//! Development-only architecture checks. Analyze the trusted workspace, never scan inputs.
use archunit::{
    metrics_in, project_files_in, Checkable, DistanceInput, DistanceMetric, MetricSubject,
};
use std::{env, error::Error, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn reject_dependency(root: &Path, source: &str, target: &str) -> Result<()> {
    let violations = project_files_in(root)
        .in_path(source)
        .should_not()
        .depend_on_files()
        .in_path(target)
        .check()?;
    if !violations.is_empty() {
        return Err(format!(
            "{source} -> {target}: {} forbidden dependencies",
            violations.len()
        )
        .into());
    }
    Ok(())
}

fn boundaries(root: &Path) -> Result<()> {
    for file in [
        "risk.rs",
        "migration/uses/history.rs",
        "migration/uses/decisions.rs",
        "migration/uses/timing.rs",
        "domain/**",
    ] {
        let source = format!("crates/pqc_scan_core/src/{file}");
        for forbidden in [
            "application.rs",
            "pipeline.rs",
            "pipeline/**",
            "walker.rs",
            "safe_read.rs",
            "safe_output.rs",
            "migration/uses/files.rs",
        ] {
            reject_dependency(
                root,
                &source,
                &format!("crates/pqc_scan_core/src/{forbidden}"),
            )?;
        }
    }
    let core = "crates/pqc_scan_core/src";
    for entry in ["pipeline/application.rs", "application.rs"] {
        for adapter in [
            "migration/uses/files.rs",
            "pipeline/filesystem.rs",
            "walker.rs",
            "safe_read.rs",
            "safe_output.rs",
        ] {
            reject_dependency(
                root,
                &format!("{core}/{entry}"),
                &format!("{core}/{adapter}"),
            )?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let root = args.next().ok_or("workspace path required")?;
    let root = Path::new(&root).canonicalize()?;
    match args.next().as_deref().and_then(|arg| arg.to_str()) {
        None => boundaries(&root)?,
        Some("--measure-only") => (),
        _ => return Err("invalid mode".into()),
    }
    let files = metrics_in(root.clone())
        .distance()
        .instability()
        .measure()?;
    let types = metrics_in(root).lcom().lcom4().measure()?;
    if files.is_empty() || types.is_empty() {
        return Err("empty architecture inventory".into());
    }
    for row in files {
        let MetricSubject::Distance(info) = row.subject() else {
            return Err("missing component".into());
        };
        let input = DistanceInput::from_distance_info(info);
        println!(
            "{}",
            serde_json::json!({
                "path": row.identifier(), "Ca": input.afferent_coupling(), "Ce": input.efferent_coupling(),
                "traits": input.traits(), "concrete": input.concrete_types(),
                "A": DistanceMetric::Abstractness.calculate(&input), "I": row.value(),
                "D": DistanceMetric::DistanceFromMainSequence.calculate(&input),
                "size_adjusted_D": DistanceMetric::NormalizedDistance.calculate(&input),
                "coupling": DistanceMetric::CouplingFactor.calculate(&input),
            })
        );
    }
    for row in types {
        let MetricSubject::Type(info) = row.subject() else {
            return Err("missing type".into());
        };
        println!(
            "{}",
            serde_json::json!({
                "path": info.file_path(), "type": row.identifier(), "LCOM4": row.value(),
                "inherent_methods": info.inherent_methods().len(), "fields": info.fields().len()
            })
        );
    }
    Ok(())
}

#[test]
fn boundary_rule_distinguishes_a_real_dependency_from_its_reverse() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .canonicalize()
        .unwrap();
    let findings = "crates/pqc_scan_core/src/domain/findings.rs";
    let risk = "crates/pqc_scan_core/src/risk.rs";
    reject_dependency(&root, risk, findings).unwrap();
    let violation = reject_dependency(&root, findings, risk).unwrap_err();
    assert!(violation.to_string().contains("forbidden dependencies"));
}
