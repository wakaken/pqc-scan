//! Only static synthetic inputs are scanned. Their projects are never executed.
use pqc_scan_core::{Detector, ScannableFile};
use pqc_scan_detectors::tree_sitter_detector::TreeSitterDetector;
use pqc_scan_knowledge::{KnowledgeSnapshot, Premises};
use pqc_scan_rules::RuleSet;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

fn knowledge() -> Arc<KnowledgeSnapshot> {
    match std::env::var_os("PQC_TASK096_DRAFT") {
        Some(path) => Arc::new(KnowledgeSnapshot::load(&PathBuf::from(path)).unwrap()),
        None => pqc_scan_knowledge::bundled_shared(),
    }
}
fn inspect(language: &str, text: &str) -> pqc_scan_core::DetectorOutcome {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules");
    let rules = RuleSet::load_matchers_from_dir(&root)
        .unwrap()
        .with_knowledge(knowledge());
    TreeSitterDetector
        .detect_detailed(
            &ScannableFile::from_bytes(
                format!("input.{language}").into(),
                text.as_bytes().to_vec(),
            ),
            &rules,
        )
        .unwrap()
}
fn known(out: &pqc_scan_core::DetectorOutcome) -> Vec<&Premises> {
    out.source_occurrences()
        .iter()
        .map(|o| o.premises())
        .filter(|p| {
            p.get("occurrence.api").is_some_and(|s| {
                s == "tls.Config.CurvePreferences" || s == "rustls.aws_lc_rs.kx_groups"
            })
        })
        .collect()
}
const GO: &str = include_str!("fixtures/task096/client.go");
const RUST: &str = include_str!("fixtures/task096/client.rs");
#[test]
fn exact_config_and_provider_are_bound_to_existing_suite_occurrence() {
    for (ext, text) in [("go", GO), ("rs", RUST)] {
        let out = inspect(ext, text);
        let facts = known(&out);
        assert!(
            !facts.is_empty(),
            "{ext}: {:?} / {:?}",
            out.detections(),
            out.source_occurrences()
        );
        for p in facts {
            assert_eq!(p["occurrence.purpose"], "tls_key_agreement");
            assert_eq!(p["occurrence.algorithm_ref"], "alg:x25519");
        }
    }
}
#[test]
fn different_shadowed_dynamic_or_mutated_settings_do_not_bind() {
    for source in [
        GO.replace("\"crypto/tls\"", "\"fake/tls\""),
        GO.replace(
            "    \"crypto/tls\"",
            "    \"crypto/tls\"\n tls \"example/other\"",
        ),
        GO.replace("    \"crypto/tls\"", "    \"crypto/tls\"\n \"example/tls\""),
        GO.replace("func Connect(", "func Connect(tls any, "),
        GO.replace("[]tls.CurveID{tls.X25519}", "dynamicGroups"),
        GO.replace(
            "    conn, err :=",
            "    config.CurvePreferences = dynamicGroups\n    conn, err :=",
        ),
        GO.replace(
            "    conn, err :=",
            "    alias := config\n    _ = alias\n    conn, err :=",
        ),
        GO.replace(
            "CipherSuites: []uint16{tls.TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256},",
            "CipherSuites: []uint16{},",
        ),
    ] {
        assert!(known(&inspect("go", &source)).is_empty(), "{source}");
    }
    for source in [
        RUST.replace("aws_lc_rs::default_provider()", "ring::default_provider()"),
        RUST.replace(
            "std::vec![rustls::crypto::aws_lc_rs::kx_group::X25519]",
            "dynamic_groups()",
        ),
        RUST.replace(
            "    let config =",
            "    provider.kx_groups = dynamic_groups();\n    let config =",
        ),
        RUST.replace(
            "    let config =",
            "    let alias = &mut provider;\n    let config =",
        ),
        format!("mod rustls {{}}\n{RUST}"),
        format!("mod std {{}}\n{RUST}"),
        format!("use attacker::*;\n{RUST}"),
    ] {
        assert!(known(&inspect("rs", &source)).is_empty(), "{source}");
    }
}

#[test]
fn nearest_project_declarations_do_not_borrow_from_siblings_or_attest_runtime() {
    use pqc_scan_core::{scan_repository_detailed, Detector, ScanConfig};
    use pqc_scan_detectors::{
        dependency_detector::DependencyDetector, regex_detector::RegexDetector,
    };
    use pqc_scan_knowledge::{DeclaredVersion, MigrationRole};
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "q096-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir(&path).unwrap();
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(path.clone());
    for (name, source) in [
        ("go/go.mod", "module example.invalid/app\n\ngo 1.23.0\n"),
        ("go/app.go", GO),
        (
            "sibling/go.mod",
            "module example.invalid/other\n\ngo 1.25.0\n",
        ),
        (
            "rust/Cargo.toml",
            "[package]\nname='owned-static'\nversion='0.0.0'\n[dependencies]\nrustls='=0.23.26'\n",
        ),
        ("rust/app.rs", RUST),
        (
            "rust/nested/Cargo.toml",
            "[package]\nname='nested-static'\nversion='0.0.0'\n[dependencies]\nrustls='=0.23.27'\n",
        ),
        ("rust/nested/app.rs", RUST),
        ("missing/app.rs", RUST),
    ] {
        let p = path.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, source).unwrap();
    }
    let rules =
        RuleSet::load_matchers_from_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"))
            .unwrap()
            .with_knowledge(knowledge());
    let detectors: Vec<Arc<dyn Detector>> = vec![
        Arc::new(TreeSitterDetector),
        Arc::new(RegexDetector),
        Arc::new(DependencyDetector),
    ];
    let doc = scan_repository_detailed(
        &ScanConfig {
            root: path,
            max_file_size_bytes: 1024 * 1024,
            threads: 1,
        },
        &rules,
        &detectors,
    )
    .unwrap();
    let mut observed = std::collections::BTreeMap::new();
    for f in &doc.legacy().findings {
        for action in &f.recommended_actions {
            if action.code_examples.is_empty() {
                continue;
            }
            let Some(plan) = doc.migration_guidance(&f.finding_id, action) else {
                continue;
            };
            if !["project.runtime.go", "project.library.rustls"]
                .contains(&plan.version_field.as_str())
            {
                continue;
            }
            assert_eq!(plan.role, MigrationRole::Primary);
            observed.insert(f.location.file.clone(), plan.declared_version.clone());
            assert!(doc.remediation_guidance(&f.finding_id, action).is_some());
        }
    }
    assert_eq!(
        observed.get("go/app.go"),
        Some(&DeclaredVersion::Unresolved)
    );
    assert_eq!(
        observed.get("rust/app.rs"),
        Some(&DeclaredVersion::Below("0.23.26".into()))
    );
    assert_eq!(
        observed.get("rust/nested/app.rs"),
        Some(&DeclaredVersion::AtOrAbove("0.23.27".into()))
    );
    assert_eq!(
        observed.get("missing/app.rs"),
        Some(&DeclaredVersion::Missing)
    );
}

#[test]
fn repeated_configs_and_oversize_inputs_keep_bounded_unknown_semantics() {
    let (prefix, body) = GO.split_once("// Connect").unwrap();
    let repeated = format!(
        "{prefix}{}",
        (0..20)
            .map(|i| format!(
                "// Connect{}",
                body.replace("func Connect(", &format!("func Connect{i}("))
            ))
            .collect::<String>()
    );
    assert!(!known(&inspect("go", &repeated)).is_empty());
    let oversized = format!("// {}\n{GO}", "x".repeat(512 * 1024));
    assert!(known(&inspect("go", &oversized)).is_empty());
}

#[test]
fn suite_names_in_comments_or_computed_values_never_become_api_references() {
    let direct = "[]uint16{tls.TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256}";
    for replacement in [
        "[]uint16{/* tls.TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256 */}",
        "[]uint16{uint16(len(\"TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256\"))}",
    ] {
        let source = GO.replace(direct, replacement);
        let out = inspect("go", &source);
        assert!(known(&out).is_empty(), "{replacement}");
        if replacement.contains("len(") {
            assert!(out
                .detections()
                .iter()
                .any(|d| d.rule_id == "TS_TLS_RSA_CIPHER_LITERAL"));
            assert!(out.source_occurrences().iter().all(|o| o
                .premises()
                .get("occurrence.kind")
                .map(String::as_str)
                != Some("api_call_reference")));
        }
    }
    for duplicated in [
        "CurvePreferences: dynamicGroups,",
        "CurvePreferences: []tls.CurveID{tls.CurveP256},",
        "CurvePreferences /* duplicate */: dynamicGroups,",
        "CipherSuites: dynamicSuites,",
    ] {
        let source = GO.replace(
            "        MinVersion:",
            &format!("        {duplicated}\n        MinVersion:"),
        );
        let out = inspect("go", &source);
        assert!(out
            .detections()
            .iter()
            .any(|d| d.rule_id == "TS_TLS_RSA_CIPHER_LITERAL"));
        assert!(known(&out).is_empty(), "{duplicated}");
    }
    let separate = GO.replace(direct, "[]uint16{}").replace(
        "    conn, err :=",
        &format!(
            "    other := &tls.Config{{CipherSuites: {direct}}}\n    _ = other\n    conn, err :="
        ),
    );
    assert!(known(&inspect("go", &separate)).is_empty());
}
