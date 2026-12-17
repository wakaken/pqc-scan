mod application;
mod filesystem;
mod inspection;
pub(crate) mod ports;
mod protection;

#[cfg(test)]
use inspection::inspect_file;

use crate::{
    recommendation, Detection, Detector, Finding, ScanConfig, ScanDiagnostic, ScanDocument,
    ScanResult, ScannableFile, SourceSnippet, SourceSnippetLine,
};
use anyhow::Result;
use pqc_scan_rules::{RuleSet, Severity};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

#[cfg(test)]
use {
    crate::{
        domain::findings::{make_finding_id, normalize_findings},
        walker, CoverageSummary, DetectorStatus, DiagnosticCode,
    },
    std::collections::BTreeMap,
};

pub use ports::ScanProgress;

/// A short-lived view of a decoded snapshot with the combined detector protections.
pub struct ProtectedSource<'a> {
    text: &'a str,
    privacy: &'a crate::privacy::SourcePrivacy,
}

impl ProtectedSource<'_> {
    /// Review-only references never carry a line of source. Skip the entire
    /// line when either detector or export privacy marks any part of it.
    pub fn allows_review_line(&self, line: usize) -> bool {
        line > 0 && !self.privacy.sensitive_match(line, 0, false, "")
    }

    /// Extra ranges are local to the observer and can only remove information.
    pub fn masked_text(&self, extra: &[std::ops::Range<usize>]) -> Option<String> {
        if self.privacy.restricts_source_matches() || self.privacy.private_marker {
            return None;
        }
        let mut privacy = self.privacy.clone();
        privacy.add_sensitive_ranges(self.text, extra);
        privacy.capture_source(self.text);
        let mut masked = String::new();
        for line in privacy.source_lines? {
            masked.push_str(&sanitize_source_line(&line));
            masked.push('\n');
        }
        Some(masked)
    }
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
    let scan = ports::Scan {
        config,
        rules,
        detectors,
        native,
        selection,
        observer,
    };
    application::execute(
        scan,
        &filesystem::Filesystem { config, read },
        chrono::Utc::now,
    )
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
            let candidates = offsets(text, &starts, d);
            let exact = candidates.into_iter().flatten().filter_map(|start| {
                let end = start.checked_add(d.evidence.r#match.len())?;
                (start < end && text.get(start..end) == Some(d.evidence.r#match.as_str()))
                    .then_some(start..end)
            });
            let drop = in_scope(exact, &self.test_ranges, text.len());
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

fn offsets(text: &str, starts: &[usize], d: &Detection) -> [Option<usize>; 2] {
    let line = d
        .location
        .line
        .checked_sub(1)
        .and_then(|line| starts.get(line))
        .copied();
    let column = d.location.column.checked_sub(1);
    // Legacy producers use character or UTF-8 byte columns. Accept only
    // exact source matches and retain any ambiguity crossing the scope.
    line.zip(column)
        .map(|(line, column)| {
            let rest = text[line..].split('\n').next().unwrap_or("");
            [
                (column < rest.len()).then(|| line + column),
                rest.char_indices()
                    .nth(column)
                    .map(|(offset, _)| line + offset),
            ]
        })
        .unwrap_or([None, None])
}
fn display_token<'a>(text: &'a str, start: usize, matched: &'a str) -> Option<&'a str> {
    let end = start.checked_add(matched.len())?;
    if text.get(start..end) == Some(matched) {
        return Some(matched);
    }
    masked_suite(text.get(start..)?, matched)
}
fn masked_suite<'a>(rest: &'a str, matched: &str) -> Option<&'a str> {
    // Long regex previews are masked. Recover only a bounded
    // public TLS suite token, requiring the exact same preview;
    // never reconstruct arbitrary source or private-key data.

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
    Some(token)
}
fn in_scope(
    spans: impl Iterator<Item = std::ops::Range<usize>>,
    ranges: &[std::ops::Range<usize>],
    len: usize,
) -> bool {
    let mut found = false;
    for span in spans {
        if !ranges
            .iter()
            .any(|r| r.start <= span.start && span.end <= r.end && r.end <= len)
        {
            return false;
        }
        found = true;
    }
    found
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
        let offsets = offsets(text, &starts, d);
        let exact = offsets.into_iter().flatten().filter_map(|start| {
            let raw = display_token(text, start, &d.evidence.r#match)?;
            let token = raw.trim_matches(['\'', '"']).to_ascii_uppercase();
            let classification = knowledge.display_reference(&token)?;
            consulted.insert(classification.id.clone());
            Some(start..start.checked_add(raw.len())?)
        });
        if in_scope(exact, ranges, text.len()) {
            d.evidence
                .metadata
                .insert("reference_kind".into(), "display_text".into());
        }
    }
}

pub fn exceeds_fail_threshold(findings: &[Finding], threshold: Severity) -> bool {
    findings.iter().any(|f| f.severity >= threshold)
}

fn attach_source_snippets(
    repository: &impl ports::Repository,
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
        let source = text_cache
            .entry(rel_file.clone())
            .or_insert_with(|| snippet_source(repository, privacy, &rel_file));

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

fn snippet_source(
    repository: &impl ports::Repository,
    privacy: &HashMap<String, crate::privacy::SourcePrivacy>,
    rel_file: &str,
) -> CachedSnippetSource {
    if let Some(lines) = privacy.get(rel_file).and_then(|p| p.source_lines.as_ref()) {
        CachedSnippetSource::TextLines(lines.iter().map(|l| sanitize_source_line(l)).collect())
    } else if privacy
        .get(rel_file)
        .is_some_and(|p| p.masks_source_context())
    {
        CachedSnippetSource::MaskedSensitiveFile
    } else {
        repository.snippet(rel_file)
    }
}
use ports::CachedSnippetSource;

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
                normalize_findings(
                    |name| walker::relative_path(root, name.as_ref()),
                    vec![detection.clone(), detection],
                    &rules
                )
                .len(),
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
    fn memory_repository_supplies_selection_bytes_and_time_without_a_real_root() {
        use ports::{Repository, Scan, WalkOutcome, WalkStats};
        use std::path::Path;
        struct Memory;
        impl Repository for Memory {
            fn enumerate(&self, selection: crate::ScanSelection) -> Result<WalkOutcome> {
                assert!(selection.exclude_tests);
                Ok(WalkOutcome {
                    files: vec!["virtual/app.js".into(), "virtual/missing.js".into()],
                    stats: WalkStats {
                        scanned: 2,
                        skipped: 0,
                    },
                    diagnostics: vec![],
                    excluded: 0,
                    failed_entries: 0,
                    scope: crate::InspectionScope::new(
                        crate::ScanConfig::default().max_file_size_bytes,
                        selection,
                    ),
                })
            }
            fn relative(&self, path: &Path) -> String {
                path.strip_prefix("virtual")
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .into()
            }
            fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
                if path.ends_with("app.js") {
                    Ok(b"RS256".to_vec())
                } else {
                    Err(std::io::ErrorKind::PermissionDenied.into())
                }
            }
            fn runtime(
                &self,
                _: &[PathBuf],
                _: &[crate::DependencySbomEntry],
                _: &pqc_scan_knowledge::KnowledgeSnapshot,
            ) -> recommendation::RuntimeProfile {
                Default::default()
            }
            fn context(&self, _: &[PathBuf]) -> Option<crate::RepositoryContext> {
                None
            }
            fn scope(
                &self,
                _: &[PathBuf],
                _: Vec<crate::recommendation::project::ProjectManifest>,
                _: &[crate::Finding],
                occurrence_facts: &std::collections::BTreeMap<String, pqc_scan_knowledge::Premises>,
            ) -> std::collections::BTreeMap<String, pqc_scan_knowledge::Premises> {
                occurrence_facts.clone()
            }
            fn snippet(&self, _: &str) -> CachedSnippetSource {
                CachedSnippetSource::Unavailable
            }
        }
        let time = "2026-01-01T00:00:00Z".parse().unwrap();
        let document = application::execute(
            Scan {
                config: &test_config("virtual".into()),
                rules: &test_rules(),
                detectors: &[Arc::new(CompleteDetector)],
                native: None,
                selection: crate::ScanSelection {
                    exclude_tests: true,
                    ..Default::default()
                },
                observer: None,
            },
            &Memory,
            || time,
        )
        .unwrap();
        assert_eq!(document.legacy().generated_at, time);
        assert_eq!(document.legacy().findings.len(), 1);
        assert_eq!(document.legacy().findings[0].location.file, "app.js");
        assert_eq!(document.coverage().read_failed_files, 1);
        assert_eq!(document.coverage().analyzed_files, 1);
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
            let normalized = normalize_findings(
                |name| walker::relative_path(&root, name.as_ref()),
                vec![detection],
                &rules,
            );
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
