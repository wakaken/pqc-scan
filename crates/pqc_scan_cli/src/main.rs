mod knowledge_cache;
use std::{
    ffi::OsString,
    io::{self, Read, Write},
    path::PathBuf,
};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};

use pqc_scan_core::{pipeline, NativeOptions, ScanConfig};
use pqc_scan_detectors::default_detectors;
use pqc_scan_report::{write_assessment_json, ReportFormat, ReportLanguage};
use pqc_scan_rules::Severity;
mod assess_command;
mod context_command;
mod diff_command;
mod file_limits;
mod knowledge_command;
mod knowledge_provenance;
#[cfg(any(
    feature = "probe-tls",
    feature = "probe-ssh",
    feature = "probe-ssh-kex"
))]
mod probe_command;
mod rule_selection;
mod serve;

#[cfg(feature = "probe-transport")]
mod probe_resolver;

#[derive(Debug, Parser)]
#[command(
    name = "pqc-scan",
    version,
    about = "PQC migration scanner for source repositories"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Inspect or validate an explicit offline cryptographic knowledge package.
    Kb {
        #[command(subcommand)]
        command: knowledge_command::KnowledgeCommand,
    },
    /// Reassess explicitly selected saved evidence offline, with scoped claims.
    Assess(assess_command::AssessArgs),
    /// List saved-evidence targets or generate explicitly scoped migration context.
    ContextTemplate(context_command::ContextArgs),
    #[cfg(any(
        feature = "probe-tls",
        feature = "probe-ssh",
        feature = "probe-ssh-kex"
    ))]
    Probe {
        #[command(subcommand)]
        command: probe_command::ProbeCommand,
    },
    #[cfg(feature = "probe-transport")]
    #[command(name = "__resolve-host", hide = true)]
    ResolveHost {
        host: String,
    },
    Scan(ScanArgs),
    /// Start a loopback-only folder picker, scanner and report viewer.
    Serve(serve::ServeArgs),
    /// Compare compatible inventories within one explicit repository scope.
    Diff(DiffArgs),
    Rules {
        #[command(subcommand)]
        command: RulesCommand,
    },
}

#[derive(Debug, Parser)]
struct DiffArgs {
    before: PathBuf,
    after: PathBuf,
    #[arg(long)]
    repository_scope: String,
    #[arg(long)]
    out_dir: PathBuf,
}

#[derive(Debug, Parser)]
struct ScanArgs {
    path: PathBuf,

    /// Pin a complete offline knowledge package for this scan.
    #[arg(long)]
    kb_dir: Option<PathBuf>,

    #[arg(long, value_enum, default_value_t = FormatArg::All)]
    format: FormatArg,

    /// Language of HTML and Markdown reports; machine outputs remain unchanged.
    #[arg(long, value_enum, default_value_t = LanguageArg::En)]
    lang: LanguageArg,

    /// Add separate CycloneDX 1.7 CBOM and dependency SBOM files.
    #[arg(long)]
    cyclonedx_17: bool,

    #[arg(long, default_value = "./pqc-report")]
    out_dir: PathBuf,

    /// Override the selected knowledge's built-in rules with an explicit directory.
    #[arg(long)]
    rules_dir: Option<PathBuf>,

    #[arg(long, value_enum)]
    fail_on: Option<FailOnArg>,

    #[arg(long, default_value_t = 0usize)]
    threads: usize,

    /// Maximum size of each selected file in MiB (1..64); detector work limits remain.
    #[arg(long, default_value_t = file_limits::DEFAULT_MIB, value_parser = file_limits::parse_mib)]
    max_file_size_mib: usize,

    /// Include normally excluded media, archives and binary data; secret-key files/keystores stay excluded.
    #[arg(long)]
    include_non_scannable: bool,

    /// Exclude files under conventional test directories or with test filenames.
    #[arg(long)]
    exclude_tests: bool,

    /// Write inspection coverage and safe failure reasons to diagnostics.json.
    #[arg(long)]
    diagnostics: bool,

    /// Write the Cryptographic Inventory and Evidence Report to scan.inventory.v1.json.
    #[arg(long)]
    inventory_json: bool,
    /// Write the offline cryptographic dependency graph to a new output directory.
    #[arg(long, requires = "inventory_json")]
    crypto_graph: bool,

    /// Offline KB advisory policy. New assessments require migration-review-v2.
    #[arg(long, value_parser = ["migration-review-v1", "migration-review-v2"], requires = "inventory_json")]
    policy_profile: Option<String>,

    /// Bounded v1 enum/boolean context JSON; support is operator-declared, not verified.
    #[arg(long, requires = "policy_profile")]
    assessment_context: Option<PathBuf>,

    /// Non-secret project identifier for inventory correspondence keys; never a remote URL.
    #[arg(long, requires = "inventory_json")]
    repository_scope: Option<String>,

    /// Return exit code 3 unless every selected inspection is known to be complete.
    #[arg(long)]
    require_complete: bool,
}

#[derive(Debug, Subcommand)]
enum RulesCommand {
    List(RulesListArgs),
    Show(RulesShowArgs),
}

#[derive(Debug, Parser)]
struct RulesListArgs {
    /// Use external rules instead of the bundled rules.
    #[arg(long)]
    rules_dir: Option<PathBuf>,
    /// Select a complete offline knowledge package instead of the bundled edition.
    #[arg(long)]
    kb_dir: Option<PathBuf>,
}

#[derive(Debug, Parser)]
struct RulesShowArgs {
    rule_id: String,

    /// Use external rules instead of the bundled rules.
    #[arg(long)]
    rules_dir: Option<PathBuf>,
    /// Select a complete offline knowledge package instead of the bundled edition.
    #[arg(long)]
    kb_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum FormatArg {
    Json,
    Html,
    Md,
    Sarif,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum LanguageArg {
    En,
    Ja,
}

impl From<LanguageArg> for ReportLanguage {
    fn from(value: LanguageArg) -> Self {
        match value {
            LanguageArg::En => Self::En,
            LanguageArg::Ja => Self::Ja,
        }
    }
}

impl From<FormatArg> for ReportFormat {
    fn from(value: FormatArg) -> Self {
        match value {
            FormatArg::Json => Self::Json,
            FormatArg::Html => Self::Html,
            FormatArg::Md => Self::Markdown,
            FormatArg::Sarif => Self::Sarif,
            FormatArg::All => Self::All,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum FailOnArg {
    High,
    Critical,
}

impl From<FailOnArg> for Severity {
    fn from(value: FailOnArg) -> Self {
        match value {
            FailOnArg::High => Self::High,
            FailOnArg::Critical => Self::Critical,
        }
    }
}

fn main() {
    let exit_code = match run() {
        Ok(status) => status.code(),
        Err(err) => {
            eprintln!("error: {err:#}");
            1
        }
    };

    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExitStatus {
    Success,
    FailThreshold,
    IncompleteInspection,
}

impl ExitStatus {
    fn code(self) -> i32 {
        match self {
            Self::Success => 0,
            Self::FailThreshold => 2,
            Self::IncompleteInspection => 3,
        }
    }
}

fn run() -> Result<ExitStatus> {
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    run_with_args(std::env::args_os(), &mut stdout, &mut stderr)
}

fn run_with_args<I, T, WOut, WErr>(
    args: I,
    stdout: &mut WOut,
    stderr: &mut WErr,
) -> Result<ExitStatus>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
    WOut: Write,
    WErr: Write,
{
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error)
            if matches!(
                error.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            ) =>
        {
            write!(stdout, "{error}")?;
            return Ok(ExitStatus::Success);
        }
        Err(error) => return Err(error.into()),
    };
    run_cli(cli, stdout, stderr)
}

fn run_cli<WOut: Write, WErr: Write>(
    cli: Cli,
    stdout: &mut WOut,
    stderr: &mut WErr,
) -> Result<ExitStatus> {
    match cli.command {
        Commands::Kb { command } => {
            knowledge_command::run(command, stdout)?;
            Ok(ExitStatus::Success)
        }
        Commands::Assess(args) => {
            assess_command::run(args, stdout)?;
            Ok(ExitStatus::Success)
        }
        Commands::ContextTemplate(args) => {
            context_command::run(args, stdout)?;
            Ok(ExitStatus::Success)
        }
        #[cfg(any(
            feature = "probe-tls",
            feature = "probe-ssh",
            feature = "probe-ssh-kex"
        ))]
        Commands::Probe { command } => Ok(
            if probe_command::run(command, stdout)? == pqc_scan_core::probe::ProbeOutcome::Completed
            {
                ExitStatus::Success
            } else {
                ExitStatus::IncompleteInspection
            },
        ),
        #[cfg(feature = "probe-transport")]
        Commands::ResolveHost { host } => {
            probe_resolver::resolve_helper(&host, stdout)?;
            Ok(ExitStatus::Success)
        }
        Commands::Scan(args) => scan_cmd(args, stdout, stderr),
        Commands::Serve(args) => {
            serve::run(args, stdout)?;
            Ok(ExitStatus::Success)
        }
        Commands::Diff(args) => {
            diff_command::run(
                &args.before,
                &args.after,
                &args.repository_scope,
                &args.out_dir,
                stdout,
            )?;
            Ok(ExitStatus::Success)
        }
        Commands::Rules { command } => match command {
            RulesCommand::List(args) => list_rules_cmd(args, stdout),
            RulesCommand::Show(args) => show_rule_cmd(args, stdout),
        },
    }
}

fn scan_cmd<WOut: Write, WErr: Write>(
    args: ScanArgs,
    stdout: &mut WOut,
    stderr: &mut WErr,
) -> Result<ExitStatus> {
    scan_cmd_with_progress(args, stdout, stderr, None)
}

fn scan_cmd_with_progress<WOut: Write, WErr: Write>(
    args: ScanArgs,
    stdout: &mut WOut,
    stderr: &mut WErr,
    observer: Option<&(dyn Fn(pipeline::ScanProgress) + Sync)>,
) -> Result<ExitStatus> {
    scan_cmd_with_knowledge_and_progress(args, stdout, stderr, observer, None)
}

fn scan_cmd_with_knowledge_and_progress<WOut: Write, WErr: Write>(
    args: ScanArgs,
    stdout: &mut WOut,
    stderr: &mut WErr,
    observer: Option<&(dyn Fn(pipeline::ScanProgress) + Sync)>,
    knowledge: Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
) -> Result<ExitStatus> {
    anyhow::ensure!(
        args.policy_profile.as_deref() != Some("migration-review-v1"),
        "migration-review-v1 output is retired; use --policy-profile migration-review-v2; v1 saved input reading remains supported"
    );
    let assessment_context = assessment_context(&args)?;
    anyhow::ensure!(
        knowledge.is_none() || args.kb_dir.is_none(),
        "duplicate_knowledge_selection"
    );
    let knowledge = scan_knowledge(&args, knowledge)?;
    let rules = rule_selection::load(args.rules_dir.as_deref(), knowledge.clone())?;
    anyhow::ensure!(!rules.is_empty(), "no rules found in selected rule set");

    let config = ScanConfig {
        root: args.path,
        max_file_size_bytes: file_limits::bytes(args.max_file_size_mib)?,
        threads: args.threads,
    };

    let mut detectors = default_detectors();
    let graph = args
        .crypto_graph
        .then(|| std::sync::Arc::new(pqc_scan_detectors::GraphCollector::new(&config.root)));
    if let Some(observer) = &graph {
        detectors.push(observer.clone());
    }
    let native_options = if args.inventory_json || args.cyclonedx_17 {
        Some(NativeOptions::new(args.repository_scope.as_deref())?)
    } else {
        None
    };
    let document = pipeline::scan_repository_with_scope(
        &config,
        &rules,
        &detectors,
        pqc_scan_core::ScanSelection {
            files: pqc_scan_core::FileSelection {
                include_non_scannable: args.include_non_scannable,
            },
            exclude_tests: args.exclude_tests,
        },
        native_options.as_ref(),
        observer,
    )?;
    let assessment = if let Some(profile) = &args.policy_profile {
        require_native_result(assessment_context, &rules, &document, profile)?
    } else {
        None
    };
    let result = document.legacy();

    if let Some(observer) = observer {
        observer(pipeline::ScanProgress::WritingReports);
    }
    drop(detectors);
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let staging = graph
        .as_ref()
        .map(|_| pqc_scan_core::safe_output::ReportSet::new(&args.out_dir))
        .transpose()?;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let destination = staging
        .as_ref()
        .map_or(args.out_dir.as_path(), |set| set.path());
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let destination = {
        anyhow::ensure!(graph.is_none(), "unsafe_graph_destination");
        args.out_dir.as_path()
    };
    // Finish the graph before rendering HTML so links use only the bindings
    // of this exact inventory. Keep the original publication/receipt order.
    let mut inventory_receipt = None;
    let export = if let Some(graph) = graph {
        let receipt = pqc_scan_report::write_inventory_json_with_receipt(&document, destination)?;
        let export = std::sync::Arc::try_unwrap(graph)
            .map_err(|_| anyhow::anyhow!("graph_in_use"))?
            .finish_document(
                document.native().context("missing_inventory")?,
                &receipt.sha256,
            )?;
        inventory_receipt = Some(receipt);
        Some(export)
    } else {
        None
    };
    let mut receipts = pqc_scan_report::write_document_reports_with_graph(
        &document,
        assessment.as_ref(),
        args.diagnostics,
        destination,
        args.format.into(),
        args.lang.into(),
        export.as_ref(),
    )?;
    publish_supplements(
        args.cyclonedx_17,
        args.diagnostics,
        args.inventory_json && inventory_receipt.is_none(),
        destination,
        &document,
        &mut receipts,
    )?;
    receipts.extend(inventory_receipt);
    let legacy_assessment_path =
        publish_assessment(destination, assessment.as_ref(), &mut receipts)?;
    if let Some(export) = export {
        let with_report = matches!(args.format, FormatArg::All | FormatArg::Html);
        for (name, bytes) in pqc_scan_report::crypto_graph::artifacts_with_knowledge(
            &export,
            args.lang.into(),
            with_report,
            &knowledge,
            &knowledge.manifest().reference_date,
        )? {
            receipts.push(pqc_scan_core::safe_output::write_with_receipt(
                &destination.join(name),
                bytes,
            )?);
        }
    }
    if let Some(kb) = rules.shared_knowledge() {
        receipts.push(knowledge_provenance::write(
            kb,
            &rules,
            &document,
            assessment.as_ref(),
            &receipts,
            destination,
        )?);
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if let Some(set) = staging {
        set.commit(&receipts)?;
        for r in &mut receipts {
            r.path = args
                .out_dir
                .join(r.path.file_name().context("invalid_graph_path")?);
        }
    }
    for out in receipts
        .into_iter()
        .map(|r| r.path)
        .chain(legacy_assessment_path)
    {
        writeln!(stdout, "written {}", out.display())?;
    }

    writeln!(stdout, "total findings: {}", result.summary.total_findings)?;
    writeln!(stdout, "scanned files: {}", result.summary.scanned_files)?;
    writeln!(stdout, "skipped files: {}", result.summary.skipped_files)?;

    write_scope_note(document.coverage().not_enumerated_population(), stderr)?;

    if !document.coverage().is_complete() {
        writeln!(stderr,
            "warning: inspection completeness is {}; use --diagnostics for details. No findings does not imply complete inspection.",
            document.coverage().status().as_str()
        )?;
        if args.require_complete {
            writeln!(
                stderr,
                "require-complete: inspection is not known to be complete"
            )?;
            return Ok(ExitStatus::IncompleteInspection);
        }
    }

    if let Some(level) = args.fail_on {
        let threshold: Severity = level.into();
        if pipeline::exceeds_fail_threshold(&result.findings, threshold) {
            writeln!(stderr, "fail-on threshold reached: {threshold}")?;
            return Ok(ExitStatus::FailThreshold);
        }
    }

    Ok(ExitStatus::Success)
}

fn require_native_result(
    assessment_context: pqc_scan_core::policy::AssessmentContext,
    rules: &pqc_scan_rules::RuleSet,
    document: &pqc_scan_core::ScanDocument,
    profile: &str,
) -> anyhow::Result<Option<pqc_scan_core::policy::AssessmentReport>> {
    let native = document
        .native()
        .ok_or_else(|| anyhow::anyhow!("policy requires inventory capture"))?;
    Ok(Some(if let Some(kb) = rules.shared_knowledge() {
        let as_of = document
            .legacy()
            .generated_at
            .format("%Y-%m-%d")
            .to_string();
        pqc_scan_core::policy::evaluate_with_knowledge(
            native,
            &assessment_context,
            profile,
            std::sync::Arc::clone(kb),
            &as_of,
        )?
    } else {
        pqc_scan_core::policy::evaluate(
            document
                .native()
                .ok_or_else(|| anyhow::anyhow!("policy requires inventory capture"))?,
            &assessment_context,
            profile,
        )?
    }))
}

fn publish_assessment(
    out: &std::path::Path,
    assessment: Option<&pqc_scan_core::policy::AssessmentReport>,
    receipts: &mut Vec<pqc_scan_core::safe_output::OutputReceipt>,
) -> anyhow::Result<Option<PathBuf>> {
    let Some(report) = assessment else {
        return Ok(None);
    };
    if report.schema_version() != 2 {
        return write_assessment_json(report, out).map(Some);
    }
    receipts.push(pqc_scan_report::write_knowledge_assessment_json_with_receipt(report, out)?);
    Ok(None)
}
fn publish_supplements(
    cyclonedx: bool,
    diagnostics: bool,
    inventory: bool,
    out: &std::path::Path,
    document: &pqc_scan_core::ScanDocument,
    receipts: &mut Vec<pqc_scan_core::safe_output::OutputReceipt>,
) -> anyhow::Result<()> {
    if cyclonedx {
        receipts.extend(pqc_scan_report::write_cyclonedx_17_with_receipts(
            document, out,
        )?);
    }
    if diagnostics {
        receipts.push(pqc_scan_report::write_diagnostics_with_receipt(
            document, out,
        )?);
    }
    if inventory {
        receipts.push(pqc_scan_report::write_inventory_json_with_receipt(
            document, out,
        )?);
    }
    Ok(())
}
fn assessment_context(
    args: &ScanArgs,
) -> std::result::Result<pqc_scan_core::policy::AssessmentContext, anyhow::Error> {
    Ok(if let Some(path) = &args.assessment_context {
        let file = std::fs::File::open(path)
            .map_err(|_| anyhow::anyhow!("failed to read assessment context"))?;
        let mut bytes = Vec::new();
        file.take(16385)
            .read_to_end(&mut bytes)
            .map_err(|_| anyhow::anyhow!("failed to read assessment context"))?;
        let text = std::str::from_utf8(&bytes)
            .map_err(|_| anyhow::anyhow!("invalid assessment context encoding"))?;
        pqc_scan_core::policy::AssessmentContext::from_json(text)?
    } else {
        pqc_scan_core::policy::AssessmentContext::default()
    })
}

fn scan_knowledge(
    args: &ScanArgs,
    knowledge: Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
) -> std::result::Result<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>, anyhow::Error> {
    Ok(if let Some(snapshot) = knowledge {
        snapshot
    } else {
        knowledge_cache::load(args.kb_dir.as_deref(), Some(&args.path))?
    })
}

fn write_scope_note<W: Write>(not_enumerated: bool, stderr: &mut W) -> std::io::Result<()> {
    if not_enumerated {
        writeln!(stderr, "note: ignore and traversal policies may leave files unenumerated; inspection completeness applies within scope. Zero findings does not establish repository-wide safety.")?;
    }
    Ok(())
}

fn list_rules_cmd<WOut: Write>(args: RulesListArgs, stdout: &mut WOut) -> Result<ExitStatus> {
    let rules = rule_selection::load(
        args.rules_dir.as_deref(),
        knowledge_cache::load(args.kb_dir.as_deref(), None)?,
    )?;

    writeln!(stdout, "rules loaded: {}", rules.len())?;
    let counts = rules.counts_by_kind();
    for (kind, count) in counts {
        writeln!(stdout, "- {:?}: {}", kind, count)?;
    }

    for rule in rules.all() {
        writeln!(
            stdout,
            "{} | kind={:?} | severity={} | risk={}",
            rule.id, rule.kind, rule.severity, rule.risk
        )?;
    }

    Ok(ExitStatus::Success)
}

fn show_rule_cmd<WOut: Write>(args: RulesShowArgs, stdout: &mut WOut) -> Result<ExitStatus> {
    let rules = rule_selection::load(
        args.rules_dir.as_deref(),
        knowledge_cache::load(args.kb_dir.as_deref(), None)?,
    )?;
    let source = rule_source(&args);

    let rule = rules
        .get(&args.rule_id)
        .with_context(|| format!("rule '{}' not found under {}", args.rule_id, source))?;

    writeln!(stdout, "id: {}", rule.id)?;
    writeln!(stdout, "kind: {:?}", rule.kind)?;
    writeln!(stdout, "category: {}", rule.category)?;
    writeln!(stdout, "severity: {}", rule.severity)?;
    writeln!(stdout, "risk: {}", rule.risk)?;
    writeln!(stdout, "confidence: {:.2}", rule.confidence)?;
    writeln!(stdout, "scope: {}", rule.scope)?;
    writeln!(stdout, "migration_hint: {}", rule.migration_hint)?;
    writeln!(stdout, "pattern: {}", rule.pattern)?;
    if let Some(description) = &rule.description {
        writeln!(stdout, "description: {}", description)?;
    }

    Ok(ExitStatus::Success)
}

fn rule_source(args: &RulesShowArgs) -> String {
    args.rules_dir
        .as_deref()
        .or(args.kb_dir.as_deref())
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "bundled knowledge".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::{Path, PathBuf},
        time::{SystemTime, UNIX_EPOCH},
    };

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("workspace root")
    }

    fn rules_dir() -> PathBuf {
        workspace_root().join("rules/default")
    }

    fn temp_dir(prefix: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock drift")
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("pqc-scan-{prefix}-{}-{unique}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn write_file(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent");
        }
        fs::write(path, contents).expect("write test file");
    }

    fn run_cli_test(args: Vec<String>) -> (Result<ExitStatus>, String, String) {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let result = run_with_args(args, &mut stdout, &mut stderr);
        let stdout = String::from_utf8(stdout).expect("utf8 stdout");
        let stderr = String::from_utf8(stderr).expect("utf8 stderr");
        (result, stdout, stderr)
    }

    #[test]
    fn explicit_regular_file_scan_retains_findings_and_strict_success() {
        let repo = temp_dir("single-file");
        let out = temp_dir("single-file-output");
        write_file(&repo, "input.js", "const algorithm = 'RS256';\n");
        let (result, stdout, stderr) = run_cli_test(vec![
            "pqc-scan".into(),
            "scan".into(),
            repo.join("input.js").display().to_string(),
            "--rules-dir".into(),
            rules_dir().display().to_string(),
            "--out-dir".into(),
            out.display().to_string(),
            "--require-complete".into(),
        ]);
        assert_eq!(result.unwrap().code(), 0);
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(out.join("report.json")).unwrap()).unwrap();
        assert!(report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["rule_id"] == "JWT_RS256"));
        assert!(stdout.contains("scanned files: 1"));
        assert!(!stderr.contains("require-complete:"));
        fs::remove_dir_all(repo).unwrap();
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn no_scope_note_when_population_is_enumerated() {
        let mut stderr = Vec::new();
        write_scope_note(false, &mut stderr).unwrap();
        assert!(stderr.is_empty());
    }

    #[test]
    fn ignored_crypto_warns_about_scope_without_changing_strict_exit() {
        let repo = temp_dir("scope-note");
        let out = temp_dir("scope-note-output");
        write_file(&repo, ".gitignore", "hidden.js\n");
        write_file(&repo, "hidden.js", "const algorithm = 'RS256';\n");
        let (result, stdout, stderr) = run_cli_test(vec![
            "pqc-scan".into(),
            "scan".into(),
            repo.display().to_string(),
            "--rules-dir".into(),
            rules_dir().display().to_string(),
            "--out-dir".into(),
            out.display().to_string(),
            "--require-complete".into(),
        ]);
        assert_eq!(result.unwrap().code(), 0);
        assert!(stdout.contains("total findings: 0"));
        assert!(stderr.contains("unenumerated"));
        assert!(stderr.contains("repository-wide safety"));
        assert!(!stderr.contains("require-complete:"));
        fs::remove_dir_all(repo).unwrap();
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn diagnostics_opt_in_exports_complete_coverage_without_changing_legacy_json() {
        let repo = temp_dir("diagnostics-input");
        let plain = temp_dir("diagnostics-plain");
        let detailed = temp_dir("diagnostics-extra");
        write_file(&repo, "app.js", "const algorithm = 'RS256';\n");
        let arguments = |out: &Path| {
            vec![
                "pqc-scan".into(),
                "scan".into(),
                repo.display().to_string(),
                "--rules-dir".into(),
                rules_dir().display().to_string(),
                "--out-dir".into(),
                out.display().to_string(),
                "--threads".into(),
                "1".into(),
            ]
        };
        let (result, stdout, stderr) = run_cli_test(arguments(&plain));
        assert_eq!(result.unwrap(), ExitStatus::Success);
        assert_eq!(stdout.matches("written ").count(), 8);
        assert!(plain.join("scan.knowledge.v2.json").is_file());
        assert!(!plain.join("diagnostics.json").exists());
        assert!(stderr.contains("unenumerated"), "{stderr}");
        let mut args = arguments(&detailed);
        args.push("--diagnostics".into());
        let (result, stdout, _) = run_cli_test(args);
        assert_eq!(result.unwrap(), ExitStatus::Success);
        assert_eq!(stdout.matches("written ").count(), 9);
        assert!(detailed.join("scan.knowledge.v2.json").is_file());
        let diagnostics: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(detailed.join("diagnostics.json")).unwrap())
                .unwrap();
        assert_eq!(diagnostics["schema_version"], "1");
        assert_eq!(diagnostics["coverage"]["status"], "complete_within_scope");
        assert_eq!(diagnostics["coverage"]["selected_files"], 1);
        assert_eq!(diagnostics["coverage"]["unknown_files"], 0);
        let mut unreported: Vec<_> = diagnostics["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| {
                assert_eq!(d["code"], "detector_not_reported");
                d["detector"].as_str().unwrap()
            })
            .collect();
        unreported.sort_unstable();
        assert!(unreported.is_empty());
        assert!(diagnostics.get("findings").is_none());
        let read = |out: &Path, file: &str| {
            serde_json::from_str::<serde_json::Value>(&fs::read_to_string(out.join(file)).unwrap())
                .unwrap()
        };
        let mut before = read(&plain, "report.json");
        let mut after = read(&detailed, "report.json");
        before.as_object_mut().unwrap().remove("generated_at");
        after.as_object_mut().unwrap().remove("generated_at");
        assert_eq!(before, after);
        for file in ["cbom.json", "dependency-sbom.json", "report.sarif"] {
            assert_eq!(read(&plain, file), read(&detailed, file), "{file}");
        }
        for path in [repo, plain, detailed] {
            fs::remove_dir_all(path).unwrap();
        }
    }

    #[test]
    fn require_complete_returns_three_before_finding_threshold_and_keeps_reports() {
        let repo = temp_dir("strict-input");
        let out = temp_dir("strict-output");
        write_file(&repo, "app.js", "const algorithm = 'RS256';\n");
        write_file(&repo, "Gemfile", "gem ENV['DYNAMIC_DEPENDENCY']\n");
        let (result, _, stderr) = run_cli_test(vec![
            "pqc-scan".into(),
            "scan".into(),
            repo.display().to_string(),
            "--rules-dir".into(),
            rules_dir().display().to_string(),
            "--out-dir".into(),
            out.display().to_string(),
            "--require-complete".into(),
            "--diagnostics".into(),
            "--fail-on".into(),
            "high".into(),
        ]);
        assert_eq!(result.unwrap().code(), 3);
        assert!(stderr.contains("require-complete"));
        assert!(out.join("report.json").exists());
        assert!(out.join("diagnostics.json").exists());
        fs::remove_dir_all(repo).unwrap();
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn require_complete_accepts_empty_scope_and_operational_errors_stay_errors() {
        let repo = temp_dir("strict-empty");
        let out = temp_dir("strict-empty-out");
        let args = |root: &Path, output: &Path| {
            vec![
                "pqc-scan".into(),
                "scan".into(),
                root.display().to_string(),
                "--rules-dir".into(),
                rules_dir().display().to_string(),
                "--out-dir".into(),
                output.display().to_string(),
                "--require-complete".into(),
                "--fail-on".into(),
                "high".into(),
            ]
        };
        let (result, _, stderr) = run_cli_test(args(&repo, &out));
        assert_eq!(result.unwrap().code(), 0);
        assert!(stderr.contains("unenumerated"));
        let (result, _, _) = run_cli_test(args(&repo.join("missing"), &out));
        assert!(result.is_err());
        let blocked = out.join("ordinary-file");
        fs::write(&blocked, "not a directory").unwrap();
        write_file(&repo, "hit.js", "RS256");
        let (result, _, _) = run_cli_test(args(&repo, &blocked));
        assert!(
            result.is_err(),
            "output errors must precede completeness/threshold gates"
        );
        fs::remove_dir_all(repo).unwrap();
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn require_complete_rejects_broken_ignore_policy_even_with_no_selected_files() {
        let repo = temp_dir("strict-ignore");
        let out = temp_dir("strict-ignore-out");
        write_file(&repo, ".gitignore", "[z-a]SYNTHETIC_IGNORE_CONTENT\n*\n");
        write_file(&repo, "ignored.txt", "ignored");
        let (result, _, stderr) = run_cli_test(vec![
            "pqc-scan".into(),
            "scan".into(),
            repo.display().to_string(),
            "--rules-dir".into(),
            rules_dir().display().to_string(),
            "--out-dir".into(),
            out.display().to_string(),
            "--diagnostics".into(),
            "--require-complete".into(),
        ]);
        assert_eq!(result.unwrap().code(), 3);
        assert!(!stderr.contains("SYNTHETIC_IGNORE_CONTENT"));
        let text = fs::read_to_string(out.join("diagnostics.json")).unwrap();
        assert!(!text.contains("SYNTHETIC_IGNORE_CONTENT"));
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["coverage"]["selected_files"], 0);
        assert_eq!(json["coverage"]["enumeration_failed_entries"], 1);
        assert_eq!(json["coverage"]["status"], "failed");
        fs::remove_dir_all(repo).unwrap();
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn scan_japanese_language_localizes_human_reports() {
        let out = temp_dir("japanese-cli");
        let (result, _, stderr) = run_cli_test(vec![
            "pqc-scan".into(),
            "scan".into(),
            workspace_root()
                .join("examples/pqc-readiness")
                .display()
                .to_string(),
            "--out-dir".into(),
            out.display().to_string(),
            "--rules-dir".into(),
            rules_dir().display().to_string(),
            "--lang".into(),
            "ja".into(),
        ]);
        assert_eq!(result.unwrap(), ExitStatus::Success);
        assert!(stderr.contains("unenumerated"), "{stderr}");
        let html = fs::read_to_string(out.join("report.html")).unwrap();
        assert!(html.contains("耐量子暗号への移行調査レポート"));
        assert!(html.contains("対応完了の保証ではありません"));
        assert!(html.contains("Goのハイブリッド鍵共有を無効にする設定"));
        assert!(html.contains("example.py"));
        let md = fs::read_to_string(out.join("report.md")).unwrap();
        assert!(md.contains("検出箇所"));
        assert!(md.contains("tlsmlkem=0"));
        let json: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        assert_eq!(json["summary"]["total_findings"], 15);
        assert!(json["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["description"].as_str().unwrap().starts_with("Go hybrid")));
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn report_language_defaults_to_english_and_rejects_unknown_values() {
        assert!(Cli::try_parse_from(["pqc-scan", "scan", ".", "--lang", "fr"]).is_err());
        let cli = Cli::try_parse_from(["pqc-scan", "scan", "."]).unwrap();
        let Commands::Scan(args) = cli.command else {
            panic!("expected scan")
        };
        assert_eq!(args.lang, LanguageArg::En);
    }

    #[test]
    fn pqc_fixtures_preserve_report_contract_and_do_not_trigger_high_gate() {
        let out = temp_dir("pqc-reports");
        let (result, stdout, stderr) = run_cli_test(vec![
            "pqc-scan".into(),
            "scan".into(),
            workspace_root()
                .join("examples/pqc-readiness")
                .display()
                .to_string(),
            "--format".into(),
            "all".into(),
            "--out-dir".into(),
            out.display().to_string(),
            "--rules-dir".into(),
            rules_dir().display().to_string(),
            "--fail-on".into(),
            "high".into(),
        ]);
        assert_eq!(result.unwrap(), ExitStatus::Success);
        assert!(stderr.contains("unenumerated"), "{stderr}");
        assert_eq!(stdout.matches("written ").count(), 8);
        assert!(out.join("scan.knowledge.v2.json").is_file());
        let report: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let hits = report["findings"].as_array().unwrap();
        assert_eq!(hits.len(), 15);
        assert_eq!(
            hits.iter()
                .filter(|hit| hit["risk"] == "quantum-safe" && hit["severity"] == "info")
                .count(),
            12
        );
        // The former API-negative fixture contains a real hybrid group name;
        // it is now a nominal inventory reference, never an API execution hit.
        let nominal = hits
            .iter()
            .filter(|hit| hit["location"]["file"] == "negative.js")
            .collect::<Vec<_>>();
        assert_eq!(nominal.len(), 1);
        assert_eq!(nominal[0]["rule_id"], "PQC_STANDARD_REFERENCE");
        assert!(hits
            .iter()
            .filter(|hit| hit["risk"] == "quantum-safe")
            .all(|hit| hit.get("recommended_actions").is_none()));
        let cbom: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(out.join("cbom.json")).unwrap()).unwrap();
        assert_eq!(cbom, report["cbom"]);
        assert_eq!(cbom.as_array().unwrap().len(), 15);
        for file in ["report.html", "report.md", "report.sarif"] {
            let text = fs::read_to_string(out.join(file)).unwrap();
            assert!(text.contains("PQC_PYTHON_API"));
            assert!(text.contains("example.py"));
            if file != "report.sarif" {
                assert!(text.contains("quantum-safe"));
            }
        }
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn synthetic_scan_acceptance_checks_all_reports() {
        let repo = temp_dir("acceptance");
        let out = temp_dir("acceptance-out");
        write_file(&repo, "positive.js", "const alg = 'RS256';\n");
        write_file(&repo, "negative.js", "// RS256\nconst RS256_helper = 1;\n");
        write_file(&repo, ".gitignore", "ignored.js\n");
        write_file(&repo, "ignored.js", "const alg = 'RS256';\n");
        write_file(
            &repo,
            "synthetic.key",
            "-----BEGIN RSA PRIVATE KEY-----\nSYNTHETIC_ACCEPTANCE_PAYLOAD\n-----END RSA PRIVATE KEY-----\n",
        );
        let (result, stdout, stderr) = run_cli_test(vec![
            "pqc-scan".into(),
            "scan".into(),
            repo.display().to_string(),
            "--format".into(),
            "all".into(),
            "--out-dir".into(),
            out.display().to_string(),
            "--rules-dir".into(),
            rules_dir().display().to_string(),
        ]);
        assert_eq!(result.expect("acceptance scan"), ExitStatus::Success);
        assert!(stderr.contains("unenumerated"), "{stderr}");
        assert_eq!(stdout.matches("written ").count(), 8);
        assert!(out.join("scan.knowledge.v2.json").is_file());
        let json: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let findings = json["findings"].as_array().unwrap();
        let hit = findings
            .iter()
            .find(|f| f["rule_id"] == "JWT_RS256")
            .unwrap();
        assert_eq!(hit["location"]["file"], "positive.js");
        assert_eq!(hit["location"]["line"], 1);
        assert!(!hit["recommended_actions"].as_array().unwrap().is_empty());
        assert!(hit["source_snippet"]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|line| line["highlighted"] == true && line["line"] == 1));
        assert!(findings.iter().all(
            |f| f["location"]["file"] != "negative.js" && f["location"]["file"] != "ignored.js"
        ));
        assert!(findings
            .iter()
            .all(|f| f["evidence"]["type"] != "private_key"));
        for name in [
            "report.json",
            "report.html",
            "report.md",
            "report.sarif",
            "cbom.json",
            "dependency-sbom.json",
        ] {
            let text = fs::read_to_string(out.join(name)).unwrap();
            assert!(
                !text.contains("SYNTHETIC_ACCEPTANCE_PAYLOAD"),
                "unmasked payload in {name}"
            );
            if name != "dependency-sbom.json" {
                assert!(text.contains("positive.js"), "missing location in {name}");
            }
        }
        for (file, field) in [
            ("cbom.json", "cbom"),
            ("dependency-sbom.json", "dependency_sbom"),
        ] {
            let inventory: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(out.join(file)).unwrap()).unwrap();
            assert_eq!(inventory, json[field]);
        }
        let sarif: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(out.join("report.sarif")).unwrap()).unwrap();
        assert_eq!(sarif["version"], "2.1.0");
        assert_eq!(
            sarif["runs"][0]["results"].as_array().unwrap().len(),
            findings.len()
        );
        fs::remove_dir_all(repo).unwrap();
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn scan_command_writes_requested_report() {
        let repo_dir = temp_dir("scan");
        let out_dir = temp_dir("scan-out");
        write_file(&repo_dir, "src/app.js", "const alg = 'RS256';\n");

        let args = vec![
            "pqc-scan".to_string(),
            "scan".to_string(),
            repo_dir.display().to_string(),
            "--format".to_string(),
            "json".to_string(),
            "--out-dir".to_string(),
            out_dir.display().to_string(),
            "--rules-dir".to_string(),
            rules_dir().display().to_string(),
            "--threads".to_string(),
            "1".to_string(),
        ];

        let (result, stdout, stderr) = run_cli_test(args);

        assert_eq!(result.expect("scan succeeds"), ExitStatus::Success);
        assert!(stderr.contains("unenumerated"), "{stderr}");
        assert!(
            out_dir.join("report.json").exists(),
            "report.json should exist"
        );
        assert!(stdout.contains("written "));
        assert!(stdout.contains("total findings:"));

        fs::remove_dir_all(repo_dir).expect("cleanup repo");
        fs::remove_dir_all(out_dir).expect("cleanup out");
    }

    #[test]
    fn scan_command_returns_fail_on_threshold_exit_code() {
        let repo_dir = temp_dir("fail-on");
        let out_dir = temp_dir("fail-on-out");
        write_file(&repo_dir, "weak.conf", "diffie-hellman-group1-sha1\n");

        let args = vec![
            "pqc-scan".to_string(),
            "scan".to_string(),
            repo_dir.display().to_string(),
            "--format".to_string(),
            "json".to_string(),
            "--out-dir".to_string(),
            out_dir.display().to_string(),
            "--rules-dir".to_string(),
            rules_dir().display().to_string(),
            "--fail-on".to_string(),
            "critical".to_string(),
            "--threads".to_string(),
            "1".to_string(),
        ];

        let (result, _stdout, stderr) = run_cli_test(args);

        assert_eq!(
            result.expect("scan succeeds with fail-on exit"),
            ExitStatus::FailThreshold
        );
        assert!(
            out_dir.join("report.json").exists(),
            "report.json should exist"
        );
        assert!(stderr.contains("fail-on threshold reached: critical"));

        fs::remove_dir_all(repo_dir).expect("cleanup repo");
        fs::remove_dir_all(out_dir).expect("cleanup out");
    }

    #[test]
    fn rules_list_command_prints_summary_and_rules() {
        let args = vec![
            "pqc-scan".to_string(),
            "rules".to_string(),
            "list".to_string(),
            "--rules-dir".to_string(),
            rules_dir().display().to_string(),
        ];

        let (result, stdout, stderr) = run_cli_test(args);

        assert_eq!(result.expect("rules list succeeds"), ExitStatus::Success);
        assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
        assert!(stdout.contains("rules loaded:"));
        assert!(stdout.contains("API_BC_RSA_ENGINE | kind=Regex"));
    }

    #[test]
    fn rules_show_command_prints_single_rule_details() {
        let args = vec![
            "pqc-scan".to_string(),
            "rules".to_string(),
            "show".to_string(),
            "JWT_RS256".to_string(),
            "--rules-dir".to_string(),
            rules_dir().display().to_string(),
        ];

        let (result, stdout, stderr) = run_cli_test(args);

        assert_eq!(result.expect("rules show succeeds"), ExitStatus::Success);
        assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
        assert!(stdout.contains("id: JWT_RS256"));
        assert!(stdout.contains("kind: Regex"));
        assert!(stdout.contains("category: JWT"));
        assert!(stdout.contains("severity: high"));
        assert!(stdout.contains("risk: quantum-vulnerable"));
        assert!(stdout.contains("scope: code"));
        assert!(stdout.contains("pattern: \\bRS256\\b"));
    }

    #[test]
    fn rules_show_command_errors_for_missing_rule_id() {
        let args = vec![
            "pqc-scan".to_string(),
            "rules".to_string(),
            "show".to_string(),
            "MISSING_RULE".to_string(),
            "--rules-dir".to_string(),
            rules_dir().display().to_string(),
        ];

        let (result, _stdout, _stderr) = run_cli_test(args);
        let err = result.expect_err("missing rule should fail");
        assert!(err.to_string().contains("rule 'MISSING_RULE' not found"));
    }

    #[test]
    fn scan_command_errors_for_missing_rules_dir() {
        let repo_dir = temp_dir("missing-rules-repo");
        write_file(&repo_dir, "src/app.js", "const alg = 'RS256';\n");
        let missing_rules_dir = repo_dir.join("missing-rules");

        let args = vec![
            "pqc-scan".to_string(),
            "scan".to_string(),
            repo_dir.display().to_string(),
            "--rules-dir".to_string(),
            missing_rules_dir.display().to_string(),
        ];

        let (result, _stdout, _stderr) = run_cli_test(args);
        let err = result.expect_err("missing rules dir should fail");
        assert!(err.to_string().contains("failed to load rules"));

        fs::remove_dir_all(repo_dir).expect("cleanup repo");
    }
}
