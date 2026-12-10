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
    assert_eq!(b["publication_admission"], "verified");
    // Task098 ended at3676. Task099 adds64 independently fact/fixture-reviewed
    // records:27 sources (19 primary,8 execution),8 capabilities,16 messages,
    // 8 routes and5 source descriptors; the existing nginx descriptor is updated.
    // Displayed-remediation validation adds 23 independently reviewed records:
    // 6 sources, 3 capabilities, 6 messages, 3 routes and 5 detection descriptors.
    assert_eq!(b["records"]["verified"], 3763);
    assert_eq!(b["records"]["draft"], 0);
    assert_eq!(b["records"]["rejected"], 0);
}

#[test]
fn admitted_seed_passes_publication_but_structurally_valid_draft_does_not() {
    let run = |root: &std::path::Path, publishable: bool| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pqc-scan"));
        command.args(["kb", "validate"]).arg(root);
        if publishable {
            command.arg("--publishable");
        }
        command.output().unwrap()
    };
    assert!(run(&knowledge(), true).status.success());
    let root = std::env::temp_dir().join(format!("pqc-kb-draft-admission-{}", std::process::id()));
    assert!(!root.exists());
    std::fs::create_dir(&root).unwrap();
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(knowledge().join("manifest.json")).unwrap()).unwrap();
    for file in manifest["files"].as_array().unwrap() {
        let path = file["path"].as_str().unwrap();
        let dest = root.join(path);
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        std::fs::write(dest, std::fs::read(knowledge().join(path)).unwrap()).unwrap();
    }
    // Add an unreferenced draft display record, preserving all admitted data,
    // references and generated-rule digests. Refresh bytes, never verification.
    let path = "curated/messages/status.yml";
    let path = if root.join(path).exists() {
        path.to_string()
    } else {
        manifest["files"]
            .as_array()
            .unwrap()
            .iter()
            .find_map(|f| {
                let p = f["path"].as_str()?;
                p.starts_with("curated/messages/").then(|| p.to_string())
            })
            .unwrap()
    };
    let mut records: Vec<serde_json::Value> =
        serde_json::from_slice(&std::fs::read(root.join(&path)).unwrap()).unwrap();
    let mut draft = records[0].clone();
    draft["id"] = "action:unadmitted-publication-control".into();
    draft["body"]["action_id"] = "unadmitted.publication.control".into();
    draft["verification"] = "draft".into();
    draft["reviewed_by"] = serde_json::Value::Null;
    draft["reviewed_at"] = serde_json::Value::Null;
    records.push(draft);
    std::fs::write(root.join(&path), serde_json::to_vec(&records).unwrap()).unwrap();
    std::fs::write(
        root.join("manifest.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    let refreshed = Command::new("python3")
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/knowledge.py"))
        .arg("refresh-manifest")
        .arg(&root)
        .output()
        .unwrap();
    assert!(refreshed.status.success());
    assert!(run(&root, false).status.success());
    let release = run(&root, true);
    std::fs::remove_dir_all(root).unwrap();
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
