//! Admission and source/target separation for task097's executed signature recipes.
use pqc_scan_knowledge::{Body, GuidanceApplicability as State, KnowledgeSnapshot, Premises};
use std::path::{Path, PathBuf};
fn snapshot() -> KnowledgeSnapshot {
    let root = std::env::var_os("PQC_TASK097_DRAFT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge"));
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
        let v: serde_json::Value = serde_json::from_slice(
            &std::fs::read(root.join(format!("curated/{kind}/reference-python-dotnet.yml")))
                .unwrap(),
        )
        .unwrap();
        let errors: Vec<_> = validator.iter_errors(&v).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "{kind}: {errors:?}");
    }
    KnowledgeSnapshot::load(&root).unwrap()
}
fn source(py: bool) -> Premises {
    [
        ("source.language", if py { "python" } else { "csharp" }),
        ("occurrence.binding", "known"),
        ("occurrence.kind", "api_call_reference"),
        ("occurrence.language", if py { "python" } else { "csharp" }),
        (
            "occurrence.library",
            if py { "cryptography" } else { "dotnet" },
        ),
        (
            "occurrence.api",
            if py {
                "rsa.generate_private_key"
            } else {
                "System.Security.Cryptography.RSA.SignData"
            },
        ),
        (
            "occurrence.operation",
            if py { "generate_keypair" } else { "sign" },
        ),
        ("occurrence.purpose", "signature"),
        ("occurrence.algorithm_ref", "alg:rsa"),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v.into()))
    .collect()
}
fn target(py: bool) -> Premises {
    let mut p: Premises = [
        ("library.version", if py { "48.0.0" } else { "10.0.0" }),
        ("backend", "openssl"),
        ("backend.version", if py { "4.0.0" } else { "3.5.4" }),
        (
            if py {
                "backend.algorithm_available"
            } else {
                "runtime.parameter_supported"
            },
            "true",
        ),
    ]
    .into_iter()
    .map(|(k, v)| (format!("target.{k}"), v.into()))
    .collect();
    if !py {
        for (k, v) in [
            ("os", "linux"),
            ("implementation", "dotnet_builtin"),
            ("experimental.spki_acknowledged", "true"),
        ] {
            p.insert(format!("target.{k}"), v.into());
        }
    }
    p
}
#[test]
fn signatures_require_exact_admission_and_preserve_unknown_incompatible_and_upgrade_states() {
    let kb = snapshot();
    let date = "2026-12-07";
    for (py, case) in [(true, "pyca-mldsa"), (false, "dotnet-mldsa")] {
        let recipe = kb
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
        let Body::Message { fields, .. } = &en.body else {
            panic!()
        };
        assert_eq!(
            fields
                .keys()
                .filter(|k| k.starts_with("remediation.capability."))
                .count(),
            5
        );
        assert!(fields["example.after"].contains(if py {
            "MLDSA65PublicKey.from_public_bytes"
        } else {
            "MLDsa.ImportSubjectPublicKeyInfo"
        }));
        if !py {
            assert!(fields["remediation.cautions"].contains("experimental (SYSLIB5006)"));
        }
        let base = source(py);
        let mut exact = base.clone();
        exact.extend(target(py));
        assert_eq!(
            kb.select_recipe(recipe, en, &base, date).applicability,
            State::Conditional
        );
        assert_eq!(
            kb.select_recipe(recipe, en, &exact, date).applicability,
            State::Conditional
        );
        for key in base.keys() {
            let mut p = exact.clone();
            p.remove(key);
            assert_eq!(
                kb.select_recipe(recipe, en, &p, date).applicability,
                State::Strategy,
                "missing {case}/{key}"
            );
            for v in ["wrong", "unknown", "conflict"] {
                p.insert(key.clone(), v.into());
                assert_eq!(
                    kb.select_recipe(recipe, en, &p, date).applicability,
                    State::Strategy,
                    "{case}/{key}/{v}"
                );
            }
        }
        for key in target(py).keys() {
            for value in ["wrong", "conflict"] {
                let mut p = exact.clone();
                p.insert(key.clone(), value.into());
                assert_eq!(
                    kb.select_recipe(recipe, en, &p, date).applicability,
                    State::Strategy,
                    "{case}/{key}/{value}"
                );
            }
            let mut missing = exact.clone();
            missing.remove(key);
            assert_eq!(
                kb.select_recipe(recipe, en, &missing, date).applicability,
                State::Conditional
            );
        }
        for version in if py {
            ["47.0.0", "48.0.1", "49.0.0"]
        } else {
            ["9.0.0", "10.0.1", "11.0.0"]
        } {
            let mut p = exact.clone();
            p.insert("target.library.version".into(), version.into());
            assert_eq!(
                kb.select_recipe(recipe, en, &p, date).applicability,
                State::Strategy
            );
        }
        let scope = if py {
            "project.library.cryptography"
        } else {
            "project.runtime.dotnet"
        };
        for kind in ["missing", "constraint_or_unresolved", "exact_declaration"] {
            let mut p = exact.clone();
            p.insert(format!("{scope}.kind"), kind.into());
            p.insert(
                format!("{scope}.declared_version"),
                if py { "46.0.0" } else { "8.0.0" }.into(),
            );
            assert_eq!(
                kb.select_recipe(recipe, en, &p, date).applicability,
                State::Conditional
            );
        }
        let mut conflict = exact.clone();
        conflict.insert(format!("{scope}.kind"), "conflict".into());
        assert_eq!(
            kb.select_recipe(recipe, en, &conflict, date).applicability,
            State::Strategy
        );
        let mut globals = base.clone();
        globals.insert("runtime.python.version".into(), "3.12.12".into());
        globals.insert("runtime.dotnet.version".into(), "10.0.0".into());
        assert_eq!(
            kb.select_recipe(recipe, en, &globals, date).applicability,
            State::Conditional
        );
        let mut no_admission = en.clone();
        no_admission
            .evidence
            .retain(|e| !e.scope.starts_with("remediation.execution.v1:"));
        assert_eq!(
            kb.select_recipe(recipe, &no_admission, &exact, date)
                .applicability,
            State::Strategy
        );
    }
}

#[test]
fn signature_context_requires_an_explicit_engine_capability() {
    use std::{collections::BTreeMap, fs};
    let root = std::env::var_os("PQC_TASK097_DRAFT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge"));
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("manifest.json")).unwrap()).unwrap();
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|v| v != "signature-reference-context.v1");
    let mut files = BTreeMap::new();
    for entry in manifest["files"].as_array().unwrap() {
        let path = entry["path"].as_str().unwrap();
        files.insert(path.to_owned(), fs::read(root.join(path)).unwrap());
    }
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    assert!(matches!(
        KnowledgeSnapshot::from_files(files),
        Err(pqc_scan_knowledge::Error::UnsupportedCapability)
    ));
}
