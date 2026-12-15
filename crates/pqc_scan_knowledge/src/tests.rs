use super::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[path = "protocol_tests.rs"]
mod protocol;

#[path = "remediation_tests.rs"]
mod remediation;

fn files() -> BTreeMap<String, Vec<u8>> {
    BUNDLED_FILES
        .iter()
        .map(|(p, b)| ((*p).into(), b.to_vec()))
        .collect()
}
fn replace(files: &mut BTreeMap<String, Vec<u8>>, path: &str, bytes: Vec<u8>) {
    let mut manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    for entry in manifest["files"].as_array_mut().unwrap() {
        if entry["path"] == path {
            entry["sha256"] = json!(sha256(&bytes));
        }
    }
    files.insert(path.into(), bytes);
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
}
fn record(id: &str, body: Value, source: bool) -> Value {
    json!({"id":id,"verification":"verified","reviewed_by":"test-fixture-authority-not-production-admission",
        "reviewed_at":"2026-12-02","valid_from":null,"valid_until":null,"supersedes":[],
        "evidence":if source {json!([])} else {json!([{"source_ref":"src:test","locator":"fixture","scope":"synthetic test-only knowledge"}])},"body":body})
}
fn fixture() -> Vec<Value> {
    vec![
        record(
            "src:test",
            json!({"kind":"source","authority":"synthetic_fixture","publisher":"test fixture","document":"synthetic fixture",
        "edition":"1","publication_status":"test_only","uri":"https://example.invalid/fixture",
        "retrieved_at":"2026-12-02","sha256":sha256(b"synthetic fixture"),"license":"test fixture"}),
            true,
        ),
        record(
            "alg:test",
            json!({"kind":"algorithm","name":"ML-KEM-768","family_ref":null,
            "upstream":{"snapshot_sha256":sha256(&files()["upstream/cyclonedx/5fee6af48d43c751dc6a5b31138f06af2b10bac5/cryptography-defs.json"]),"family":"ML-KEM","pattern":"ML-KEM-(512|768|1024)","curve":null},
            "unmapped_reason":null,"legacy":{"namespace":"named","identifier":"ML-KEM-768","purpose":"reference","parameters":{}},"components":[]}),
            false,
        ),
        record(
            "det:test",
            json!({"kind":"detection","channel":"source_api","adapter":"identity.v1","language":null,
            "key":"named:test-alias","target_ref":"alg:test","values":{},"rule":null}),
            false,
        ),
    ]
}
fn package(records: Vec<Value>) -> BTreeMap<String, Vec<u8>> {
    let mut f = files();
    let mut manifest_value: Value = serde_json::from_slice(&f["manifest.json"]).unwrap();
    manifest_value["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|v| v != "remediation-guidance.v1");
    f.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest_value).unwrap(),
    );
    let manifest: Manifest = serde_json::from_value(manifest_value).unwrap();
    for entry in manifest
        .files
        .iter()
        .filter(|f| f.role == FileRole::Curated)
    {
        replace(&mut f, &entry.path, b"[]\n".to_vec());
    }
    replace(
        &mut f,
        "curated/detection/rules.yml",
        serde_json::to_vec(&records).unwrap(),
    );
    f
}

#[test]
fn c_rule_routing_is_explicit_and_bound_to_the_canonical_target() {
    let route = record(
        "det:c-route-fixture",
        json!({
            "kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,
            "key":"source.c.rule:ML-KEM-768","target_ref":"alg:test",
            "values":{"rule":"C_FAMILY_PQC_API"},"rule":null
        }),
        false,
    );
    let mut rows = fixture();
    rows.push(route.clone());
    assert!(KnowledgeSnapshot::from_files(package(rows.clone())).is_ok());
    for (field, value, error) in [
        ("key", json!("source.c.rule:RSA"), Error::Conflict),
        ("target_ref", Value::Null, Error::InvalidData),
        (
            "values",
            json!({"rule":"RUN_ARBITRARY_HANDLER"}),
            Error::InvalidData,
        ),
    ] {
        let mut changed = rows.clone();
        changed.last_mut().unwrap()["body"][field] = value;
        assert_eq!(
            KnowledgeSnapshot::from_files(package(changed)).unwrap_err(),
            error
        );
    }
}

#[test]
fn hybrid_monitor_policy_requires_boolean_and_declared_capability() {
    let mut rows = fixture();
    rows.push(record(
        "claim:monitor-control",
        json!({"kind":"assessment",
        "subject_ref":"alg:test","property":"negotiated_hybrid_monitor",
        "value":{"type":"boolean","value":true},"when":[]}),
        false,
    ));
    assert!(KnowledgeSnapshot::from_files(package(rows.clone())).is_ok());
    let mut files = package(rows.clone());
    let mut manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|value| value != "hybrid-monitor.v1");
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(files).unwrap_err(),
        Error::UnsupportedCapability
    );
    rows.last_mut().unwrap()["body"]["value"] = json!({"type":"text","value":"true"});
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
        Error::InvalidData
    );
}

#[test]
fn report_equivalence_is_bounded_rule_presentation_with_an_explicit_capability() {
    let mut rows = fixture();
    rows.push(record(
        "action:equivalence-control",
        json!({"kind":"message",
        "action_id":"rule.TEST_CONTROL","language":"en",
        "fields":{"equivalence_group":"fixture.reference"},"steps":[],"references":[]}),
        false,
    ));
    assert!(KnowledgeSnapshot::from_files(package(rows.clone())).is_ok());
    let mut files = package(rows.clone());
    let mut manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|v| v != "report-equivalence.v1");
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(files).unwrap_err(),
        Error::UnsupportedCapability
    );
    for (field, value) in [
        ("language", json!("ja")),
        ("action_id", json!("unrelated.action")),
    ] {
        let mut changed = rows.clone();
        changed.last_mut().unwrap()["body"][field] = value;
        assert!(KnowledgeSnapshot::from_files(package(changed)).is_err());
    }
    for value in [
        "invalid group".to_owned(),
        "x".repeat(129),
        "{{kb:cap:forged#version_min}}".to_owned(),
    ] {
        let mut changed = rows.clone();
        changed.last_mut().unwrap()["body"]["fields"]["equivalence_group"] = value.into();
        assert!(KnowledgeSnapshot::from_files(package(changed)).is_err());
    }
}

#[test]
fn source_rule_registration_count_is_bounded_even_for_drafts() {
    let mut rows = fixture();
    for i in 0..128 {
        let mut row = record(
            &format!("det:registration-{i}"),
            json!({
                "kind":"detection","channel":"source_api","adapter":"source-facts.v1",
                "language":null,"key":format!("REGISTERED_{i}"),"target_ref":null,
                "values":{"handler":"JavaPqc"},"message_ref":null,
                "rule":{"id":format!("REGISTERED_{i}"),"kind":"tree_sitter","scope":"java","pattern":"Signature"}
            }),
            false,
        );
        row["verification"] = json!("draft");
        row["reviewed_by"] = Value::Null;
        row["reviewed_at"] = Value::Null;
        rows.push(row);
    }
    assert!(KnowledgeSnapshot::from_files(package(rows.clone())).is_ok());
    let mut extra = rows.last().unwrap().clone();
    extra["id"] = json!("det:registration-over-limit");
    extra["body"]["key"] = json!("REGISTERED_OVER_LIMIT");
    extra["body"]["rule"]["id"] = json!("REGISTERED_OVER_LIMIT");
    rows.push(extra);
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
        Error::ResourceLimit
    );
}

#[test]
fn regex_source_selectors_cannot_request_new_parsers_or_languages() {
    let mut row = record(
        "det:go-import",
        json!({
            "kind":"detection","channel":"lexical","adapter":"regex.v1","language":null,
            "key":"GO_IMPORT","target_ref":null,"values":{"selector":"go_import"},
            "rule":{"id":"GO_IMPORT","kind":"regex","scope":"code","pattern":"crypto/ecdh"}
        }),
        false,
    );
    let mut rows = fixture();
    rows.push(row.clone());
    assert!(KnowledgeSnapshot::from_files(package(rows.clone())).is_ok());
    let mut undeclared = package(rows.clone());
    let mut manifest: Value = serde_json::from_slice(&undeclared["manifest.json"]).unwrap();
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|c| c != "go-import.v1");
    undeclared.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(undeclared).unwrap_err(),
        Error::UnsupportedCapability
    );
    for (field, value) in [
        ("values", json!({"selector":"evaluate_source"})),
        ("language", json!("java")),
        ("adapter", json!("go-import.v1")),
    ] {
        row["body"][field] = value;
        *rows.last_mut().unwrap() = row.clone();
        assert_eq!(
            KnowledgeSnapshot::from_files(package(rows.clone())).unwrap_err(),
            Error::UnsupportedCapability
        );
    }
}

#[test]
fn reference_only_php_keygen_requires_a_declared_capability_and_no_partial_pair() {
    let mut rows = fixture();
    rows.push(record(
        "det:reference-only-keygen",
        json!({
            "kind":"detection","channel":"source_api","adapter":"lookup.v1",
            "language":"php","key":"source.php.compat:fixture_keygen",
            "target_ref":"alg:test","values":{"operation":"keygen"},"rule":null
        }),
        false,
    ));
    assert!(KnowledgeSnapshot::from_files(package(rows.clone())).is_ok());
    let mut undeclared = package(rows.clone());
    let mut manifest: Value = serde_json::from_slice(&undeclared["manifest.json"]).unwrap();
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|c| c != "php-reference-only-keygen.v1");
    undeclared.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(undeclared).unwrap_err(),
        Error::UnsupportedCapability
    );
    for values in [
        json!({"operation":"keygen","first_role":"sign"}),
        json!({"operation":"keygen","first_role":"sign","second_role":"arbitrary"}),
        json!({"operation":"keygen","return_tracking":"evaluate"}),
    ] {
        rows.last_mut().unwrap()["body"]["values"] = values;
        assert_eq!(
            KnowledgeSnapshot::from_files(package(rows.clone())).unwrap_err(),
            Error::InvalidData
        );
    }
}
fn claim(id: &str, value: &str, when: Value) -> Value {
    record(
        id,
        json!({"kind":"assessment","subject_ref":"alg:test","property":"quantum",
        "value":{"type":"text","value":value},"when":when}),
        false,
    )
}

fn synthetic_candidate_snapshot() -> KnowledgeSnapshot {
    let mut f = files();
    let manifest: Manifest = serde_json::from_slice(&f["manifest.json"]).unwrap();
    for entry in manifest
        .files
        .iter()
        .filter(|f| f.role == FileRole::Curated)
    {
        let mut records: Vec<Record> = serde_yaml::from_slice(&f[&entry.path]).unwrap();
        for record in &mut records {
            assert_ne!(record.verification, Verification::Rejected);
            record.verification = Verification::Verified;
            record.reviewed_by = Some("synthetic-date-test-NOT-production-admission".into());
            record.reviewed_at = Some(manifest.reference_date.clone());
            if let Body::Source {
                authority,
                publication_status,
                ..
            } = &mut record.body
            {
                *authority = SourceAuthority::SyntheticFixture;
                *publication_status = "synthetic_test_only".into();
            }
        }
        replace(&mut f, &entry.path, serde_json::to_vec(&records).unwrap());
    }
    KnowledgeSnapshot::from_files(f).unwrap()
}

#[test]
fn candidate_rustls_defaults_require_explicit_non_fips_builds() {
    let kb = synthetic_candidate_snapshot();
    for (version, operation) in [
        ("0.23.22", "tls_offer"),
        ("0.23.27", "tls_offer"),
        ("0.23.27", "preferred_tls_offer"),
    ] {
        let mut premises = Premises::from([
            ("library.version".into(), version.into()),
            ("provider".into(), "aws-lc-rs".into()),
            ("groups".into(), "provider_defaults".into()),
            ("feature.prefer-post-quantum".into(), "enabled".into()),
        ]);
        let query = |p: &Premises| {
            kb.capabilities(
                "library:rustls",
                operation,
                "construction:tls-x25519mlkem768",
                p,
                "2026-12-02",
            )
        };
        assert!(
            matches!(query(&premises), Resolution::Unknown(_)),
            "{version}/{operation}"
        );
        premises.insert("feature.fips".into(), "enabled".into());
        assert!(matches!(query(&premises), Resolution::NotApplicable));
        premises.insert("feature.fips".into(), "disabled".into());
        assert!(matches!(query(&premises), Resolution::Known(_)));
    }
}

#[test]
fn candidate_ruby_operations_require_the_specific_wrapper_method() {
    let kb = synthetic_candidate_snapshot();
    for (operation, target, field) in [
        (
            "configure_groups",
            "construction:tls-x25519mlkem768",
            "wrapper.groups_setter_available",
        ),
        (
            "configure_signature_algorithms",
            "family:ml-dsa",
            "wrapper.sigalgs_setter_available",
        ),
        (
            "inspect_negotiated_group",
            "construction:tls-x25519mlkem768",
            "wrapper.group_getter_available",
        ),
    ] {
        let mut premises = Premises::from([
            ("library.version".into(), "4.0.0".into()),
            ("backend.algorithm_available".into(), "true".into()),
            ("wrapper.unrelated_method_available".into(), "true".into()),
        ]);
        let query = |p: &Premises| {
            kb.capabilities("library:ruby-openssl", operation, target, p, "2026-12-02")
        };
        assert!(
            matches!(query(&premises), Resolution::Unknown(_)),
            "{operation}"
        );
        premises.insert(field.into(), "false".into());
        assert!(matches!(query(&premises), Resolution::NotApplicable));
        premises.insert(field.into(), "true".into());
        assert!(matches!(query(&premises), Resolution::Known(_)));
    }
}

#[test]
fn initial_standardization_intervals_do_not_claim_future_or_unknown_transition_status() {
    // Enable copies in memory only, retaining all actual record intervals. The
    // resulting source authorities cannot pass publication admission.
    let kb = synthetic_candidate_snapshot();
    let facts = Premises::new();
    for subject in ["alg:ml-kem-768", "alg:ml-dsa-65", "alg:slh-dsa-sha2-128s"] {
        assert!(!matches!(
            kb.assessment(subject, "standardization", &facts, "2024-08-12"),
            Resolution::Known(_)
        ));
        assert!(
            matches!(kb.assessment(subject, "standardization", &facts, "2024-08-13"), Resolution::Known(FactValue::Text(v)) if v == "nist_final")
        );
    }
    for subject in [
        "alg:x25519kyber768draft00",
        "construction:tls-secp256r1-kyber768draft00",
    ] {
        assert!(
            matches!(kb.assessment(subject, "standardization", &facts, "2026-07-31"), Resolution::Known(FactValue::Text(v)) if v == "draft")
        );
        assert!(!matches!(
            kb.assessment(subject, "standardization", &facts, "2026-08-15"),
            Resolution::Known(_)
        ));
        assert!(
            matches!(kb.assessment(subject, "standardization", &facts, "2026-09-01"), Resolution::Known(FactValue::Text(v)) if v == "obsolete_pre_standard")
        );
        let Body::Algorithm { components, .. } = &kb.verified(subject).unwrap().body else {
            panic!()
        };
        assert!(!components.is_empty());
        assert!(components.iter().any(|component| matches!(
            kb.assessment(&component.algorithm_ref, "quantum", &facts, "2026-08-15"),
            Resolution::Known(_)
        )));
    }
    for subject in [
        "construction:tls-x25519mlkem768",
        "construction:ssh-mlkem768x25519-sha256",
    ] {
        assert!(!matches!(
            kb.assessment(subject, "standardization", &facts, "2026-08-01"),
            Resolution::Known(_)
        ));
        assert!(
            matches!(kb.assessment(subject, "standardization", &facts, "2026-09-01"), Resolution::Known(FactValue::Text(v)) if v == "rfc_specified")
        );
    }
}

#[test]
fn advice_compares_one_catalog_baseline_without_claiming_provider_support() {
    let mut rows = fixture();
    rows.push(record("cap:baseline-test", json!({"kind":"capability","subject":"library:test","operation":"sign","algorithm_ref":"alg:test","when":[{"operator":"version_range","field":"library.version","min":"24.6","max_exclusive":"25.0"},{"operator":"equal","field":"provider","value":"required"}],"support":"supported","requirements":[]}), false));
    for comparison in ["before", "at_least"] {
        rows.push(record(&format!("guidance:baseline-{comparison}"), json!({"kind":"recommendation","match_field":"source.language","match_value":"java","when":[{"operator":"version_baseline","field":"runtime.java.declared_version","capability_ref":"cap:baseline-test","comparison":comparison}],"order":1,"terminal":true,"action_ref":null}), false));
    }
    let kb = KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    for (version, before) in [("24.5.99", true), ("24.6", false), ("25", false)] {
        let facts = Premises::from([
            ("source.language".into(), "java".into()),
            ("runtime.java.declared_version".into(), version.into()),
        ]);
        let advice = kb.recommendations(&facts, "2026-12-02");
        assert_eq!(advice.len(), 2);
        for (r, status) in advice {
            let selected = r.id.ends_with(if before { "before" } else { "at_least" });
            assert_eq!(
                status,
                if selected {
                    Applicability::Applicable
                } else {
                    Applicability::NotApplicable
                }
            );
            assert_eq!(
                condition_dependencies(r).collect::<Vec<_>>(),
                ["cap:baseline-test"]
            );
            assert_eq!(
                kb.applicable(&facts, "2026-12-02")
                    .find(|(a, _)| a.id == r.id)
                    .unwrap()
                    .1,
                status
            );
        }
    }
    assert!(matches!(
        kb.capabilities(
            "library:test",
            "sign",
            "alg:test",
            &Premises::new(),
            "2026-12-02"
        ),
        Resolution::Unknown(_)
    ));
    for version in [None, Some("24.x"), Some(">=24")] {
        let mut facts = Premises::from([("source.language".into(), "java".into())]);
        if let Some(version) = version {
            facts.insert("runtime.java.declared_version".into(), version.into());
        }
        assert!(kb
            .recommendations(&facts, "2026-12-02")
            .iter()
            .all(|(_, s)| *s == Applicability::Unknown));
    }
    rows[3]["valid_until"] = json!("2026-12-01");
    let expired = KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    let facts = Premises::from([
        ("source.language".into(), "java".into()),
        ("runtime.java.declared_version".into(), "24.6".into()),
    ]);
    assert!(expired
        .recommendations(&facts, "2026-12-02")
        .iter()
        .all(|(_, s)| *s == Applicability::Unknown));
    rows[3]["valid_until"] = Value::Null;
    rows[3]["verification"] = json!("draft");
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
        Error::InvalidReference
    );
    let mut invalid = fixture();
    invalid.push(claim("claim:baseline-not-advice", "vulnerable", json!([{"operator":"version_baseline","field":"runtime.java.declared_version","capability_ref":"alg:test","comparison":"before"}])));
    assert!(KnowledgeSnapshot::from_files(package(invalid)).is_err());
}

#[test]
fn factual_messages_share_capability_versions_without_asserting_deployed_support() {
    let mut rows = fixture();
    rows.push(record("cap:message-test", json!({"kind":"capability","subject":"library:test","operation":"generate_keypair","algorithm_ref":"alg:test","when":[{"operator":"version_range","field":"library.version","min":"2.4.0","max_exclusive":"3.0.0"},{"operator":"equal","field":"provider","value":"required"}],"support":"supported","requirements":[]}), false));
    rows.last_mut().unwrap()["body"]["when"].as_array_mut().unwrap().push(json!({"operator":"version_range","field":"backend.version","min":"3.5.0","max_exclusive":"4.1.0"}));
    rows.last_mut().unwrap()["valid_until"] = json!("2026-12-01");
    for (locale, text) in [("en", "Documented minimum {{kb:cap:message-test#version_min}}; verify the provider."), ("ja", "文書上の下限は{{kb:cap:message-test#version_min}}です。プロバイダーを確認してください。コマンドは実行しません：$(ignored)")] {
        rows.push(record(&format!("action:message-test-{locale}"), json!({"kind":"message","action_id":"message.test","language":locale,"fields":{"description":text},"steps":["Before {{kb:cap:message-test#version_max_exclusive}} only.","Backend interval {{kb:cap:message-test#backend_version_min}} to {{kb:cap:message-test#backend_version_max_exclusive}}; actual backend is unknown."],"references":[]}), false));
    }
    let kb = KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    assert!(matches!(
        kb.capabilities(
            "library:test",
            "generate_keypair",
            "alg:test",
            &Premises::new(),
            "2026-12-01"
        ),
        Resolution::Unknown(_)
    ));
    for locale in ["en", "ja"] {
        let message = kb.message_at("message.test", locale, "2026-12-01").unwrap();
        let (rendered, used) = kb.render_message(message, "2026-12-01").unwrap();
        assert!(used.contains("cap:message-test"));
        let Body::Message { fields, steps, .. } = &rendered.body else {
            panic!();
        };
        assert!(fields["description"].contains("2.4.0"));
        assert_eq!(steps[0], "Before 3.0.0 only.");
        assert_eq!(
            steps[1],
            "Backend interval 3.5.0 to 4.1.0; actual backend is unknown."
        );
        if locale == "ja" {
            assert!(fields["description"].contains("$(ignored)"));
        }
        assert!(kb.render_message(message, "2026-12-02").is_none());
    }
    rows[3]["body"]["when"][0]["min"] = json!("2.5.0");
    let updated = KnowledgeSnapshot::from_files(package(rows)).unwrap();
    let message = updated
        .message_at("message.test", "ja", "2026-12-01")
        .unwrap();
    let (rendered, _) = updated.render_message(message, "2026-12-01").unwrap();
    assert!(serde_json::to_string(&rendered).unwrap().contains("2.5.0"));
}

#[test]
fn factual_message_references_reject_unreviewed_missing_or_executable_properties() {
    for text in [
        "{{kb:cap:missing#version_min}}",
        "{{kb:cap:missing#execute}}",
        "{{kb:cap:missing#version_min}",
    ] {
        let mut rows = fixture();
        rows.push(record("action:invalid-template", json!({"kind":"message","action_id":"invalid.template","language":"en","fields":{"description":text},"steps":[],"references":[]}), false));
        assert!(KnowledgeSnapshot::from_files(package(rows)).is_err());
    }
    let mut rows = fixture();
    let mut cap = record(
        "cap:draft-message",
        json!({"kind":"capability","subject":"library:test","operation":"sign","algorithm_ref":"alg:test","when":[{"operator":"version_range","field":"library.version","min":"1","max_exclusive":"2"}],"support":"supported","requirements":[]}),
        false,
    );
    cap["verification"] = json!("draft");
    rows.push(cap);
    rows.push(record("action:invalid-template", json!({"kind":"message","action_id":"invalid.template","language":"en","fields":{"description":"{{kb:cap:draft-message#version_min}}"},"steps":[],"references":[]}), false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
        Error::InvalidReference
    );
}

#[test]
fn actual_bundled_bytes_validate_and_drafts_remain_excluded() {
    let kb = bundled();
    assert_eq!(kb.manifest().schema_version, 1);
    assert_eq!(kb.upstream()["algorithms"].as_array().unwrap().len(), 99);
    assert_eq!(
        kb.records()
            .filter(|r| matches!(r.body, Body::Detection { rule: Some(_), .. }))
            .count(),
        137
    );
    for record in kb
        .records()
        .filter(|r| r.verification == Verification::Draft)
    {
        assert!(kb.verified(&record.id).is_none());
        if let Body::Detection { adapter, key, .. } = &record.body {
            if let Some(selected) = kb.detection(adapter, key) {
                assert_ne!(selected.id, record.id);
            }
        }
    }
}

#[test]
fn data_cannot_forge_engine_uncertainty_or_standard_category_markers() {
    for prefix in ["knowledge_unknown:", "standards_restriction:"] {
        for property in [
            "classical_concerns",
            "standards_restrictions",
            "parameter_rule",
        ] {
            let mut rows = fixture();
            let value = if property == "parameter_rule" {
                json!({"type":"fields","value":{"min_key_bits":"2048","below_minimum_concern":format!("{prefix}hide_a_known_concern")}})
            } else {
                json!({"type":"texts","value":[format!("{prefix}hide_a_known_concern")]})
            };
            rows.push(record("claim:forged-category", json!({"kind":"assessment","subject_ref":"alg:test","property":property,"value":value,"when":[]}), false));
            assert!(
                KnowledgeSnapshot::from_files(package(rows)).is_err(),
                "{property}: {prefix}"
            );
        }
    }
}

#[test]
fn declared_value_or_presentation_capabilities_are_not_detection_adapters() {
    for adapter in [
        "message-capability.v1",
        "integer-range.v1",
        "version-dotted.v1",
        "version-baseline.v1",
    ] {
        let mut rows = fixture();
        rows.push(record("det:not-an-adapter", json!({"kind":"detection","channel":"source_api","adapter":adapter,"language":null,"key":"test","target_ref":null,"values":{},"rule":null}), false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
            Error::UnsupportedCapability
        );
    }
}

#[test]
fn one_snapshot_resolves_added_data_and_retains_legacy_projection() {
    let before = KnowledgeSnapshot::from_files(package(vec![])).unwrap();
    let after = KnowledgeSnapshot::from_files(package(fixture())).unwrap();
    assert!(matches!(
        before.identify("named", "test-alias"),
        Resolution::Unknown(_)
    ));
    let Resolution::Known(found) = after.identify("named", "test-alias") else {
        panic!("data addition was ignored")
    };
    let Body::Algorithm { legacy, .. } = &found.body else {
        panic!("wrong target kind")
    };
    assert_eq!(legacy.identifier, "ML-KEM-768");
    assert_eq!(legacy.purpose, "reference");
    assert_ne!(before.digest(), after.digest());
    assert_eq!(
        after.digest(),
        KnowledgeSnapshot::from_files(package(fixture()))
            .unwrap()
            .digest()
    );
}

#[test]
fn missing_false_and_matching_conditions_do_not_collapse() {
    let mut records = fixture();
    records.push(claim("claim:conditional","designed_resistant",json!([{"operator":"version_range","field":"runtime.version","min":"3.5.0","max_exclusive":"3.6.0"}])));
    let kb = KnowledgeSnapshot::from_files(package(records)).unwrap();
    assert_eq!(
        kb.assessment("alg:test", "quantum", &Premises::new(), "2026-12-02"),
        Resolution::Unknown("missing_condition_premise")
    );
    let p = Premises::from([("runtime.version".into(), "3.5.0".into())]);
    assert_eq!(
        kb.assessment("alg:test", "quantum", &p, "2026-12-02"),
        Resolution::Known(&FactValue::Text("designed_resistant".into()))
    );
    let p = Premises::from([("runtime.version".into(), "3.6.0".into())]);
    assert_eq!(
        kb.assessment("alg:test", "quantum", &p, "2026-12-02"),
        Resolution::NotApplicable
    );
    let p = Premises::from([("runtime.version".into(), "3.5.0-preview".into())]);
    assert_eq!(
        kb.assessment("alg:test", "quantum", &p, "2026-12-02"),
        Resolution::Unknown("missing_condition_premise")
    );
}

#[test]
fn overlapping_verified_contradictions_are_rejected() {
    let mut records = fixture();
    records.push(claim("claim:a", "vulnerable", json!([])));
    records.push(claim("claim:b", "designed_resistant", json!([])));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::Conflict
    );
    let mut records = fixture();
    records.push(claim(
        "claim:a",
        "vulnerable",
        json!([{"operator":"equal","field":"purpose","value":"signature"}]),
    ));
    records.push(claim(
        "claim:b",
        "unknown",
        json!([{"operator":"equal","field":"purpose","value":"key_establishment"}]),
    ));
    assert!(KnowledgeSnapshot::from_files(package(records)).is_ok());
}

#[test]
fn draft_records_never_authorize_verified_results() {
    let mut records = fixture();
    records[1]["verification"] = json!("draft");
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::InvalidReference
    );
    let mut records = fixture();
    records[0]["verification"] = json!("draft");
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::InvalidReference
    );
}

#[test]
fn rejects_duplicates_broken_references_cycles_and_unavailable_adapters() {
    let mut records = fixture();
    records.push(records[1].clone());
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::Conflict
    );
    let mut records = fixture();
    records[2]["body"]["target_ref"] = json!("src:test");
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::InvalidReference
    );
    let mut records = fixture();
    records[1]["body"]["family_ref"] = json!("alg:test");
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::InvalidReference
    );
    let mut records = fixture();
    records[2]["body"]["adapter"] = json!("execute_arbitrary_code");
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::UnsupportedCapability
    );
}

#[test]
fn rejects_unsafe_yaml_duplicate_keys_and_digest_tampering() {
    let mut p = package(fixture());
    p.get_mut("curated/detection/rules.yml").unwrap().push(b' ');
    assert_eq!(
        KnowledgeSnapshot::from_files(p).unwrap_err(),
        Error::DigestMismatch
    );
    for bytes in [
        b"- &a {id: x}\n- *a\n".as_slice(),
        b"!evil []",
        b"{id: one, id: two}",
        b"[]\n---\n[]",
    ] {
        let mut p = files();
        replace(&mut p, "curated/detection/rules.yml", bytes.to_vec());
        assert!(KnowledgeSnapshot::from_files(p).is_err());
    }
    assert!(validate_yaml("value: 'literal &value *not_alias !not_tag'\n").is_ok());
    let mut p = files();
    p.insert(
        "manifest.json".into(),
        b"{\"schema_version\":1,\"schema_version\":1}".to_vec(),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(p).unwrap_err(),
        Error::InvalidData
    );
}

#[test]
fn hash_manifest_traversal_and_remote_schema_references_are_rejected() {
    let mut p = files();
    let mut m: Value = serde_json::from_slice(&p["manifest.json"]).unwrap();
    m["files"][0]["path"] = json!("../outside");
    p.insert("manifest.json".into(), serde_json::to_vec(&m).unwrap());
    assert_eq!(
        KnowledgeSnapshot::from_files(p).unwrap_err(),
        Error::InvalidData
    );
    let mut p = files();
    replace(
        &mut p,
        "schemas/records-v1.schema.json",
        br#"{"$ref":"https://example.invalid/schema"}"#.to_vec(),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(p).unwrap_err(),
        Error::InvalidReference
    );
    let mut p = files();
    p.insert("unlisted".into(), vec![]);
    assert_eq!(
        KnowledgeSnapshot::from_files(p).unwrap_err(),
        Error::InvalidData
    );
}

#[cfg(unix)]
#[test]
fn filesystem_snapshot_is_immutable_and_refuses_linked_files() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "pqc-kb-test-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    std::fs::create_dir(&root).unwrap();
    let _cleanup = Cleanup(root.clone());
    let p = package(fixture());
    for (path, bytes) in &p {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    let kb = KnowledgeSnapshot::load(&root).unwrap();
    let path = root.join("curated/detection/rules.yml");
    std::fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(root.join("manifest.json"), &path).unwrap();
    assert!(KnowledgeSnapshot::load(&root).is_err());
    assert!(matches!(
        kb.identify("named", "test-alias"),
        Resolution::Known(_)
    ));
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(KnowledgeSnapshot::load(&root).is_err());
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, &p["curated/detection/rules.yml"]).unwrap();
    let directory = root.join("curated/detection");
    let moved = root.join("detection-original");
    std::fs::rename(&directory, &moved).unwrap();
    std::os::unix::fs::symlink(&moved, &directory).unwrap();
    assert!(KnowledgeSnapshot::load(&root).is_err());
}

#[test]
fn library_capability_is_scoped_by_version_provider_and_missing_facts() {
    let mut records = fixture();
    let capability = record(
        "cap:test",
        json!({"kind":"capability","subject":"library:test","operation":"encapsulate","algorithm_ref":"alg:test",
        "when":[{"operator":"version_range","field":"library.version","min":"3.5.0","max_exclusive":"3.6.0"},{"operator":"equal","field":"provider","value":"default"}],
        "support":"supported","requirements":["enabled_in_actual_build"]}),
        false,
    );
    records.push(capability.clone());
    let kb = KnowledgeSnapshot::from_files(package(records.clone())).unwrap();
    assert_eq!(
        kb.capabilities(
            "library:test",
            "encapsulate",
            "alg:test",
            &Premises::new(),
            "2026-12-02"
        ),
        Resolution::Unknown("missing_capability_premise")
    );
    let mut facts = Premises::from([
        ("library.version".into(), "3.5.0".into()),
        ("provider".into(), "default".into()),
    ]);
    let Resolution::Known(matches) = kb.capabilities(
        "library:test",
        "encapsulate",
        "alg:test",
        &facts,
        "2026-12-02",
    ) else {
        panic!("expected documented capability");
    };
    assert_eq!(matches.len(), 1);
    let Body::Capability { requirements, .. } = &matches[0].body else {
        unreachable!()
    };
    assert_eq!(requirements, &["enabled_in_actual_build"]);
    facts.insert("provider".into(), "unknown-provider".into());
    assert_eq!(
        kb.capabilities(
            "library:test",
            "encapsulate",
            "alg:test",
            &facts,
            "2026-12-02"
        ),
        Resolution::NotApplicable
    );
    let mut opposite = capability;
    opposite["id"] = json!("cap:opposite");
    opposite["body"]["support"] = json!("unsupported");
    records.push(opposite);
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::Conflict
    );
}

#[test]
fn historical_identity_and_fact_types_are_checked_without_a_hidden_clock() {
    let mut records = fixture();
    records[2]["valid_from"] = json!("2026-12-01");
    let kb = KnowledgeSnapshot::from_files(package(records)).unwrap();
    assert!(matches!(
        kb.identify_at("named", "test-alias", "2026-11-30"),
        Resolution::Unknown(_)
    ));
    assert!(matches!(
        kb.identify_at("named", "test-alias", "2026-12-01"),
        Resolution::Known(_)
    ));
    let mut records = fixture();
    records.push(claim("claim:invalid", "absolutely_safe", json!([])));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::InvalidData
    );
}

#[test]
fn data_cannot_request_an_unimplemented_source_analysis_handler() {
    let mut records = fixture();
    records.push(record("det:unknown-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"test-handler","target_ref":null,"values":{"handler":"NewUnimplementedSyntax"},"rule":{"id":"test-handler","kind":"tree_sitter","scope":"java","pattern":"test"}}),false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::UnsupportedCapability
    );
}

#[test]
fn dated_identifier_replacements_are_deterministic_and_overlaps_are_rejected() {
    let mut records = fixture();
    let mut old = records.pop().unwrap();
    old["valid_until"] = json!("2026-12-01");
    let mut new = old.clone();
    new["id"] = json!("det:replacement");
    new["valid_from"] = json!("2026-12-02");
    new["valid_until"] = Value::Null;
    new["supersedes"] = json!(["det:test"]);
    records.push(old);
    records.push(new);
    let kb = KnowledgeSnapshot::from_files(package(records.clone())).unwrap();
    assert_eq!(
        kb.detection_at("identity.v1", "named:test-alias", "2026-12-01")
            .unwrap()
            .id,
        "det:test"
    );
    assert_eq!(
        kb.detection_at("identity.v1", "named:test-alias", "2026-12-02")
            .unwrap()
            .id,
        "det:replacement"
    );
    assert!(kb
        .detection_at("identity.v1", "named:test-alias", "invalid-date")
        .is_none());
    records.last_mut().unwrap()["valid_from"] = json!("2026-12-01");
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::Conflict
    );
}

#[test]
fn an_identifier_does_not_resolve_a_future_or_expired_algorithm() {
    let mut records = fixture();
    records[1]["valid_from"] = json!("2026-12-02");
    records[1]["valid_until"] = json!("2026-12-03");
    let kb = KnowledgeSnapshot::from_files(package(records)).unwrap();
    assert!(matches!(
        kb.identify_at("named", "test-alias", "2026-12-01"),
        Resolution::Unknown(_)
    ));
    assert!(matches!(
        kb.identify_at("named", "test-alias", "2026-12-02"),
        Resolution::Known(_)
    ));
    assert!(matches!(
        kb.identify_at("named", "test-alias", "2026-12-04"),
        Resolution::Unknown(_)
    ));
}

#[test]
fn source_normalization_cannot_emit_an_identity_different_from_its_target() {
    let mut records = fixture();
    records.push(record("det:inconsistent-source",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"java","key":"source.recognized:ML-KEM-768","target_ref":"alg:test","values":{"namespace":"named","identifier":"RSA","purpose":"reference"},"rule":null}),false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::InvalidReference
    );
}

#[test]
fn der_bindings_cannot_add_decoders_or_bypass_parameter_checks() {
    let mut rows = fixture();
    rows.push(record("det:der-test",json!({"kind":"detection","channel":"public_identifier","adapter":"public-der.v1","language":null,"key":"der.public_key:1.2.3.4","target_ref":"alg:test","values":{"encoding":"raw_fixed","parameters":"absent"},"rule":null}),false));
    KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    for (key, value) in [
        ("encoding", "execute_decoder"),
        ("parameters", "ignore"),
        ("read_file", "extra.der"),
    ] {
        let mut bad = rows.clone();
        bad.last_mut().unwrap()["body"]["values"][key] = json!(value);
        assert!(
            KnowledgeSnapshot::from_files(package(bad)).is_err(),
            "accepted DER capability {key}"
        );
    }
    let mut missing = rows;
    missing.last_mut().unwrap()["body"]["target_ref"] = Value::Null;
    assert!(KnowledgeSnapshot::from_files(package(missing)).is_err());
}

#[test]
fn canonical_identity_is_derived_once_and_conflicting_aliases_cannot_override_it() {
    let rows = fixture();
    let kb = KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    let Resolution::Known(found) = kb.identify("named", "ML-KEM-768") else {
        panic!("canonical identity was not derived");
    };
    assert_eq!(found.id, "alg:test");
    let mut ambiguous = rows.clone();
    let mut second = rows.iter().find(|r| r["id"] == "alg:test").unwrap().clone();
    second["id"] = json!("alg:second-projection");
    ambiguous.push(second.clone());
    let kb = KnowledgeSnapshot::from_files(package(ambiguous)).unwrap();
    assert!(matches!(
        kb.identify("named", "ML-KEM-768"),
        Resolution::Unknown("ambiguous_identifier")
    ));
    second["body"]["legacy"]["identifier"] = json!("RSA");
    let mut conflicting = rows;
    conflicting.push(second);
    conflicting.push(record("det:conflicting-canonical",json!({"kind":"detection","channel":"public_identifier","adapter":"identity.v1","language":null,"key":"named:ML-KEM-768","target_ref":"alg:second-projection","values":{},"rule":null}),false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(conflicting)).unwrap_err(),
        Error::Conflict
    );
}

#[test]
fn source_projection_cannot_reassign_an_admitted_native_algorithm_spelling() {
    for channel in ["recognized", "source_api"] {
        let mut rows = fixture();
        let mut rsa = rows.iter().find(|r| r["id"] == "alg:test").unwrap().clone();
        rsa["id"] = json!("alg:rsa-other");
        rsa["body"]["name"] = json!("RSA");
        rsa["body"]["legacy"]["identifier"] = json!("RSA");
        rows.push(rsa);
        rows.push(record("det:source-alias",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":format!("source.{channel}:ML-KEM-768"),"target_ref":"alg:rsa-other","values":{},"rule":null}),false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
            Error::Conflict
        );
    }
}

#[test]
fn a_migration_subject_has_a_bounded_candidate_envelope() {
    let mut rows = fixture();
    rows.push(record("action:bounded",json!({"kind":"message","action_id":"bounded.migration","language":"en","fields":{},"steps":[],"references":[]}),false));
    for i in 0..33 {
        rows.push(record(&format!("migration:bounded-{i}"),json!({"kind":"migration","from_ref":"alg:test","use_case":"key_establishment","candidate_refs":["alg:test"],"requirements":[],"constraints":[],"action_ref":"action:bounded","when":[]}),false));
    }
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
        Error::ResourceLimit
    );
}

#[test]
fn node_bindings_select_only_existing_finite_analysis_roles() {
    let valid = json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.node.api:generateKeyPairSync","target_ref":null,"values":{"role":"keypair","selector_index":"0","returns_keypair":"true"},"rule":null});
    let mut records = fixture();
    records.push(record("det:node", valid.clone(), false));
    KnowledgeSnapshot::from_files(package(records)).unwrap();
    for body in [
        {
            let mut b = valid.clone();
            b["values"]["role"] = json!("execute_code");
            b
        },
        {
            let mut b = valid.clone();
            b["values"]["selector_index"] = json!("6");
            b
        },
        {
            let mut b = valid.clone();
            b["values"]["script"] = json!("run");
            b
        },
        {
            let mut b = valid.clone();
            b["language"] = json!("java");
            b
        },
        {
            let mut b = valid.clone();
            b["key"] = json!("source.node.type:ed448");
            b["values"] = json!({});
            b
        },
    ] {
        let mut records = fixture();
        records.push(record("det:node", body, false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
            Error::InvalidData
        );
    }
}

#[test]
fn rust_bindings_cannot_invent_state_tracking_or_tuple_roles() {
    for (key, target, values) in [
        (
            "source.rust.crate:ml_kem",
            Some("alg:test"),
            json!({"tuple_keypair":"true"}),
        ),
        (
            "source.rust.type:ml_kem::MlKem768",
            Some("alg:test"),
            json!({}),
        ),
        (
            "source.rust.receiver:ml_kem::encapsulate",
            None,
            json!({"tuple_index":"1"}),
        ),
        ("source.rust.generation:ml_kem::generate", None, json!({})),
        (
            "source.rust.tls_type:openssl::ssl::SslMethod",
            None,
            json!({}),
        ),
    ] {
        let body = json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"rust","key":key,"target_ref":target,"values":values,"rule":null});
        let mut records = fixture();
        records.push(record("det:rust", body.clone(), false));
        KnowledgeSnapshot::from_files(package(records)).unwrap();
        let mut invalid = body.clone();
        invalid["values"]["state_transition"] = json!("execute");
        let mut records = fixture();
        records.push(record("det:rust", invalid, false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
            Error::InvalidData
        );
        let mut invalid = body;
        invalid["language"] = json!("java");
        let mut records = fixture();
        records.push(record("det:rust", invalid, false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
            Error::InvalidData
        );
    }
    let mut records = fixture();
    records.push(record("det:rust",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"rust","key":"source.rust.receiver:ml_kem::encapsulate","target_ref":null,"values":{"tuple_index":"2"},"rule":null}),false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
        Error::InvalidData
    );
}

#[test]
fn csharp_bindings_select_finite_roles_without_inventing_state_or_rules() {
    let valid = json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"csharp","key":"source.csharp.class:System.Security.Cryptography.MLKem","target_ref":"alg:test","values":{"role":"pqc","rule":"CSHARP_PQC_API"},"rule":null});
    let mut records = fixture();
    records.push(record("det:csharp", valid.clone(), false));
    KnowledgeSnapshot::from_files(package(records)).unwrap();
    for body in [
        {
            let mut b = valid.clone();
            b["values"]["role"] = json!("execute_custom_state");
            b
        },
        {
            let mut b = valid.clone();
            b["values"]["rule"] = json!("ANY_CUSTOM_ID");
            b
        },
        {
            let mut b = valid.clone();
            b["values"]["selector_script"] = json!("eval");
            b
        },
        {
            let mut b = valid.clone();
            b["target_ref"] = Value::Null;
            b
        },
        {
            let mut b = valid.clone();
            b["language"] = json!("java");
            b
        },
        json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"csharp","key":"source.csharp.init:classical:Init","target_ref":null,"values":{},"rule":null}),
        json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"csharp","key":"source.csharp.factory:classical:Create","target_ref":null,"values":{"selector_required":"true"},"rule":null}),
    ] {
        let mut records = fixture();
        records.push(record("det:csharp", body, false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
            Error::InvalidData
        );
    }
}

#[test]
fn php_source_descriptors_reject_missing_write_barriers_and_unimplemented_roles() {
    let fixed = json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"php","key":"source.php.function:known_function","target_ref":"alg:test","values":{"role":"fixed","rule":"PHP_PQC_API","label":"Synthetic function","output_index":"1","output_label":"output"},"rule":null});
    let pair = json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"php","key":"source.php.static:known_class::generate","target_ref":null,"values":{"operation":"generate","first_role":"decap","second_role":"encap"},"rule":null});
    let mut records = fixture();
    records.push(record("det:php", fixed.clone(), false));
    records.push(record("det:php-pair", pair.clone(), false));
    KnowledgeSnapshot::from_files(package(records)).unwrap();
    for body in [
        {
            let mut b = fixed.clone();
            b["values"].as_object_mut().unwrap().remove("output_label");
            b
        },
        {
            let mut b = fixed.clone();
            b["values"]["output_index"] = json!("16");
            b
        },
        {
            let mut b = fixed.clone();
            b["values"]["execute"] = json!("eval");
            b
        },
        {
            let mut b = fixed.clone();
            b["values"]["role"] = json!("new_dynamic_state");
            b
        },
        {
            let mut b = fixed.clone();
            b["language"] = json!("java");
            b
        },
        {
            let mut b = pair.clone();
            b["values"]["first_role"] = json!("sign");
            b
        },
        {
            let mut b = pair;
            b["values"]["second_role"] = json!("decap");
            b
        },
    ] {
        let mut records = fixture();
        records.push(record("det:php", body, false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
            Error::InvalidData
        );
    }
}

#[test]
fn jose_adapter_requires_header_consistency_fields_and_registered_roles() {
    let options = json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.jose.options","target_ref":null,"values":{"algorithm":"algorithm","header":"header","header_algorithm":"alg"},"rule":null});
    let mut records = fixture();
    records.push(record("det:jose", options.clone(), false));
    KnowledgeSnapshot::from_files(package(records)).unwrap();
    for body in [
        {
            let mut b = options.clone();
            b["values"]
                .as_object_mut()
                .unwrap()
                .remove("header_algorithm");
            b
        },
        {
            let mut b = options.clone();
            b["values"]["evaluate_header"] = json!("eval");
            b
        },
        {
            let mut b = options.clone();
            b["language"] = json!("java");
            b
        },
        {
            let mut b = options.clone();
            b["key"] = json!("source.jose.execute");
            b
        },
        json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.jose.algorithm:PS256","target_ref":null,"values":{},"rule":null}),
    ] {
        let mut records = fixture();
        records.push(record("det:jose", body, false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(records)).unwrap_err(),
            Error::InvalidData
        );
    }
}

#[test]
fn catalog_editions_are_explicit_canonical_data_not_an_implicit_code_version() {
    let original = package(fixture());
    for invalid in [
        Value::Null,
        json!("2"),
        json!("02.0.0"),
        json!("v2.0.0"),
        json!("2.0.0-draft"),
    ] {
        let mut files = original.clone();
        let mut manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
        manifest["assessment_catalog_version"] = invalid;
        files.insert(
            "manifest.json".into(),
            serde_json::to_vec(&manifest).unwrap(),
        );
        assert_eq!(
            KnowledgeSnapshot::from_files(files).unwrap_err(),
            Error::InvalidData
        );
    }
    let mut files = original;
    let mut manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    manifest["assessment_catalog_version"] = json!("3.4.5");
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(files)
            .unwrap()
            .manifest()
            .assessment_catalog_version,
        "3.4.5"
    );
}

#[test]
fn filesystem_packages_load_portably_and_do_not_reload_after_capture() {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "pqc-kb-portable-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(root.clone());
    let files = package(fixture());
    for (relative, bytes) in &files {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    let snapshot = KnowledgeSnapshot::load(&root).unwrap();
    assert!(matches!(
        snapshot.identify("named", "test-alias"),
        Resolution::Known(_)
    ));
    let path = root.join("curated/detection/rules.yml");
    std::fs::write(&path, b"changed after capture").unwrap();
    assert!(matches!(
        snapshot.identify("named", "test-alias"),
        Resolution::Known(_)
    ));
    assert_eq!(
        KnowledgeSnapshot::load(&root).unwrap_err(),
        Error::DigestMismatch
    );
    std::fs::write(&path, vec![b' '; loader::FILE_LIMIT + 1]).unwrap();
    assert_eq!(
        KnowledgeSnapshot::load(&root).unwrap_err(),
        Error::ResourceLimit
    );
}

#[test]
fn package_paths_reject_platform_devices_streams_and_ambiguous_names() {
    for path in [
        "curated/NUL.yml",
        "curated/con.txt",
        "curated/LPT1",
        "curated/COM¹.txt",
        "curated/a.",
        "curated/a ",
        "curated/a:b",
        "curated/a?b",
        "curated/a\\b",
        "curated/a\nb",
    ] {
        assert_eq!(
            validation::path(path).unwrap_err(),
            Error::InvalidData,
            "{path}"
        );
    }
    for path in [
        "curated/algorithms/aes.yml",
        "upstream/cyclonedx/abc/LICENSE",
        "curated/COM10.yml",
    ] {
        validation::path(path).unwrap();
    }
}

#[test]
fn supplied_schemas_cannot_replace_the_model_validator_or_expand_recursive_programs() {
    for schema in [
        json!({"$ref":"#"}),
        json!({"allOf":[{"$ref":"#"},{"$ref":"#"}]}),
        json!(true),
        json!({"type":"array","items":true,"pattern":"(a+)+$"}),
    ] {
        let mut captured = files();
        replace(
            &mut captured,
            "schemas/records-v1.schema.json",
            serde_json::to_vec(&schema).unwrap(),
        );
        assert_eq!(
            KnowledgeSnapshot::from_files(captured).unwrap_err(),
            Error::UnsupportedCapability
        );
    }
    let mut captured = files();
    let manifest: Value = serde_json::from_slice(&captured["manifest.json"]).unwrap();
    let path = manifest["upstream"]["schema_path"]
        .as_str()
        .unwrap()
        .to_owned();
    replace(
        &mut captured,
        &path,
        serde_json::to_vec(&json!({"$ref":"#"})).unwrap(),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(captured).unwrap_err(),
        Error::UnsupportedCapability
    );
}

#[test]
fn schema_documentation_can_change_without_relaxing_properties_or_enum_data() {
    let mut captured = files();
    let path = "schemas/records-v1.schema.json";
    let mut schema: Value = serde_json::from_slice(&captured[path]).unwrap();
    schema["description"] = json!("Updated explanatory documentation, same format.");
    replace(&mut captured, path, serde_json::to_vec(&schema).unwrap());
    KnowledgeSnapshot::from_files(captured).unwrap();
    let a = json!({"type":"object","properties":{"description":{"type":"string"}}});
    let b = json!({"type":"object","properties":{"description":{"type":"number"}}});
    assert!(!validation::compatible_schema(&a, &b));
    assert!(!validation::compatible_schema(
        &json!({"enum":[{"description":"a"}]}),
        &json!({"enum":[{"description":"b"}]})
    ));
}

#[test]
fn public_source_descriptors_reject_expressions_and_unsupported_semantics() {
    for (key, language, channel, values) in [
        (
            "source.ruby.constructor:OpenSSL::Cipher:new",
            Some("ruby"),
            "source_api",
            json!({}),
        ),
        (
            "source.node.receiver:sign",
            None,
            "source_api",
            json!({"operation":"sign"}),
        ),
        (
            "source.python.alias_module:Crypto.PublicKey",
            Some("python"),
            "source_type",
            json!({"descendants":"true"}),
        ),
        (
            "source.display_api:RSA_check_key_ex",
            Some("c"),
            "source_api",
            json!({"name":"RSA_check_key_ex"}),
        ),
        (
            "source.configuration:tls_group:ffdhe6144",
            None,
            "configuration",
            json!({"name":"ffdhe6144"}),
        ),
        (
            "source.library:Example library reference",
            None,
            "source_type",
            json!({"marker":"library_ref_example"}),
        ),
    ] {
        let mut rows = fixture();
        rows.push(record("det:descriptor", json!({"kind":"detection","channel":channel,"adapter":"lookup.v1","language":language,"key":key,"target_ref":null,"values":values,"rule":null}), false));
        KnowledgeSnapshot::from_files(package(rows)).unwrap();
    }
    for (key, language, channel, values) in [
        (
            "source.ruby.constructor:OpenSSL::Cipher:eval(secret)",
            Some("ruby"),
            "source_api",
            json!({}),
        ),
        (
            "source.ruby.class:OpenSSL::Cipher",
            Some("ruby"),
            "source_api",
            json!({"execute":"true"}),
        ),
        (
            "source.node.receiver:run",
            None,
            "source_api",
            json!({"operation":"execute"}),
        ),
        (
            "source.python.alias_module:Crypto.PublicKey",
            Some("python"),
            "source_type",
            json!({"descendants":"eval"}),
        ),
        (
            "source.python.alias_module:Crypto..PublicKey",
            Some("python"),
            "source_type",
            json!({"descendants":"true"}),
        ),
        (
            "source.display_api:RSA_check_key_ex",
            Some("c"),
            "source_api",
            json!({"name":"RSA_check_key_ex(secret)"}),
        ),
        (
            "source.configuration:tls_group:ffdhe6144/DEFAULT",
            None,
            "configuration",
            json!({"name":"ffdhe6144"}),
        ),
        (
            "source.configuration:expression:provider",
            None,
            "configuration",
            json!({"name":"provider"}),
        ),
        (
            "source.library:Example library reference",
            None,
            "source_type",
            json!({"marker":"negotiated_safe"}),
        ),
        (
            "source.library:Example library reference",
            None,
            "source_type",
            json!({"marker":"library_ref_example", "installed":"true"}),
        ),
        (
            "source.c.api:SSL_CTX_set1_groups_list",
            None,
            "source_api",
            json!({"role":"configuration","configuration_kind":"eval"}),
        ),
    ] {
        let mut rows = fixture();
        rows.push(record("det:descriptor", json!({"kind":"detection","channel":channel,"adapter":"lookup.v1","language":language,"key":key,"target_ref":null,"values":values,"rule":null}), false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
            Error::InvalidData,
            "accepted {key}"
        );
    }
    let mut rows = fixture();
    rows.push(record("det:wrong-rule-key", json!({"kind":"detection","channel":"lexical","adapter":"regex.v1","language":null,"key":"OTHER_RULE","target_ref":null,"values":{},"rule":{"id":"RULE","kind":"regex","scope":"all","pattern":"RSA"}}),false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
        Error::InvalidData
    );
}

#[test]
fn c_factories_and_transfers_cannot_invent_state_roles_or_unbounded_arguments() {
    let valid = json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.c.constructor:EVP_PKEY_CTX_new_from_name","target_ref":null,"values":{"input":"selector","role":"context","index":"1","selector_kind":"evp_name"},"rule":null});
    let mut rows = fixture();
    rows.push(record("det:c-factory", valid.clone(), false));
    KnowledgeSnapshot::from_files(package(rows)).unwrap();
    for (key, values, target) in [
        (
            "source.c.constructor:factory",
            json!({"input":"execute","role":"context","index":"1","selector_kind":"evp_name"}),
            Value::Null,
        ),
        (
            "source.c.constructor:factory",
            json!({"input":"selector","role":"key","index":"1","selector_kind":"evp_name"}),
            Value::Null,
        ),
        (
            "source.c.constructor:factory",
            json!({"input":"selector","role":"oqs_sig","index":"1","selector_kind":"oqs_kem"}),
            Value::Null,
        ),
        (
            "source.c.constructor:factory",
            json!({"input":"tracked","role":"context","index":"1","required_role":"arbitrary"}),
            Value::Null,
        ),
        (
            "source.c.constructor:factory",
            json!({"input":"fixed","role":"low_level"}),
            Value::Null,
        ),
        (
            "source.c.selector:evp_name:literal:ML-KEM-768",
            json!({}),
            Value::Null,
        ),
        (
            "source.c.selector:eval:literal:ML-KEM-768",
            json!({}),
            json!("alg:test"),
        ),
        (
            "source.c.operation:operation",
            json!({"role":"context","index":"10","unknown_rule":"api"}),
            Value::Null,
        ),
        (
            "source.c.output:operation",
            json!({"indices":"1,1"}),
            Value::Null,
        ),
        (
            "source.c.output:operation",
            json!({"indices":"-1"}),
            Value::Null,
        ),
        (
            "source.c.transfer:operation",
            json!({"kind":"runtime_call","input_index":"0","output_index":"1"}),
            Value::Null,
        ),
        (
            "source.c.transfer:operation",
            json!({"kind":"generated_key","input_index":"0","output_index":"64"}),
            Value::Null,
        ),
    ] {
        let mut rows = fixture();
        let mut body = valid.clone();
        body["key"] = json!(key);
        body["values"] = values;
        body["target_ref"] = target;
        rows.push(record("det:c-factory", body, false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
            Error::InvalidData,
            "accepted {key}"
        );
    }
}

#[test]
fn localized_messages_are_date_bound_and_never_resolved_by_last_writer() {
    let message = |id, language, title| {
        record(
            id,
            json!({"kind":"message","action_id":"test.display","language":language,"fields":{"title":title},"steps":[],"references":[]}),
            false,
        )
    };
    let mut rows = fixture();
    rows.push(message("action:en", "en", "English"));
    rows.push(message("action:ja", "ja", "日本語"));
    let snapshot = KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    assert_eq!(
        snapshot
            .message_at("test.display", "ja", "2026-12-02")
            .unwrap()
            .id,
        "action:ja"
    );
    assert!(snapshot
        .message_at("test.display", "fr", "2026-12-02")
        .is_none());
    let mut draft = message("action:ja-draft", "ja", "未検証");
    draft["verification"] = json!("draft");
    rows.push(draft);
    let snapshot = KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    assert_eq!(
        snapshot
            .message_at("test.display", "ja", "2026-12-02")
            .unwrap()
            .id,
        "action:ja"
    );
    let duplicate = message("action:ja-other", "ja", "矛盾");
    rows.push(duplicate);
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows.clone())).unwrap_err(),
        Error::Conflict
    );
    rows[4]["valid_until"] = json!("2026-12-01");
    rows.last_mut().unwrap()["valid_from"] = json!("2026-12-02");
    let snapshot = KnowledgeSnapshot::from_files(package(rows)).unwrap();
    assert_eq!(
        snapshot
            .message_at("test.display", "ja", "2026-12-01")
            .unwrap()
            .id,
        "action:ja"
    );
    assert_eq!(
        snapshot
            .message_at("test.display", "ja", "2026-12-02")
            .unwrap()
            .id,
        "action:ja-other"
    );
}

#[test]
fn c_include_and_call_effect_descriptors_cannot_execute_or_read_sources() {
    for (key, channel, values, valid) in [
        (
            "source.c.include:<vendor/crypto.h>",
            "source_type",
            json!({"label":"Vendor include reference"}),
            true,
        ),
        (
            "source.c.include:HEADER_MACRO",
            "source_type",
            json!({"label":"Vendor include reference"}),
            false,
        ),
        (
            "source.c.include:<vendor/crypto.h>",
            "source_type",
            json!({"label":"Vendor", "read_file":"private.pem"}),
            false,
        ),
        (
            "source.c.call_effect:VendorSign",
            "source_api",
            json!({"effect":"preserve_bindings"}),
            true,
        ),
        (
            "source.c.call_effect:VendorSign",
            "source_api",
            json!({"effect":"execute_api"}),
            false,
        ),
    ] {
        let mut rows = fixture();
        rows.push(record("det:c-public-policy", json!({"kind":"detection","channel":channel,"adapter":"lookup.v1","language":"c","key":key,"target_ref":null,"values":values,"rule":null}), false));
        let result = KnowledgeSnapshot::from_files(package(rows));
        assert_eq!(
            result.is_ok(),
            valid,
            "unexpected descriptor validation for {key}"
        );
    }
}

#[test]
fn advice_requires_admitted_messages_and_keeps_unknown_conditions_unapplied() {
    let message = record(
        "action:advice",
        json!({"kind":"message","action_id":"fixture.advice","language":"en","fields":{"output_id":"fixture.review","title":"Review this reference","rationale":"Synthetic advice only.","priority":"planned"},"steps":[],"references":[]}),
        false,
    );
    let advice = json!({"kind":"recommendation","match_field":"source.language","match_value":"java","when":[{"operator":"version_range","field":"runtime.java.declared_version","min":"24","max_exclusive":"26"}],"order":10,"terminal":true,"action_ref":"action:advice"});
    let mut rows = fixture();
    rows.push(message.clone());
    rows.push(record("guidance:advice", advice.clone(), false));
    let snapshot = KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    let mut facts = Premises::from([("source.language".into(), "java".into())]);
    assert_eq!(
        snapshot.recommendations(&facts, "2026-12-02")[0].1,
        Applicability::Unknown
    );
    facts.insert("runtime.java.declared_version".into(), "24.7".into());
    assert_eq!(
        snapshot.recommendations(&facts, "2026-12-02")[0].1,
        Applicability::Applicable
    );
    facts.insert("runtime.java.declared_version".into(), ">=24".into());
    assert_eq!(
        snapshot.recommendations(&facts, "2026-12-02")[0].1,
        Applicability::Unknown
    );
    rows.push(record("guidance:other-terminal", advice.clone(), false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
        Error::Conflict
    );
    for (field, value) in [
        ("action_ref", json!("action:missing")),
        ("order", json!(4097)),
        ("match_field", json!("execute_script")),
    ] {
        let mut rows = fixture();
        rows.push(message.clone());
        let mut invalid = advice.clone();
        invalid[field] = value;
        rows.push(record("guidance:invalid", invalid, false));
        assert!(KnowledgeSnapshot::from_files(package(rows)).is_err());
    }
    let mut rows = fixture();
    let mut unreviewed = message;
    unreviewed["verification"] = json!("draft");
    rows.push(unreviewed);
    rows.push(record("guidance:advice", advice, false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
        Error::InvalidReference
    );
}

#[test]
fn negative_conditions_do_not_turn_missing_facts_into_negative_evidence() {
    let mut rows = fixture();
    let mut conditioned = claim(
        "claim:negative",
        "vulnerable",
        json!([{"operator":"not_equal","field":"provider","value":"excluded"}]),
    );
    rows.push(conditioned.clone());
    let snapshot = KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    assert!(matches!(
        snapshot.assessment("alg:test", "quantum", &Premises::new(), "2026-12-02"),
        Resolution::Unknown(_)
    ));
    assert!(matches!(
        snapshot.assessment(
            "alg:test",
            "quantum",
            &Premises::from([("provider".into(), "available".into())]),
            "2026-12-02"
        ),
        Resolution::Known(_)
    ));
    conditioned["id"] = json!("claim:positive");
    conditioned["body"]["when"] =
        json!([{"operator":"equal","field":"provider","value":"excluded"}]);
    conditioned["body"]["value"] = json!({"type":"text","value":"unknown"});
    rows.push(conditioned);
    KnowledgeSnapshot::from_files(package(rows)).unwrap();
}

#[test]
fn advice_flags_only_classify_bounded_public_references() {
    let body = json!({"kind":"detection","channel":"configuration","adapter":"lookup.v1","language":null,"key":"advice.flag:test","target_ref":null,"values":{"field":"finding.location","operator":"contains","case":"ascii_insensitive","value":"gateway","fact":"reference.middleware.gateway"},"rule":null});
    let mut rows = fixture();
    rows.push(record("det:flag", body.clone(), false));
    let snapshot = KnowledgeSnapshot::from_files(package(rows)).unwrap();
    assert_eq!(snapshot.advice_flags("2026-12-02").len(), 1);
    for (field, value) in [
        ("field", "read_source"),
        ("operator", "execute"),
        ("case", "evaluate"),
        ("fact", "installed.library.supported"),
    ] {
        let mut invalid = body.clone();
        invalid["values"][field] = json!(value);
        let mut rows = fixture();
        rows.push(record("det:flag", invalid, false));
        assert_eq!(
            KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
            Error::InvalidData
        );
    }
}

#[test]
fn definition_and_inventory_descriptors_require_finite_shapes_and_capabilities() {
    for (key, values, cap) in [
        (
            "source.c.definition:VendorGenerate",
            json!({"top_level":"required","binding":"required"}),
            "source-definitions.v1",
        ),
        (
            "source.c.conditional:VENDOR_KEX",
            json!({}),
            "source-definitions.v1",
        ),
        (
            "inventory.identity:named:ML-KEM-768",
            json!({"parameters":"uninterpreted"}),
            "inventory-identity.v1",
        ),
    ] {
        let body = json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":key,"target_ref":"alg:test","values":values,"rule":null});
        let mut rows = fixture();
        rows.push(record("det:projection", body.clone(), false));
        KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
        let mut without = package(rows.clone());
        let mut manifest: Value = serde_json::from_slice(&without["manifest.json"]).unwrap();
        manifest["required_capabilities"]
            .as_array_mut()
            .unwrap()
            .retain(|x| x != cap);
        without.insert(
            "manifest.json".into(),
            serde_json::to_vec(&manifest).unwrap(),
        );
        assert_eq!(
            KnowledgeSnapshot::from_files(without).unwrap_err(),
            Error::UnsupportedCapability
        );
        for (field, value) in [
            ("language", json!("java")),
            ("target_ref", Value::Null),
            ("values", json!({"execute":"arbitrary"})),
        ] {
            let mut invalid = rows.clone();
            invalid.last_mut().unwrap()["body"][field] = value;
            assert!(KnowledgeSnapshot::from_files(package(invalid)).is_err());
        }
    }
    let mut rows = fixture();
    rows.push(record("det:projection",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"inventory.identity:named:Other","target_ref":"alg:test","values":{"parameters":"uninterpreted"},"rule":null}),false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
        Error::Conflict
    );
}

#[test]
fn display_text_descriptors_are_closed_and_do_not_infer_algorithm_identity() {
    let body = json!({"kind":"detection","channel":"lexical","adapter":"lookup.v1","language":null,"key":"display.token:ED448","target_ref":null,"values":{"spelling":"Ed448"},"rule":null});
    let base = fixture();
    let empty = KnowledgeSnapshot::from_files(package(base.clone())).unwrap();
    assert!(empty.display_reference("Ed448").is_none());
    let mut rows = base;
    rows.push(record("det:display-test", body.clone(), false));
    let kb = KnowledgeSnapshot::from_files(package(rows.clone())).unwrap();
    assert_eq!(
        kb.display_reference("ed448").unwrap().id,
        "det:display-test"
    );
    assert_eq!(kb.display_reference_prefilters("// Ed448").len(), 1);
    assert!(kb.display_reference_prefilters("// Other").is_empty());
    assert!(matches!(
        kb.identify("named", "Ed448"),
        Resolution::Unknown(_)
    ));
    assert!(kb.display_reference(&"A".repeat(129)).is_none());
    assert!(kb.display_reference("Ed448()").is_none());
    for (key, value) in [
        ("language", json!("java")),
        ("target_ref", json!("alg:test")),
        (
            "rule",
            json!({"id":"X","kind":"regex","scope":"code","pattern":"X"}),
        ),
        ("message_ref", json!("action:missing")),
        ("values", json!({"spelling":"OTHER"})),
        ("values", json!({"spelling":"Ed448","execute":"code"})),
        ("key", json!("display.token:ed448")),
        ("key", json!("display.shape:arbitrary")),
    ] {
        let mut invalid = rows.clone();
        invalid.last_mut().unwrap()["body"][key] = value;
        assert!(
            KnowledgeSnapshot::from_files(package(invalid)).is_err(),
            "{key}"
        );
    }
    let mut without = package(rows);
    let mut manifest: Value = serde_json::from_slice(&without["manifest.json"]).unwrap();
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|x| x != "display-text.v1");
    without.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(without).unwrap_err(),
        Error::UnsupportedCapability
    );
}

#[test]
fn display_prefilter_registration_budget_is_enforced_before_source_scanning() {
    let mut rows = fixture();
    for n in 0..128 {
        rows.push(record(&format!("det:display-{n}"),json!({"kind":"detection","channel":"lexical","adapter":"lookup.v1","language":null,"key":format!("display.token:ALG{n}"),"target_ref":null,"values":{"spelling":format!("ALG{n}")},"rule":null}),false));
    }
    assert!(KnowledgeSnapshot::from_files(package(rows.clone())).is_ok());
    rows.push(record("det:display-over-budget",json!({"kind":"detection","channel":"lexical","adapter":"lookup.v1","language":null,"key":"display.token:EXTRA","target_ref":null,"values":{"spelling":"EXTRA"},"rule":null}),false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows)).unwrap_err(),
        Error::ResourceLimit
    );
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn cache_reuses_only_current_authenticated_complete_knowledge() {
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let mut random = [0; 16];
    getrandom::fill(&mut random).unwrap();
    let root =
        Cleanup(std::env::temp_dir().join(format!("pqc-kb-cache-package-{}", hex::encode(random))));
    let original = package(fixture());
    let first = KnowledgeSnapshot::from_files_cached(original.clone(), &root.0).unwrap();
    let entries = || {
        std::fs::read_dir(&root.0)
            .unwrap()
            .map(|p| p.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "bin"))
            .collect::<Vec<_>>()
    };
    let path = entries().pop().expect("cache published");
    let metadata = std::fs::metadata(&path).unwrap();
    let second = KnowledgeSnapshot::from_files_cached(original.clone(), &root.0).unwrap();
    let fingerprint =
        |k: &KnowledgeSnapshot| serde_json::to_value(k.records().collect::<Vec<_>>()).unwrap();
    assert_eq!(fingerprint(&first), fingerprint(&second));
    assert_eq!(first.digest(), second.digest());
    assert_eq!(
        metadata.modified().unwrap(),
        std::fs::metadata(&path).unwrap().modified().unwrap()
    );
    std::fs::write(&path, b"interrupted cache").unwrap();
    let repaired = KnowledgeSnapshot::from_files_cached(original.clone(), &root.0).unwrap();
    assert_eq!(fingerprint(&first), fingerprint(&repaired));
    assert!(crate::cache::Cache::open(&root.0)
        .unwrap()
        .read(first.digest())
        .is_some());
    let mut changed = original.clone();
    let name = "curated/detection/rules.yml";
    let bytes = changed.get_mut(name).unwrap();
    bytes.push(b' ');
    assert_eq!(
        KnowledgeSnapshot::from_files_cached(changed, &root.0).err(),
        Some(Error::DigestMismatch)
    );
    let mut missing = original.clone();
    missing.remove(name);
    assert_eq!(
        KnowledgeSnapshot::from_files_cached(missing, &root.0).err(),
        Some(Error::InvalidData)
    );
    let mut changed = original.clone();
    let bytes = String::from_utf8(changed[name].clone())
        .unwrap()
        .replace("ML-KEM-768", "ML-KEM-769");
    replace(&mut changed, name, bytes.into_bytes());
    let third = KnowledgeSnapshot::from_files_cached(changed, &root.0).unwrap();
    assert_ne!(first.digest(), third.digest());
    assert_ne!(fingerprint(&first), fingerprint(&third));
    assert_eq!(entries().len(), 2);
    std::fs::remove_file(root.0.join("key")).unwrap();
    let rotated = KnowledgeSnapshot::from_files_cached(original, &root.0).unwrap();
    assert_eq!(fingerprint(&first), fingerprint(&rotated));
}

#[path = "occurrence_tests.rs"]
mod occurrence_context;

#[test]
fn claim_precedence_is_independent_of_lookup_order() {
    use crate::model::Query;
    let kb = bundled();
    let facts = Premises::new();
    assert!(matches!(
        kb.capabilities("missing", "absent", "absent", &facts, "2026-12-01"),
        Resolution::Unknown("capability_unavailable")
    ));
    assert!(matches!(
        kb.migrations("absent", "unknown", &facts, "2026-12-01"),
        Resolution::Unknown("migration_unavailable")
    ));
    assert_eq!(
        Resolution::agreement([(1, Applicable), (1, Unknown)].into_iter()),
        Resolution::Unknown("missing_condition_premise")
    );
    use Applicability::{Applicable, NotApplicable, Unknown};
    for rows in [
        [(1, Unknown), (2, Applicable), (1, Applicable)],
        [(1, Applicable), (2, Applicable), (1, Unknown)],
    ] {
        assert_eq!(
            Resolution::agreement(rows.into_iter()),
            Resolution::Unknown("contradictory_claims")
        );
        assert_eq!(
            Resolution::candidates(rows.into_iter(), Query::Migration),
            Resolution::Unknown("missing_migration_premise")
        );
    }
    assert_eq!(
        Resolution::agreement([(1, Applicable), (1, Applicable)].into_iter()),
        Resolution::Known(1)
    );
    assert_eq!(
        Resolution::agreement([(1, NotApplicable)].into_iter()),
        Resolution::NotApplicable
    );
    assert_eq!(
        Resolution::<i32>::agreement(std::iter::empty()),
        Resolution::Unknown("knowledge_unavailable")
    );
    assert_eq!(
        Resolution::candidates(
            [(2, Applicable), (0, NotApplicable), (1, Applicable)].into_iter(),
            Query::Capability
        ),
        Resolution::Known(vec![2, 1])
    );
}
