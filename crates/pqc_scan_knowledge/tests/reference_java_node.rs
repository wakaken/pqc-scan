//! Admission/selection contracts for executed task095 reference examples.
use pqc_scan_knowledge::{bundled, recipe_digest, Body, GuidanceApplicability as State, Premises};

fn source(case: &str) -> Premises {
    let java = case.starts_with("java-");
    let mut facts: Premises = [
        (
            "source.language",
            if java {
                "java"
            } else if case.ends_with("-ts") {
                "typescript"
            } else {
                "javascript"
            },
        ),
        ("occurrence.binding", "known"),
        ("occurrence.kind", "api_call_reference"),
        (
            "occurrence.language",
            if java {
                "java"
            } else if case.ends_with("-ts") {
                "typescript"
            } else {
                "javascript"
            },
        ),
        (
            "occurrence.library",
            if java { "java.security" } else { "node:crypto" },
        ),
        (
            "occurrence.api",
            if java {
                "java.security.Signature.getInstance"
            } else {
                "crypto.Sign.sign"
            },
        ),
        (
            "occurrence.operation",
            if java { "prepare_signature" } else { "sign" },
        ),
        ("occurrence.purpose", "signature"),
        ("occurrence.algorithm_ref", "alg:rsa"),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v.into()))
    .collect();
    if java {
        facts.insert(
            "occurrence.implementation".into(),
            if case == "java-bc" {
                "bouncycastle"
            } else {
                "standard_jdk"
            }
            .into(),
        );
    } else if case.contains("webcrypto") {
        facts.insert("occurrence.library".into(), "node:webcrypto".into());
        facts.insert(
            "occurrence.api".into(),
            "webcrypto.subtle.generateKey".into(),
        );
        facts.insert("occurrence.operation".into(), "generate_keypair".into());
    }
    facts
}
fn target(case: &str) -> Premises {
    let rows: &[(&str, &str)] = if case == "java-jca" {
        &[
            ("library.version", "24.0.2"),
            ("implementation", "openjdk_reference"),
            ("provider.algorithm_available", "true"),
            ("provider", "SUN"),
            ("implementation.runtime.distribution", "Eclipse Temurin"),
            ("implementation.runtime.version", "24.0.2"),
            ("implementation.runtime.build", "24.0.2+12"),
        ]
    } else if case == "java-bc" {
        &[
            ("library.version", "1.85.0"),
            ("provider", "BC"),
            ("provider.loaded", "true"),
            ("implementation.runtime.distribution", "Eclipse Temurin"),
            ("implementation.runtime.version", "24.0.2"),
            ("implementation.runtime.build", "24.0.2+12"),
        ]
    } else {
        &[
            ("library.version", "25.9.0"),
            ("backend", "openssl"),
            ("backend.version", "3.5.5"),
            ("build.pqc", "enabled"),
            ("implementation.runtime.name", "Node.js"),
        ]
    };
    rows.iter()
        .map(|(k, v)| (format!("target.{k}"), v.to_string()))
        .collect()
}
#[test]
fn six_executed_recipes_have_independent_locales_operations_and_selection_boundaries() {
    let kb = bundled();
    let date = &kb.manifest().reference_date;
    for case in [
        "java-jca",
        "java-bc",
        "node-crypto-js",
        "node-crypto-ts",
        "node-webcrypto-js",
        "node-webcrypto-ts",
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
        assert_eq!(recipe_digest(en), recipe_digest(ja));
        for message in [en, ja] {
            let Body::Message { fields, .. } = &message.body else {
                panic!()
            };
            assert_eq!(
                fields
                    .keys()
                    .filter(|k| k.starts_with("remediation.capability."))
                    .count(),
                5
            );
            assert!(fields["example.after"].contains("publicSpki"));
            assert!(!fields["example.after"].contains("signJwt"));
            if case.contains("webcrypto") {
                assert!(
                    fields["remediation.cautions"].contains("experimental")
                        || fields["remediation.cautions"].contains("実験的")
                );
            }
            let base = source(case);
            assert_eq!(
                kb.select_recipe(r, en, &base, date).applicability,
                State::Conditional
            );
            let mut exact = base.clone();
            exact.extend(target(case));
            assert_eq!(
                kb.select_recipe(r, en, &exact, date).applicability,
                State::Conditional,
                "{case}"
            );
            for key in [
                "occurrence.binding",
                "occurrence.kind",
                "occurrence.language",
                "occurrence.library",
                "occurrence.api",
                "occurrence.operation",
                "occurrence.purpose",
                "occurrence.algorithm_ref",
            ] {
                let mut missing = exact.clone();
                missing.remove(key);
                assert_eq!(
                    kb.select_recipe(r, en, &missing, date).applicability,
                    State::Strategy,
                    "{case}/{key} missing"
                );
                let mut wrong = exact.clone();
                wrong.insert(key.into(), "wrong".into());
                assert_eq!(
                    kb.select_recipe(r, en, &wrong, date).applicability,
                    State::Strategy,
                    "{case}/{key} wrong"
                );
            }
            for (key, wrong) in [
                ("occurrence.purpose", "jose_signature"),
                ("occurrence.purpose", "encryption"),
                ("occurrence.kind", "comment"),
                ("occurrence.kind", "dependency_reference"),
                ("project.runtime.node.kind", "conflict"),
            ] {
                let mut facts = exact.clone();
                facts.insert(key.into(), wrong.into());
                assert_eq!(
                    kb.select_recipe(r, en, &facts, date).applicability,
                    State::Strategy,
                    "{case}/{key}"
                );
            }
            for (key, _) in target(case).into_iter().filter(|(key, _)| {
                !key.contains("implementation.runtime.distribution")
                    && !key.contains("implementation.runtime.build")
                    && !key.contains("implementation.runtime.version")
            }) {
                let mut wrong = exact.clone();
                wrong.insert(
                    key.clone(),
                    if key.ends_with("version") {
                        "0.0.0"
                    } else {
                        "unsupported"
                    }
                    .into(),
                );
                assert_eq!(
                    kb.select_recipe(r, en, &wrong, date).applicability,
                    State::Strategy,
                    "{case}/{key} false"
                );
            }
            let version = if case == "java-jca" {
                "24.0.2"
            } else if case == "java-bc" {
                "1.85.0"
            } else {
                "25.9.0"
            };
            for value in [
                "1.0.0", "24.0.1", "24.0.2", "24.0.3", "1.84.0", "1.85.0", "1.85.1", "25.8.0",
                "25.9.0", "25.9.1",
            ] {
                let mut facts = exact.clone();
                facts.insert("target.library.version".into(), value.into());
                assert_eq!(
                    kb.select_recipe(r, en, &facts, date).applicability,
                    if (case == "java-jca" && value.starts_with("24."))
                        || (case == "java-bc" && value == version)
                        || (!case.starts_with("java-")
                            && (value.starts_with("25.8.") || value == "25.9.0"))
                    {
                        State::Conditional
                    } else {
                        State::Strategy
                    },
                    "{case}/{value}"
                );
            }
            let mut global = base.clone();
            global.extend(
                target(case)
                    .into_iter()
                    .map(|(k, v)| (format!("runtime.{k}"), v)),
            );
            assert_eq!(
                kb.select_recipe(r, en, &global, date).applicability,
                State::Conditional
            );
        }
    }
}

#[test]
fn stale_execution_binding_and_untrusted_generic_matcher_cannot_admit_code() {
    use pqc_scan_knowledge::{sha256, KnowledgeSnapshot};
    use std::{collections::BTreeMap, fs, path::Path};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let original: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("manifest.json")).unwrap()).unwrap();
    for mutation in ["code", "binding", "adapter", "kind", "language"] {
        let mut manifest = original.clone();
        let mut files: BTreeMap<String, Vec<u8>> = manifest["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                let p = e["path"].as_str().unwrap();
                (p.into(), fs::read(root.join(p)).unwrap())
            })
            .collect();
        let path = if mutation == "code" {
            "curated/messages/reference-java-node.yml"
        } else {
            "curated/detection/reference-java-node.yml"
        };
        let mut rows: serde_json::Value = serde_json::from_slice(&files[path]).unwrap();
        if mutation == "code" {
            for row in rows.as_array_mut().unwrap() {
                if row["body"]["action_id"] == "advice.reference.java-jca" {
                    row["body"]["fields"]["example.after"] =
                        serde_json::json!("unexecuted replacement");
                }
            }
        } else {
            let b = &mut rows[0]["body"];
            match mutation {
                "binding" => {
                    b["values"]["binding_ref"] =
                        serde_json::json!("det:rule-ts_rsa_key_size_literal")
                }
                "adapter" => b["adapter"] = serde_json::json!("regex.v1"),
                "kind" => b["values"]["kind"] = serde_json::json!("symbol_reference"),
                "language" => b["language"] = serde_json::json!("javascript"),
                _ => unreachable!(),
            }
        }
        let bytes = serde_json::to_vec(&rows).unwrap();
        for entry in manifest["files"].as_array_mut().unwrap() {
            if entry["path"] == path {
                entry["sha256"] = serde_json::json!(sha256(&bytes));
            }
        }
        files.insert(path.into(), bytes);
        files.insert(
            "manifest.json".into(),
            serde_json::to_vec(&manifest).unwrap(),
        );
        let loaded = KnowledgeSnapshot::from_files(files);
        if mutation == "code" {
            let kb = loaded.unwrap();
            let date = &kb.manifest().reference_date;
            let r = kb.record("guidance:reference-java-jca").unwrap();
            let msg = kb.record("action:reference-java-jca-en").unwrap();
            let mut facts = source("java-jca");
            facts.extend(target("java-jca"));
            assert_eq!(
                kb.select_recipe(r, msg, &facts, date).applicability,
                State::Strategy
            );
        } else {
            assert!(loaded.is_err(), "{mutation}");
        }
    }
}

#[test]
fn upgrade_plans_preserve_current_incompatibility_and_check_future_targets() {
    use pqc_scan_knowledge::{migration_plan, DeclaredVersion, MigrationRole};
    let kb = bundled();
    let date = &kb.manifest().reference_date;
    for (case, field, old, boundary, newer) in [
        ("java-jca", "project.runtime.java", "17", "24", "27"),
        (
            "java-bc",
            "project.library.java.security",
            "1.78.1",
            "1.85.0",
            "1.87.0",
        ),
        (
            "node-crypto-js",
            "project.runtime.node",
            "18.20.0",
            "24.6.0",
            "26.0.0",
        ),
        (
            "node-webcrypto-ts",
            "project.runtime.node",
            "18.20.0",
            "24.7.0",
            "26.0.0",
        ),
    ] {
        let rec = kb.record(&format!("guidance:reference-{case}")).unwrap();
        let msg = kb.record(&format!("action:reference-{case}-en")).unwrap();
        for (version, below) in [(old, true), (boundary, false), (newer, false)] {
            let mut facts = source(case);
            facts.insert(format!("{field}.kind"), "exact_declaration".into());
            facts.insert(format!("{field}.declared_version"), version.into());
            facts.insert("library.version".into(), "0.0.1".into());
            facts.insert("provider".into(), "current-unsupported-provider".into());
            let selected = kb.select_recipe(rec, msg, &facts, date);
            assert_eq!(
                selected.applicability,
                State::Conditional,
                "{case}/{version}"
            );
            assert_eq!(facts["library.version"], "0.0.1");
            assert!(selected
                .unresolved_conditions
                .contains("migration.upgrade_or_configuration_not_attested"));
            let plan = migration_plan(msg, &facts).unwrap();
            assert_eq!(plan.role, MigrationRole::Primary);
            assert_eq!(
                matches!(plan.declared_version, DeclaredVersion::Below(_)),
                below
            );
            let mut projected = msg.clone();
            plan.project(&mut projected);
            let Body::Message { fields, steps, .. } = projected.body else {
                panic!()
            };
            assert!(fields["title"].contains("after upgrade"));
            assert!(steps[0].contains(version));
            assert!(steps[0].contains("not evidence of current support"));
            facts.extend(target(case));
            assert_eq!(
                kb.select_recipe(rec, msg, &facts, date).applicability,
                State::Conditional
            );
            facts.insert("target.library.version".into(), "0.0.1".into());
            assert_eq!(
                kb.select_recipe(rec, msg, &facts, date).applicability,
                State::Strategy
            );
        }
        for state in ["missing", "constraint_or_unresolved", "conflict"] {
            let mut facts = source(case);
            facts.insert(format!("{field}.kind"), state.into());
            facts.insert(
                format!("{field}.declared_version"),
                "TASK095_SECRET_CANARY".into(),
            );
            let plan = migration_plan(msg, &facts).unwrap();
            let mut projected = msg.clone();
            plan.project(&mut projected);
            assert!(!serde_json::to_string(&projected)
                .unwrap()
                .contains("TASK095_SECRET_CANARY"));
            assert_eq!(
                kb.select_recipe(rec, msg, &facts, date).applicability,
                if state == "conflict" {
                    State::Strategy
                } else {
                    State::Conditional
                }
            );
        }
    }
    // An explicitly incompatible future Java runtime is not an upgrade plan.
    let mut bc = source("java-bc");
    bc.extend(target("java-bc"));
    bc.insert(
        "target.implementation.runtime.version".into(),
        "7.0.0".into(),
    );
    assert_eq!(
        kb.select_recipe(
            kb.record("guidance:reference-java-bc").unwrap(),
            kb.record("action:reference-java-bc-en").unwrap(),
            &bc,
            date
        )
        .applicability,
        State::Strategy
    );
}

#[test]
fn api_and_implementation_routes_are_disjoint_and_alternatives_are_code_free() {
    use pqc_scan_knowledge::{migration_role, MigrationRole};
    let kb = bundled();
    let date = &kb.manifest().reference_date;
    for (case, other) in [
        ("java-jca", "java-bc"),
        ("java-bc", "java-jca"),
        ("node-crypto-js", "node-webcrypto-js"),
        ("node-webcrypto-ts", "node-crypto-ts"),
    ] {
        let facts = source(case);
        let other_rec = kb.record(&format!("guidance:reference-{other}")).unwrap();
        let other_msg = kb.record(&format!("action:reference-{other}-en")).unwrap();
        assert_eq!(
            kb.select_recipe(other_rec, other_msg, &facts, date)
                .applicability,
            State::Strategy
        );
        let alternate = kb.record(&format!("action:alternative-{case}-en")).unwrap();
        assert_eq!(migration_role(alternate), Some(MigrationRole::Alternative));
        let Body::Message { fields, .. } = &alternate.body else {
            panic!()
        };
        assert_eq!(fields["remediation.kind"], "strategy");
        assert!(fields.keys().all(|k| !k.starts_with("example.")));
    }
    for implementation in ["unknown", "BC-object", "other-provider"] {
        let mut facts = source("java-jca");
        facts.insert("occurrence.implementation".into(), implementation.into());
        assert_eq!(
            kb.select_recipe(
                kb.record("guidance:reference-java-jca").unwrap(),
                kb.record("action:reference-java-jca-en").unwrap(),
                &facts,
                date
            )
            .applicability,
            State::Strategy
        );
    }
}

#[test]
fn transition_semantics_are_closed_paired_bounded_and_capability_gated() {
    use pqc_scan_knowledge::{sha256, KnowledgeSnapshot};
    use std::{collections::BTreeMap, fs, path::Path};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    for mutation in [
        "unknown_key",
        "incomplete",
        "invalid_scope",
        "wrong_minimum",
        "untested_version",
        "locale_role",
        "provider_gate",
        "algorithm_gate",
        "occurrence_gate",
    ] {
        let mut manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("manifest.json")).unwrap()).unwrap();
        let gate = mutation.ends_with("_gate");
        if gate {
            manifest["required_capabilities"]
                .as_array_mut()
                .unwrap()
                .retain(|v| v != "remediation-transition.v1");
        }
        let mut files = BTreeMap::new();
        for entry in manifest["files"].as_array_mut().unwrap() {
            let path = entry["path"].as_str().unwrap().to_owned();
            let mut bytes = fs::read(root.join(&path)).unwrap();
            if path.ends_with("reference-java-node.yml") {
                let mut rows: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
                if path.contains("/messages/") {
                    for row in rows.as_array_mut().unwrap() {
                        let id = row["id"].as_str().unwrap().to_owned();
                        let fields = row["body"]["fields"].as_object_mut().unwrap();
                        if gate {
                            fields.retain(|k, _| !k.starts_with("remediation.migration."));
                        } else if id == "action:reference-java-jca-en"
                            || id == "action:reference-java-jca-ja"
                        {
                            match mutation {
                                "unknown_key" => {
                                    fields.insert(
                                        "remediation.migration.typo".into(),
                                        serde_json::json!("value"),
                                    );
                                }
                                "incomplete" => {
                                    fields.remove("remediation.migration.stage");
                                }
                                "invalid_scope" => {
                                    fields.insert(
                                        "remediation.migration.version_field".into(),
                                        serde_json::json!("runtime.java"),
                                    );
                                }
                                "wrong_minimum" => {
                                    fields.insert(
                                        "remediation.migration.minimum_version".into(),
                                        serde_json::json!("1.0.0"),
                                    );
                                }
                                "untested_version" => {
                                    fields.insert(
                                        "remediation.migration.tested_version".into(),
                                        serde_json::json!("1.0.0"),
                                    );
                                }
                                "locale_role" if id == "action:reference-java-jca-ja" => {
                                    fields.insert(
                                        "remediation.migration.role".into(),
                                        serde_json::json!("alternative"),
                                    );
                                }
                                _ => {}
                            }
                        }
                    }
                }
                if gate && path.contains("/migration/") {
                    for row in rows.as_array_mut().unwrap() {
                        row["body"]["when"].as_array_mut().unwrap().retain(|c| {
                            !matches!(
                                c["field"].as_str(),
                                Some(
                                    "occurrence.implementation"
                                        | "occurrence.provider"
                                        | "occurrence.provider_mode"
                                )
                            ) && !c["field"].as_str().unwrap().starts_with("project.build.")
                        });
                    }
                }
                if gate && path.contains("/detection/") {
                    rows.as_array_mut().unwrap().retain(|row| {
                        let key = row["body"]["key"].as_str().unwrap();
                        if key.starts_with("source.implementation.") {
                            return mutation == "provider_gate";
                        }
                        if key.starts_with("source.node.webcrypto.") {
                            return mutation == "algorithm_gate";
                        }
                        if key.contains("webcrypto.subtle.generateKey") {
                            return mutation == "occurrence_gate";
                        }
                        true
                    });
                }
                bytes = serde_json::to_vec(&rows).unwrap();
            }
            entry["sha256"] = serde_json::json!(sha256(&bytes));
            files.insert(path, bytes);
        }
        files.insert(
            "manifest.json".into(),
            serde_json::to_vec(&manifest).unwrap(),
        );
        let result = KnowledgeSnapshot::from_files(files);
        if gate {
            assert!(
                matches!(
                    result,
                    Err(pqc_scan_knowledge::Error::UnsupportedCapability)
                ),
                "{mutation}"
            );
        } else {
            assert!(result.is_err(), "{mutation}");
        }
    }
}
