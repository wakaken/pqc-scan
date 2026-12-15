//! The scan use case owns ordering, inspection coverage and the output boundary.
use super::{
    attach_source_snippets,
    inspection::inspect_file,
    ports::{Repository, Scan},
    protection::Protection,
    FileDisposition, FileOutcome, ScanProgress,
};
use crate::{
    domain::findings::{build_cbom, build_dependency_sbom, normalize_findings, summarize},
    recommendation, CoverageSummary, DiagnosticCode, ScanDiagnostic, ScanDocument, ScanResult,
    ScannableFile,
};
use chrono::{DateTime, Utc};
use rayon::prelude::*;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::atomic::{AtomicU64, Ordering},
};

pub(super) fn execute(
    scan: Scan<'_>,
    repository: &impl Repository,
    now: impl FnOnce() -> DateTime<Utc>,
) -> anyhow::Result<ScanDocument> {
    let Scan {
        config,
        rules,
        native,
        selection,
        ..
    } = scan;
    scan.notify(ScanProgress::Enumerating);
    let walk = repository.enumerate(selection)?;
    let files = walk.files;
    let context = repository.context(&files);
    let mut diagnostics = walk.diagnostics;
    let mut coverage = CoverageSummary::new();
    coverage.selected_files = files.len() as u64;
    coverage.excluded_enumerated_files = walk.excluded;
    coverage.enumeration_failed_entries = walk.failed_entries;

    let outcomes = inspect(&scan, repository, &files, context.as_ref())?;
    scan.notify(ScanProgress::Aggregating);

    let Inspection {
        detections,
        observations,
        source_occurrences,
        project_manifests,
        mut knowledge_record_ids,
        privacy_by_file,
    } = aggregate(outcomes, &mut coverage, &mut diagnostics);

    let relative = |name: &str| repository.relative(std::path::Path::new(name));
    let dependency_sbom = build_dependency_sbom(relative, &detections);
    let runtime_profile = repository.runtime(&files, &dependency_sbom, rules.knowledge());
    let mut findings = normalize_findings(relative, detections, rules);
    let occurrence_facts = recommendation::context::bind(
        &config.root,
        source_occurrences,
        &findings,
        &mut knowledge_record_ids,
    );
    let scoped_facts = repository.scope(&files, project_manifests, &findings, &occurrence_facts);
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
    attach_source_snippets(repository, &mut findings, &privacy_by_file);
    findings.sort_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then(a.location.file.cmp(&b.location.file))
    });

    let cbom = build_cbom(&findings);

    let summary = summarize(&findings, walk.stats.scanned, walk.stats.skipped);

    let protection = Protection::capture(
        &config.root,
        &mut findings,
        &cbom,
        &observations,
        &privacy_by_file,
    );
    let legacy = ScanResult {
        generated_at: now(),
        findings,
        cbom,
        dependency_sbom,
        summary,
    };
    let mut document = ScanDocument::new(legacy, diagnostics, coverage, walk.scope);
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
    if let Some(options) = native {
        document = bind_native(document, &scan, observations, options)?;
    }
    protection.apply(&mut document, &privacy_by_file);
    Ok(document)
}

fn bind_native(
    mut document: ScanDocument,
    scan: &Scan<'_>,
    observations: Vec<crate::ObservationDraft>,
    options: &crate::NativeOptions,
) -> anyhow::Result<ScanDocument> {
    let native = crate::inventory::NativeScan::build(
        &scan.config.root,
        scan.rules,
        &document.legacy().findings,
        observations,
        options,
        serde_json::to_value(document.diagnostics_report())?,
        &document.legacy().generated_at.to_rfc3339(),
    );
    document
        .knowledge_record_ids
        .extend(native.knowledge_record_ids.iter().cloned());
    Ok(document.with_native(native))
}

struct Inspection {
    detections: Vec<crate::Detection>,
    observations: Vec<crate::ObservationDraft>,
    source_occurrences: Vec<recommendation::context::SourceOccurrence>,
    project_manifests: Vec<recommendation::project::ProjectManifest>,
    knowledge_record_ids: BTreeSet<String>,
    privacy_by_file: HashMap<String, crate::privacy::SourcePrivacy>,
}

fn count_file(coverage: &mut CoverageSummary, disposition: FileDisposition) {
    use FileDisposition as D;
    if disposition != D::ReadFailed {
        coverage.read_ok_files += 1;
    }
    match disposition {
        D::ReadFailed => coverage.read_failed_files += 1,
        D::Analyzed => coverage.analyzed_files += 1,
        D::Partial => coverage.partial_files += 1,
        D::Failed => coverage.analysis_failed_files += 1,
        D::Unsupported => coverage.unsupported_files += 1,
        D::NotApplicable => coverage.not_applicable_files += 1,
        D::Unknown => coverage.unknown_files += 1,
    }
}

fn aggregate(
    outcomes: Vec<FileOutcome>,
    coverage: &mut CoverageSummary,
    diagnostics: &mut Vec<ScanDiagnostic>,
) -> Inspection {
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
        count_file(coverage, outcome.disposition);
        knowledge_record_ids.extend(outcome.knowledge_record_ids);
        source_occurrences.extend(outcome.source_occurrences);
        project_manifests.extend(outcome.project_manifests);
        observations.extend(outcome.observations);
        detections.extend(outcome.detections);
        diagnostics.extend(outcome.diagnostics);
    }

    Inspection {
        detections,
        observations,
        source_occurrences,
        project_manifests,
        knowledge_record_ids,
        privacy_by_file,
    }
}

fn inspect(
    scan: &Scan<'_>,
    repository: &impl Repository,
    files: &[std::path::PathBuf],
    context: Option<&crate::RepositoryContext>,
) -> anyhow::Result<Vec<FileOutcome>> {
    let thread_count = if scan.config.threads == 0 {
        num_cpus::get()
    } else {
        scan.config.threads
    };
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(thread_count)
        .build()?;

    let Scan {
        rules,
        detectors,
        native,
        selection,
        ..
    } = *scan;
    let total = files.len() as u64;
    let processed = AtomicU64::new(0);
    scan.notify(ScanProgress::Inspecting {
        processed: 0,
        total,
    });
    Ok(pool.install(|| {
        files
            .par_iter()
            .map(|path| {
                let relative = repository.relative(path);
                let bytes = match repository.read(path) {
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
                    context,
                );
                if selection.exclude_tests {
                    outcome.exclude_test_findings(&file);
                }
                outcome
            })
            .inspect(|_| {
                let processed = processed.fetch_add(1, Ordering::Relaxed) + 1;
                scan.notify(ScanProgress::Inspecting { processed, total });
            })
            .collect()
    }))
}
