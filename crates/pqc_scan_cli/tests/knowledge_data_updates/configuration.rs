use super::*;

#[test]
fn same_executable_registers_public_configuration_without_claiming_negotiation() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let controls = root.join("controls");
    let rules = root.join("rules");
    for dir in [&input, &controls, &rules] {
        std::fs::create_dir(dir).unwrap();
    }
    std::fs::write(
        input.join("groups.c"),
        "void configure(void) { SSL_CTX_set1_groups_list(ctx, \"ffdhe6144\"); }\n",
    )
    .unwrap();
    // Unknown lists and richer OpenSSL syntax require parser support, rather
    // than dropping members or interpreting them as successful negotiation.
    for (file, value) in [
        ("unknown.c", "ffdhe6144:UnknownGroup"),
        ("syntax.c", "*ffdhe6144"),
        ("tuple.c", "ffdhe6144/X25519"),
    ] {
        std::fs::write(
            controls.join(file),
            format!("void configure(void) {{ SSL_CTX_set1_groups_list(ctx, \"{value}\"); }}\n"),
        )
        .unwrap();
    }
    let pattern = r"\bSSL_CTX_set1_groups_list\b";
    std::fs::write(rules.join("test.yml"), serde_json::to_vec(&json!([{
        "id":"C_FAMILY_CRYPTO_API","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,
        "migration_hint":"Review the public configuration.","pattern":pattern,"scope":"c","description":"Synthetic group configuration registration."
    }])).unwrap()).unwrap();
    let mut data = records();
    data.push(record("det:synthetic-config-handler", json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"C_FAMILY_CRYPTO_API","target_ref":null,
        "values":{"file":"groups.yml","handler":"CFamilyClassical","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.5","migration_hint":"Review the public configuration.","description":"Synthetic group configuration registration."},
        "rule":{"id":"C_FAMILY_CRYPTO_API","kind":"tree_sitter","scope":"c","pattern":pattern}}),false));
    data.push(record("det:synthetic-config-api", json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.c.api:SSL_CTX_set1_groups_list","target_ref":null,"values":{"role":"configuration","configuration_kind":"tls_group"},"rule":null}),false));
    package(&root.join("a-kb"), data.clone());
    data.push(record("det:synthetic-config-group", json!({"kind":"detection","channel":"configuration","adapter":"lookup.v1","language":"c","key":"source.configuration:tls_group:ffdhe6144","target_ref":null,"values":{"name":"ffdhe6144"},"rule":null}),false));
    package(&root.join("b-kb"), data);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b"] {
        scan(
            &input,
            &root.join(format!("{variant}-kb")),
            &rules,
            &root.join(format!("{variant}-out")),
        );
    }
    scan(
        &controls,
        &root.join("b-kb"),
        &rules,
        &root.join("controls-out"),
    );
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    let marker = "source_tls_group_ref:ffdhe6144";
    assert!(!read("a-out/scan.inventory.v1.json")["observations"]
        .as_array()
        .unwrap()
        .iter()
        .any(|o| o["evidence"]["marker_kind"] == marker));
    let inventory = read("b-out/scan.inventory.v1.json");
    assert!(inventory["observations"]
        .as_array()
        .unwrap()
        .iter()
        .any(|o| o["evidence"]["marker_kind"] == marker
            && o["assurance"] == "syntactic"
            && o["usage"] == "referenced"));
    assert!(inventory["assets"]
        .as_array()
        .unwrap()
        .iter()
        .all(|a| a["kind"] != "algorithm"));
    assert!(read("controls-out/scan.inventory.v1.json")["observations"]
        .as_array()
        .unwrap()
        .iter()
        .all(|o| o["evidence"]["marker_kind"]
            .as_str()
            .is_none_or(|m| !m.starts_with("source_tls_group_ref:"))));
    assert!(read("b-out/scan.knowledge.v1.json")["trace"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["id"] == "det:synthetic-config-group"));
}
