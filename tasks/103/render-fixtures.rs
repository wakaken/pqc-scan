//! Renderer-only synthetic edge data. Never executes sample/KB/scanned programs.
use pqc_scan_core::{CodeExample, ScanResult, SourceSnippet, SourceSnippetLine};
use pqc_scan_report::{write_reports_with_language, ReportFormat, ReportLanguage};
use std::{env,fs,path::Path};
fn main() {
    let args:Vec<_>=env::args().collect();
    let mut result:ScanResult=serde_json::from_slice(&fs::read(&args[1]).unwrap()).unwrap();
    result.findings.truncate(1);
    let f=&mut result.findings[0];
    f.rule_id="SYNTHETIC_RENDERER_ONLY".into(); f.finding_id="synthetic-renderer-only".into(); f.evidence.metadata.clear(); f.evidence.snippet_preview.clear();
    f.migration_hint="Synthetic renderer fixture only; not a scanner or recipe admission result.".into();
    f.category="synthetic-renderer-fixture".into(); f.severity=serde_json::from_str("\"info\"").unwrap();
    f.risk=serde_json::from_str("\"quantum-uncertain\"").unwrap();
    f.description="Synthetic renderer-only edge states; no recipe or deployment support claim".into();
    f.location.file="synthetic-renderer-only.txt".into(); f.location.line=0; f.location.column=0;
    f.evidence.r#match="Synthetic reference state".into();
    f.source_snippet=Some(SourceSnippet{lines:vec![SourceSnippetLine{line:0,text:"password = 'FIXTURE103_CANARY'".into(),highlighted:true}]});
    let mut a=f.recommended_actions[0].clone();
    a.action_id="custom.renderer-only".into(); a.title="Synthetic renderer-only comparisons".into();
    a.rationale="These synthetic strings exercise presentation, not cryptographic support or source patches.".into();
    a.steps=vec!["Review the complete reference before adapting it. This fixture cannot establish a supported migration.".into()];
    a.references.clear();
    let before=(0..24).map(|i|format!("unchanged {i}\n")).collect::<String>();
    let after=before.replace("unchanged 2\n","changed first\n").replace("unchanged 21\n","changed last\n");
    a.code_examples=vec![
        CodeExample{language:"text".into(),before,after},
        CodeExample{language:"text".into(),before:"identical\n".into(),after:"identical\n".into()},
        CodeExample{language:"text".into(),before:"before only\n".into(),after:String::new()},
        CodeExample{language:"text".into(),before:String::new(),after:"after only\n".into()},
        CodeExample{language:"text".into(),before:"α\u{2028}β\r\nold\r\n".into(),after:"α\u{2028}β\nnew\n".into()},
        CodeExample{language:"text".into(),before:"before\n".repeat(513),after:"after\n".repeat(513)},
        CodeExample{language:"text".into(),before:format!("{}<old>\n","x".repeat(5000)),after:format!("{}<new>\n","x".repeat(5000))},
    ];
    let mut no_example=a.clone();no_example.action_id="custom.no-example".into();
    no_example.title="No applicable reference (synthetic control)".into();no_example.code_examples.clear();
    f.recommended_actions=vec![a,no_example];
    result.cbom.clear(); result.dependency_sbom.clear(); result.summary.total_findings=1; result.summary.scanned_files=0; result.summary.skipped_files=0; result.summary.by_severity.clear(); result.summary.by_severity.insert("info".into(),1); result.summary.by_risk.clear(); result.summary.by_risk.insert("quantum-uncertain".into(),1);
    for (name,lang) in [("en",ReportLanguage::En),("ja",ReportLanguage::Ja)] {
        write_reports_with_language(&result,&Path::new(&args[2]).join(name),ReportFormat::Html,lang).unwrap();
        write_reports_with_language(&result,&Path::new(&args[2]).join(name),ReportFormat::Markdown,lang).unwrap();
    }
}
