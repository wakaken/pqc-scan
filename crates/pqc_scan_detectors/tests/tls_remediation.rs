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
fn go_group_list_is_a_native_reference_without_claiming_config_assignment() {
    let source = "package example\nimport \"crypto/tls\"\nfunc Groups() []tls.CurveID { return []tls.CurveID{tls.X25519} }";
    let out = inspect("go", source);
    let list = out
        .source_occurrences()
        .iter()
        .map(|o| o.premises())
        .find(|p| p.get("occurrence.api").map(String::as_str) == Some("tls.CurveID"))
        .unwrap();
    assert_eq!(list["occurrence.operation"], "group_preferences");
    assert_eq!(list["occurrence.purpose"], "tls_key_agreement");
    for source in [
        source.replace("tls.X25519}", "tls.X25519,}"),
        source.replace("tls.X25519}", "/* policy */ tls.X25519, /* end */}"),
        source.replace("Groups", "UnrelatedTransportPolicy"),
    ] {
        assert!(
            inspect("go", &source).source_occurrences().iter().any(|o| {
                o.premises().get("occurrence.api").map(String::as_str) == Some("tls.CurveID")
            }),
            "{source}"
        );
    }
    for text in [
        source.replace("crypto/tls", "other/tls"),
        source.replace("func Groups()", "func Groups(tls any)"),
        source.replace(
            "[]tls.CurveID{tls.X25519}",
            "[]tls.CurveID{tls.X25519MLKEM768, tls.X25519}",
        ),
        source.replace(
            "return []tls.CurveID{tls.X25519}",
            "return []other.CurveID{tls.X25519}",
        ),
        format!("package example\n// {source:?}"),
    ] {
        assert!(
            !inspect("go", &text)
                .detections()
                .iter()
                .any(|d| d.rule_id == "TS_GO_CLASSICAL_GROUP_REFERENCE"),
            "{text}"
        );
    }
}
#[test]
fn rustls_struct_group_override_does_not_require_rsa_or_aes_cipher_suites() {
    let source = "fn main() { let config = rustls::crypto::CryptoProvider { cipher_suites: std::vec![rustls::crypto::aws_lc_rs::cipher_suite::TLS13_CHACHA20_POLY1305_SHA256], kx_groups: std::vec![rustls::crypto::aws_lc_rs::kx_group::X25519], ..rustls::crypto::aws_lc_rs::default_provider() }; println!(\"application output\"); }";
    let out = inspect("rs", source);
    assert!(!known(&out).is_empty(), "{:?}", out.source_occurrences());
    for source in [
        source.replace("kx_group::X25519]", "kx_group::X25519,]"),
        source.replace("kx_group::X25519]", "kx_group::X25519, /* local policy */]"),
        source.replace(
            "rustls::crypto::CryptoProvider",
            "rustls :: crypto :: CryptoProvider",
        ),
        source
            .replace("config", "unrelated_transport_policy")
            .replace("main", "assemble"),
        source.replace("println!", "std::println!"),
        format!(
            "use injected::println;\n{}",
            source.replace("println!", "std::println!")
        ),
    ] {
        assert!(!known(&inspect("rs", &source)).is_empty(), "{source}");
    }
    for source in [
        source.replace("rustls::crypto::CryptoProvider", "custom::CryptoProvider"),
        source.replace("std::vec!", "custom!"),
        source.replace("aws_lc_rs::default_provider()", "ring::default_provider()"),
        source.replace("kx_groups:", "other_groups:"),
        source.replace("fn main()", "fn main(rustls: Other)"),
        format!("mod rustls {{}}\n{source}"),
        source.replace("kx_group::X25519]", "kx_group::X25519MLKEM768]"),
        format!("use injected::install; install!();\n{source}"),
        format!("use injected::println;\n{source}"),
        format!("use injected::install as println;\n{source}"),
        format!("include!(\"foreign_namespace.rs\");\n{source}"),
        source.replace("kx_group::X25519]", "kx_group::X /*X25519*/ 25519]"),
        source.replace("kx_group::X25519]", "kx_group: /*X25519*/ :X25519]"),
    ] {
        let out = inspect("rs", &source);
        assert!(known(&out).is_empty(), "{source}");
        assert!(
            !out.detections()
                .iter()
                .any(|d| d.rule_id == "TS_RUSTLS_CLASSICAL_GROUP_REFERENCE"),
            "{source}"
        );
    }
}
#[test]
fn rustls_group_context_keeps_many_structs_and_reports_preparation_limits() {
    let provider = "rustls::crypto::CryptoProvider { kx_groups: std::vec![rustls::crypto::aws_lc_rs::kx_group::X25519], ..rustls::crypto::aws_lc_rs::default_provider() }";
    for count in [32, 33] {
        let body = (0..count)
            .map(|i| format!("let p{i} = {provider};"))
            .collect::<String>();
        let out = inspect("rs", &format!("fn main() {{{body}}}"));
        assert_eq!(
            out.detections()
                .iter()
                .filter(|d| d.rule_id == "TS_RUSTLS_CLASSICAL_GROUP_REFERENCE")
                .count(),
            count
        );
    }
    let duplicate = format!("fn main() {{ let p = rustls::crypto::CryptoProvider {{ {} ..rustls::crypto::aws_lc_rs::default_provider() }}; }}", "kx_groups: std::vec![rustls::crypto::aws_lc_rs::kx_group::X25519],".repeat(2000));
    assert!(known(&inspect("rs", &duplicate)).is_empty());
    let large = format!(
        "// {}\nfn main() {{ let p = {provider}; }}",
        "x".repeat(512 * 1024)
    );
    let out = inspect("rs", &large);
    assert_eq!(out.status(), pqc_scan_core::DetectorStatus::Truncated);
    let nodes = format!(
        "fn main() {{ {} let p = {provider}; }}",
        "let x=0;".repeat(15_000)
    );
    assert!(nodes.len() < 512 * 1024);
    assert_eq!(
        inspect("rs", &nodes).status(),
        pqc_scan_core::DetectorStatus::Truncated
    );
}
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
        let out = inspect("rs", &source);
        assert!(known(&out).is_empty(), "{source}");
        assert!(
            !out.detections()
                .iter()
                .any(|d| d.rule_id == "TS_RUSTLS_CLASSICAL_GROUP_REFERENCE"),
            "{source}"
        );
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
            for occurrence in out.source_occurrences() {
                let facts = occurrence.premises();
                if facts.get("occurrence.kind").map(String::as_str) == Some("api_call_reference") {
                    // The independent explicit native group list remains a
                    // reference; the computed suite name must not become one.
                    assert_eq!(
                        facts.get("occurrence.api").map(String::as_str),
                        Some("tls.CurveID")
                    );
                    assert_eq!(facts["occurrence.operation"], "group_preferences");
                    assert_eq!(facts["occurrence.algorithm_ref"], "alg:x25519");
                }
            }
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

#[test]
fn modified_native_group_rule_keeps_custom_matching_without_native_provenance() {
    for (language, id, text) in [
        (
            "go",
            "TS_GO_CLASSICAL_GROUP_REFERENCE",
            "package main\nfunc main(){ MARKER() }",
        ),
        (
            "rs",
            "TS_RUSTLS_CLASSICAL_GROUP_REFERENCE",
            "fn main(){ MARKER(); }",
        ),
    ] {
        let dir = std::env::temp_dir().join(format!(
            "pqc-group-custom-{}-{language}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("custom.yml"), format!("- id: {id}\n  kind: tree_sitter\n  category: TLS\n  severity: medium\n  risk: quantum-uncertain\n  confidence: 0.8\n  pattern: MARKER\n  scope: {}\n  migration_hint: Inspect the custom match.\n  description: Custom syntax match.\n", if language=="rs" {"rust"} else {"go"})).unwrap();
        let rules = RuleSet::load_matchers_from_dir(&dir)
            .unwrap()
            .with_knowledge(knowledge());
        let out = TreeSitterDetector
            .detect_detailed(
                &ScannableFile::from_bytes(
                    format!("input.{language}").into(),
                    text.as_bytes().to_vec(),
                ),
                &rules,
            )
            .unwrap();
        assert!(
            out.detections().iter().any(|d| d.rule_id == id),
            "custom matcher must retain generic matching"
        );
        assert!(out.source_occurrences().iter().all(|o| o
            .premises()
            .get("occurrence.binding")
            .map(String::as_str)
            != Some("known")));
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn go_group_preparation_limits_are_reported_without_concrete_guidance() {
    let source = "package main\nimport \"crypto/tls\"\nfunc Groups() []tls.CurveID { return []tls.CurveID{tls.X25519} }";
    let large = format!("// {}\n{source}", "x".repeat(512 * 1024));
    let out = inspect("go", &large);
    assert_eq!(out.status(), pqc_scan_core::DetectorStatus::Truncated);
    assert!(out.source_occurrences().iter().all(|o| o
        .premises()
        .get("occurrence.api")
        .map(String::as_str)
        != Some("tls.CurveID")));
}
