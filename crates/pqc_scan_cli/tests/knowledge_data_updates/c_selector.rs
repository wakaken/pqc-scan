use super::*;

#[test]
fn same_executable_adds_c_selector_without_changing_parser_or_key_tracking() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let controls = root.join("controls");
    let rules = root.join("rules");
    for path in [&input, &controls, &rules] {
        std::fs::create_dir(path).unwrap();
    }
    std::fs::write(input.join("literal.c"), "void f(void) { EVP_PKEY_CTX *k = EVP_PKEY_CTX_new_from_name(NULL, \"Ed448\", NULL); EVP_PKEY_sign(k, private_input); }\n").unwrap();
    std::fs::write(input.join("alias.c"), "void f(void) { const char *algorithm = \"Ed448\"; EVP_PKEY_CTX *k = EVP_PKEY_CTX_new_from_name(NULL, algorithm, NULL); EVP_PKEY_sign(k, private_input); }\n").unwrap();
    for (file, source) in [
        ("macro.c", "#define SELECTOR \"Ed448\"\nvoid f(void) { EVP_PKEY_CTX *k = EVP_PKEY_CTX_new_from_name(NULL, SELECTOR, NULL); EVP_PKEY_sign(k, data); }\n"),
        ("unknown.c", "void f(void) { EVP_PKEY_CTX *k = EVP_PKEY_CTX_new_from_name(NULL, \"Ed448-extra\", NULL); EVP_PKEY_sign(k, data); }\n"),
        ("id.c", "void f(void) { EVP_PKEY_CTX *k = EVP_PKEY_CTX_new_from_name(NULL, Ed448, NULL); EVP_PKEY_sign(k, data); }\n"),
        ("shadow.c", "void f(void) { int EVP_PKEY_CTX_new_from_name; EVP_PKEY_CTX *k = EVP_PKEY_CTX_new_from_name(NULL, \"Ed448\", NULL); EVP_PKEY_sign(k, data); }\n"),
    ] { std::fs::write(controls.join(file), source).unwrap(); }
    std::fs::write(input.join("registered.c"), r#"void f(void) { EVP_PKEY_CTX *k = SyntheticContextFromName(NULL, "Ed448", NULL); SyntheticSign(k, private_input); }"#).unwrap();
    let generated = r#"void f(void) { EVP_PKEY_CTX *c = EVP_PKEY_CTX_new_from_name(NULL, "Ed448", NULL); EVP_PKEY *key = NULL; SyntheticGenerate(c, &key); EVP_PKEY_CTX *s = EVP_PKEY_CTX_new_from_pkey(NULL, key, NULL); SyntheticSign(s, private_input); }"#;
    std::fs::write(input.join("generated.c"), generated).unwrap();
    let unknown_effect = r#"void f(void) { EVP_PKEY_CTX *k = EVP_PKEY_CTX_new_from_name(NULL, "Ed448", NULL); SyntheticTouch(&k); SyntheticSign(k, private_input); }"#;
    std::fs::write(input.join("unknown-effect.c"), unknown_effect).unwrap();
    let pattern = r"\bEVP_PKEY_(?:CTX_new_from_name|sign)\b";
    std::fs::write(rules.join("test.yml"),serde_json::to_vec(&json!([{"id":"C_FAMILY_CRYPTO_API","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review the referenced API.","pattern":pattern,"scope":"c","description":"Synthetic selector registration test."}])).unwrap()).unwrap();
    let mut data = records();
    data.push(record("det:synthetic-c-selector-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"C_FAMILY_CRYPTO_API","target_ref":null,"values":{"file":"selector.yml","handler":"CFamilyClassical","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.5","migration_hint":"Review the referenced API.","description":"Synthetic selector registration test."},"rule":{"id":"C_FAMILY_CRYPTO_API","kind":"tree_sitter","scope":"c","pattern":pattern}}),false));
    for (id, key, target, values) in [
        (
            "factory",
            "source.c.api:EVP_PKEY_CTX_new_from_name",
            None,
            json!({"role":"context_constructor"}),
        ),
        (
            "operation",
            "source.c.api:EVP_PKEY_sign",
            None,
            json!({"role":"context_operation"}),
        ),
        (
            "normalize",
            "source.source_api:Ed448",
            Some("alg:synthetic-ed448"),
            json!({}),
        ),
    ] {
        data.push(record(&format!("det:synthetic-c-selector-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":key,"target_ref":target,"values":values,"rule":null}),false));
    }
    data.push(record("det:synthetic-c-constructor",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.c.constructor:EVP_PKEY_CTX_new_from_name","target_ref":null,"values":{"input":"selector","role":"context","index":"1","selector_kind":"evp_name"},"rule":null}),false));
    data.push(record("det:synthetic-c-sign-operation",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.c.operation:EVP_PKEY_sign","target_ref":null,"values":{"role":"context","index":"0","unknown_rule":"api"},"rule":null}),false));
    c_preserve_bindings(&mut data);
    package(&root.join("a-kb"), data.clone());
    data.push(record("det:synthetic-c-ed448-selector", json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.c.selector:evp_name:literal:Ed448","target_ref":"alg:synthetic-ed448","values":{},"rule":null}),false));
    data.push(record("det:synthetic-c-extra-factory-api",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.c.api:SyntheticContextFromName","target_ref":null,"values":{"role":"context_constructor"},"rule":null}),false));
    data.push(record("det:synthetic-c-extra-factory",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.c.constructor:SyntheticContextFromName","target_ref":null,"values":{"input":"selector","role":"context","index":"1","selector_kind":"evp_name"},"rule":null}),false));
    data.push(record("det:synthetic-c-extra-operation-api",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.c.api:SyntheticSign","target_ref":null,"values":{"role":"context_operation"},"rule":null}),false));
    data.push(record("det:synthetic-c-extra-operation",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.c.operation:SyntheticSign","target_ref":null,"values":{"role":"context","index":"0","unknown_rule":"api"},"rule":null}),false));
    for (id, key, values) in [
        (
            "generate-api",
            "source.c.api:SyntheticGenerate",
            json!({"role":"context_operation"}),
        ),
        (
            "generate-op",
            "source.c.operation:SyntheticGenerate",
            json!({"role":"context","index":"0","unknown_rule":"api"}),
        ),
        (
            "generate-transfer",
            "source.c.transfer:SyntheticGenerate",
            json!({"kind":"generated_key","input_index":"0","output_index":"1"}),
        ),
        (
            "from-key-api",
            "source.c.api:EVP_PKEY_CTX_new_from_pkey",
            json!({"role":"context_constructor"}),
        ),
        (
            "from-key-factory",
            "source.c.constructor:EVP_PKEY_CTX_new_from_pkey",
            json!({"input":"tracked","role":"context","index":"1","required_role":"key"}),
        ),
    ] {
        data.push(record(&format!("det:synthetic-c-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":key,"target_ref":null,"values":values,"rule":null}),false));
    }
    c_preserve_bindings(&mut data);
    data.push(record("det:synthetic-c-unreviewed-effect",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.c.api:SyntheticTouch","target_ref":null,"values":{"role":"registered_legacy_api"},"rule":null}),false));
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
    let known = |v: Value| {
        v["assets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["kind"] == "algorithm" && a["attributes"]["identifier"] == "Ed448")
    };
    assert!(!known(read("a-out/scan.inventory.v1.json")));
    assert!(known(read("b-out/scan.inventory.v1.json")));
    assert!(!known(read("controls-out/scan.inventory.v1.json")));
    let inventory = read("b-out/scan.inventory.v1.json");
    for file in ["literal.c", "alias.c", "registered.c"] {
        assert!(
            inventory["observations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["target"]["path"] == file
                    && o["assurance"] == "syntactic"
                    && o["usage"] == "referenced"
                    && o["asset_ids"].as_array().unwrap().len() > 1),
            "missing tracked reference in {file}"
        );
    }
    let algorithm_id = inventory["assets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["kind"] == "algorithm" && a["attributes"]["identifier"] == "Ed448")
        .unwrap()["id"]
        .clone();
    let start = generated.find("SyntheticSign").unwrap();
    assert!(
        inventory["observations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["target"]["path"] == "generated.c"
                && o["target"]["byte_start"] == start
                && o["asset_ids"].as_array().unwrap().contains(&algorithm_id)),
        "generated key role did not reach the downstream signing reference"
    );
    let start = unknown_effect.find("SyntheticSign").unwrap();
    assert!(
        inventory["observations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["target"]["path"] == "unknown-effect.c"
                && o["target"]["byte_start"] == start
                && !o["asset_ids"].as_array().unwrap().contains(&algorithm_id)),
        "API membership alone preserved a key across an unknown call effect"
    );
    assert!(read("b-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "Ed448"
            && a["algorithm"]["quantum"] == "vulnerable"));
    assert!(read("b-out/scan.knowledge.v1.json")["trace"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["id"] == "det:synthetic-c-ed448-selector"));
}

// Explicit fixture assertions about binding effects, not real library capabilities.
fn c_preserve_bindings(data: &mut Vec<Value>) {
    let additions: Vec<_> = data.iter().filter_map(|r| {
        let name = r["body"]["key"].as_str()?.strip_prefix("source.c.api:")?;
        let id = format!("det:fixture-effect-{name}");
        if data.iter().any(|r| r["id"] == id) { return None; }
        Some(record(&id, json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":format!("source.c.call_effect:{name}"),"target_ref":null,"values":{"effect":"preserve_bindings"},"rule":null}), false))
    }).collect();
    data.extend(additions);
}

#[test]
fn same_executable_does_not_lend_privacy_positions_to_cross_language_or_namespace_namesakes() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rules = root.join("rules");
    std::fs::create_dir(&input).unwrap();
    std::fs::create_dir(&rules).unwrap();
    for (file, source) in [
        (
            "php-name.c",
            r#"void f(){openssl_verify("SYNTH_PRIVACY_NAMESAKE_A",0,"SYNTH_PRIVACY_NAMESAKE_B");}"#,
        ),
        (
            "case.c",
            r#"void f(){rsa_sign("SYNTH_PRIVACY_NAMESAKE_A",0,"SYNTH_PRIVACY_NAMESAKE_B");}"#,
        ),
        (
            "namespace.cpp",
            r#"void f(){other::sign("SYNTH_PRIVACY_NAMESAKE_A",0,"SYNTH_PRIVACY_NAMESAKE_B");}"#,
        ),
    ] {
        std::fs::write(input.join(file), source).unwrap();
    }
    let pattern = "synthetic_privacy_no_pattern_match";
    let scope = "c,cpp";
    let metadata = json!({"category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.5","migration_hint":"Review the reference.","description":"Synthetic privacy boundary."});
    std::fs::write(rules.join("test.yml"), serde_json::to_vec(&json!([{
        "id":"C_FAMILY_CRYPTO_API","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,
        "migration_hint":"Review the reference.","description":"Synthetic privacy boundary.","pattern":pattern,"scope":scope
    }])).unwrap()).unwrap();
    let mut data = records();
    let mut values = metadata;
    values["file"] = "c.yml".into();
    values["handler"] = "CFamilyClassical".into();
    data.push(record("det:privacy-handler", json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"C_FAMILY_CRYPTO_API","target_ref":null,"values":values,"rule":{"id":"C_FAMILY_CRYPTO_API","kind":"tree_sitter","scope":scope,"pattern":pattern}}), false));
    package(&root.join("a-kb"), data.clone());
    for (index, name) in ["openssl_verify", "rsa_sign", "other::sign"]
        .into_iter()
        .enumerate()
    {
        for (suffix, key, values) in [
            (
                "api",
                format!("source.c.api:{name}"),
                json!({"role":"context_operation"}),
            ),
            (
                "operation",
                format!("source.c.operation:{name}"),
                json!({"role":"key","index":"0","unknown_rule":"api"}),
            ),
        ] {
            data.push(record(&format!("det:privacy-{index}-{suffix}"), json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":key,"target_ref":null,"values":values,"rule":null}), false));
        }
    }
    package(&root.join("b-kb"), data);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b"] {
        let out = root.join(format!("{variant}-out"));
        scan(&input, &root.join(format!("{variant}-kb")), &rules, &out);
        let report: Value =
            serde_json::from_slice(&std::fs::read(out.join("report.json")).unwrap()).unwrap();
        assert_eq!(
            report["findings"].as_array().unwrap().len(),
            if variant == "a" { 0 } else { 3 }
        );
        for entry in std::fs::read_dir(out).unwrap() {
            let bytes = std::fs::read(entry.unwrap().path()).unwrap();
            assert!(!String::from_utf8_lossy(&bytes).contains("SYNTH_PRIVACY_NAMESAKE_"));
        }
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}

#[test]
fn same_executable_changes_definition_identity_and_inventory_interpretation_from_data() {
    let f = Fixture::new();
    let root = &f.0;
    let input = root.join("input");
    let rules = root.join("rules");
    std::fs::create_dir(&input).unwrap();
    std::fs::create_dir(&rules).unwrap();
    std::fs::write(input.join("definition.cpp"), "int VendorGenerate(int n){return n;}\nint other::VendorGenerate(int n){return n;}\nvoid f(){VendorGenerate(1);}\n// VendorGenerate\n").unwrap();
    let pattern = r"\bVendorGenerate\b";
    std::fs::write(rules.join("test.yml"), serde_json::to_vec(&json!([{"id":"SOURCE_IMPLEMENTATION_REFERENCE","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Inspect the definition.","description":"Synthetic implementation reference.","scope":"c,cpp","pattern":pattern}])).unwrap()).unwrap();
    let mut data = records();
    data.push(record("det:synthetic-definition-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"SOURCE_IMPLEMENTATION_REFERENCE","target_ref":null,"values":{"file":"definition.yml","handler":"ImplementationReference","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.5","migration_hint":"Inspect the definition.","description":"Synthetic implementation reference."},"rule":{"id":"SOURCE_IMPLEMENTATION_REFERENCE","kind":"tree_sitter","scope":"c,cpp","pattern":pattern}}),false));
    package(&root.join("a"), data.clone());
    data.push(record("det:synthetic-definition",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.c.definition:VendorGenerate","target_ref":"alg:synthetic-ed448","values":{},"rule":null}),false));
    package(&root.join("b"), data.clone());
    data.push(record("det:synthetic-inventory",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"inventory.identity:named:Ed448","target_ref":"alg:synthetic-ed448","values":{"parameters":"uninterpreted"},"rule":null}),false));
    package(&root.join("c"), data);
    let executable = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(executable).unwrap());
    for edition in ["a", "b", "c"] {
        scan(
            &input,
            &root.join(edition),
            &rules,
            &root.join(format!("out-{edition}")),
        );
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(executable).unwrap())
    );
    let read = |edition: &str, name: &str| {
        serde_json::from_slice::<Value>(
            &std::fs::read(root.join(format!("out-{edition}/{name}"))).unwrap(),
        )
        .unwrap()
    };
    let algorithms = |v: &Value| {
        v["assets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["kind"] == "algorithm")
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(algorithms(&read("a", "scan.inventory.v1.json")).is_empty());
    let b = read("b", "scan.inventory.v1.json");
    let c = read("c", "scan.inventory.v1.json");
    let b_alg = algorithms(&b);
    let c_alg = algorithms(&c);
    assert_eq!(b_alg.len(), 1);
    assert_eq!(c_alg.len(), 1);
    assert_eq!(b_alg[0]["id"], c_alg[0]["id"]);
    assert_eq!(b_alg[0]["attributes"], c_alg[0]["attributes"]);
    assert_eq!(
        b_alg[0]["identity_basis"],
        "normalized_identifier_and_reported_parameters"
    );
    assert_eq!(
        c_alg[0]["identity_basis"],
        "identifier_only_parameters_not_fully_interpreted"
    );
    let resolved: Vec<_> = c["observations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|o| o["asset_ids"].as_array().unwrap().contains(&c_alg[0]["id"]))
        .collect();
    assert_eq!(
        resolved.len(),
        1,
        "calls,comments and foreign qualified definitions must not inherit the mapping"
    );
    assert_eq!(resolved[0]["target"]["byte_start"], 4);
    assert_eq!(resolved[0]["usage"], "referenced");
    let provenance = read("c", "scan.knowledge.v1.json");
    for id in ["det:synthetic-definition", "det:synthetic-inventory"] {
        assert!(provenance["trace"]["records"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == id));
    }
}
