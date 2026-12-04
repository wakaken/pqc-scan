//! Only explicitly selected, feature-enabled endpoint operations can reach this module.
use anyhow::Result;
use clap::{Args, Subcommand};
#[cfg(feature = "probe-tls")]
use pqc_scan_core::probe::host_name;
use pqc_scan_core::{
    probe::{ProbeOutcome, ProbeReport, ProbeTarget},
    target_policy::{Cancellation, ProbeBudget, ProbeLimits, TargetPolicy, TargetRequest},
};
use std::{io::Write, path::PathBuf};

#[derive(Debug, Subcommand)]
pub(crate) enum ProbeCommand {
    #[cfg(feature = "probe-tls")]
    Tls(TlsArgs),
    #[cfg(feature = "probe-ssh")]
    Ssh(SshArgs),
    #[cfg(feature = "probe-ssh-kex")]
    SshKex(SshKexArgs),
}
#[derive(Debug, Args)]
pub(crate) struct CommonArgs {
    host: String,
    #[arg(long,value_parser=clap::value_parser!(u16).range(1..))]
    port: u16,
    #[arg(long)]
    allow_cidr: Vec<String>,
    #[arg(long)]
    out_dir: Option<PathBuf>,
    #[arg(long,value_enum,default_value_t=crate::LanguageArg::En)]
    lang: crate::LanguageArg,
}
#[cfg(feature = "probe-ssh")]
#[derive(Debug, Args)]
pub(crate) struct SshArgs {
    #[command(flatten)]
    common: CommonArgs,
    #[arg(long)]
    kb_dir: Option<PathBuf>,
}
#[cfg(feature = "probe-tls")]
#[derive(Debug, Args)]
pub(crate) struct TlsArgs {
    #[arg(long)]
    kb_dir: Option<PathBuf>,
    #[command(flatten)]
    common: CommonArgs,
    #[arg(long)]
    server_name: Option<String>,
    #[arg(long)]
    ca_file: Option<PathBuf>,
}
#[cfg(feature = "probe-ssh-kex")]
#[derive(Debug, Args)]
pub(crate) struct SshKexArgs {
    #[command(flatten)]
    common: CommonArgs,
    /// Separately provisioned trusted OpenSSH Ed25519 PUBLIC host key for this endpoint.
    #[arg(long)]
    host_key_file: PathBuf,
}
fn cancellation() -> Result<Cancellation> {
    let cancellation = Cancellation::new();
    let signal = cancellation.clone();
    #[cfg(unix)]
    {
        let mut signals = signal_hook::iterator::Signals::new([signal_hook::consts::SIGINT])
            .map_err(|_| anyhow::anyhow!("failed to install probe cancellation handler"))?;
        // Cancellation also locks and shuts down the socket: run it on a worker,
        // never in the asynchronous signal handler. Like ctrlc's handler, this
        // worker serves the single probe command for the lifetime of the process.
        std::thread::Builder::new()
            .name("pqc-probe-sigint".into())
            .spawn(move || {
                for _ in signals.forever() {
                    signal.cancel();
                }
            })
            .map_err(|_| anyhow::anyhow!("failed to install probe cancellation handler"))?;
    }
    #[cfg(not(unix))]
    ctrlc::set_handler(move || signal.cancel())
        .map_err(|_| anyhow::anyhow!("failed to install probe cancellation handler"))?;
    Ok(cancellation)
}
#[cfg(feature = "probe-ssh-kex")]
fn write<T: serde::Serialize>(
    report: ProbeReport<T>,
    args: &CommonArgs,
    default_dir: &str,
    stdout: &mut impl Write,
) -> Result<ProbeOutcome> {
    write_selected(report, args, default_dir, stdout, None)
}
fn write_selected<T: serde::Serialize>(
    report: ProbeReport<T>,
    args: &CommonArgs,
    default_dir: &str,
    stdout: &mut impl Write,
    selected: Option<(
        &pqc_scan_knowledge::KnowledgeSnapshot,
        &std::collections::BTreeSet<String>,
    )>,
) -> Result<ProbeOutcome> {
    report.validate()?;
    let out_dir = args
        .out_dir
        .clone()
        .unwrap_or_else(|| PathBuf::from(default_dir));
    let receipts =
        pqc_scan_report::write_probe_reports_with_receipts(&report, &out_dir, args.lang.into())?;
    for receipt in &receipts {
        writeln!(stdout, "written {}", receipt.path.display())?;
    }
    if let Some((kb, ids)) = selected {
        let receipt = crate::knowledge_provenance::write_probe(kb, ids, &receipts, &out_dir)?;
        writeln!(stdout, "written {}", receipt.path.display())?;
    }
    let code = serde_json::to_value(report.outcome)?;
    writeln!(stdout, "outcome: {}", code.as_str().unwrap_or("failed"))?;
    Ok(report.outcome)
}

pub(crate) fn run(command: ProbeCommand, stdout: &mut impl Write) -> Result<ProbeOutcome> {
    match command {
        #[cfg(feature = "probe-tls")]
        ProbeCommand::Tls(args) => {
            use pqc_scan_probe_tls::{TlsOptions, TlsProbe};
            let request = TargetRequest::new(&args.common.host, args.common.port)?;
            let policy = TargetPolicy::new(&args.common.allow_cidr)?;
            let options = TlsOptions {
                verification_name: args
                    .server_name
                    .unwrap_or_else(|| host_name(request.host())),
                ca_file: args.ca_file,
            };
            let knowledge = crate::knowledge_cache::load(args.kb_dir.as_deref(), None)?;
            let probe = TlsProbe::new_with_knowledge(&options, knowledge.clone())?;
            let unknown = ProbeTarget::requested(&request);
            let limits = ProbeLimits::default();
            let budget = ProbeBudget::new(limits.clone(), cancellation()?)?;
            let target = policy.resolve(
                request,
                &mut crate::probe_resolver::ProcessResolver::new()?,
                &budget,
            );
            let report = match target {
                Ok(target) => probe.run_with_knowledge(target, budget),
                Err(error) => probe.failed_with_knowledge(unknown, &limits, error.into()),
            };
            let consulted = report.details.knowledge_record_ids().clone();
            write_selected(
                report,
                &args.common,
                "./pqc-probe/tls",
                stdout,
                args.kb_dir
                    .as_ref()
                    .map(|_| (knowledge.as_ref(), &consulted)),
            )
        }
        #[cfg(feature = "probe-ssh-kex")]
        ProbeCommand::SshKex(args) => {
            let request = TargetRequest::new(&args.common.host, args.common.port)?;
            let policy = TargetPolicy::new(&args.common.allow_cidr)?;
            let probe = pqc_scan_probe_ssh::SshKexProbe::new(&args.host_key_file)?;
            let unknown = ProbeTarget::requested(&request);
            let limits = ProbeLimits::default();
            let budget = ProbeBudget::new(limits.clone(), cancellation()?)?;
            let target = policy.resolve(
                request,
                &mut crate::probe_resolver::ProcessResolver::new()?,
                &budget,
            );
            let report = match target {
                Ok(target) => probe.run(target, budget),
                Err(error) => probe.failed(unknown, &limits, error.into()),
            };
            write(report, &args.common, "./pqc-probe/ssh-kex", stdout)
        }
        #[cfg(feature = "probe-ssh")]
        ProbeCommand::Ssh(args) => {
            let request = TargetRequest::new(&args.common.host, args.common.port)?;
            let policy = TargetPolicy::new(&args.common.allow_cidr)?;
            let knowledge = crate::knowledge_cache::load(args.kb_dir.as_deref(), None)?;
            let probe = pqc_scan_probe_ssh::SshProbe::new();
            let unknown = ProbeTarget::requested(&request);
            let limits = ProbeLimits::default();
            let budget = ProbeBudget::new(limits.clone(), cancellation()?)?;
            let target = policy.resolve(
                request,
                &mut crate::probe_resolver::ProcessResolver::new()?,
                &budget,
            );
            let report = match target {
                Ok(target) => probe.run_with_knowledge(target, budget, knowledge.clone()),
                Err(error) => probe
                    .failed(unknown, &limits, error.into())
                    .map_details(|d| d.with_knowledge(knowledge.clone())),
            };
            let consulted = report.details.knowledge_record_ids();
            write_selected(
                report,
                &args.common,
                "./pqc-probe/ssh",
                stdout,
                args.kb_dir
                    .as_ref()
                    .map(|_| (knowledge.as_ref(), &consulted)),
            )
        }
    }
}
