//! Source-bound admission and target selection for task098's owned TLS recipes.
use pqc_scan_knowledge::{Body, GuidanceApplicability as State, KnowledgeSnapshot, Premises};
use std::path::{Path, PathBuf};
fn root() -> PathBuf {
    std::env::var_os("PQC_TASK098_DRAFT")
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
        let p = root.join(format!("curated/{kind}/reference-openssl-ruby.yml"));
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
    let language = if go { "c" } else { "ruby" };
    let mut facts: Premises = [
        ("source.language", language),
        ("occurrence.language", language),
        ("occurrence.binding", "known"),
        ("occurrence.kind", "api_call_reference"),
        (
            "occurrence.library",
            if go { "openssl" } else { "ruby:openssl" },
        ),
        (
            "occurrence.api",
            if go {
                "SSL_CTX_set1_groups_list"
            } else {
                "OpenSSL::SSL::SSLContext.groups"
            },
        ),
        ("occurrence.operation", "configure_groups"),
        ("occurrence.purpose", "tls_key_agreement"),
        ("occurrence.algorithm_ref", "alg:x25519"),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v.into()))
    .collect();
    if !go {
        facts.insert("occurrence.package".into(), "openssl".into());
    }
    facts
}
fn target(go: bool) -> Premises {
    let mut p: Premises = [
        ("library.version", if go { "3.5.4" } else { "4.0.0" }),
        ("provider", "default"),
        ("backend.algorithm_available", "true"),
        ("tls.version", "1.3"),
    ]
    .into_iter()
    .map(|(k, v)| (format!("target.{k}"), v.into()))
    .collect();
    if !go {
        p.extend(
            [
                ("backend", "openssl"),
                ("backend.version", "3.5.4"),
                ("wrapper.groups_setter_available", "true"),
                ("wrapper.group_getter_available", "true"),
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
    for (go, case) in [
        (true, "openssl-c"),
        (true, "openssl-cxx"),
        (false, "ruby-tls"),
    ] {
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
        let mut base = source(go);
        if case == "openssl-cxx" {
            for key in ["source.language", "occurrence.language"] {
                base.insert(key.into(), "cpp".into());
            }
        }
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
            ["3.5.3", "3.5.5", "4.0.0"]
        } else {
            ["3.3.0", "4.0.1", "5.0.0"]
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
            "project.library.openssl"
        } else {
            "project.library.ruby:openssl"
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
            "SSL_CTX_set_verify(ctx, SSL_VERIFY_PEER"
        } else {
            "context.verify_hostname = true"
        }));
        assert!(!fields["example.after"].contains("InsecureSkipVerify"));
        assert!(!fields["example.after"].contains("dangerous"));
    }
}

#[test]
fn new_context_gate_is_required_but_legacy_context_remains_compatible() {
    let root = root();
    let mut m: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    m["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|v| v != "native-tls-reference-context.v1");
    let mut files: std::collections::BTreeMap<String, Vec<u8>> = m["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let p = v["path"].as_str().unwrap();
            (p.into(), std::fs::read(root.join(p)).unwrap())
        })
        .collect();
    files.insert("manifest.json".into(), serde_json::to_vec(&m).unwrap());
    assert!(KnowledgeSnapshot::from_files(files.clone()).is_err());
    let name = "curated/detection/reference-openssl-ruby.yml";
    let contexts: Vec<serde_json::Value> = serde_json::from_slice(&files[name]).unwrap();
    for context in contexts {
        let mut isolated: Vec<serde_json::Value> = serde_json::from_slice(&files[name]).unwrap();
        isolated.retain(|v| v["id"] == context["id"]);
        let bytes = serde_json::to_vec(&isolated).unwrap();
        // Rehash the mutated test-only file so integrity validation is not the rejection.
        use sha2::{Digest, Sha256};
        let hash = format!("{:x}", Sha256::digest(&bytes));
        let mut one = m.clone();
        for entry in one["files"].as_array_mut().unwrap() {
            if entry["path"] == name {
                entry["sha256"] = hash.clone().into();
            }
        }
        let mut changed = files.clone();
        changed.insert(name.into(), bytes);
        changed.insert("manifest.json".into(), serde_json::to_vec(&one).unwrap());
        assert!(
            matches!(
                KnowledgeSnapshot::from_files(changed),
                Err(pqc_scan_knowledge::Error::UnsupportedCapability)
            ),
            "{}",
            context["id"]
        );
    }
}

#[test]
fn exact_implementation_method_gates_do_not_change_generic_wrapper_queries() {
    use pqc_scan_knowledge::Resolution;
    let kb = snapshot();
    let version = Premises::from([
        ("library.version".into(), "4.0.0".into()),
        ("backend.algorithm_available".into(), "true".into()),
    ]);
    for (operation, field, other) in [
        (
            "configure_groups",
            "wrapper.groups_setter_available",
            "wrapper.group_getter_available",
        ),
        (
            "inspect_negotiated_group",
            "wrapper.group_getter_available",
            "wrapper.groups_setter_available",
        ),
    ] {
        let mut generic = version.clone();
        generic.insert(field.into(), "true".into());
        assert!(matches!(
            kb.capabilities(
                "library:ruby-openssl",
                operation,
                "construction:tls-x25519mlkem768",
                &generic,
                "2026-12-07"
            ),
            Resolution::Known(_)
        ));
        let mut p = target(false)
            .into_iter()
            .map(|(k, v)| (k.strip_prefix("target.").unwrap().to_owned(), v))
            .collect::<Premises>();
        let query = |p: &Premises| {
            kb.capabilities(
                "implementation:ruby-openssl-4.0.0-openssl-3.5.4",
                operation,
                "construction:tls-x25519mlkem768",
                p,
                "2026-12-07",
            )
        };
        p.remove(field);
        assert!(matches!(query(&p), Resolution::Unknown(_)));
        p.insert(other.into(), "true".into());
        assert!(matches!(query(&p), Resolution::Unknown(_)));
        p.insert(field.into(), "false".into());
        assert!(matches!(query(&p), Resolution::NotApplicable));
        p.insert(field.into(), "true".into());
        assert!(matches!(query(&p), Resolution::Known(_)));
    }
}
