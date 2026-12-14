use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

use anyhow::Result;
use chrono::Utc;
use rayon::prelude::*;

use pqc_scan_rules::{RuleSet, Severity};

use crate::model::{
    CbomEntry, DependencySbomEntry, Detection, Finding, ScanConfig, ScanResult, ScanSummary,
    ScannableFile, SourceSnippet, SourceSnippetLine,
};
use crate::{
    recommendation, risk, walker, CoverageSummary, Detector, DetectorStatus, DiagnosticCode,
    ScanDiagnostic, ScanDocument,
};

/// Work completed, not evidence of successful or complete inspection.
/// Callbacks may run concurrently; consumers must tolerate out-of-order counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanProgress {
    Enumerating,
    Inspecting { processed: u64, total: u64 },
    Aggregating,
    WritingReports,
}

pub fn scan_repository(
    config: &ScanConfig,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
) -> Result<ScanResult> {
    Ok(scan_repository_detailed(config, rules, detectors)?.into_legacy())
}

pub fn scan_repository_detailed(
    config: &ScanConfig,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
) -> Result<ScanDocument> {
    scan_with_reader(config, rules, detectors, &|path| {
        crate::safe_read::read(&config.root, path, config.max_file_size_bytes)
    })
}

/// Capture native and legacy views during one detector execution, without changing defaults.
pub fn scan_repository_native(
    config: &ScanConfig,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
    options: &crate::NativeOptions,
) -> Result<ScanDocument> {
    scan_observed_with_reader(
        config,
        rules,
        detectors,
        &|path| crate::safe_read::read(&config.root, path, config.max_file_size_bytes),
        Some(options),
        crate::FileSelection::default(),
    )
}

fn scan_with_reader<F>(
    config: &ScanConfig,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
    read: &F,
) -> Result<ScanDocument>
where
    F: Fn(&std::path::Path) -> std::io::Result<Vec<u8>> + Sync,
{
    scan_observed_with_reader(
        config,
        rules,
        detectors,
        read,
        None,
        crate::FileSelection::default(),
    )
}

fn scan_observed_with_reader<F>(
    config: &ScanConfig,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
    read: &F,
    native: Option<&crate::NativeOptions>,
    selection: crate::FileSelection,
) -> Result<ScanDocument>
where
    F: Fn(&std::path::Path) -> std::io::Result<Vec<u8>> + Sync,
{
    scan_with_progress_reader(
        config,
        rules,
        detectors,
        read,
        native,
        selection.into(),
        None,
    )
}

fn scan_with_progress_reader<F>(
    config: &ScanConfig,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
    read: &F,
    native: Option<&crate::NativeOptions>,
    selection: crate::ScanSelection,
    observer: Option<&(dyn Fn(ScanProgress) + Sync)>,
) -> Result<ScanDocument>
where
    F: Fn(&std::path::Path) -> std::io::Result<Vec<u8>> + Sync,
{
    let notify = |event| {
        if let Some(observer) = observer {
            observer(event);
        }
    };
    notify(ScanProgress::Enumerating);
    let walk = walker::walk_repository_detailed_with_scope(
        &config.root,
        config.max_file_size_bytes,
        selection,
    )?;
    let files = walk.files;
    let context = crate::RepositoryContext::new(&config.root, &files, config.max_file_size_bytes);
    let mut diagnostics = walk.diagnostics;
    let mut coverage = CoverageSummary::new();
    coverage.selected_files = files.len() as u64;
    coverage.excluded_enumerated_files = walk.excluded;
    coverage.enumeration_failed_entries = walk.failed_entries;

    let thread_count = if config.threads == 0 {
        num_cpus::get()
    } else {
        config.threads
    };
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(thread_count)
        .build()?;

    let total = files.len() as u64;
    let processed = AtomicU64::new(0);
    notify(ScanProgress::Inspecting {
        processed: 0,
        total,
    });
    let outcomes: Vec<FileOutcome> = pool.install(|| {
        files
            .par_iter()
            .map(|path| {
                let relative = walker::relative_path(&config.root, path);
                let bytes = match read(path) {
                    Ok(v) => v,
                    Err(_) => {
                        return FileOutcome {
                            detections: Vec::new(),
                            observations: Vec::new(),
                            source_occurrences: Vec::new(),
                            project_manifests: Vec::new(),
                            knowledge_record_ids: Default::default(),
                            diagnostics: vec![ScanDiagnostic::new(
                                DiagnosticCode::ReadFailed,
                                Some(relative),
                                None,
                            )],
                            disposition: FileDisposition::ReadFailed,
                            privacy: None,
                            test_ranges: Vec::new(),
                        }
                    }
                };

                let file = ScannableFile::from_bytes(path.clone(), bytes);
                let mut outcome = inspect_file(
                    &file,
                    &relative,
                    rules,
                    detectors,
                    native.is_some(),
                    context.as_ref(),
                );
                if selection.exclude_tests {
                    outcome.exclude_test_findings(&file);
                }
                outcome
            })
            .inspect(|_| {
                let processed = processed.fetch_add(1, Ordering::Relaxed) + 1;
                notify(ScanProgress::Inspecting { processed, total });
            })
            .collect()
    });
    notify(ScanProgress::Aggregating);

    let mut detections = Vec::new();
    let mut observations = Vec::new();
    let mut source_occurrences = Vec::new();
    let mut project_manifests = Vec::new();
    let mut knowledge_record_ids = BTreeSet::new();
    let mut privacy_by_file = HashMap::new();
    for outcome in outcomes {
        if let Some((path, privacy)) = outcome.privacy {
            privacy_by_file.insert(path, privacy);
        }
        use FileDisposition as D;
        if outcome.disposition != D::ReadFailed {
            coverage.read_ok_files += 1;
        }
        match outcome.disposition {
            D::ReadFailed => coverage.read_failed_files += 1,
            D::Analyzed => coverage.analyzed_files += 1,
            D::Partial => coverage.partial_files += 1,
            D::Failed => coverage.analysis_failed_files += 1,
            D::Unsupported => coverage.unsupported_files += 1,
            D::NotApplicable => coverage.not_applicable_files += 1,
            D::Unknown => coverage.unknown_files += 1,
        }
        knowledge_record_ids.extend(outcome.knowledge_record_ids);
        source_occurrences.extend(outcome.source_occurrences);
        project_manifests.extend(outcome.project_manifests);
        observations.extend(outcome.observations);
        detections.extend(outcome.detections);
        diagnostics.extend(outcome.diagnostics);
    }

    let dependency_sbom = build_dependency_sbom(&config.root, &detections);
    let runtime_profile = recommendation::RuntimeProfile::from_repository_with_knowledge_limited(
        &config.root,
        &files,
        &dependency_sbom,
        config.max_file_size_bytes,
        rules.knowledge(),
    );
    let mut findings = normalize_findings(&config.root, detections, rules);
    let occurrence_facts = recommendation::context::bind(
        &config.root,
        source_occurrences,
        &findings,
        &mut knowledge_record_ids,
    );
    let mut projects =
        recommendation::project::ProjectIndex::new(&config.root, &files, project_manifests);
    let scoped_facts: BTreeMap<_, _> = findings
        .iter()
        .map(|finding| {
            let mut facts = occurrence_facts
                .get(&finding.finding_id)
                .cloned()
                .unwrap_or_default();
            facts.extend(projects.for_finding(finding, &facts));
            (finding.finding_id.clone(), facts)
        })
        .collect();
    let (action_variants, remediation_guidance) = if let Some(kb) = rules.shared_knowledge() {
        recommendation::knowledge::annotate(
            &mut findings,
            &runtime_profile,
            kb,
            &mut knowledge_record_ids,
            &scoped_facts,
        )
    } else {
        recommendation::annotate_findings(&mut findings, &runtime_profile);
        (BTreeMap::new(), BTreeMap::new())
    };
    attach_source_snippets(
        &config.root,
        config.max_file_size_bytes,
        &mut findings,
        &privacy_by_file,
    );
    findings.sort_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then(a.location.file.cmp(&b.location.file))
    });

    let cbom = build_cbom(&findings);

    let mut summary = ScanSummary {
        total_findings: findings.len(),
        by_severity: BTreeMap::new(),
        by_risk: BTreeMap::new(),
        scanned_files: walk.stats.scanned,
        skipped_files: walk.stats.skipped,
    };

    for finding in &findings {
        *summary
            .by_severity
            .entry(finding.severity.as_str().to_string())
            .or_insert(0) += 1;
        *summary
            .by_risk
            .entry(finding.risk.as_str().to_string())
            .or_insert(0) += 1;
    }

    let sensitive_ids = findings
        .iter()
        .filter(|f| {
            privacy_by_file.get(&f.location.file).is_some_and(|p| {
                p.sensitive_match(
                    f.location.line,
                    f.location.column,
                    f.evidence.metadata.get("detector").is_none_or(|d| {
                        !matches!(
                            d.as_str(),
                            "regex_detector" | "certificate_detector" | "dependency_detector"
                        )
                    }),
                    &f.evidence.r#match,
                )
            })
        })
        .map(|f| f.finding_id.clone())
        .collect();
    // A detector may truncate a surrounding preview before we see it. Once
    // syntax is lost, protect the entire preview for files with known context.
    for f in &mut findings {
        if privacy_by_file
            .get(&f.location.file)
            .is_some_and(|p| p.protects_preview())
        {
            f.evidence.snippet_preview = "[masked-sensitive-content]".into();
        }
    }
    // Associate fixed library/configuration labels and core-redacted source
    // excerpts before raw equality material is discarded. The source-display
    // flag keeps those excerpts out of CBOM algorithm restoration.
    let mut public_source_labels = BTreeMap::new();
    for draft in &observations {
        if let Some(label) = draft.public_source_label() {
            let source_display = draft.source_api_display.as_ref() == Some(&label);
            let label = (label, source_display);
            for binding in &draft.bindings {
                if let Some(key) = binding.key(&config.root) {
                    public_source_labels
                        .entry(key)
                        .and_modify(|old| {
                            if *old != Some(label.clone()) {
                                *old = None;
                            }
                        })
                        .or_insert(Some(label.clone()));
                }
            }
        }
    }
    let safe_finding_labels: Vec<_> = findings
        .iter()
        .map(|f| {
            public_source_labels
                .get(&(
                    f.rule_id.clone(),
                    f.location.file.clone(),
                    f.location.line,
                    f.location.column,
                    f.evidence.r#match.clone(),
                ))
                .cloned()
                .flatten()
        })
        .collect();
    let safe_cbom_labels: BTreeMap<_, _> = findings
        .iter()
        .zip(&safe_finding_labels)
        .filter_map(|(f, label)| {
            label
                .as_ref()
                // API excerpts are presentation only. CBOM has no column and
                // can represent several calls on one source line; assigning a
                // particular call name would invent an algorithm identity.
                .filter(|(_, source_display)| !source_display)
                .map(|label| {
                    (
                        (
                            format!("{}:{}", f.location.file, f.location.line),
                            f.category.clone(),
                            f.evidence.r#match.clone(),
                        ),
                        label.0.clone(),
                    )
                })
        })
        .collect();
    let safe_cbom_labels: Vec<_> = cbom
        .iter()
        .map(|r| {
            safe_cbom_labels
                .get(&(
                    r.location.clone(),
                    r.usage_type.clone(),
                    r.algorithm.clone(),
                ))
                .cloned()
        })
        .collect();
    let legacy = ScanResult {
        generated_at: Utc::now(),
        findings,
        cbom,
        dependency_sbom,
        summary,
    };
    let mut document = ScanDocument::new(legacy, diagnostics, coverage, config);
    document.remediation_guidance = remediation_guidance;
    document.knowledge_presentation = crate::knowledge::KnowledgePresentation::capture(
        rules,
        &document.legacy().findings,
        &mut knowledge_record_ids,
        action_variants,
    );
    if let Some(presentation) = &mut document.knowledge_presentation {
        presentation.bind_migrations(&document.remediation_guidance);
    }
    document.knowledge_record_ids.extend(knowledge_record_ids);
    document.knowledge_record_ids.extend(
        observations
            .iter()
            .flat_map(|o| o.knowledge_record_ids.iter().cloned()),
    );
    document.record_secret_exclusion_policy();
    if !selection.files.include_non_scannable {
        document.record_binary_exclusion_policy();
    }
    if selection.exclude_tests {
        document.record_test_exclusion_policy();
    }
    if walk.custom_excludes {
        document.record_custom_exclusion_policy();
    }
    if let Some(options) = native {
        let native = crate::inventory::NativeScan::build(
            &config.root,
            rules,
            &document.legacy().findings,
            observations,
            options,
            serde_json::to_value(document.diagnostics_report())?,
            &document.legacy().generated_at.to_rfc3339(),
        );
        document
            .knowledge_record_ids
            .extend(native.knowledge_record_ids.iter().cloned());
        document = document.with_native(native);
    }
    let display_reference_ids: HashSet<_> = document
        .legacy()
        .findings
        .iter()
        .filter(|f| {
            f.evidence
                .metadata
                .get("reference_kind")
                .is_some_and(|s| s == "display_text")
                && f.description
                    == "An algorithm name appears in non-executable text or a symbol declaration."
        })
        .map(|f| f.finding_id.clone())
        .collect();
    crate::privacy::sanitize_with_context(document.legacy_mut(), &sensitive_ids);
    for finding in &mut document.legacy_mut().findings {
        if privacy_by_file
            .get(&finding.location.file)
            .is_some_and(|p| p.restricts_source_matches())
        {
            // Metadata is detector-owned and may duplicate a secret token. Native
            // typed facts have already been constructed without raw metadata.
            for value in finding.evidence.metadata.values_mut() {
                *value = "[masked-sensitive-content]".into();
            }
        }
        // Restore only the fixed classification produced before sanitization,
        // never a scanned token, preview or arbitrary detector metadata value.
        if display_reference_ids.contains(&finding.finding_id) {
            finding
                .evidence
                .metadata
                .insert("reference_kind".into(), "display_text".into());
        }
    }
    for (finding, label) in document
        .legacy_mut()
        .findings
        .iter_mut()
        .zip(safe_finding_labels)
    {
        if let Some((label, _)) = label {
            finding.evidence.r#match = label;
        }
        // Producer previews may already be shortened. Use the sanitized source
        // window rather than trying to reconstruct lost credential syntax.
        if let Some(snippet) = &finding.source_snippet {
            finding.evidence.snippet_preview = snippet
                .lines
                .iter()
                .map(|l| l.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(240)
                .collect();
        }
    }
    for (row, label) in document.legacy_mut().cbom.iter_mut().zip(safe_cbom_labels) {
        if let Some(label) = label {
            row.algorithm = label;
        }
    }
    Ok(document)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileDisposition {
    ReadFailed,
    Analyzed,
    Partial,
    Failed,
    Unsupported,
    NotApplicable,
    Unknown,
}

struct FileOutcome {
    detections: Vec<Detection>,
    observations: Vec<crate::ObservationDraft>,
    source_occurrences: Vec<recommendation::context::SourceOccurrence>,
    project_manifests: Vec<recommendation::project::ProjectManifest>,
    knowledge_record_ids: BTreeSet<String>,
    diagnostics: Vec<ScanDiagnostic>,
    disposition: FileDisposition,
    privacy: Option<(String, crate::privacy::SourcePrivacy)>,
    test_ranges: Vec<std::ops::Range<usize>>,
}

impl FileOutcome {
    fn exclude_test_findings(&mut self, file: &ScannableFile) {
        let Some(text) = file.text.as_deref() else {
            return;
        };
        if self.test_ranges.is_empty() {
            return;
        }
        let starts: Vec<_> = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        let mut omitted = std::collections::HashSet::new();
        self.detections.retain(|d| {
            let line = d
                .location
                .line
                .checked_sub(1)
                .and_then(|line| starts.get(line))
                .copied();
            let column = d.location.column.checked_sub(1);
            // Legacy producers use character or UTF-8 byte columns. Accept only
            // exact source matches and retain any ambiguity crossing the scope.
            let candidates = line
                .zip(column)
                .map(|(line, column)| {
                    let rest = text[line..].split('\n').next().unwrap_or("");
                    [
                        (column < rest.len()).then(|| line + column),
                        rest.char_indices()
                            .nth(column)
                            .map(|(offset, _)| line + offset),
                    ]
                })
                .unwrap_or([None, None]);
            let mut exact = candidates
                .into_iter()
                .flatten()
                .filter_map(|start| {
                    let end = start.checked_add(d.evidence.r#match.len())?;
                    (start < end && text.get(start..end) == Some(d.evidence.r#match.as_str()))
                        .then_some(start..end)
                })
                .peekable();
            let drop = exact.peek().is_some()
                && exact.all(|span| {
                    self.test_ranges
                        .iter()
                        .any(|r| r.start <= span.start && span.end <= r.end && r.end <= text.len())
                });
            if drop {
                omitted.insert((
                    Some(d.rule_id.clone()),
                    Some(d.location.line),
                    Some(d.location.column),
                ));
            }
            !drop
        });
        for d in &self.detections {
            omitted.remove(&(
                Some(d.rule_id.clone()),
                Some(d.location.line),
                Some(d.location.column),
            ));
        }
        self.observations
            .retain(|o| !omitted.contains(&(o.rule_id.clone(), o.target.line, o.target.column)));
    }
}

fn inspect_file(
    file: &ScannableFile,
    relative: &str,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
    native: bool,
    context: Option<&crate::RepositoryContext>,
) -> FileOutcome {
    let mut source_privacy = file
        .text
        .as_deref()
        .map(crate::privacy::SourcePrivacy::from_text)
        .unwrap_or_default();
    let source_offsets = native
        .then(|| {
            file.text
                .as_deref()
                .and_then(|text| crate::text_encoding::source_offsets(&file.bytes, text))
        })
        .flatten();
    let mut observations = Vec::new();
    let mut source_occurrences = Vec::new();
    let mut project_manifests = Vec::new();
    let mut knowledge_record_ids = BTreeSet::new();
    let mut detections = Vec::new();
    let mut diagnostics = Vec::new();
    let mut typed_source_references_only = false;
    let mut test_ranges = Vec::new();
    let mut display_ranges = Vec::new();
    let mut public_algorithm_ranges =
        std::collections::BTreeMap::<(usize, usize), BTreeSet<String>>::new();
    let (mut complete, mut failed, mut unsupported, mut partial, mut unknown) =
        (false, false, false, false, detectors.is_empty());
    if detectors.is_empty() {
        diagnostics.push(ScanDiagnostic::new(DiagnosticCode::NoDetectors, None, None));
    }
    for detector in detectors {
        let mut explanation = None;
        let code = match detector.detect_in_repository(file, rules, context, native) {
            Err(_) => {
                failed = true;
                Some(DiagnosticCode::DetectorFailed)
            }
            Ok(outcome) => {
                for (range, name) in outcome.public_algorithm_ranges() {
                    if range.start < range.end
                        && file.text.as_ref().is_some_and(|t| range.end <= t.len())
                    {
                        let names = public_algorithm_ranges
                            .entry((range.start, range.end))
                            .or_default();
                        if names.len() < 16 {
                            names.insert(name.clone());
                        }
                    }
                }
                typed_source_references_only |= outcome.typed_source_references_only();
                if outcome.sensitive_source_context() {
                    source_privacy.protect_source_context();
                }
                test_ranges.extend_from_slice(outcome.test_ranges());
                display_ranges.extend_from_slice(outcome.display_ranges());
                if let Some(text) = &file.text {
                    source_privacy.add_sensitive_ranges(text, outcome.sensitive_ranges());
                }
                explanation = outcome.diagnostic_message().map(str::to_owned);
                let code = match outcome.status() {
                    DetectorStatus::Complete => {
                        complete = true;
                        None
                    }
                    DetectorStatus::NotApplicable => None,
                    DetectorStatus::Unsupported => {
                        unsupported = true;
                        Some(DiagnosticCode::DetectorUnsupported)
                    }
                    DetectorStatus::Partial => {
                        partial = true;
                        Some(DiagnosticCode::DetectorPartial)
                    }
                    DetectorStatus::Truncated => {
                        partial = true;
                        Some(DiagnosticCode::DetectorTruncated)
                    }
                    DetectorStatus::NotReported => {
                        unknown = true;
                        Some(DiagnosticCode::DetectorNotReported)
                    }
                };
                if let Some(kb) = rules.shared_knowledge() {
                    knowledge_record_ids.extend(
                        outcome
                            .knowledge_record_ids()
                            .iter()
                            .filter(|id| kb.verified(id).is_some())
                            .cloned(),
                    );
                }
                source_occurrences.extend(outcome.source_occurrences().iter().cloned());
                project_manifests.extend(
                    outcome
                        .project_manifests()
                        .iter()
                        .filter(|m| m.belongs_to(file))
                        .cloned(),
                );
                observations.extend(outcome.observations().iter().cloned());
                detections.extend(outcome.into_detections());
                code
            }
        };
        if let Some(code) = code {
            // Legacy coverage notices are detector-wide, avoiding one duplicate per file.
            let target =
                (code != DiagnosticCode::DetectorNotReported).then(|| relative.to_string());
            diagnostics.push(
                ScanDiagnostic::new(code, target, Some(detector.name().into()))
                    .with_explanation(explanation.as_deref()),
            );
        }
    }
    // Build presentation from the inspected snapshot after all producers have
    // supplied secret spans, before native byte-coordinate conversion.
    for draft in &mut observations {
        if !draft.source_api_typed {
            if let Some((start, end)) = draft
                .target
                .byte_start
                .zip(draft.target.byte_end)
                .filter(|(a, b)| a < b)
            {
                if let Some(((_, public_end), names)) = public_algorithm_ranges
                    .range(..=(start, usize::MAX))
                    .next_back()
                {
                    if end <= *public_end {
                        draft.use_public_algorithm_literal(names);
                    }
                }
            }
        }
        if draft.source_api_display.is_some() {
            draft.source_api_display = file.text.as_deref().and_then(|text| {
                let (start, end) = draft.source_span()?;
                source_privacy.source_excerpt(text, start, end)
            });
        }
        if !draft.source_api_typed
            && source_privacy.sensitive(
                draft.target.line.unwrap_or(0),
                draft.target.column.unwrap_or(0),
                true,
            )
        {
            draft.algorithms.clear();
        }
        if matches!(
            draft.method.as_str(),
            "lexical_match" | "ast_pattern" | "configuration_match"
        ) {
            if let Some(map) = &source_offsets {
                let raw = |offset: usize| {
                    map.binary_search_by_key(&offset, |p| p.0)
                        .ok()
                        .map(|i| map[i].1)
                };
                draft.target.byte_start = draft.target.byte_start.and_then(raw);
                draft.target.byte_end = draft.target.byte_end.and_then(raw);
            }
        }
    }
    observations = observations
        .into_iter()
        .map(|draft| draft.bind_to_inspected_file(&file.path, relative))
        .collect();
    // Every admitted text family uses the protected inspected snapshot. The
    // fallback loader still withholds dependency containers without a snapshot.
    if !detections.is_empty() {
        if let Some(text) = &file.text {
            source_privacy.capture_source(text);
        }
    }
    if file.text.is_none()
        && crate::text_encoding::has_wide_bom(&file.bytes)
        && !crate::file_selection::is_secret_key_path(&file.path)
    {
        unsupported = true;
        diagnostics.push(ScanDiagnostic::new(
            DiagnosticCode::DetectorUnsupported,
            Some(relative.into()),
            Some("text_decoder".into()),
        ));
    }
    if typed_source_references_only || source_privacy.restricts_source_matches() {
        // Opaque lexical tokens in a key-bearing source file may themselves be
        // key payload. Preserve occurrences/links, but never promote payload
        // vocabulary to an algorithm. Explicit finite source API facts survive.
        for draft in &mut observations {
            if !draft.source_api_typed
                && matches!(
                    draft.method.as_str(),
                    "lexical_match" | "ast_pattern" | "configuration_match"
                )
            {
                draft.algorithms.clear();
            }
        }
    }
    recommendation::context::validate_file(file, &mut source_occurrences);
    for occurrence in &mut source_occurrences {
        occurrence.mark_display(&display_ranges);
    }
    let privacy = (!source_privacy.is_empty()).then(|| (relative.to_owned(), source_privacy));
    mark_display_references(
        &mut detections,
        file,
        &display_ranges,
        rules.knowledge(),
        &mut knowledge_record_ids,
    );
    let usable = complete || !detections.is_empty();
    let disposition = if partial || ((failed || unsupported) && usable) {
        FileDisposition::Partial
    } else if failed {
        FileDisposition::Failed
    } else if unsupported {
        FileDisposition::Unsupported
    } else if unknown {
        FileDisposition::Unknown
    } else if complete {
        FileDisposition::Analyzed
    } else {
        FileDisposition::NotApplicable
    };
    FileOutcome {
        knowledge_record_ids,
        observations,
        source_occurrences,
        project_manifests,
        detections,
        diagnostics,
        disposition,
        privacy,
        test_ranges,
    }
}

fn mark_display_references(
    detections: &mut [Detection],
    file: &ScannableFile,
    ranges: &[std::ops::Range<usize>],
    knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
    consulted: &mut BTreeSet<String>,
) {
    let Some(text) = file.text.as_deref() else {
        return;
    };
    if ranges.is_empty() {
        return;
    }
    let starts: Vec<_> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .collect();
    for d in detections {
        if !matches!(
            d.evidence.r#type.as_str(),
            "regex_match" | "tree_sitter_match"
        ) {
            continue;
        }
        let Some(line) = d
            .location
            .line
            .checked_sub(1)
            .and_then(|i| starts.get(i))
            .copied()
        else {
            continue;
        };
        let Some(column) = d.location.column.checked_sub(1) else {
            continue;
        };
        let rest = text[line..].split('\n').next().unwrap_or("");
        let offsets = [
            (column < rest.len()).then(|| line + column),
            rest.char_indices().nth(column).map(|(i, _)| line + i),
        ];
        let mut exact = offsets
            .into_iter()
            .flatten()
            .filter_map(|start| {
                let matched = d.evidence.r#match.as_str();
                let end = start.checked_add(matched.len())?;
                let raw = if text.get(start..end) == Some(matched) {
                    matched
                } else {
                    // Long regex previews are masked. Recover only a bounded
                    // public TLS suite token, requiring the exact same preview;
                    // never reconstruct arbitrary source or private-key data.
                    let rest = text.get(start..)?;
                    let size = rest
                        .bytes()
                        .take(129)
                        .take_while(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
                        .count();
                    if size > 128 {
                        return None;
                    }
                    let token = rest.get(..size)?;
                    if !token.starts_with("TLS_")
                        || !token.contains("_WITH_")
                        || crate::model::mask_preview(token) != matched
                    {
                        return None;
                    }
                    token
                };
                let token = raw.trim_matches(['\'', '"']).to_ascii_uppercase();
                let classification = knowledge.display_reference(&token)?;
                consulted.insert(classification.id.clone());
                Some(start..start.checked_add(raw.len())?)
            })
            .peekable();
        if exact.peek().is_some()
            && exact.all(|span| {
                ranges
                    .iter()
                    .any(|r| r.start <= span.start && span.end <= r.end && r.end <= text.len())
            })
        {
            d.evidence
                .metadata
                .insert("reference_kind".into(), "display_text".into());
        }
    }
}

fn normalize_findings(
    root: &std::path::Path,
    detections: Vec<Detection>,
    rules: &RuleSet,
) -> Vec<Finding> {
    let mut dedup = HashSet::new();
    let mut findings = Vec::new();

    for detection in detections {
        let rule = match rules.get(&detection.rule_id) {
            Some(v) => v,
            None => continue,
        };

        let relative_file = relativize_path(root, &detection.location.file);
        let finding_id = make_finding_id(
            &rule.id,
            &relative_file,
            detection.location.line,
            detection.location.column,
            &detection.evidence.r#match,
        );
        if !dedup.insert(finding_id.clone()) {
            continue;
        }
        let display_reference = detection
            .evidence
            .metadata
            .get("reference_kind")
            .is_some_and(|s| s == "display_text");
        let severity = if display_reference {
            pqc_scan_rules::Severity::Info
        } else {
            risk::adjusted_severity(rule, &detection)
        };

        let description = rule
            .description
            .clone()
            .unwrap_or_else(|| format!("Rule {} matched a quantum-relevant crypto usage", rule.id));

        findings.push(Finding {
            finding_id,
            rule_id: rule.id.clone(),
            category: rule.category.clone(),
            risk: rule.risk,
            severity,
            confidence: rule.confidence,
            description: if display_reference { "An algorithm name appears in non-executable text or a symbol declaration.".into() } else { description },
            migration_hint: if display_reference { "This text alone does not establish cryptographic use. Inspect the implementation and effective configuration separately.".into() } else { rule.migration_hint.clone() },
            location: crate::model::Location {
                file: relative_file,
                line: detection.location.line,
                column: detection.location.column,
            },
            evidence: detection.evidence,
            recommended_actions: Vec::new(),
            source_snippet: None,
        });
    }

    findings
}

fn make_finding_id(
    rule_id: &str,
    file: &str,
    line: usize,
    column: usize,
    evidence: &str,
) -> String {
    crate::identity::native_id(
        "finding",
        &[
            rule_id,
            file,
            &line.to_string(),
            &column.to_string(),
            evidence,
        ],
    )
}

fn relativize_path(root: &std::path::Path, path: &str) -> String {
    walker::relative_path(root, std::path::Path::new(path))
}

fn build_cbom(findings: &[Finding]) -> Vec<CbomEntry> {
    let mut seen = HashSet::new();
    let mut cbom = Vec::new();

    for finding in findings {
        let location = format!("{}:{}", finding.location.file, finding.location.line);
        let key = (
            finding.rule_id.as_str(),
            finding.location.file.as_str(),
            finding.location.line,
            finding.evidence.r#match.as_str(),
        );
        if !seen.insert(key) {
            continue;
        }

        cbom.push(CbomEntry {
            component: finding
                .location
                .file
                .split('/')
                .next()
                .unwrap_or("repo")
                .to_string(),
            algorithm: finding.evidence.r#match.clone(),
            usage_type: finding.category.clone(),
            location,
            quantum_risk: finding.risk,
            migration_hint: finding.migration_hint.clone(),
        });
    }

    cbom
}

fn build_dependency_sbom(
    root: &std::path::Path,
    detections: &[Detection],
) -> Vec<DependencySbomEntry> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for detection in detections {
        let meta = &detection.evidence.metadata;
        let marker = meta
            .get("inventory_type")
            .map(|x| x.as_str())
            .unwrap_or_default();
        if marker != "dependency" {
            continue;
        }

        let name = meta.get("dep_name").cloned().unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let version = meta
            .get("dep_version")
            .cloned()
            .unwrap_or_else(|| "unknown".to_string());
        let ecosystem = meta
            .get("dep_ecosystem")
            .cloned()
            .unwrap_or_else(|| "unknown".to_string());
        let source_type = meta
            .get("dep_source_type")
            .cloned()
            .unwrap_or_else(|| "manifest".to_string());
        let purl = meta.get("dep_purl").cloned().unwrap_or_default();
        let source_file = relativize_path(root, &detection.location.file);

        let dedup_key = format!("{}:{}:{}:{}", ecosystem, name, version, source_file);
        if !seen.insert(dedup_key) {
            continue;
        }

        out.push(DependencySbomEntry {
            name,
            version,
            ecosystem,
            source_file,
            source_type,
            purl,
        });
    }

    out.sort_by(|a, b| {
        a.ecosystem
            .cmp(&b.ecosystem)
            .then(a.name.cmp(&b.name))
            .then(a.version.cmp(&b.version))
            .then(a.source_file.cmp(&b.source_file))
    });
    out
}

pub fn exceeds_fail_threshold(findings: &[Finding], threshold: Severity) -> bool {
    findings.iter().any(|f| f.severity >= threshold)
}

fn attach_source_snippets(
    root: &std::path::Path,
    max_bytes: usize,
    findings: &mut [Finding],
    privacy: &HashMap<String, crate::privacy::SourcePrivacy>,
) {
    let mut text_cache: HashMap<String, CachedSnippetSource> = HashMap::new();

    for finding in findings {
        if finding.evidence.r#type == "private_key" {
            finding.source_snippet = Some(SourceSnippet {
                lines: vec![SourceSnippetLine {
                    line: finding.location.line,
                    text: "[masked-private-key-material]".to_string(),
                    highlighted: true,
                }],
            });
            continue;
        }

        let rel_file = finding.location.file.clone();
        let source = text_cache.entry(rel_file.clone()).or_insert_with(|| {
            if let Some(lines) = privacy.get(&rel_file).and_then(|p| p.source_lines.as_ref()) {
                CachedSnippetSource::TextLines(
                    lines.iter().map(|l| sanitize_source_line(l)).collect(),
                )
            } else if privacy
                .get(&rel_file)
                .is_some_and(|p| p.masks_source_context())
            {
                CachedSnippetSource::MaskedSensitiveFile
            } else {
                load_snippet_source(
                    root,
                    &if root.is_file()
                        && root.file_name().is_some_and(|n| {
                            std::path::Path::new(n) == std::path::Path::new(&rel_file)
                        })
                    {
                        root.to_path_buf()
                    } else {
                        root.join(&rel_file)
                    },
                    max_bytes,
                )
            }
        });

        finding.source_snippet = match source {
            CachedSnippetSource::MaskedSensitiveFile => {
                finding.evidence.snippet_preview = "[masked-sensitive-file-content]".to_string();
                Some(SourceSnippet {
                    lines: vec![SourceSnippetLine {
                        line: finding.location.line,
                        text: "[masked-sensitive-file-content]".to_string(),
                        highlighted: true,
                    }],
                })
            }
            CachedSnippetSource::TextLines(all_lines) => {
                build_source_snippet(all_lines, finding.location.line, 2, 2)
            }
            CachedSnippetSource::Unavailable => None,
        };
    }
}

enum CachedSnippetSource {
    MaskedSensitiveFile,
    TextLines(Vec<String>),
    Unavailable,
}

fn load_snippet_source(
    root: &std::path::Path,
    path: &std::path::Path,
    max_bytes: usize,
) -> CachedSnippetSource {
    let bytes = match crate::safe_read::read(root, path, max_bytes) {
        Ok(v) => v,
        Err(_) => return CachedSnippetSource::Unavailable,
    };
    let Some(raw) = crate::model::ScannableFile::from_bytes(path.to_path_buf(), bytes).text else {
        return CachedSnippetSource::Unavailable;
    };
    // Locator credentials can be escaped or live outside parsed dependency records.
    // Never copy source context from these containers into any report.
    if contains_private_key_marker(&raw)
        || crate::classifier::is_dependency_manifest(path)
        || crate::classifier::is_sbom_file(path)
    {
        return CachedSnippetSource::MaskedSensitiveFile;
    }

    let sanitized = mask_private_key_blocks(&raw);
    CachedSnippetSource::TextLines(sanitized.lines().map(sanitize_source_line).collect())
}

fn build_source_snippet(
    lines: &[String],
    target_line: usize,
    before: usize,
    after: usize,
) -> Option<SourceSnippet> {
    if lines.is_empty() || target_line == 0 {
        return None;
    }

    let target_idx = usize::min(target_line - 1, lines.len() - 1);
    let start = target_idx.saturating_sub(before);
    let end = usize::min(target_idx.saturating_add(after), lines.len() - 1);

    let mut snippet_lines = Vec::new();
    for (idx, text) in lines.iter().enumerate().take(end + 1).skip(start) {
        snippet_lines.push(SourceSnippetLine {
            line: idx + 1,
            text: sanitize_source_line(text),
            highlighted: idx == target_idx,
        });
    }

    if snippet_lines.is_empty() {
        None
    } else {
        Some(SourceSnippet {
            lines: snippet_lines,
        })
    }
}

fn sanitize_source_line(line: &str) -> String {
    if looks_like_private_key_line(line) {
        return "[masked-private-key-material]".to_string();
    }
    if looks_like_base64_secret(line) {
        return "[masked-sensitive-content]".to_string();
    }

    let mut out = crate::privacy::redact_text(line).replace('\r', "");
    if out.chars().count() > 240 {
        out = out.chars().take(240).collect::<String>();
        out.push_str("...");
    }
    out
}

fn looks_like_private_key_line(line: &str) -> bool {
    let upper = line.to_ascii_uppercase();
    upper.contains("BEGIN RSA PRIVATE KEY")
        || upper.contains("BEGIN PRIVATE KEY")
        || upper.contains("BEGIN OPENSSH PRIVATE KEY")
        || upper.contains("END RSA PRIVATE KEY")
        || upper.contains("END PRIVATE KEY")
        || upper.contains("END OPENSSH PRIVATE KEY")
}

fn contains_private_key_marker(text: &str) -> bool {
    let upper = text.to_ascii_uppercase();
    upper.contains("BEGIN RSA PRIVATE KEY")
        || upper.contains("BEGIN PRIVATE KEY")
        || upper.contains("BEGIN OPENSSH PRIVATE KEY")
        || upper.contains("BEGIN EC PRIVATE KEY")
        || upper.contains("BEGIN DSA PRIVATE KEY")
        || upper.contains("BEGIN ENCRYPTED PRIVATE KEY")
}

fn mask_private_key_blocks(text: &str) -> String {
    let mut out = String::new();
    let mut in_private_key_block = false;

    for line in text.lines() {
        let upper = line.to_ascii_uppercase();
        let is_begin = upper.contains("BEGIN RSA PRIVATE KEY")
            || upper.contains("BEGIN PRIVATE KEY")
            || upper.contains("BEGIN OPENSSH PRIVATE KEY");
        let is_end = upper.contains("END RSA PRIVATE KEY")
            || upper.contains("END PRIVATE KEY")
            || upper.contains("END OPENSSH PRIVATE KEY");

        if is_begin {
            in_private_key_block = true;
        }

        if in_private_key_block {
            out.push_str("[masked-private-key-material]\n");
        } else {
            out.push_str(line);
            out.push('\n');
        }

        if is_end {
            in_private_key_block = false;
        }
    }

    out
}

fn looks_like_base64_secret(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.len() < 64 || trimmed.chars().any(char::is_whitespace) {
        return false;
    }

    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=' | '-' | '_'))
    {
        return false;
    }

    trimmed.starts_with("MII") || trimmed.ends_with('=')
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(prefix: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock drift")
            .as_nanos();
        dir.push(format!("pqc-scan-{prefix}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn inline_test_filter_retains_masked_normalized_and_shared_location_observations() {
        let text = "#[cfg(test)] mod checks {\nconst ALG: &str = \"RS256\";\nconst KEY: &str = \"-----BEGIN PRIVATE KEY-----\";\nfn example() { alias_call(); }\n}\n";
        let file = ScannableFile::from_bytes(PathBuf::from("sample.rs"), text.as_bytes().to_vec());
        let make = |original: &str, reported: String| {
            let offset = text.find(original).unwrap();
            let (line, column) = crate::model::line_col_for_offset(text, offset);
            Detection {
                rule_id: "SOURCE_FACT".into(),
                location: crate::Location {
                    file: "sample.rs".into(),
                    line,
                    column,
                },
                evidence: crate::Evidence {
                    r#type: "test".into(),
                    r#match: reported,
                    snippet_preview: String::new(),
                    metadata: BTreeMap::new(),
                },
            }
        };
        let header = "-----BEGIN PRIVATE KEY-----";
        let masked = crate::model::mask_preview(header);
        assert_ne!(masked, header);
        let detections = vec![
            make("RS256", "RS256".into()),
            make(header, header.into()),
            make(header, masked.clone()),
            make("alias_call()", "canonical_api()".into()),
        ];
        let observations = detections
            .iter()
            .map(|d| {
                crate::ObservationDraft::source(d, crate::ObservationMethod::AstPattern, "", None)
            })
            .collect();
        let range = 0..text.len();
        let mut outcome = FileOutcome {
            detections,
            observations,
            source_occurrences: Vec::new(),
            project_manifests: Vec::new(),
            knowledge_record_ids: Default::default(),
            diagnostics: vec![],
            disposition: FileDisposition::Analyzed,
            privacy: None,
            test_ranges: vec![range],
        };
        outcome.exclude_test_findings(&file);
        let retained: Vec<_> = outcome
            .detections
            .iter()
            .map(|d| d.evidence.r#match.as_str())
            .collect();
        assert_eq!(retained, [masked.as_str(), "canonical_api()"]);
        assert_eq!(outcome.observations.len(), 3);
        let exact_line = crate::model::line_col_for_offset(text, text.find("RS256").unwrap()).0;
        assert!(outcome
            .observations
            .iter()
            .all(|o| o.target.line != Some(exact_line)));
        // A kept masked record shares the header's source position. Preserve
        // both native observations there instead of deleting by position alone.
        let header_line = crate::model::line_col_for_offset(text, text.find(header).unwrap()).0;
        assert_eq!(
            outcome
                .observations
                .iter()
                .filter(|o| o.target.line == Some(header_line))
                .count(),
            2
        );
    }

    #[test]
    fn inline_test_filter_retains_cross_boundary_unlocated_and_ambiguous_columns() {
        for (text, range, line, column, reported) in [
            ("RS256", 0..3, 1, 1, "RS256"),
            ("RS256", 0..5, 0, 1, "RS256"),
            ("RS256", 0..5, 1, 0, "RS256"),
            ("RS256", 0..5, 1, usize::MAX, "RS256"),
            ("RS256", 0..99, 1, 1, "RS256"),
            // The byte-column reading points outside the scope, while the
            // character-column reading points inside it. Keep the ambiguity.
            ("😀RSARSA", 7..10, 1, 5, "RSA"),
        ] {
            let file =
                ScannableFile::from_bytes(PathBuf::from("sample.rs"), text.as_bytes().to_vec());
            let d = Detection {
                rule_id: "SOURCE_FACT".into(),
                location: crate::Location {
                    file: "sample.rs".into(),
                    line,
                    column,
                },
                evidence: crate::Evidence {
                    r#type: "test".into(),
                    r#match: reported.into(),
                    snippet_preview: String::new(),
                    metadata: BTreeMap::new(),
                },
            };
            let observations = vec![crate::ObservationDraft::source(
                &d,
                crate::ObservationMethod::AstPattern,
                "",
                None,
            )];
            let mut outcome = FileOutcome {
                detections: vec![d],
                observations,
                source_occurrences: Vec::new(),
                project_manifests: Vec::new(),
                knowledge_record_ids: Default::default(),
                diagnostics: vec![],
                disposition: FileDisposition::Analyzed,
                privacy: None,
                test_ranges: vec![range],
            };
            outcome.exclude_test_findings(&file);
            assert_eq!(outcome.detections.len(), 1, "{text}: {line}:{column}");
            assert_eq!(outcome.observations.len(), 1);
        }
    }

    #[test]
    fn secret_files_never_reach_reader_or_detectors_even_with_scope_override() {
        let root = temp_dir("secret-exclusion");
        let names = [
            "id_rsa",
            "privkey.pem",
            "server.key",
            "bundle.p12",
            "bundle.pfx",
            "store.jks",
        ];
        for name in names {
            fs::write(root.join(name), "SYNTHETIC_EXCLUDED RS256").unwrap();
        }
        fs::write(root.join("public.txt"), "RS256").unwrap();
        fs::write(root.join(".pqcignore"), "!*.key\n!*.pfx\n").unwrap();
        for include_non_scannable in [false, true] {
            let calls = std::sync::Mutex::new(Vec::new());
            let read = |path: &std::path::Path| {
                calls.lock().unwrap().push(path.to_path_buf());
                assert_eq!(path.file_name().unwrap(), "public.txt");
                fs::read(path)
            };
            let document = scan_observed_with_reader(
                &test_config(root.clone()),
                &test_rules(),
                &[Arc::new(CompleteDetector)],
                &read,
                None,
                crate::FileSelection {
                    include_non_scannable,
                },
            )
            .unwrap();
            assert_eq!(*calls.lock().unwrap(), vec![root.join("public.txt")]);
            assert_eq!(document.coverage().selected_files(), 1);
            assert_eq!(
                document.coverage().excluded_enumerated_files(),
                names.len() as u64 + 1
            );
            assert!(serde_json::to_string(&document.diagnostics_report())
                .unwrap()
                .contains(crate::file_selection::SECRET_POLICY_LABEL));
            for name in names {
                let document = scan_observed_with_reader(
                    &test_config(root.join(name)),
                    &test_rules(),
                    &[],
                    &|_| panic!("excluded file was opened"),
                    None,
                    crate::FileSelection {
                        include_non_scannable,
                    },
                )
                .unwrap();
                assert_eq!(document.coverage().selected_files(), 0);
                assert_eq!(document.coverage().excluded_enumerated_files(), 1);
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn progress_counts_attempts_including_read_failures_without_changing_results() {
        let root = temp_dir("progress");
        fs::write(root.join("ok.js"), "RS256").unwrap();
        fs::write(root.join("unreadable.js"), "RS256").unwrap();
        let config = test_config(root.clone());
        let rules = test_rules();
        let detectors: Vec<Arc<dyn Detector>> = vec![Arc::new(CompleteDetector)];
        let read = |path: &std::path::Path| {
            if path.ends_with("unreadable.js") {
                Err(std::io::ErrorKind::PermissionDenied.into())
            } else {
                fs::read(path)
            }
        };
        let events = std::sync::Mutex::new(Vec::new());
        let observer = |event| events.lock().unwrap().push(event);
        let observed = scan_with_progress_reader(
            &config,
            &rules,
            &detectors,
            &read,
            None,
            crate::ScanSelection::default(),
            Some(&observer),
        )
        .unwrap();
        let ordinary = scan_with_reader(&config, &rules, &detectors, &read).unwrap();
        assert_eq!(
            serde_json::to_value(&observed.legacy().findings).unwrap(),
            serde_json::to_value(&ordinary.legacy().findings).unwrap()
        );
        assert_eq!(
            serde_json::to_value(observed.coverage()).unwrap(),
            serde_json::to_value(ordinary.coverage()).unwrap()
        );
        assert_eq!(observed.coverage().read_failed_files, 1);
        let events = events.into_inner().unwrap();
        assert_eq!(events.first(), Some(&ScanProgress::Enumerating));
        assert_eq!(events.last(), Some(&ScanProgress::Aggregating));
        let mut counts: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                ScanProgress::Inspecting { processed, total } => {
                    assert_eq!(*total, 2);
                    Some(*processed)
                }
                _ => None,
            })
            .collect();
        counts.sort();
        assert_eq!(counts, vec![0, 1, 2]);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn empty_scan_reports_zero_work_and_enumeration_error_is_not_completion() {
        let root = temp_dir("empty-progress");
        let events = std::sync::Mutex::new(Vec::new());
        let observer = |event| events.lock().unwrap().push(event);
        let config = test_config(root.clone());
        scan_repository_with_progress(
            &config,
            &test_rules(),
            &[],
            crate::FileSelection::default(),
            None,
            Some(&observer),
        )
        .unwrap();
        assert_eq!(
            *events.lock().unwrap(),
            vec![
                ScanProgress::Enumerating,
                ScanProgress::Inspecting {
                    processed: 0,
                    total: 0
                },
                ScanProgress::Aggregating
            ]
        );
        fs::remove_dir_all(&root).unwrap();
        events.lock().unwrap().clear();
        assert!(scan_repository_with_progress(
            &config,
            &test_rules(),
            &[],
            crate::FileSelection::default(),
            None,
            Some(&observer)
        )
        .is_err());
        assert_eq!(*events.lock().unwrap(), vec![ScanProgress::Enumerating]);
    }

    #[test]
    fn finding_identity_frames_every_boundary_and_uses_full_versioned_digest() {
        assert_ne!(
            make_finding_id("R", "p", 1, 23, "x"),
            make_finding_id("R", "p", 12, 3, "x")
        );
        assert_ne!(
            make_finding_id("AB", "C", 1, 1, "x"),
            make_finding_id("A", "BC", 1, 1, "x")
        );
        assert_ne!(
            make_finding_id("R", "p", 1, 2, "3x"),
            make_finding_id("R", "p", 1, 23, "x")
        );
        assert_ne!(
            make_finding_id("R", "日本😀.js", 1, 1, ""),
            make_finding_id("R", "日本😀.js", 1, 1, "x")
        );
        assert_eq!(
            make_finding_id("JWT_RS256", "app.js", 1, 1, "RS256"),
            "finding-v1-1abe60eccc9ffe7713d06b2900e64abb83ba7aac0b3a5724a35292c969dd1cd8"
        );
    }

    #[test]
    fn finding_identity_is_checkout_independent_and_deduplicates_exact_tuples() {
        let left = temp_dir("finding-left");
        let right = temp_dir("finding-right");
        let rules = test_rules();
        let mut ids = Vec::new();
        for root in [&left, &right] {
            fs::write(root.join("app.js"), "RS256").unwrap();
            let doc = scan_repository_detailed(
                &test_config(root.clone()),
                &rules,
                &[Arc::new(CompleteDetector)],
            )
            .unwrap();
            assert_eq!(doc.legacy().findings.len(), 1);
            assert_eq!(doc.legacy().findings[0].location.file, "app.js");
            ids.push(doc.legacy().findings[0].finding_id.clone());
            let file = ScannableFile::from_bytes(root.join("app.js"), b"RS256".to_vec());
            let detection = CompleteDetector.detect(&file, &rules).unwrap().remove(0);
            assert_eq!(
                normalize_findings(root, vec![detection.clone(), detection], &rules).len(),
                1
            );
        }
        assert_eq!(ids[0], ids[1]);
        assert_eq!(
            ids[0],
            "finding-v1-1abe60eccc9ffe7713d06b2900e64abb83ba7aac0b3a5724a35292c969dd1cd8"
        );
        fs::remove_dir_all(left).unwrap();
        fs::remove_dir_all(right).unwrap();
    }

    #[test]
    fn single_file_input_retains_basename_snippet_and_directory_identity() {
        let root = temp_dir("single-file-name");
        let path = root.join("日本 app.js");
        fs::write(&path, "RS256").unwrap();
        let rules = test_rules();
        let file_doc = scan_repository_detailed(
            &test_config(path.clone()),
            &rules,
            &[Arc::new(CompleteDetector)],
        )
        .unwrap();
        let dir_doc = scan_repository_detailed(
            &test_config(root.clone()),
            &rules,
            &[Arc::new(CompleteDetector)],
        )
        .unwrap();
        let file = &file_doc.legacy().findings[0];
        let directory = &dir_doc.legacy().findings[0];
        assert_eq!(file.location.file, "日本 app.js");
        assert_eq!(file.finding_id, directory.finding_id);
        assert_eq!(file.source_snippet.as_ref().unwrap().lines[0].text, "RS256");
        assert_eq!(
            crate::identity::relative_path(&path, path.to_str().unwrap()).as_deref(),
            Some("日本 app.js")
        );
        assert_eq!(
            ScannableFile::from_bytes(path.clone(), b"RS256".to_vec()).as_relative_path(&path),
            "日本 app.js"
        );
        // Equal directories are not treated as a named source file.
        assert!(walker::relative_path(&root, &root).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    struct CompleteDetector;

    impl Detector for CompleteDetector {
        fn name(&self) -> &'static str {
            "complete-test-detector"
        }

        fn detect(&self, file: &ScannableFile, _: &RuleSet) -> Result<Vec<Detection>> {
            if !file.text.as_deref().unwrap_or("").contains("RS256") {
                return Ok(Vec::new());
            }
            Ok(vec![Detection {
                rule_id: "JWT_RS256".into(),
                location: crate::Location {
                    file: file.path.to_string_lossy().into_owned(),
                    line: 1,
                    column: 1,
                },
                evidence: crate::Evidence {
                    r#type: "test".into(),
                    r#match: "RS256".into(),
                    snippet_preview: "RS256".into(),
                    metadata: BTreeMap::new(),
                },
            }])
        }

        fn detect_detailed(
            &self,
            file: &ScannableFile,
            rules: &RuleSet,
        ) -> Result<crate::DetectorOutcome> {
            Ok(crate::DetectorOutcome::complete(self.detect(file, rules)?))
        }
    }

    struct LegacyEmptyDetector;

    impl Detector for LegacyEmptyDetector {
        fn name(&self) -> &'static str {
            "legacy-empty"
        }

        fn detect(&self, _: &ScannableFile, _: &RuleSet) -> Result<Vec<Detection>> {
            Ok(Vec::new())
        }
    }

    struct FailingDetector;

    impl Detector for FailingDetector {
        fn name(&self) -> &'static str {
            "failing-test-detector"
        }

        fn detect(&self, _: &ScannableFile, _: &RuleSet) -> Result<Vec<Detection>> {
            anyhow::bail!("SYNTHETIC_ERROR_CONTENT_MUST_NOT_BE_EXPORTED")
        }
    }

    fn test_rules() -> RuleSet {
        RuleSet::load_from_dir(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../rules"))
            .expect("checked-in rules")
    }

    fn test_config(root: PathBuf) -> ScanConfig {
        ScanConfig {
            root,
            threads: 1,
            ..ScanConfig::default()
        }
    }

    #[test]
    fn normalization_preserves_declared_confidence_and_metadata_exactly() {
        let root = temp_dir("normalization-confidence");
        let rule_dir = root.join("rules");
        fs::create_dir(&rule_dir).unwrap();
        for confidence in [0.0_f32, 0.17, 0.449, 0.45, 0.83, 1.0] {
            fs::write(rule_dir.join("confidence.yml"), format!(
                "id: CONFIDENCE_ORACLE\nkind: regex\ncategory: custom\nseverity: info\nrisk: quantum-uncertain\nconfidence: {confidence}\nmigration_hint: Retain the source heuristic.\npattern: TOKEN\nscope: code\n"
            )).unwrap();
            let rules = RuleSet::load_from_dir(&rule_dir).unwrap();
            let detection = Detection {
                rule_id: "CONFIDENCE_ORACLE".into(),
                location: crate::Location {
                    file: root.join("input.rs").to_string_lossy().into_owned(),
                    line: 3,
                    column: 7,
                },
                evidence: crate::Evidence {
                    r#type: "test".into(),
                    r#match: "TOKEN".into(),
                    snippet_preview: "TOKEN".into(),
                    metadata: BTreeMap::from([("source".into(), "explicit-test-oracle".into())]),
                },
            };
            let expected_evidence = detection.evidence.clone();
            let normalized = normalize_findings(&root, vec![detection], &rules);
            assert_eq!(normalized.len(), 1);
            let finding = &normalized[0];
            assert_eq!(finding.confidence.to_bits(), confidence.to_bits());
            assert_eq!(finding.location.file, "input.rs");
            assert_eq!((finding.location.line, finding.location.column), (3, 7));
            assert_eq!(finding.severity, Severity::Info);
            assert_eq!(
                serde_json::to_value(&finding.evidence).unwrap(),
                serde_json::to_value(&expected_evidence).unwrap()
            );
        }
        fs::remove_dir_all(root).unwrap();
    }

    fn assert_coverage_partitions(c: &crate::CoverageSummary) {
        assert_eq!(
            c.selected_files(),
            c.read_ok_files() + c.read_failed_files()
        );
        assert_eq!(
            c.read_ok_files(),
            c.analyzed_files()
                + c.partial_files()
                + c.analysis_failed_files()
                + c.unsupported_files()
                + c.not_applicable_files()
                + c.unknown_files()
        );
    }

    #[test]
    fn detailed_scan_distinguishes_empty_success_from_legacy_unknown() {
        let root = temp_dir("inspection-empty");
        fs::write(root.join("empty.txt"), "no cryptography").unwrap();
        let config = test_config(root.clone());
        let rules = test_rules();
        let complete =
            scan_repository_detailed(&config, &rules, &[Arc::new(CompleteDetector)]).unwrap();
        assert!(complete.legacy().findings.is_empty());
        assert!(complete.coverage().is_complete());
        assert_eq!(complete.coverage().analyzed_files(), 1);
        assert_coverage_partitions(complete.coverage());

        let unknown =
            scan_repository_detailed(&config, &rules, &[Arc::new(LegacyEmptyDetector)]).unwrap();
        assert!(unknown.legacy().findings.is_empty());
        assert_eq!(
            unknown.coverage().status(),
            crate::InspectionStatus::Unknown
        );
        assert_eq!(unknown.coverage().unknown_files(), 1);
        assert!(unknown
            .diagnostics()
            .iter()
            .any(|d| { d.code() == crate::DiagnosticCode::DetectorNotReported }));
        assert_coverage_partitions(unknown.coverage());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn sc01_zero_findings_preserve_read_failure_until_rescan() {
        let root = temp_dir("sc01");
        fs::write(root.join("settings.conf"), "ordinary configuration").unwrap();
        let config = test_config(root.clone());
        let detectors: Vec<Arc<dyn Detector>> = vec![Arc::new(CompleteDetector)];
        let rules = test_rules();
        let failed = scan_with_reader(&config, &rules, &detectors, &|_| {
            Err(std::io::ErrorKind::PermissionDenied.into())
        })
        .unwrap();
        let complete = scan_repository_detailed(&config, &rules, &detectors).unwrap();
        for report in [&failed, &complete] {
            assert!(report.legacy().findings.is_empty());
            assert_eq!(report.coverage().selected_files(), 1);
            assert_coverage_partitions(report.coverage());
        }
        assert_eq!(failed.coverage().status(), crate::InspectionStatus::Failed);
        assert_eq!(failed.coverage().read_failed_files(), 1);
        assert_eq!(failed.coverage().analyzed_files(), 0);
        let diagnostics = serde_json::to_value(failed.diagnostics_report()).unwrap();
        assert!(diagnostics["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "read_failed" && d["file"] == "settings.conf"));
        assert_eq!(
            complete.coverage().status(),
            crate::InspectionStatus::CompleteWithinScope
        );
        assert_eq!(complete.coverage().analyzed_files(), 1);
        assert_eq!(complete.coverage().read_failed_files(), 0);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn read_failure_retains_other_files_and_legacy_selected_count() {
        let root = temp_dir("inspection-read");
        fs::write(root.join("hit.js"), "RS256").unwrap();
        fs::write(root.join("empty.txt"), "nothing").unwrap();
        fs::write(root.join("unreadable.conf"), "unread").unwrap();
        let document = scan_with_reader(
            &test_config(root.clone()),
            &test_rules(),
            &[Arc::new(CompleteDetector)],
            &|path| {
                if path.ends_with("unreadable.conf") {
                    Err(std::io::Error::other("SYNTHETIC_READ_ERROR_CONTENT"))
                } else {
                    fs::read(path)
                }
            },
        )
        .unwrap();
        assert_eq!(document.legacy().findings.len(), 1);
        assert_eq!(document.legacy().summary.scanned_files, 3);
        assert_eq!(document.coverage().selected_files(), 3);
        assert_eq!(document.coverage().read_failed_files(), 1);
        assert_eq!(document.coverage().analyzed_files(), 2);
        assert_eq!(
            document.coverage().status(),
            crate::InspectionStatus::Partial
        );
        assert_coverage_partitions(document.coverage());
        let json = serde_json::to_value(document.diagnostics_report()).unwrap();
        assert!(json["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| { d["code"] == "read_failed" && d["file"] == "unreadable.conf" }));
        assert!(!json.to_string().contains("SYNTHETIC_READ_ERROR_CONTENT"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn detector_error_preserves_other_hits_and_does_not_export_error_content() {
        let root = temp_dir("inspection-detector");
        fs::write(root.join("hit.js"), "RS256").unwrap();
        let document = scan_repository_detailed(
            &test_config(root.clone()),
            &test_rules(),
            &[Arc::new(FailingDetector), Arc::new(CompleteDetector)],
        )
        .unwrap();
        assert_eq!(document.legacy().findings.len(), 1);
        assert_eq!(document.coverage().partial_files(), 1);
        assert_eq!(document.coverage().analysis_failed_files(), 0);
        assert_eq!(
            document.coverage().status(),
            crate::InspectionStatus::Partial
        );
        assert_coverage_partitions(document.coverage());
        let json = serde_json::to_value(document.diagnostics_report()).unwrap();
        assert_eq!(json["schema_version"], "1");
        assert!(json["diagnostics"].as_array().unwrap().iter().any(|d| {
            d["code"] == "detector_failed" && d["detector"] == "failing-test-detector"
        }));
        assert!(!json.to_string().contains("SYNTHETIC_ERROR_CONTENT"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn all_detector_errors_are_failed_not_empty_success() {
        let root = temp_dir("inspection-failed");
        fs::write(root.join("input.txt"), "anything").unwrap();
        let document = scan_repository_detailed(
            &test_config(root.clone()),
            &test_rules(),
            &[Arc::new(FailingDetector)],
        )
        .unwrap();
        assert!(document.legacy().findings.is_empty());
        assert_eq!(document.coverage().analysis_failed_files(), 1);
        assert_eq!(
            document.coverage().status(),
            crate::InspectionStatus::Failed
        );
        assert_coverage_partitions(document.coverage());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn exclusions_describe_declared_scope_and_do_not_become_successful_inspections() {
        let root = temp_dir("inspection-scope");
        fs::write(root.join("README.md"), "ignored by policy").unwrap();
        fs::write(root.join("big.txt"), "0123456789").unwrap();
        fs::write(root.join("ok.txt"), "ok").unwrap();
        let mut config = test_config(root.clone());
        config.max_file_size_bytes = 4;
        let document =
            scan_repository_detailed(&config, &test_rules(), &[Arc::new(CompleteDetector)])
                .unwrap();
        assert_eq!(document.coverage().selected_files(), 1);
        assert_eq!(document.coverage().excluded_enumerated_files(), 2);
        assert_eq!(document.legacy().summary.skipped_files, 2);
        assert!(document.coverage().is_complete());
        assert!(document.coverage().not_enumerated_population());
        let json = serde_json::to_value(document.diagnostics_report()).unwrap();
        assert_eq!(json["scope"]["max_file_size_bytes"], 4);
        assert_eq!(json["scope"]["git_ignore"], true);
        assert_eq!(json["diagnostics"].as_array().unwrap().len(), 2);
        assert_coverage_partitions(document.coverage());
        fs::remove_dir_all(root).unwrap();
    }

    struct StatusDetector(DetectorStatus, bool);

    impl Detector for StatusDetector {
        fn name(&self) -> &'static str {
            "status-test-detector"
        }

        fn detect(&self, file: &ScannableFile, rules: &RuleSet) -> Result<Vec<Detection>> {
            if self.1 {
                CompleteDetector.detect(file, rules)
            } else {
                Ok(Vec::new())
            }
        }

        fn detect_detailed(
            &self,
            file: &ScannableFile,
            rules: &RuleSet,
        ) -> Result<crate::DetectorOutcome> {
            Ok(crate::DetectorOutcome::new(
                self.detect(file, rules)?,
                self.0,
            ))
        }
    }

    #[test]
    fn detailed_statuses_partition_files_without_claiming_false_completeness() {
        use crate::InspectionStatus as I;
        use DetectorStatus as S;
        let root = temp_dir("inspection-status");
        fs::write(root.join("hit.js"), "RS256").unwrap();
        for (status, emit_hit, count_key, overall) in [
            (S::Complete, false, "analyzed_files", I::CompleteWithinScope),
            (
                S::NotApplicable,
                false,
                "not_applicable_files",
                I::CompleteWithinScope,
            ),
            (S::Unsupported, false, "unsupported_files", I::Partial),
            (S::Partial, false, "partial_files", I::Partial),
            (S::Truncated, false, "partial_files", I::Partial),
            (S::NotReported, false, "unknown_files", I::Unknown),
            // A hit contradicts "not applicable"; preserve it without declaring completion.
            (S::NotApplicable, true, "partial_files", I::Partial),
        ] {
            let document = scan_repository_detailed(
                &test_config(root.clone()),
                &test_rules(),
                &[Arc::new(StatusDetector(status, emit_hit))],
            )
            .unwrap();
            assert_eq!(
                document.coverage().status(),
                overall,
                "{status:?}, {emit_hit}"
            );
            let c = serde_json::to_value(document.coverage()).unwrap();
            assert_eq!(c[count_key], 1, "{status:?}, {emit_hit}");
            assert_eq!(document.legacy().findings.len(), usize::from(emit_hit));
            assert_coverage_partitions(document.coverage());
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn selected_files_without_detectors_are_unknown_but_empty_scope_can_complete() {
        let root = temp_dir("inspection-no-detectors");
        let config = test_config(root.clone());
        let empty = scan_repository_detailed(&config, &test_rules(), &[]).unwrap();
        assert!(empty.coverage().is_complete());
        fs::write(root.join("input.txt"), "nothing").unwrap();
        let selected = scan_repository_detailed(&config, &test_rules(), &[]).unwrap();
        assert_eq!(selected.coverage().unknown_files(), 1);
        assert!(!selected.coverage().is_complete());
        assert_coverage_partitions(selected.coverage());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn legacy_adapter_runs_once_and_wrapper_keeps_the_same_result() {
        struct CountingLegacy(std::sync::atomic::AtomicUsize);
        impl Detector for CountingLegacy {
            fn name(&self) -> &'static str {
                "counting-legacy"
            }
            fn detect(&self, file: &ScannableFile, rules: &RuleSet) -> Result<Vec<Detection>> {
                self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                CompleteDetector.detect(file, rules)
            }
        }
        let root = temp_dir("inspection-wrapper");
        fs::write(root.join("hit.js"), "RS256").unwrap();
        let detector = Arc::new(CountingLegacy(std::sync::atomic::AtomicUsize::new(0)));
        let detectors: Vec<Arc<dyn Detector>> = vec![detector.clone()];
        let config = test_config(root.clone());
        let rules = test_rules();
        let legacy = scan_repository(&config, &rules, &detectors).unwrap();
        assert_eq!(detector.0.load(std::sync::atomic::Ordering::SeqCst), 1);
        let detailed = scan_repository_detailed(&config, &rules, &detectors).unwrap();
        assert_eq!(detector.0.load(std::sync::atomic::Ordering::SeqCst), 2);
        let mut before = serde_json::to_value(legacy).unwrap();
        let mut after = serde_json::to_value(detailed.legacy()).unwrap();
        before.as_object_mut().unwrap().remove("generated_at");
        after.as_object_mut().unwrap().remove("generated_at");
        assert_eq!(before, after);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn masks_entire_private_key_block() {
        let text = "before\n-----BEGIN PRIVATE KEY-----\nSUPERSECRETBASE64PAYLOAD\n-----END PRIVATE KEY-----\nafter\n";
        let masked = mask_private_key_blocks(text);

        assert!(!masked.contains("SUPERSECRETBASE64PAYLOAD"));
        assert!(masked.contains("[masked-private-key-material]"));
        assert!(masked.contains("before"));
        assert!(masked.contains("after"));
    }

    #[test]
    fn marks_sensitive_file_for_snippet_masking() {
        let root = temp_dir("pipeline-mask");
        let file = root.join("leak.conf");
        fs::write(
            &file,
            "ssl_protocols TLSv1;\n-----BEGIN PRIVATE KEY-----\nMIIEV...SECRET...\n-----END PRIVATE KEY-----\n",
        )
        .expect("write file");

        match load_snippet_source(&root, &file, 2 * 1024 * 1024) {
            CachedSnippetSource::MaskedSensitiveFile => {}
            other => panic!(
                "expected masked sensitive file, got {:?}",
                type_name(&other)
            ),
        }
    }

    fn type_name(source: &CachedSnippetSource) -> &'static str {
        match source {
            CachedSnippetSource::MaskedSensitiveFile => "MaskedSensitiveFile",
            CachedSnippetSource::TextLines(_) => "TextLines",
            CachedSnippetSource::Unavailable => "Unavailable",
        }
    }
}

#[cfg(test)]
mod opaque_container_snippet_tests {
    use super::*;
    use std::fs;
    #[test]
    fn pkcs12_payloads_are_never_reread_as_source_snippets() {
        let root = std::env::temp_dir().join(format!("pqc-opaque-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        for ext in ["p12", "pfx", "P12", "PFX"] {
            let path = root.join(format!("container.{ext}"));
            fs::write(&path, b"opaque synthetic container payload without NUL").unwrap();
            assert!(matches!(
                load_snippet_source(&root, &path, 2 * 1024 * 1024),
                CachedSnippetSource::Unavailable
            ));
        }
        fs::remove_dir_all(root).unwrap();
    }
}

/// Additive entry point for explicit file selection without changing ScanConfig.
pub fn scan_repository_with_selection(
    config: &ScanConfig,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
    selection: crate::FileSelection,
    native: Option<&crate::NativeOptions>,
) -> Result<ScanDocument> {
    scan_observed_with_reader(
        config,
        rules,
        detectors,
        &|path| crate::safe_read::read(&config.root, path, config.max_file_size_bytes),
        native,
        selection,
    )
}

/// Observe bounded work counters without changing the selected files or scan result.
pub fn scan_repository_with_progress(
    config: &ScanConfig,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
    selection: crate::FileSelection,
    native: Option<&crate::NativeOptions>,
    observer: Option<&(dyn Fn(ScanProgress) + Sync)>,
) -> Result<ScanDocument> {
    scan_with_progress_reader(
        config,
        rules,
        detectors,
        &|path| crate::safe_read::read(&config.root, path, config.max_file_size_bytes),
        native,
        selection.into(),
        observer,
    )
}

#[cfg(test)]
#[path = "quality055.rs"]
mod quality055;

#[cfg(test)]
#[path = "../tests/support/pipeline_quality.rs"]
mod individual_quality;

/// Scan with an explicit, recorded scope while preserving older entry points.
pub fn scan_repository_with_scope(
    config: &ScanConfig,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
    selection: crate::ScanSelection,
    native: Option<&crate::NativeOptions>,
    observer: Option<&(dyn Fn(ScanProgress) + Sync)>,
) -> Result<ScanDocument> {
    scan_with_progress_reader(
        config,
        rules,
        detectors,
        &|path| crate::safe_read::read(&config.root, path, config.max_file_size_bytes),
        native,
        selection,
        observer,
    )
}
