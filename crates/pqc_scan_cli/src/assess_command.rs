use clap::Args;
use pqc_scan_core::migration::{evaluate, Error, InputFormat, MigrationContext, SavedEvidence};
use std::{io::Write, path::PathBuf};

#[derive(Debug, Args)]
pub(crate) struct AssessArgs {
    /// One saved JSON file; never scanned or executed.
    input: PathBuf,
    /// Explicit inventory-v1, tls-v1, ssh-offers-v1 or ssh-kex-v1.
    #[arg(long)]
    input_format: String,
    /// Explicit evaluation instant with UTC offset and whole seconds.
    #[arg(long)]
    as_of: String,
    /// Scoped migration-context-v1 file; old assessment context is separate.
    #[arg(long)]
    context: Option<PathBuf>,
    /// Explicit local knowledge package; emits migration assessment v2.
    #[arg(long)]
    kb_dir: Option<PathBuf>,
    #[arg(long)]
    out_dir: PathBuf,
    /// Initial HTML and Markdown language: en or ja.
    #[arg(long, default_value = "en")]
    lang: String,
    /// Optional non-secret display label for the HTML report (up to 256 bytes).
    #[arg(long)]
    report_label: Option<String>,
}
pub(crate) fn run(args: AssessArgs, stdout: &mut impl Write) -> anyhow::Result<()> {
    let language = match args.lang.as_str() {
        "en" => pqc_scan_report::ReportLanguage::En,
        "ja" => pqc_scan_report::ReportLanguage::Ja,
        _ => return Err(anyhow::anyhow!("unsupported_language")),
    };
    let format: InputFormat = args.input_format.parse()?;
    let snapshot = args
        .kb_dir
        .as_deref()
        .map(pqc_scan_knowledge::KnowledgeSnapshot::load)
        .transpose()?
        .map(std::sync::Arc::new);
    let evidence = if let Some(kb) = &snapshot {
        SavedEvidence::read_with_knowledge(&args.input, format, kb.clone(), &args.as_of)?
    } else {
        SavedEvidence::read(&args.input, format)?
    };
    let context = args
        .context
        .as_deref()
        .map(MigrationContext::read)
        .transpose()
        .map_err(|e| match e {
            Error::InvalidInput | Error::InvalidContextBinding => {
                anyhow::anyhow!("invalid_context")
            }
            other => anyhow::Error::from(other),
        })?;
    let report = if args.kb_dir.is_some() {
        pqc_scan_core::migration::evaluate_with_knowledge(&evidence, context.as_ref(), &args.as_of)?
    } else {
        evaluate(&evidence, context.as_ref(), &args.as_of)?
    };
    if let Some(kb) = snapshot.as_deref() {
        evidence.validate_output_paths(
            context.as_ref(),
            &[args.out_dir.join("scan.knowledge.v1.json")],
        )?;
        let receipts = pqc_scan_report::write_knowledge_migration_assessment_reports(
            &report,
            &evidence,
            context.as_ref(),
            &args.out_dir,
            language,
            args.report_label.as_deref(),
            |_| {},
        )?;
        super::knowledge_provenance::write_saved(
            kb,
            &evidence,
            context.as_ref(),
            &report,
            &receipts,
            &args.out_dir,
        )?;
    } else {
        pqc_scan_report::write_migration_assessment_reports_with_label_and_progress(
            &report,
            &evidence,
            context.as_ref(),
            &args.out_dir,
            language,
            args.report_label.as_deref(),
            |_| {},
        )?;
    }
    writeln!(
        stdout,
        "written {} {} {}",
        report.json_file_name(),
        pqc_scan_report::MIGRATION_MARKDOWN,
        pqc_scan_report::MIGRATION_HTML
    )?;
    Ok(())
}
