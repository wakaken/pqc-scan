use clap::Args;
use pqc_scan_core::migration::{Error, InputFormat, MigrationContext, SavedEvidence};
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
    /// Review explicitly registered cryptographic uses in a fresh output directory.
    #[arg(long)]
    use_context: Option<PathBuf>,
    /// Add use declarations to a matching saved static graph (inventory-v1 only).
    #[arg(long, requires = "use_context")]
    crypto_graph: Option<PathBuf>,
    /// Compare a prior use assessment without treating it as fresh evidence.
    #[arg(long, requires = "use_context")]
    compare_use_result: Option<PathBuf>,
    /// Also compare the original inventory bound to that prior result.
    #[arg(long, requires = "compare_use_result")]
    previous_inventory: Option<PathBuf>,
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
    let snapshot = crate::knowledge_cache::load(args.kb_dir.as_deref(), None)?;
    let evidence =
        SavedEvidence::read_with_knowledge(&args.input, format, snapshot.clone(), &args.as_of)?;
    let context = read_context(&args)?;
    let review =
        pqc_scan_core::application::Review::start(&evidence, context.as_ref(), &args.as_of)?;
    use pqc_scan_core::migration::uses;
    let report = review.assessment();
    let extra = use_reports(&args, &review, language, &snapshot)?;
    let out = &args.out_dir;
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let staging = extra
        .as_ref()
        .map(|_| pqc_scan_core::safe_output::ReportSet::new(out))
        .transpose()
        .map_err(|_| Error::UnsafeOutput)?;
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let out = staging.as_ref().map_or(out.as_path(), |set| set.path());
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    if extra.is_some() {
        return Err(Error::UnsafeOutput.into());
    }
    evidence.validate_output_paths(context.as_ref(), &[out.join("scan.knowledge.v2.json")])?;
    let mut receipts = pqc_scan_report::write_knowledge_migration_assessment_reports(
        report,
        &evidence,
        context.as_ref(),
        out,
        language,
        args.report_label.as_deref(),
        |_| {},
    )?;
    let provenance = super::knowledge_provenance::write_saved(
        &snapshot,
        &evidence,
        context.as_ref(),
        report,
        &receipts,
        out,
    )?;
    if let Some(files) = extra {
        receipts.push(provenance);
        for (name, data) in files {
            receipts.push(
                pqc_scan_core::safe_output::write_with_receipt(&out.join(name), data)
                    .map_err(|_| Error::UnsafeOutput)?,
            );
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        staging
            .ok_or(Error::UnsafeOutput)?
            .commit(&receipts)
            .map_err(|_| Error::UnsafeOutput)?;
        if args.crypto_graph.is_some() {
            writeln!(
                stdout,
                "written {} {}",
                pqc_scan_report::crypto_graph::JSON,
                pqc_scan_report::crypto_graph::HTML
            )?;
        }
        writeln!(
            stdout,
            "written {} {} {}",
            uses::JSON,
            uses::MARKDOWN,
            uses::HTML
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

fn read_context(args: &AssessArgs) -> anyhow::Result<Option<MigrationContext>> {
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
    Ok(context)
}
type UseReports = Vec<(&'static str, Vec<u8>)>;
fn use_reports(
    args: &AssessArgs,
    review: &pqc_scan_core::application::Review<'_>,
    language: pqc_scan_report::ReportLanguage,
    snapshot: &pqc_scan_knowledge::KnowledgeSnapshot,
) -> anyhow::Result<Option<UseReports>> {
    use pqc_scan_core::migration::uses;
    let extra = if let Some(path) = args.use_context.as_deref() {
        let bytes = uses::read_context(path)?;
        let previous = args
            .compare_use_result
            .as_deref()
            .map(uses::read_previous)
            .transpose()?;
        let inventory = args
            .previous_inventory
            .as_deref()
            .map(uses::read_inventory)
            .transpose()?;
        let inputs = uses::UseInputs {
            context: &bytes,
            previous: previous.as_deref(),
            previous_inventory: inventory.as_deref(),
        };
        let (result, graph) = if let Some(path) = args.crypto_graph.as_deref() {
            let (result, graph) = review.assess_uses_with_graph(inputs, path)?;
            (result, Some(graph))
        } else {
            (review.assess_uses(inputs)?, None)
        };
        let mut files = Vec::from(pqc_scan_report::use_report::artifacts(&result, language)?);
        if let Some(graph) = graph {
            files.extend(pqc_scan_report::crypto_graph::artifacts_with_knowledge(
                &graph,
                language,
                false,
                snapshot,
                &pqc_scan_core::migration::parse_as_of(&args.as_of)?[..10],
            )?);
        }
        Some(files)
    } else {
        None
    };
    Ok(extra)
}
