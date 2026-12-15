//! Capture label bindings before native inventory creation. Apply masking only
//! after identity and references have been established, before returning a document.
use crate::{privacy::SourcePrivacy, CbomEntry, Finding, ObservationDraft, ScanDocument};
use std::collections::{BTreeMap, HashMap, HashSet};

// Source excerpts may label a finding but cannot identify an algorithm in a CBOM.
#[derive(Clone, PartialEq)]
struct PublicLabel {
    text: String,
    source_display: bool,
}

pub(super) struct Protection {
    sensitive_ids: HashSet<String>,
    safe_finding_labels: Vec<Option<PublicLabel>>,
    safe_cbom_labels: Vec<Option<String>>,
}

impl Protection {
    pub(super) fn capture(
        root: &std::path::Path,
        findings: &mut [Finding],
        cbom: &[CbomEntry],
        observations: &[ObservationDraft],
        privacy_by_file: &HashMap<String, SourcePrivacy>,
    ) -> Self {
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
        for f in findings.iter_mut() {
            if privacy_by_file
                .get(&f.location.file)
                .is_some_and(|p| p.protects_preview())
            {
                f.evidence.snippet_preview = "[masked-sensitive-content]".into();
            }
        }
        let safe_finding_labels = finding_labels(root, findings, observations);
        let safe_cbom_labels = algorithm_labels(findings, &safe_finding_labels, cbom);
        Self {
            sensitive_ids,
            safe_finding_labels,
            safe_cbom_labels,
        }
    }
    pub(super) fn apply(
        self,
        document: &mut ScanDocument,
        privacy_by_file: &HashMap<String, SourcePrivacy>,
    ) {
        let Self {
            sensitive_ids,
            safe_finding_labels,
            safe_cbom_labels,
        } = self;
        let display_reference_ids = display_references(&document.legacy().findings);
        crate::privacy::sanitize_with_context(document.legacy_mut(), &sensitive_ids);
        sanitize_metadata(
            &mut document.legacy_mut().findings,
            privacy_by_file,
            &display_reference_ids,
        );
        for (finding, label) in document
            .legacy_mut()
            .findings
            .iter_mut()
            .zip(safe_finding_labels)
        {
            if let Some(label) = label {
                finding.evidence.r#match = label.text;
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
    }
}

fn display_references(findings: &[Finding]) -> HashSet<String> {
    findings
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
        .collect()
}
fn sanitize_metadata(
    findings: &mut [Finding],
    privacy_by_file: &HashMap<String, SourcePrivacy>,
    display_reference_ids: &HashSet<String>,
) {
    for finding in findings {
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
}
fn finding_labels(
    root: &std::path::Path,
    findings: &[Finding],
    observations: &[ObservationDraft],
) -> Vec<Option<PublicLabel>> {
    // Associate fixed library/configuration labels and core-redacted source
    // excerpts before raw equality material is discarded. The source-display
    // flag keeps those excerpts out of CBOM algorithm restoration.
    let mut public_source_labels = BTreeMap::new();
    for draft in observations {
        let Some(label) = draft.public_source_label() else {
            continue;
        };
        let source_display = draft.source_api_display.as_ref() == Some(&label);
        let label = PublicLabel {
            text: label,
            source_display,
        };
        for key in draft
            .bindings
            .iter()
            .filter_map(|binding| binding.key(root))
        {
            public_source_labels
                .entry(key)
                .and_modify(|old: &mut Option<PublicLabel>| {
                    if old.as_ref() != Some(&label) {
                        *old = None;
                    }
                })
                .or_insert(Some(label.clone()));
        }
    }
    findings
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
        .collect()
}

fn algorithm_labels(
    findings: &[Finding],
    safe_finding_labels: &[Option<PublicLabel>],
    cbom: &[CbomEntry],
) -> Vec<Option<String>> {
    let safe_cbom_labels: BTreeMap<_, _> = findings
        .iter()
        .zip(safe_finding_labels)
        .filter_map(|(f, label)| {
            label
                .as_ref()
                // API excerpts are presentation only. CBOM has no column and
                // can represent several calls on one source line; assigning a
                // particular call name would invent an algorithm identity.
                .filter(|label| !label.source_display)
                .map(|label| {
                    (
                        (
                            format!("{}:{}", f.location.file, f.location.line),
                            f.category.clone(),
                            f.evidence.r#match.clone(),
                        ),
                        label.text.clone(),
                    )
                })
        })
        .collect();
    cbom.iter()
        .map(|r| {
            safe_cbom_labels
                .get(&(
                    r.location.clone(),
                    r.usage_type.clone(),
                    r.algorithm.clone(),
                ))
                .cloned()
        })
        .collect()
}
