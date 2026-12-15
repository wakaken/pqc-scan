//! Fixed synthetic renderer controls; no scanned source or KB code is executed.
use std::{path::Path, sync::Arc};
use pqc_scan_core::{scan_repository_native, NativeOptions, ScanConfig};
use pqc_scan_report::{write_document_reports, write_reports_with_language, ReportFormat, ReportLanguage};
fn main() -> anyhow::Result<()> {
    let root = Path::new("/Users/waka/development/pqc/pqc-scan");
    let evidence = root.join("tasks/101/evidence/20261208-guidance-01");
    let frozen = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let kb = Arc::new(pqc_scan_knowledge::KnowledgeSnapshot::load(&evidence.join("synthetic-ui-kb-v2"))?);
    let rules = pqc_scan_rules::RuleSet::load_matchers_from_dir(&frozen.join("rules"))?.with_knowledge(kb);
    let mut document = scan_repository_native(&ScanConfig {
        root: evidence.join("synthetic-ui-input-v2"), threads: 1, ..Default::default()
    }, &rules, &pqc_scan_detectors::default_detectors(), &NativeOptions::new(Some("synthetic-ui-control"))?)?;
    let constructed = document.task101_synthetic_matched_renderer_control();
    for (locale, language) in [("en",ReportLanguage::En),("ja",ReportLanguage::Ja)] {
        let matched = evidence.join("reports").join(format!("synthetic-matched-harness-{locale}"));
        anyhow::ensure!(!matched.exists(), "new output required");
        write_document_reports(&document,None,false,&matched,ReportFormat::All,language)?;
        let mut legacy = document.legacy().clone();
        for finding in &mut legacy.findings {
            finding.source_snippet=None;
            for action in &mut finding.recommended_actions {
                action.title="Custom reference UI control (untranslated original); applicability unconfirmed".into();
            }
        }
        let custom=evidence.join("reports").join(format!("synthetic-custom-harness-{locale}"));
        anyhow::ensure!(!custom.exists(), "new output required");
        write_reports_with_language(&legacy,&custom,ReportFormat::All,language)?;
    }
    println!("Synthetic renderer controls written: {constructed} private bindings; no selection/operation/deployment admission");
    Ok(())
}
