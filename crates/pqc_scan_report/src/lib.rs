mod compact;
pub mod crypto_graph;
pub mod cyclonedx;
mod deduplicated;
pub use cyclonedx::{write_cyclonedx_17, write_cyclonedx_17_with_receipts};
mod file_tree;
mod grouping;
mod guidance_view;
mod html_report;
mod inspection;
mod presentation;
mod probe_report;
pub use probe_report::{write_probe_reports, write_probe_reports_with_receipts};
mod japanese;
mod json_report;
mod markdown_report;
mod migration_copy;
mod migration_html;
mod migration_view;
pub use migration_html::{migration_html_bytes, MIGRATION_HTML};
pub use migration_view::{
    migration_location, migration_location_label, migration_overview, migration_scope_key,
};
/// Identical offline/served report renderer; contains no policy engine.
pub fn migration_view_script() -> &'static str {
    include_str!("migration.js")
}
pub fn migration_view_styles() -> &'static str {
    include_str!("migration.css")
}
/// Share saved-role terminology with optional local workflow selectors.
pub fn migration_role_label(role: &str, language: ReportLanguage) -> &str {
    migration_copy::Labels(language).token(role)
}
mod migration_markdown;
mod migration_report;
pub use migration_markdown::{migration_markdown_bytes, MIGRATION_MARKDOWN};
pub use migration_report::{
    migration_json_bytes, write_knowledge_migration_assessment_reports,
    write_migration_assessment_json, write_migration_assessment_reports,
    write_migration_assessment_reports_with_label_and_progress,
    write_migration_assessment_reports_with_progress, MigrationReportProgress,
    MAX_MIGRATION_REPORT_BYTES, MIGRATION_JSON,
};
mod guidance_compact;
mod guidance_html;
mod reference_diff;
mod remediation;
mod sarif_report;

use std::path::{Path, PathBuf};

use anyhow::Result;

use pqc_scan_core::{ScanDocument, ScanResult};

/// Write only the explicitly requested, versioned inspection diagnostics artifact.
pub fn write_diagnostics(document: &ScanDocument, out_dir: &Path) -> Result<PathBuf> {
    Ok(write_diagnostics_with_receipt(document, out_dir)?.path)
}

pub fn write_diagnostics_with_receipt(
    document: &ScanDocument,
    out_dir: &Path,
) -> Result<pqc_scan_core::safe_output::OutputReceipt> {
    pqc_scan_core::safe_output::create_dir_all(out_dir)?;
    let path = out_dir.join("diagnostics.json");
    json_report::write_diagnostics(document, &path)
}

/// Write a separately selected local assessment without changing inventory v1.
pub fn write_assessment_json(
    report: &pqc_scan_core::policy::AssessmentReport,
    out_dir: &Path,
) -> Result<PathBuf> {
    report.validate()?;
    anyhow::ensure!(
        report.schema_version() == 1,
        "v1 writer requires v1 assessment"
    );
    pqc_scan_core::safe_output::create_dir_all(out_dir)?;
    let path = out_dir.join("scan.assessment.v1.json");
    pqc_scan_core::safe_output::write(&path, serde_json::to_string_pretty(report)?)?;
    Ok(path)
}

/// Write a KB assessment without relabeling it as the historical fixed catalog.
pub fn write_knowledge_assessment_json(
    report: &pqc_scan_core::policy::AssessmentReport,
    out_dir: &Path,
) -> Result<PathBuf> {
    Ok(write_knowledge_assessment_json_with_receipt(report, out_dir)?.path)
}

pub fn write_knowledge_assessment_json_with_receipt(
    report: &pqc_scan_core::policy::AssessmentReport,
    out_dir: &Path,
) -> Result<pqc_scan_core::safe_output::OutputReceipt> {
    report.validate()?;
    anyhow::ensure!(
        report.schema_version() == 2,
        "v2 writer requires KB assessment"
    );
    pqc_scan_core::safe_output::create_dir_all(out_dir)?;
    let path = out_dir.join("scan.assessment.v2.json");
    Ok(pqc_scan_core::safe_output::write_with_receipt(
        &path,
        serde_json::to_string_pretty(report)?,
    )?)
}

/// Write the explicitly captured Cryptographic Inventory and Evidence Report.
/// Default legacy writer expansion remains unchanged.
pub fn write_inventory_json(document: &ScanDocument, out_dir: &Path) -> Result<PathBuf> {
    write_observation_json(document, out_dir, "scan.inventory.v1.json")
}

pub fn write_inventory_json_with_receipt(
    document: &ScanDocument,
    out_dir: &Path,
) -> Result<pqc_scan_core::safe_output::OutputReceipt> {
    let native = document
        .native()
        .ok_or_else(|| anyhow::anyhow!("native observations were not captured"))?;
    pqc_scan_core::safe_output::create_dir_all(out_dir)?;
    json_report::write_native_json(native, &out_dir.join("scan.inventory.v1.json"))
}

/// Compatibility entrypoint retaining the original scan.native.v1.json filename.
pub fn write_native_json(document: &ScanDocument, out_dir: &Path) -> Result<PathBuf> {
    write_observation_json(document, out_dir, "scan.native.v1.json")
}

fn write_observation_json(
    document: &ScanDocument,
    out_dir: &Path,
    filename: &str,
) -> Result<PathBuf> {
    pqc_scan_core::safe_output::create_dir_all(out_dir)?;
    let native = document.native().ok_or_else(|| {
        anyhow::anyhow!("native observations were not captured; use scan_repository_native")
    })?;
    let path = out_dir.join(filename);
    json_report::write_native_json(native, &path)?;
    Ok(path)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    Json,
    Html,
    Markdown,
    Sarif,
    All,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ReportLanguage {
    #[default]
    En,
    Ja,
}

fn localized<'a>(lang: ReportLanguage, en: &'a str, ja: &'a str) -> &'a str {
    if lang == ReportLanguage::Ja {
        ja
    } else {
        en
    }
}

impl ReportFormat {
    pub fn expand(self) -> Vec<ReportFormat> {
        match self {
            ReportFormat::All => vec![
                ReportFormat::Json,
                ReportFormat::Html,
                ReportFormat::Markdown,
                ReportFormat::Sarif,
            ],
            value => vec![value],
        }
    }
}

pub fn write_reports(
    result: &ScanResult,
    out_dir: &Path,
    format: ReportFormat,
) -> Result<Vec<PathBuf>> {
    write_reports_with_language(result, out_dir, format, ReportLanguage::En)
}

/// Localize human-facing reports only; machine outputs retain their stable content.
pub fn write_reports_with_language(
    result: &ScanResult,
    out_dir: &Path,
    format: ReportFormat,
    language: ReportLanguage,
) -> Result<Vec<PathBuf>> {
    write_reports_context(result, out_dir, format, language, None)
}

/// Render scope-limited human diagnostics and an optional existing assessment.
/// Machine artifacts and legacy writer entrypoints keep their contracts.
pub fn write_document_reports(
    document: &ScanDocument,
    assessment: Option<&pqc_scan_core::policy::AssessmentReport>,
    diagnostics: bool,
    out_dir: &Path,
    format: ReportFormat,
    language: ReportLanguage,
) -> Result<Vec<PathBuf>> {
    let context = inspection::HumanContext {
        document,
        assessment,
        diagnostics,
        graph: None,
    };
    context.validate()?;
    write_reports_context(document.legacy(), out_dir, format, language, Some(&context))
}

fn write_reports_context(
    result: &ScanResult,
    out_dir: &Path,
    format: ReportFormat,
    language: ReportLanguage,
    context: Option<&inspection::HumanContext<'_>>,
) -> Result<Vec<PathBuf>> {
    Ok(
        publish_reports_context(result, out_dir, format, language, context)?
            .into_iter()
            .map(|r| r.path)
            .collect(),
    )
}

pub fn write_document_reports_with_receipts(
    document: &ScanDocument,
    assessment: Option<&pqc_scan_core::policy::AssessmentReport>,
    diagnostics: bool,
    out_dir: &Path,
    format: ReportFormat,
    language: ReportLanguage,
) -> Result<Vec<pqc_scan_core::safe_output::OutputReceipt>> {
    write_document_reports_with_graph(
        document,
        assessment,
        diagnostics,
        out_dir,
        format,
        language,
        None,
    )
}

/// Only supply the graph being published alongside this scan in the same report set.
pub fn write_document_reports_with_graph(
    document: &ScanDocument,
    assessment: Option<&pqc_scan_core::policy::AssessmentReport>,
    diagnostics: bool,
    out_dir: &Path,
    format: ReportFormat,
    language: ReportLanguage,
    graph: Option<&pqc_scan_core::crypto_graph::Document>,
) -> Result<Vec<pqc_scan_core::safe_output::OutputReceipt>> {
    let context = inspection::HumanContext {
        document,
        assessment,
        diagnostics,
        graph,
    };
    context.validate()?;
    publish_reports_context(document.legacy(), out_dir, format, language, Some(&context))
}

fn publish_reports_context(
    result: &ScanResult,
    out_dir: &Path,
    format: ReportFormat,
    language: ReportLanguage,
    context: Option<&inspection::HumanContext<'_>>,
) -> Result<Vec<pqc_scan_core::safe_output::OutputReceipt>> {
    pqc_scan_core::safe_output::create_dir_all(out_dir)?;
    let mut sanitized = result.clone();
    sanitize_scan_result(&mut sanitized);
    let mut outputs = Vec::new();
    for selected in format.expand() {
        let receipt = match selected {
            ReportFormat::Json => publish_json(out_dir, context, &sanitized)?,
            ReportFormat::Html => {
                let path = out_dir.join("report.html");
                let receipts = context_html(language, context, &sanitized, path)?;
                outputs.extend(receipts);
                continue;
            }
            ReportFormat::Markdown => {
                let path = out_dir.join("report.md");
                publish_markdown(language, context, &sanitized, path)?
            }
            ReportFormat::Sarif => publish_sarif(out_dir, context, &sanitized)?,
            ReportFormat::All => continue,
        };
        outputs.push(receipt);
    }
    outputs.push(json_report::write_cbom(
        &sanitized,
        &out_dir.join("cbom.json"),
    )?);
    outputs.push(json_report::write_dependency_sbom(
        &sanitized,
        &out_dir.join("dependency-sbom.json"),
    )?);
    Ok(outputs)
}

fn context_html(
    language: ReportLanguage,
    context: Option<&inspection::HumanContext<'_>>,
    sanitized: &ScanResult,
    path: PathBuf,
) -> std::result::Result<Vec<pqc_scan_core::safe_output::OutputReceipt>, anyhow::Error> {
    Ok(if let Some(context) = context {
        compact::html_report_with_context(sanitized, &path, language, Some(context))?
    } else if language == ReportLanguage::Ja {
        japanese::write_html(sanitized, &path)?
    } else {
        html_report::write_html_report(sanitized, &path)?
    })
}

fn publish_json(
    out_dir: &Path,
    context: Option<&inspection::HumanContext<'_>>,
    sanitized: &ScanResult,
) -> std::result::Result<pqc_scan_core::safe_output::OutputReceipt, anyhow::Error> {
    Ok(if let Some(context) = context {
        json_report::write_document_json_report(
            context.document,
            sanitized,
            &out_dir.join("report.json"),
        )?
    } else {
        json_report::write_json_report(sanitized, &out_dir.join("report.json"))?
    })
}

fn publish_markdown(
    language: ReportLanguage,
    context: Option<&inspection::HumanContext<'_>>,
    sanitized: &ScanResult,
    path: PathBuf,
) -> std::result::Result<pqc_scan_core::safe_output::OutputReceipt, anyhow::Error> {
    Ok(if let Some(context) = context {
        compact::markdown_report_with_context(sanitized, &path, language, Some(context))?
    } else if language == ReportLanguage::Ja {
        japanese::write_markdown(sanitized, &path)?
    } else {
        markdown_report::write_markdown_report(sanitized, &path)?
    })
}

fn publish_sarif(
    out_dir: &Path,
    context: Option<&inspection::HumanContext<'_>>,
    sanitized: &ScanResult,
) -> std::result::Result<pqc_scan_core::safe_output::OutputReceipt, anyhow::Error> {
    Ok(if let Some(context) = context {
        sarif_report::write_sarif_report_with_document(
            sanitized,
            Some(context.document),
            &out_dir.join("report.sarif"),
        )?
    } else {
        sarif_report::write_sarif_report(sanitized, &out_dir.join("report.sarif"))?
    })
}

fn sanitize_scan_result(result: &mut ScanResult) {
    pqc_scan_core::privacy::sanitize_scan_result(result);
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use pqc_scan_core::{
        CbomEntry, DependencySbomEntry, Evidence, Finding, Location, ScanResult, ScanSummary,
        SourceSnippet, SourceSnippetLine,
    };
    use pqc_scan_rules::{Risk, Severity};
    use serde_json::Value;
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    const LONG_BASE64_SECRET: &str =
        "MIIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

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

    fn sample_result() -> ScanResult {
        let finding = Finding {
            finding_id: "f1".to_string(),
            rule_id: "K8S_INGRESS_RSA_CIPHERS".to_string(),
            category: "Middleware".to_string(),
            risk: Risk::QuantumVulnerable,
            severity: Severity::High,
            confidence: 0.8,
            description: "test finding".to_string(),
            migration_hint: "remove rsa".to_string(),
            location: Location {
                file: "ingress.yaml".to_string(),
                line: 3,
                column: 5,
            },
            evidence: Evidence {
                r#type: "regex_match".to_string(),
                r#match: "-----BEGIN PRIVATE KEY-----".to_string(),
                snippet_preview: LONG_BASE64_SECRET.to_string(),
                metadata: BTreeMap::new(),
            },
            recommended_actions: Vec::new(),
            source_snippet: Some(SourceSnippet {
                lines: vec![SourceSnippetLine {
                    line: 3,
                    text: LONG_BASE64_SECRET.to_string(),
                    highlighted: true,
                }],
            }),
        };

        ScanResult {
            generated_at: Utc::now(),
            findings: vec![finding],
            cbom: vec![CbomEntry {
                component: "ingress.yaml".to_string(),
                algorithm: "TLS_RSA".to_string(),
                usage_type: "TLS".to_string(),
                location: "ingress.yaml:3".to_string(),
                quantum_risk: Risk::QuantumVulnerable,
                migration_hint: "remove rsa".to_string(),
            }],
            dependency_sbom: vec![DependencySbomEntry {
                name: "openssl".to_string(),
                version: "1.1.1".to_string(),
                ecosystem: "system".to_string(),
                source_file: "Dockerfile".to_string(),
                source_type: "manifest".to_string(),
                purl: "pkg:generic/openssl@1.1.1".to_string(),
            }],
            summary: ScanSummary {
                total_findings: 1,
                by_severity: BTreeMap::from([("high".to_string(), 1)]),
                by_risk: BTreeMap::from([("quantum-vulnerable".to_string(), 1)]),
                scanned_files: 1,
                skipped_files: 0,
            },
        }
    }

    #[test]
    fn write_reports_masks_sensitive_fragments() {
        let out_dir = temp_dir("report-mask");
        let result = sample_result();
        write_reports(&result, &out_dir, ReportFormat::All).expect("write reports");

        let json_report =
            fs::read_to_string(out_dir.join("report.json")).expect("read report.json");
        let html_report =
            fs::read_to_string(out_dir.join("report.html")).expect("read report.html");

        assert!(!json_report.contains(LONG_BASE64_SECRET));
        assert!(!html_report.contains(LONG_BASE64_SECRET));
        assert!(json_report.contains("[masked-private-key-material]"));
    }

    #[test]
    fn write_reports_preserves_json_inventory_contracts() {
        let out_dir = temp_dir("report-json-contract");
        let result = sample_result();
        write_reports(&result, &out_dir, ReportFormat::Json).expect("write json reports");

        let json_report =
            fs::read_to_string(out_dir.join("report.json")).expect("read report.json");
        let cbom = fs::read_to_string(out_dir.join("cbom.json")).expect("read cbom.json");
        let dependency_sbom = fs::read_to_string(out_dir.join("dependency-sbom.json"))
            .expect("read dependency-sbom.json");

        let json_value: Value = serde_json::from_str(&json_report).expect("parse report.json");
        let cbom_value: Value = serde_json::from_str(&cbom).expect("parse cbom.json");
        let dependency_value: Value =
            serde_json::from_str(&dependency_sbom).expect("parse dependency-sbom.json");

        assert_eq!(
            json_value["findings"][0]["evidence"]["match"],
            "[masked-private-key-material]"
        );
        assert_eq!(
            json_value["findings"][0]["evidence"]["snippet_preview"],
            "[masked-sensitive-content]"
        );
        assert_eq!(cbom_value[0]["algorithm"], "TLS_RSA");
        assert_eq!(dependency_value[0]["source_file"], "Dockerfile");
        assert!(dependency_value[0].get("sourceFile").is_none());
    }

    #[test]
    fn sarif_output_uses_camel_case_fields() {
        let out_dir = temp_dir("report-sarif");
        let result = sample_result();
        write_reports(&result, &out_dir, ReportFormat::Sarif).expect("write sarif report");

        let raw = fs::read_to_string(out_dir.join("report.sarif")).expect("read report.sarif");
        let v: Value = serde_json::from_str(&raw).expect("parse sarif");

        let rule = &v["runs"][0]["tool"]["driver"]["rules"][0];
        let result_item = &v["runs"][0]["results"][0];
        let location = &result_item["locations"][0];

        assert!(result_item.get("ruleId").is_some());
        assert!(result_item.get("rule_id").is_none());
        assert!(rule.get("shortDescription").is_some());
        assert!(rule.get("short_description").is_none());
        assert!(location.get("physicalLocation").is_some());
        assert!(location.get("physical_location").is_none());
    }
}

pub mod use_report;
