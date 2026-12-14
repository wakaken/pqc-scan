use super::*;
fn rows() -> Vec<Value> {
    let mut rows = fixture();
    rows.push(record("det:occurrence-input",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.node.api:fixture","target_ref":null,"values":{"role":"reference"},"rule":null,"message_ref":null}),false));
    rows.push(record("det:occurrence",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.remediation.source.node.api:fixture","target_ref":null,"values":{"binding_ref":"det:occurrence-input","kind":"api_call_reference","library":"test","api":"Test.sign","operation":"sign","purpose":"signature"},"rule":null,"message_ref":null}),false));
    rows
}
fn guarded(rows: Vec<Value>) -> BTreeMap<String, Vec<u8>> {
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
#[test]
fn occurrence_descriptors_require_guard_and_current_exact_binding() {
    assert!(KnowledgeSnapshot::from_files(guarded(rows())).is_ok());
    assert_eq!(
        KnowledgeSnapshot::from_files(package(rows())).unwrap_err(),
        Error::UnsupportedCapability
    );
    for case in [
        "missing",
        "expired",
        "wrong",
        "unknown-key",
        "unknown-field",
        "operation",
        "purpose",
        "expression",
        "configuration-fields",
        "language",
        "unverified",
        "expired-source",
        "future-source",
        "source-adapter",
    ] {
        let mut rows = rows();
        match case {
            "missing" => {
                rows[4]["body"]["values"]["binding_ref"] = json!("det:missing");
            }
            "expired" => rows[3]["valid_until"] = json!("2020-01-01"),
            "wrong" => rows[4]["body"]["key"] = json!("source.remediation.source.node.api:other"),
            "unknown-key" => rows[4]["body"]["key"] = json!("source.remediation.unknown"),
            "unknown-field" => rows[4]["body"]["values"]["typo"] = json!("value"),
            "operation" => rows[4]["body"]["values"]["operation"] = json!("invented_operation"),
            "purpose" => rows[4]["body"]["values"]["purpose"] = json!("kem"),
            "configuration-fields" => rows[4]["body"]["values"]["format"] = json!("nginx"),
            "language" => {
                rows[3]["body"]["language"] = json!("c");
                rows[4]["body"]["language"] = json!("python");
            }
            "unverified" => rows[3]["verification"] = json!("draft"),
            "expired-source" => rows[0]["valid_until"] = json!("2020-01-01"),
            "future-source" => rows[0]["valid_from"] = json!("2030-01-01"),
            "source-adapter" => rows[3]["body"]["adapter"] = json!("identity.v1"),
            _ => rows[4]["body"]["values"]["api"] = json!("{{kb:expression}}"),
        }
        assert!(
            KnowledgeSnapshot::from_files(guarded(rows)).is_err(),
            "{case}"
        );
    }
    for (key, date) in [("valid_until", "2020-01-01"), ("valid_from", "2030-01-01")] {
        let mut rows = rows();
        rows[3][key] = json!(date);
        rows[4][key] = json!(date);
        assert!(
            KnowledgeSnapshot::from_files(guarded(rows)).is_ok(),
            "{key}"
        );
    }
    let kb = KnowledgeSnapshot::from_files(guarded(rows())).unwrap();
    assert_eq!(
        source_context_dependencies(kb.record("det:occurrence").unwrap()).collect::<Vec<_>>(),
        vec!["det:occurrence-input"]
    );
}
