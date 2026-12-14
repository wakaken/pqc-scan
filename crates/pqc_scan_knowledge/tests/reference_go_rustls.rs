//! Source-bound admission and target selection for task096's owned TLS recipes.
use pqc_scan_knowledge::{Body, GuidanceApplicability as State, KnowledgeSnapshot, Premises};
use std::path::{Path, PathBuf};
fn root() -> PathBuf {
    std::env::var_os("PQC_TASK096_DRAFT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge"))
}
fn snapshot() -> KnowledgeSnapshot {
    let root = root();
    let schema: serde_json::Value = serde_json::from_slice(
        &std::fs::read(root.join("schemas/records-v1.schema.json")).unwrap(),
    )
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    for kind in [
        "sources",
        "capabilities",
        "messages",
        "migration",
        "detection",
    ] {
        let p = root.join(format!("curated/{kind}/reference-go-rustls.yml"));
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        let errors: Vec<_> = validator.iter_errors(&v).map(|e| format!("{e}")).collect();
        assert!(errors.is_empty(), "{kind}: {errors:?}");
    }
    KnowledgeSnapshot::load(&root).unwrap()
}
#[test]
fn tls_knowledge_is_valid() {
    snapshot();
}

fn source(go: bool) -> Premises {
    let language = if go { "go" } else { "rust" };
    [
        ("source.language", language),
        ("occurrence.binding", "known"),
        ("occurrence.kind", "api_call_reference"),
        ("occurrence.language", language),
        (
            "occurrence.library",
            if go { "crypto/tls" } else { "rustls" },
        ),
        (
            "occurrence.api",
            if go {
                "tls.Config.CurvePreferences"
            } else {
                "rustls.aws_lc_rs.kx_groups"
            },
        ),
        ("occurrence.operation", "configure_groups"),
        ("occurrence.purpose", "tls_key_agreement"),
        ("occurrence.algorithm_ref", "alg:x25519"),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v.into()))
    .collect()
}
fn target(go: bool) -> Premises {
    let mut p: Premises = [
        (
            "target.library.version",
            if go { "1.24.0" } else { "0.23.27" },
        ),
        ("target.tls.version", "1.3"),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v.into()))
    .collect();
    if go {
        p.insert("target.implementation".into(), "go_standard_library".into());
        p.insert("target.tls.fips_only".into(), "disabled".into());
        p.insert("target.runtime.godebug.tlsmlkem".into(), "enabled".into());
    } else {
        p.extend(
            [
                ("provider", "aws-lc-rs"),
                ("provider.version", "1.13.0"),
                ("backend.version", "0.28.2"),
                ("feature.aws_lc_rs", "enabled"),
                ("feature.std", "enabled"),
                ("feature.tls12", "enabled"),
                ("feature.fips", "disabled"),
            ]
            .into_iter()
            .map(|(k, v)| (format!("target.{k}"), v.into())),
        );
    }
    p
}
#[test]
fn source_and_future_target_are_separate_with_closed_failures() {
    let kb = snapshot();
    let date = "2026-12-07";
    for (go, case) in [(true, "go-tls"), (false, "rustls-tls")] {
        let r = kb
            .verified_at(&format!("guidance:reference-{case}"), date)
            .unwrap();
        let en = kb
            .verified_at(&format!("action:reference-{case}-en"), date)
            .unwrap();
        let ja = kb
            .verified_at(&format!("action:reference-{case}-ja"), date)
            .unwrap();
        assert_eq!(
            pqc_scan_knowledge::recipe_digest(en),
            pqc_scan_knowledge::recipe_digest(ja)
        );
        let base = source(go);
        let mut exact = base.clone();
        exact.extend(target(go));
        assert_eq!(
            kb.select_recipe(r, en, &base, date).applicability,
            State::Conditional
        );
        assert_eq!(
            kb.select_recipe(r, en, &exact, date).applicability,
            State::Conditional
        );
        for key in base.keys() {
            let mut p = exact.clone();
            p.remove(key);
            assert_eq!(
                kb.select_recipe(r, en, &p, date).applicability,
                State::Strategy,
                "missing {case}/{key}"
            );
            p.insert(key.clone(), "wrong".into());
            assert_eq!(
                kb.select_recipe(r, en, &p, date).applicability,
                State::Strategy,
                "wrong {case}/{key}"
            );
        }
        for (key, value) in target(go) {
            let mut p = exact.clone();
            p.insert(key.clone(), "wrong".into());
            assert_eq!(
                kb.select_recipe(r, en, &p, date).applicability,
                State::Strategy,
                "false {case}/{key}"
            );
            p.insert(key, "conflict".into());
            assert_eq!(
                kb.select_recipe(r, en, &p, date).applicability,
                State::Strategy
            );
            assert!(!value.is_empty());
        }
        for v in if go {
            ["1.23.0", "1.24.1", "1.25.0"]
        } else {
            ["0.23.26", "0.23.28", "0.24.0"]
        } {
            let mut p = exact.clone();
            p.insert("target.library.version".into(), v.into());
            assert_eq!(
                kb.select_recipe(r, en, &p, date).applicability,
                State::Strategy,
                "exact edition boundary {case}/{v}"
            );
        }
        let scope = if go {
            "project.runtime.go"
        } else {
            "project.library.rustls"
        };
        for kind in ["missing", "constraint_or_unresolved", "exact_declaration"] {
            let mut p = exact.clone();
            p.insert(format!("{scope}.kind"), kind.into());
            p.insert(
                format!("{scope}.declared_version"),
                if go { "1.23.0" } else { "0.23.26" }.into(),
            );
            assert_eq!(
                kb.select_recipe(r, en, &p, date).applicability,
                State::Conditional
            );
        }
        let mut conflict = exact.clone();
        conflict.insert(format!("{scope}.kind"), "conflict".into());
        assert_eq!(
            kb.select_recipe(r, en, &conflict, date).applicability,
            State::Strategy
        );
        let mut globals = base.clone();
        globals.insert("runtime.go.version".into(), "1.24.0".into());
        globals.insert("runtime.rust.version".into(), "1.93.1".into());
        assert_eq!(
            kb.select_recipe(r, en, &globals, date).applicability,
            State::Conditional
        );
        let Body::Message { fields, .. } = &en.body else {
            panic!()
        };
        assert!(fields["example.after"].contains(if go {
            "RootCAs: roots"
        } else {
            "with_root_certificates(roots)"
        }));
        assert!(!fields["example.after"].contains("InsecureSkipVerify"));
        assert!(!fields["example.after"].contains("dangerous"));
    }
}
