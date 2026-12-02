use std::{path::PathBuf, process::Command};

fn knowledge() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../knowledge")
}

#[test]
fn bundled_and_explicit_data_have_identical_validated_identity() {
    let bundled = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .args(["kb", "info"])
        .output()
        .unwrap();
    let explicit = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .args(["kb", "info", "--kb-dir"])
        .arg(knowledge())
        .output()
        .unwrap();
    assert!(
        bundled.status.success(),
        "{}",
        String::from_utf8_lossy(&bundled.stderr)
    );
    assert!(
        explicit.status.success(),
        "{}",
        String::from_utf8_lossy(&explicit.stderr)
    );
    let b: serde_json::Value = serde_json::from_slice(&bundled.stdout).unwrap();
    let e: serde_json::Value = serde_json::from_slice(&explicit.stdout).unwrap();
    assert_eq!(b, e);
    assert_eq!(b["structural_validation"], "passed");
    assert_eq!(b["publication_admission"], "incomplete");
    assert_eq!(b["records"]["verified"], 0);
    assert!(b["records"]["draft"].as_u64().unwrap() >= 139);
}

#[test]
fn structural_validation_is_not_publication_admission() {
    let structural = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .args(["kb", "validate"])
        .arg(knowledge())
        .output()
        .unwrap();
    assert!(structural.status.success());
    let release = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .args(["kb", "validate"])
        .arg(knowledge())
        .arg("--publishable")
        .output()
        .unwrap();
    assert_eq!(release.status.code(), Some(1));
    assert!(release.stdout.is_empty());
    assert!(String::from_utf8_lossy(&release.stderr).contains("knowledge_admission_incomplete"));
}

#[test]
fn unavailable_package_fails_with_fixed_error_and_no_source_disclosure() {
    let output = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .args(["kb", "validate", "/unavailable-secret-like-pqc-test-path"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("knowledge_input_unavailable"));
    assert!(!error.contains("unavailable-secret-like-pqc-test-path"));
}
