//! Identity, severity and inventory membership are independent of the file system.
use crate::{risk, CbomEntry, DependencySbomEntry, Detection, Finding};
use pqc_scan_rules::RuleSet;
use std::collections::HashSet;

pub(crate) fn normalize_findings(
    relative: impl Fn(&str) -> String,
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

        let relative_file = relative(&detection.location.file);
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

pub(crate) fn make_finding_id(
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

pub(crate) fn build_cbom(findings: &[Finding]) -> Vec<CbomEntry> {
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

pub(crate) fn build_dependency_sbom(
    relative: impl Fn(&str) -> String,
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
        let source_file = relative(&detection.location.file);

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

pub(crate) fn summarize(
    findings: &[Finding],
    scanned: usize,
    skipped: usize,
) -> crate::ScanSummary {
    use std::collections::BTreeMap;
    let mut summary = crate::ScanSummary {
        total_findings: findings.len(),
        by_severity: BTreeMap::new(),
        by_risk: BTreeMap::new(),
        scanned_files: scanned,
        skipped_files: skipped,
    };

    for finding in findings {
        *summary
            .by_severity
            .entry(finding.severity.as_str().to_string())
            .or_insert(0) += 1;
        *summary
            .by_risk
            .entry(finding.risk.as_str().to_string())
            .or_insert(0) += 1;
    }

    summary
}
