use super::*;

fn rows(kind: &str) -> Vec<Value> {
    let mut rows = fixture();
    rows[1]["body"]["name"] = json!("Synthetic signature identity");
    rows[1]["body"]["legacy"]["identifier"] = json!("test-signature");
    rows[1]["body"]["upstream"] = Value::Null;
    rows[1]["body"]["unmapped_reason"] = json!("Synthetic contract fixture only");
    for operation in ["generate_keypair", "sign", "verify"] {
        rows.push(record(&format!("cap:recipe-{operation}"), json!({"kind":"capability","subject":"library:test","operation":operation,"algorithm_ref":"alg:test","when":[{"operator":"version_range","field":"library.version","min":"2.0","max_exclusive":"3.0"},{"operator":"equal","field":"provider","value":"required"}],"support":"supported","requirements":[]}), false));
    }
    for locale in ["en", "ja"] {
        let mut fields = json!({"title":"Synthetic contract fixture","rationale":"Not an admitted working recipe","priority":"advisory","output_id":"test.recipe","remediation.kind":kind,"remediation.cautions":"Keep keys ephemeral; verify interoperability."});
        if kind != "strategy" {
            fields["remediation.prerequisites"] =
                json!("Library {{kb:cap:recipe-sign#version_min}}; verify the provider.");
            fields["remediation.validation"] =
                json!("Use only reviewed, fixed test fixtures; never execute KB text.");
            fields["example.language"] = json!("text");
            fields["example.before"] = json!("synthetic before; not executable");
            fields["example.after"] =
                json!("synthetic after; $(not_executed) <script>not executed</script>");
            for op in ["generate_keypair", "sign", "verify"] {
                fields[format!("remediation.capability.{op}")] = json!(format!("cap:recipe-{op}"));
            }
        }
        rows.push(record(&format!("action:recipe-{locale}"), json!({"kind":"message","action_id":"test.recipe","language":locale,"fields":fields,"steps":[],"references":["https://example.invalid/fixture"]}), false));
    }
    rows
}

fn package_with_guard(rows: Vec<Value>) -> BTreeMap<String, Vec<u8>> {
    let mut files = package(rows);
    let mut manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .push(json!("remediation-guidance.v1"));
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    files
}

fn change_field(rows: &mut [Value], key: &str, value: Option<Value>) {
    for row in rows.iter_mut().filter(|r| r["body"]["kind"] == "message") {
        if let Some(value) = &value {
            row["body"]["fields"][key] = value.clone();
        } else {
            row["body"]["fields"].as_object_mut().unwrap().remove(key);
        }
    }
}

#[test]
fn remediation_data_only_contract_and_direct_dependencies() {
    for kind in ["code", "configuration", "strategy"] {
        let kb = KnowledgeSnapshot::from_files(package_with_guard(rows(kind))).unwrap();
        for locale in ["en", "ja"] {
            let msg = kb.message_at("test.recipe", locale, "2026-12-02").unwrap();
            let (rendered, used) = kb.render_message(msg, "2026-12-02").unwrap();
            let Body::Message { fields, .. } = rendered.body else {
                panic!()
            };
            if kind == "strategy" {
                assert_eq!(message_dependencies(msg).unwrap().len(), 0);
            } else {
                assert_eq!(message_dependencies(msg).unwrap().len(), 3);
                assert!(fields["remediation.prerequisites"].contains("2.0"));
                assert_eq!(
                    fields["example.after"],
                    "synthetic after; $(not_executed) <script>not executed</script>"
                );
                for id in [
                    "cap:recipe-generate_keypair",
                    "cap:recipe-sign",
                    "cap:recipe-verify",
                    "alg:test",
                    "src:test",
                ] {
                    assert!(used.contains(id), "{id}");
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
            }
        }
    }
}

#[test]
fn remediation_rejects_partial_unknown_empty_oversized_or_executable_templates() {
    let invalid = [
        ("remediation.kind", None),
        ("remediation.kind", Some(json!("automatic_fix"))),
        ("remediation.prerequisites", None),
        ("remediation.cautions", Some(json!("   "))),
        ("remediation.validation", None),
        ("remediation.validation", Some(json!("x".repeat(4097)))),
        ("remediation.validation", Some(json!("あ".repeat(1366)))),
        (
            "remediation.validation",
            Some(json!("[\"embedded array\"]")),
        ),
        ("remediation.caution", Some(json!("misspelled"))),
        ("remediation.capability.", Some(json!("cap:recipe-sign"))),
        (
            "remediation.capability.sign",
            Some(json!("{{kb:cap:recipe-sign#version_min}}")),
        ),
        ("example.before", None),
        ("example.language", Some(json!(" "))),
        (
            "example.after",
            Some(json!("{{kb:cap:recipe-sign#version_min}}")),
        ),
        ("example.command", Some(json!("unrecognized"))),
        (
            "output_id",
            Some(json!("{{kb:cap:recipe-sign#version_min}}")),
        ),
    ];
    for (key, value) in invalid {
        let mut data = rows("code");
        change_field(&mut data, key, value);
        assert!(
            KnowledgeSnapshot::from_files(package_with_guard(data)).is_err(),
            "{key}"
        );
    }
    let mut data = rows("strategy");
    change_field(&mut data, "example.after", Some(json!("disallowed")));
    assert!(KnowledgeSnapshot::from_files(package_with_guard(data)).is_err());
}

#[test]
fn remediation_requires_guard_but_old_packages_and_schema_stay_readable() {
    let mut old = files();
    let mut manifest: Value = serde_json::from_slice(&old["manifest.json"]).unwrap();
    manifest["data_version"] = json!("0.6.0");
    old.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    let legacy = KnowledgeSnapshot::from_files(old).unwrap();
    assert_eq!(legacy.manifest().data_version, "0.6.0");
    assert!(legacy.records().count() > 3000);
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows("code"))).unwrap_err(),
        Error::UnsupportedCapability
    );
    let mut files = package_with_guard(rows("code"));
    let mut manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .push(json!("remediation-guidance.v999"));
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(files).unwrap_err(),
        Error::UnsupportedCapability
    );
    // A schema without the new descriptive annotations has the same structure.
    let mut schema: Value = serde_json::from_slice(SUPPORTED_RECORD_SCHEMA).unwrap();
    fn strip(v: &mut Value) {
        if let Some(o) = v.as_object_mut() {
            o.remove("description");
            for value in o.values_mut() {
                strip(value);
            }
        } else if let Some(a) = v.as_array_mut() {
            for value in a {
                strip(value);
            }
        }
    }
    strip(&mut schema);
    let mut files = package_with_guard(rows("code"));
    replace(
        &mut files,
        "schemas/records-v1.schema.json",
        serde_json::to_vec(&schema).unwrap(),
    );
    assert!(KnowledgeSnapshot::from_files(files).is_ok());
}

#[test]
fn remediation_rejects_wrong_unadmitted_expired_or_inconsistent_operation_references() {
    for (field, value) in [
        ("verification", json!("draft")),
        ("verification", json!("rejected")),
        ("valid_until", json!("2026-12-01")),
        ("valid_from", json!("2026-12-03")),
        ("body.operation", json!("generate_keypair")),
        ("body.algorithm_ref", json!("family:missing")),
        ("body.support", json!("unsupported")),
        ("body.support", json!("unknown")),
    ] {
        let mut data = rows("code");
        let target = data
            .iter_mut()
            .find(|r| r["id"] == "cap:recipe-sign")
            .unwrap();
        if let Some(key) = field.strip_prefix("body.") {
            target["body"][key] = value;
        } else {
            target[field] = value;
        }
        assert!(
            KnowledgeSnapshot::from_files(package_with_guard(data)).is_err(),
            "{field}"
        );
    }
    for id in [
        "cap:missing",
        "alg:test",
        "src:test",
        "sensitive-synthetic-canary",
    ] {
        let mut data = rows("code");
        change_field(&mut data, "remediation.capability.sign", Some(json!(id)));
        let error = KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err();
        assert!(!error.to_string().contains(id));
    }
    let mut data = rows("code");
    let mut other = data[1].clone();
    other["id"] = json!("alg:other");
    other["body"]["legacy"]["identifier"] = json!("other");
    other["body"]["upstream"] = Value::Null;
    other["body"]["unmapped_reason"] = json!("synthetic");
    data.push(other);
    data.iter_mut()
        .find(|r| r["id"] == "cap:recipe-verify")
        .unwrap()["body"]["algorithm_ref"] = json!("alg:other");
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::Conflict
    );
    let mut data = rows("code");
    data.iter_mut()
        .find(|r| r["id"] == "cap:recipe-verify")
        .unwrap()["body"]["operation"] = json!("encapsulate");
    change_field(&mut data, "remediation.capability.verify", None);
    change_field(
        &mut data,
        "remediation.capability.encapsulate",
        Some(json!("cap:recipe-verify")),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::Conflict
    );
    let mut data = rows("code");
    data[0]["valid_until"] = json!("2026-12-01");
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::InvalidReference
    );
}

#[test]
fn remediation_locale_pairs_preserve_machine_values_and_examples() {
    for key in [
        "remediation.kind",
        "remediation.capability.sign",
        "example.after",
        "example.language",
        "output_id",
        "priority",
    ] {
        let mut data = rows("code");
        let last = data.last_mut().unwrap();
        last["body"]["fields"][key] = json!("different");
        assert!(
            KnowledgeSnapshot::from_files(package_with_guard(data)).is_err(),
            "{key}"
        );
    }
    for key in [
        "remediation.prerequisites",
        "remediation.cautions",
        "remediation.validation",
    ] {
        let mut data = rows("code");
        data.last_mut().unwrap()["body"]["fields"][key] =
            json!(if key == "remediation.prerequisites" {
                "文書上の下限は{{kb:cap:recipe-sign#version_min}}です。"
            } else {
                "日本語の説明です。"
            });
        assert!(KnowledgeSnapshot::from_files(package_with_guard(data)).is_ok());
    }
    let mut data = rows("code");
    data.pop();
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::InvalidReference
    );
    let mut data = rows("code");
    data.last_mut().unwrap()["valid_until"] = json!("2026-12-03");
    assert!(KnowledgeSnapshot::from_files(package_with_guard(data)).is_err());
    let mut data = rows("strategy");
    data.last_mut().unwrap()["body"]["fields"]
        .as_object_mut()
        .unwrap()
        .remove("remediation.cautions");
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::Conflict
    );
}

#[test]
fn remediation_direct_dependencies_expire_at_render_time_without_mutating_snapshot() {
    let mut data = rows("code");
    data.iter_mut()
        .find(|r| r["id"] == "cap:recipe-verify")
        .unwrap()["valid_until"] = json!("2026-12-02");
    let files = package_with_guard(data.clone());
    let captured = KnowledgeSnapshot::from_files(files.clone()).unwrap();
    let msg = captured
        .message_at("test.recipe", "en", "2026-12-02")
        .unwrap();
    assert!(captured.render_message(msg, "2026-12-02").is_some());
    assert!(captured.render_message(msg, "2026-12-03").is_none());
    data.iter_mut()
        .find(|r| r["id"] == "cap:recipe-sign")
        .unwrap()["body"]["when"][0]["min"] = json!("2.5");
    let updated = KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap();
    assert_ne!(captured.digest(), updated.digest());
    let render = |kb: &KnowledgeSnapshot| {
        serde_json::to_string(
            &kb.render_message(
                kb.message_at("test.recipe", "en", "2026-12-02").unwrap(),
                "2026-12-02",
            )
            .unwrap()
            .0,
        )
        .unwrap()
    };
    assert!(render(&captured).contains("Library 2.0"));
    assert!(render(&updated).contains("Library 2.5"));
    assert_eq!(files, package_with_guard(rows_with_expiry()));
}

fn rows_with_expiry() -> Vec<Value> {
    let mut data = rows("code");
    data.iter_mut()
        .find(|r| r["id"] == "cap:recipe-verify")
        .unwrap()["valid_until"] = json!("2026-12-02");
    data
}

#[test]
fn remediation_resource_limits_and_reserved_descriptor_rejection() {
    let mut data = rows("strategy");
    for i in 0..9 {
        change_field(
            &mut data,
            &format!("remediation.capability.operation_{i}"),
            Some(json!("cap:recipe-sign")),
        );
    }
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::ResourceLimit
    );
    let mut data = rows("strategy");
    for i in 0..33 {
        change_field(&mut data, &format!("extra_{i}"), Some(json!("bounded")));
    }
    assert!(KnowledgeSnapshot::from_files(package_with_guard(data)).is_err());
    for key in ["remediation.source:test", "source.remediation.api:test"] {
        let mut data = fixture();
        data.push(record("det:reserved-context", json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":key,"values":{},"target_ref":null,"rule":null}), false));
        for files in [package(data.clone()), package_with_guard(data)] {
            assert_eq!(
                KnowledgeSnapshot::from_files(files).unwrap_err(),
                Error::UnsupportedCapability
            );
        }
    }
}

#[test]
fn remediation_checks_algorithm_purpose_subject_and_conflicting_premises() {
    let mut data = rows("code");
    data.push(record("claim:recipe-purpose", json!({"kind":"assessment","subject_ref":"alg:test","property":"purpose","value":{"type":"text","value":"key_establishment"},"when":[]}), false));
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data.clone())).unwrap_err(),
        Error::Conflict
    );
    data.last_mut().unwrap()["body"]["value"]["value"] = json!("signature");
    assert!(KnowledgeSnapshot::from_files(package_with_guard(data.clone())).is_ok());
    data.last_mut().unwrap()["body"]["value"]["value"] = json!("unknown");
    assert!(KnowledgeSnapshot::from_files(package_with_guard(data)).is_ok());
    let mut data = rows("code");
    data.iter_mut()
        .find(|r| r["id"] == "cap:recipe-verify")
        .unwrap()["body"]["subject"] = json!("library:unrelated");
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::Conflict
    );
    for condition in [
        json!({"operator":"equal","field":"provider","value":"incompatible"}),
        json!({"operator":"version_range","field":"library.version","min":"3.0","max_exclusive":"4.0"}),
    ] {
        let mut data = rows("code");
        data.iter_mut()
            .find(|r| r["id"] == "cap:recipe-verify")
            .unwrap()["body"]["when"] = json!([condition]);
        assert_eq!(
            KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
            Error::Conflict
        );
    }
}

#[test]
fn remediation_message_sources_and_locale_fact_references_are_checked() {
    let mut data = rows("code");
    let mut source = data[0].clone();
    source["id"] = json!("src:message-only");
    source["valid_until"] = json!("2026-12-01");
    data.push(source);
    for row in data.iter_mut().filter(|r| r["body"]["kind"] == "message") {
        row["evidence"][0]["source_ref"] = json!("src:message-only");
    }
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::InvalidReference
    );
    let mut data = rows("strategy");
    data[0]["valid_until"] = json!("2026-12-02");
    let kb = KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap();
    let msg = kb.message_at("test.recipe", "en", "2026-12-02").unwrap();
    assert!(kb.render_message(msg, "2026-12-02").is_some());
    assert!(kb.render_message(msg, "2026-12-03").is_none());
    let mut data = rows("code");
    data[0]["body"]["authority"] = json!("local_policy");
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::InvalidReference
    );
    for text in [
        "{{kb:cap:recipe-verify#version_min}}",
        "{{kb:cap:recipe-sign#version_max_exclusive}}",
    ] {
        let mut data = rows("code");
        data.last_mut().unwrap()["body"]["fields"]["remediation.prerequisites"] = json!(text);
        assert_eq!(
            KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
            Error::Conflict
        );
    }
    let mut data = rows("code");
    for row in data.iter_mut().filter(|r| r["body"]["kind"] == "message") {
        row["body"]["references"] =
            json!(["https://example.invalid/{{kb:cap:recipe-sign#version_min}}"]);
    }
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::InvalidData
    );
}

#[test]
fn remediation_boundaries_new_operations_and_retired_records_remain_data_only() {
    let mut data = rows("code");
    change_field(
        &mut data,
        "remediation.cautions",
        Some(json!("x".repeat(4096))),
    );
    // Unknown operations have no inferred purpose. Exact operation/algorithm/
    // subject references and independent factual admission are still required.
    for i in 0..5 {
        let operation = format!("public_transfer_{i}");
        data.push(record(&format!("cap:recipe-transfer-{i}"), json!({"kind":"capability","subject":"library:test","operation":operation,"algorithm_ref":"alg:test","when":[],"support":"supported","requirements":[]}), false));
        change_field(
            &mut data,
            &format!("remediation.capability.{operation}"),
            Some(json!(format!("cap:recipe-transfer-{i}"))),
        );
    }
    let message = data
        .iter()
        .find(|r| r["body"]["kind"] == "message")
        .unwrap();
    let count = message["body"]["fields"].as_object().unwrap().len();
    for i in count..32 {
        change_field(&mut data, &format!("extra_{i}"), Some(json!("literal")));
    }
    let kb = KnowledgeSnapshot::from_files(package_with_guard(data.clone())).unwrap();
    let msg = kb.message_at("test.recipe", "en", "2026-12-02").unwrap();
    assert_eq!(message_dependencies(msg).unwrap().len(), 8);
    assert!(kb.render_message(msg, "2026-12-02").is_some());
    // Historical recipes retain evidence, while current recipes cannot borrow
    // historical capabilities whose validity has ended.
    for row in data
        .iter_mut()
        .filter(|r| ["message", "capability"].contains(&r["body"]["kind"].as_str().unwrap()))
    {
        row["valid_until"] = json!("2026-12-01");
    }
    let kb = KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap();
    assert!(kb.message_at("test.recipe", "en", "2026-12-02").is_none());
    assert!(kb
        .render_message(
            kb.message_at("test.recipe", "en", "2026-12-01").unwrap(),
            "2026-12-01"
        )
        .is_some());
}

#[test]
fn remediation_template_only_sources_and_optional_cautions_follow_contract() {
    let mut data = rows("code");
    change_field(&mut data, "remediation.cautions", None);
    assert!(KnowledgeSnapshot::from_files(package_with_guard(data)).is_ok());
    let mut data = rows("strategy");
    let mut expired = data[0].clone();
    expired["id"] = json!("src:cap-only");
    expired["valid_until"] = json!("2026-12-01");
    data.push(expired);
    data.iter_mut()
        .find(|r| r["id"] == "cap:recipe-sign")
        .unwrap()["evidence"][0]["source_ref"] = json!("src:cap-only");
    change_field(
        &mut data,
        "remediation.prerequisites",
        Some(json!("{{kb:cap:recipe-sign#version_min}}")),
    );
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap_err(),
        Error::InvalidReference
    );
    let mut data = rows("strategy");
    change_field(
        &mut data,
        "remediation.capability.sign",
        Some(json!("cap:recipe-sign")),
    );
    let mut files = package_with_guard(data);
    let mut manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|c| c != "message-capability.v1");
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    assert!(KnowledgeSnapshot::from_files(files).is_ok());
}

#[test]
fn remediation_protocol_signature_operations_cannot_borrow_kem_support() {
    for operation in [
        "tls_signature",
        "x509_signature",
        "configure_signature_algorithms",
    ] {
        let mut data = rows("strategy");
        data.push(record("claim:recipe-purpose", json!({"kind":"assessment","subject_ref":"alg:test","property":"purpose","value":{"type":"text","value":"key_establishment"},"when":[]}), false));
        data.iter_mut()
            .find(|r| r["id"] == "cap:recipe-sign")
            .unwrap()["body"]["operation"] = json!(operation);
        change_field(
            &mut data,
            &format!("remediation.capability.{operation}"),
            Some(json!("cap:recipe-sign")),
        );
        assert_eq!(
            KnowledgeSnapshot::from_files(package_with_guard(data.clone())).unwrap_err(),
            Error::Conflict
        );
        data.last_mut().unwrap()["body"]["value"]["value"] = json!("signature");
        assert!(KnowledgeSnapshot::from_files(package_with_guard(data)).is_ok());
    }
}

fn selection_rows(admitted: bool) -> (Vec<Value>, Premises) {
    let mut data = rows("code");
    let source = Premises::from([
        ("occurrence.binding".into(), "known".into()),
        ("occurrence.kind".into(), "api_call_reference".into()),
        ("occurrence.language".into(), "javascript".into()),
        ("occurrence.library".into(), "library:test".into()),
        ("occurrence.api".into(), "test.sign".into()),
        ("occurrence.operation".into(), "sign".into()),
        ("occurrence.purpose".into(), "signature".into()),
        ("occurrence.algorithm_ref".into(), "alg:old".into()),
    ]);
    if admitted {
        let mut receipt = data[0].clone();
        receipt["id"] = json!("src:execution-test");
        receipt["body"]["authority"] = json!("implementation_evidence");
        receipt["body"]["document"] = json!("Remediation execution receipt v1");
        data.push(receipt);
        // Synthetic selection contract only: this fixture does not admit a
        // working cryptographic example or execute text from the package.
        for row in data.iter_mut().filter(|r| r["body"]["kind"] == "message") {
            let message: Record = serde_json::from_value(row.clone()).unwrap();
            row["evidence"].as_array_mut().unwrap().push(json!({"source_ref":"src:execution-test","locator":"synthetic selection receipt, not real execution","scope":format!("remediation.execution.v1:{}", recipe_digest(&message).unwrap())}));
        }
    }
    let when: Vec<_> = source
        .iter()
        .map(|(k, v)| json!({"operator":"equal","field":k,"value":v}))
        .collect();
    data.push(record("guidance:recipe", json!({"kind":"recommendation","match_field":"finding.category","match_value":"CryptoAPI","when":when,"order":1,"terminal":true,"action_ref":"action:recipe-en"}), false));
    let mut facts = source;
    facts.insert("finding.category".into(), "CryptoAPI".into());
    (data, facts)
}
fn select(kb: &KnowledgeSnapshot, facts: &Premises) -> RecipeSelection {
    kb.select_recipe(
        kb.verified_at("guidance:recipe", "2026-12-02").unwrap(),
        kb.message_at("test.recipe", "en", "2026-12-02").unwrap(),
        facts,
        "2026-12-02",
    )
}
#[test]
fn remediation_selection_admission_source_identity_and_environment_are_separate() {
    let (data, mut facts) = selection_rows(true);
    let kb = KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap();
    assert_eq!(
        select(&kb, &facts).applicability,
        GuidanceApplicability::Conditional
    );
    assert_eq!(select(&kb, &facts).unresolved_conditions.len(), 6);
    facts.insert("library.version".into(), "2.0".into());
    facts.insert("provider".into(), "required".into());
    assert_eq!(
        select(&kb, &facts).applicability,
        GuidanceApplicability::Matched
    );
    for version in ["1.99", "3.0", "10.0"] {
        facts.insert("library.version".into(), version.into());
        assert_eq!(
            select(&kb, &facts).applicability,
            GuidanceApplicability::Strategy
        );
    }
    for version in ["2.0", "2.0.1", "2.99"] {
        facts.insert("library.version".into(), version.into());
        assert_eq!(
            select(&kb, &facts).applicability,
            GuidanceApplicability::Matched
        );
    }
    facts.remove("provider");
    facts.insert("library.version".into(), "1.9".into());
    assert_eq!(
        select(&kb, &facts).applicability,
        GuidanceApplicability::Strategy,
        "false beats unknown"
    );
    facts.insert("library.version".into(), "2.0".into());
    facts.insert("library.kind".into(), "conflict".into());
    assert_eq!(
        select(&kb, &facts).applicability,
        GuidanceApplicability::Strategy
    );
    facts.remove("library.kind");
    for key in [
        "occurrence.api",
        "occurrence.purpose",
        "occurrence.algorithm_ref",
        "occurrence.binding",
        "occurrence.kind",
    ] {
        let mut changed = facts.clone();
        changed.remove(key);
        assert_eq!(
            select(&kb, &changed).applicability,
            GuidanceApplicability::Strategy,
            "{key}"
        );
    }
    for kind in [
        "comment",
        "dependency_reference",
        "name_literal",
        "display_text",
        "symbol_reference",
        "unknown",
    ] {
        let mut changed = facts.clone();
        changed.insert("occurrence.kind".into(), kind.into());
        assert_eq!(
            select(&kb, &changed).applicability,
            GuidanceApplicability::Strategy
        );
    }
    let (data, facts) = selection_rows(false);
    let kb = KnowledgeSnapshot::from_files(package_with_guard(data)).unwrap();
    assert_eq!(
        select(&kb, &facts).applicability,
        GuidanceApplicability::Strategy,
        "verified flag alone is not execution admission"
    );
}
#[test]
fn remediation_selection_rejects_wrong_purpose_weak_routing_and_stale_display_binding() {
    for change in ["purpose", "negative", "digest", "legacy", "runtime"] {
        let (mut data, mut facts) = selection_rows(true);
        if change == "purpose" {
            facts.insert("occurrence.purpose".into(), "jose_signature".into());
            for row in &mut data {
                if row["body"]["kind"] == "recommendation" {
                    for c in row["body"]["when"].as_array_mut().unwrap() {
                        if c["field"] == "occurrence.purpose" {
                            c["value"] = json!("jose_signature");
                        }
                    }
                }
            }
        }
        if change == "negative" {
            for row in &mut data {
                if row["body"]["kind"] == "recommendation" {
                    row["body"]["when"]
                        .as_array_mut()
                        .unwrap()
                        .retain(|c| c["field"] != "occurrence.api");
                }
            }
        }
        if change == "digest" {
            change_field(
                &mut data,
                "example.after",
                Some(json!("changed unexecuted bytes")),
            );
        }
        if change == "legacy" {
            for row in &mut data {
                if row["body"]["kind"] == "message" {
                    row["body"]["fields"]
                        .as_object_mut()
                        .unwrap()
                        .retain(|k, _| !k.starts_with("remediation."));
                }
            }
        }
        if change == "runtime" {
            for row in &mut data {
                if row["body"]["kind"] == "capability" {
                    row["body"]["when"].as_array_mut().unwrap().push(json!({"operator":"version_range","field":"runtime.node.declared_version","min":"2.0","max_exclusive":"3.0"}));
                }
            }
            facts.insert("runtime.node.declared_version".into(), "2.0".into());
        }
        let kb = KnowledgeSnapshot::from_files(package_with_guard(data))
            .unwrap_or_else(|e| panic!("{change}: {e:?}"));
        let state = select(&kb, &facts).applicability;
        assert_eq!(
            state,
            if change == "runtime" {
                GuidanceApplicability::Conditional
            } else {
                GuidanceApplicability::Strategy
            },
            "{change}"
        );
    }
}

#[test]
fn remediation_recipe_action_identity_and_snapshot_binding_are_not_interchangeable() {
    let (data, mut facts) = selection_rows(true);
    let kb = KnowledgeSnapshot::from_files(package_with_guard(data.clone())).unwrap();
    facts.insert("library.version".into(), "2.0".into());
    facts.insert("provider".into(), "required".into());
    let recommendation = kb.verified_at("guidance:recipe", "2026-12-02").unwrap();
    let message = kb.message_at("test.recipe", "en", "2026-12-02").unwrap();
    let mut forged = message.clone();
    if let Body::Message { fields, .. } = &mut forged.body {
        fields.insert("example.after".into(), "not reviewed".into());
    }
    assert_eq!(
        kb.select_recipe(recommendation, &forged, &facts, "2026-12-02")
            .applicability,
        GuidanceApplicability::Strategy
    );
    let mut other = message.clone();
    other.id = "action:other-en".into();
    if let Body::Message { action_id, .. } = &mut other.body {
        *action_id = "test.other".into();
    }
    let mut other_ja = other.clone();
    other_ja.id = "action:other-ja".into();
    if let Body::Message { language, .. } = &mut other_ja.body {
        *language = "ja".into();
    }
    let mut rows = data;
    rows.push(serde_json::to_value(other).unwrap());
    rows.push(serde_json::to_value(other_ja).unwrap());
    assert_eq!(
        KnowledgeSnapshot::from_files(package_with_guard(rows)).unwrap_err(),
        Error::Conflict,
        "distinct recipes cannot collapse under output_id"
    );
}

#[test]
fn remediation_configuration_selection_keeps_roles_and_protocol_purpose_disjoint() {
    let (mut rows, mut facts) = selection_rows(true);
    facts.insert("occurrence.kind".into(), "configuration_directive".into());
    facts.insert("occurrence.operation".into(), "configure_groups".into());
    facts.insert("occurrence.purpose".into(), "tls_key_agreement".into());
    for (k, v) in [
        ("format", "test_format"),
        ("directive", "groups"),
        ("role", "client"),
    ] {
        facts.insert(format!("occurrence.{k}"), v.into());
    }
    let when: Vec<_> = facts
        .iter()
        .filter(|(k, _)| k.starts_with("occurrence."))
        .map(|(k, v)| json!({"operator":"equal","field":k,"value":v}))
        .collect();
    for row in &mut rows {
        if row["body"]["kind"] == "recommendation" {
            row["body"]["when"] = json!(when);
        }
        if row["body"]["kind"] == "capability" {
            row["body"]["operation"] = json!("configure_groups");
        }
        if row["body"]["kind"] == "message" {
            let f = row["body"]["fields"].as_object_mut().unwrap();
            f.insert("remediation.kind".into(), json!("configuration"));
            f.retain(|k, _| !k.starts_with("remediation.capability."));
            f.insert(
                "remediation.capability.configure_groups".into(),
                json!("cap:recipe-sign"),
            );
            let record: Record = serde_json::from_value(row.clone()).unwrap();
            row["evidence"].as_array_mut().unwrap().retain(|e| {
                !e["scope"]
                    .as_str()
                    .unwrap()
                    .starts_with("remediation.execution.")
            });
            row["evidence"].as_array_mut().unwrap().push(json!({"source_ref":"src:execution-test","locator":"synthetic config selection only","scope":format!("remediation.execution.v1:{}",recipe_digest(&record).unwrap())}));
        }
    }
    let kb = KnowledgeSnapshot::from_files(package_with_guard(rows)).unwrap();
    assert_eq!(
        select(&kb, &facts).applicability,
        GuidanceApplicability::Conditional
    );
    for (key, value) in [
        ("occurrence.role", "server"),
        ("occurrence.purpose", "ssh_key_agreement"),
        ("occurrence.purpose", "certificate_signature"),
        ("occurrence.directive", "unknown"),
    ] {
        let mut wrong = facts.clone();
        wrong.insert(key.into(), value.into());
        assert_eq!(
            select(&kb, &wrong).applicability,
            GuidanceApplicability::Strategy
        );
    }
    facts.insert("library.version".into(), "2.0".into());
    facts.insert("provider".into(), "required".into());
    assert_eq!(
        select(&kb, &facts).applicability,
        GuidanceApplicability::Matched
    );
    let mut bounded = facts.clone();
    for index in 0..64 - bounded.len() {
        bounded.insert(format!("filler{index}"), "value".into());
    }
    assert_eq!(bounded.len(), 64);
    assert_eq!(
        select(&kb, &bounded).applicability,
        GuidanceApplicability::Matched
    );
    bounded.insert("overflow".into(), "value".into());
    assert_eq!(
        select(&kb, &bounded).applicability,
        GuidanceApplicability::Strategy
    );
}

#[test]
fn remediation_selection_never_interchanges_operation_classes_or_accepts_unknown_operations() {
    for purpose in [
        "encryption",
        "kem",
        "tls_authentication",
        "certificate_signature",
        "jose_signature",
        "ssh_key_agreement",
    ] {
        let (mut rows, mut facts) = selection_rows(true);
        facts.insert("occurrence.purpose".into(), purpose.into());
        for r in &mut rows {
            if r["body"]["kind"] == "recommendation" {
                for c in r["body"]["when"].as_array_mut().unwrap() {
                    if c["field"] == "occurrence.purpose" {
                        c["value"] = json!(purpose);
                    }
                }
            }
        }
        let kb = KnowledgeSnapshot::from_files(package_with_guard(rows)).unwrap();
        assert_eq!(
            select(&kb, &facts).applicability,
            GuidanceApplicability::Strategy,
            "{purpose}"
        );
    }
    let (mut rows, facts) = selection_rows(true);
    for r in &mut rows {
        if r["id"] == "cap:recipe-generate_keypair" {
            r["body"]["operation"] = json!("unknown_operation");
        }
        if r["body"]["kind"] == "message" {
            let f = r["body"]["fields"].as_object_mut().unwrap();
            let v = f.remove("remediation.capability.generate_keypair").unwrap();
            f.insert("remediation.capability.unknown_operation".into(), v);
            let message: Record = serde_json::from_value(r.clone()).unwrap();
            r["evidence"].as_array_mut().unwrap().retain(|e| {
                !e["scope"]
                    .as_str()
                    .unwrap()
                    .starts_with("remediation.execution.")
            });
            r["evidence"].as_array_mut().unwrap().push(json!({"source_ref":"src:execution-test","locator":"synthetic unknown-operation contract","scope":format!("remediation.execution.v1:{}",recipe_digest(&message).unwrap())}));
        }
    }
    let kb = KnowledgeSnapshot::from_files(package_with_guard(rows)).unwrap();
    assert_eq!(
        select(&kb, &facts).applicability,
        GuidanceApplicability::Strategy
    );
}

#[test]
fn remediation_execution_receipts_use_publishable_implementation_evidence_not_api_sources() {
    for (authority, document, expected) in [
        (
            "synthetic_fixture",
            "Remediation execution receipt v1",
            GuidanceApplicability::Strategy,
        ),
        (
            "implementation_evidence",
            "Remediation execution receipt v1",
            GuidanceApplicability::Conditional,
        ),
        (
            "implementation_evidence",
            "ordinary implementation source",
            GuidanceApplicability::Strategy,
        ),
        (
            "primary",
            "official API specification",
            GuidanceApplicability::Strategy,
        ),
    ] {
        let (mut rows, facts) = selection_rows(true);
        // Keep independent capability factual evidence on its primary Source;
        // the execution receipt is a separately bound implementation Source.
        let mut receipt = rows[0].clone();
        receipt["id"] = json!("src:receipt");
        receipt["body"]["authority"] = json!(authority);
        receipt["body"]["document"] = json!(document);
        rows.push(receipt);
        for r in &mut rows {
            if r["body"]["kind"] == "message" {
                for e in r["evidence"].as_array_mut().unwrap() {
                    if e["scope"]
                        .as_str()
                        .unwrap()
                        .starts_with("remediation.execution.")
                    {
                        e["source_ref"] = json!("src:receipt");
                    }
                }
            }
        }
        let kb = KnowledgeSnapshot::from_files(package_with_guard(rows)).unwrap();
        assert_eq!(
            select(&kb, &facts).applicability,
            expected,
            "{authority}/{document}"
        );
    }
}

#[test]
fn remediation_selection_rechecks_full_dependency_dates_at_query_time() {
    for expired in [
        "src:execution-test",
        "src:test",
        "alg:test",
        "cap:recipe-sign",
    ] {
        let (mut rows, mut facts) = selection_rows(true);
        rows.iter_mut().find(|r| r["id"] == expired).unwrap()["valid_until"] = json!("2026-12-03");
        let kb = KnowledgeSnapshot::from_files(package_with_guard(rows)).unwrap();
        facts.insert("library.version".into(), "2.0".into());
        facts.insert("provider".into(), "required".into());
        assert_eq!(
            select(&kb, &facts).applicability,
            GuidanceApplicability::Matched
        );
        let date = "2026-12-04";
        let r = kb.verified_at("guidance:recipe", date).unwrap();
        let m = kb.message_at("test.recipe", "en", date).unwrap();
        assert_eq!(
            kb.select_recipe(r, m, &facts, date).applicability,
            GuidanceApplicability::Strategy,
            "{expired}"
        );
    }
}

#[test]
fn remediation_ssh_kex_selects_both_roles_without_borrowing_tls_or_signature_support() {
    for role in ["client", "server"] {
        let (mut rows, mut facts) = selection_rows(false);
        for (key, value) in [
            ("kind", "configuration_directive"),
            ("library", "openssh"),
            ("format", "openssh"),
            ("directive", "KexAlgorithms"),
            ("role", role),
            ("operation", "configure_ssh_kex"),
            ("purpose", "ssh_key_agreement"),
        ] {
            facts.insert(format!("occurrence.{key}"), value.into());
        }
        let mut receipt = rows[0].clone();
        receipt["id"] = json!("src:ssh-receipt-test");
        receipt["body"]["authority"] = json!("implementation_evidence");
        receipt["body"]["document"] = json!("Remediation execution receipt v1");
        rows.push(receipt);
        let when: Vec<_> = facts
            .iter()
            .filter(|(k, _)| k.starts_with("occurrence."))
            .map(|(k, v)| json!({"operator":"equal","field":k,"value":v}))
            .collect();
        for row in &mut rows {
            if row["body"]["kind"] == "recommendation" {
                row["body"]["when"] = json!(when);
            }
            if row["id"] == "cap:recipe-sign" {
                row["body"]["operation"] = json!("configure_ssh_kex");
            }
            if row["body"]["kind"] == "message" {
                let f = row["body"]["fields"].as_object_mut().unwrap();
                f.insert("remediation.kind".into(), json!("configuration"));
                f.retain(|k, _| !k.starts_with("remediation.capability."));
                f.insert(
                    "remediation.capability.configure_ssh_kex".into(),
                    json!("cap:recipe-sign"),
                );
                let message: Record = serde_json::from_value(row.clone()).unwrap();
                row["evidence"].as_array_mut().unwrap().push(json!({"source_ref":"src:ssh-receipt-test","locator":"synthetic SSH role selection only; no C12 admission","scope":format!("remediation.execution.v1:{}",recipe_digest(&message).unwrap())}));
            }
        }
        let kb = KnowledgeSnapshot::from_files(package_with_guard(rows.clone())).unwrap();
        assert_eq!(
            select(&kb, &facts).applicability,
            GuidanceApplicability::Conditional,
            "{role}"
        );
        facts.insert("library.version".into(), "2.0".into());
        facts.insert("provider".into(), "required".into());
        assert_eq!(
            select(&kb, &facts).applicability,
            GuidanceApplicability::Matched
        );
        let mut wrong = facts.clone();
        wrong.insert(
            "occurrence.role".into(),
            if role == "client" { "server" } else { "client" }.into(),
        );
        assert_eq!(
            select(&kb, &wrong).applicability,
            GuidanceApplicability::Strategy
        );
        for (target_op, target_purpose) in [
            ("configure_groups", "tls_key_agreement"),
            ("sign", "signature"),
        ] {
            let mut wrong = rows.clone();
            for r in &mut wrong {
                if r["id"] == "cap:recipe-sign" {
                    r["body"]["operation"] = json!(target_op);
                }
                if r["body"]["kind"] == "message" {
                    let f = r["body"]["fields"].as_object_mut().unwrap();
                    f.remove("remediation.capability.configure_ssh_kex");
                    f.insert(
                        format!("remediation.capability.{target_op}"),
                        json!("cap:recipe-sign"),
                    );
                    let message: Record = serde_json::from_value(r.clone()).unwrap();
                    r["evidence"].as_array_mut().unwrap().retain(|e| {
                        !e["scope"]
                            .as_str()
                            .unwrap()
                            .starts_with("remediation.execution.")
                    });
                    r["evidence"].as_array_mut().unwrap().push(json!({"source_ref":"src:ssh-receipt-test","locator":"synthetic wrong protocol purpose","scope":format!("remediation.execution.v1:{}",recipe_digest(&message).unwrap())}));
                }
            }
            let kb = KnowledgeSnapshot::from_files(package_with_guard(wrong)).unwrap();
            assert_eq!(
                select(&kb, &facts).applicability,
                GuidanceApplicability::Strategy,
                "SSH cannot use {target_purpose}"
            );
        }
    }
}

#[test]
fn remediation_related_scoped_conflicts_cannot_be_downgraded_to_unknown_deployment() {
    let (rows, facts) = selection_rows(true);
    let kb = KnowledgeSnapshot::from_files(package_with_guard(rows)).unwrap();
    assert_eq!(
        select(&kb, &facts).applicability,
        GuidanceApplicability::Conditional
    );
    for key in [
        "project.library.library:test.kind",
        "project.runtime.node.kind",
    ] {
        for state in [
            "missing",
            "constraint_or_unresolved",
            "exact_declaration",
            "conflict",
        ] {
            let mut context = facts.clone();
            context.insert(key.into(), state.into());
            assert_eq!(
                select(&kb, &context).applicability,
                if state == "conflict" {
                    GuidanceApplicability::Strategy
                } else {
                    GuidanceApplicability::Conditional
                },
                "{key}={state}"
            );
        }
    }
}
