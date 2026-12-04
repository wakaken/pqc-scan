use super::*;

#[test]
fn same_executable_adds_c_headers_without_claiming_linked_capability() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let controls = root.join("controls");
    let rules = root.join("rules");
    for dir in [&input, &controls, &rules] {
        std::fs::create_dir(dir).unwrap();
    }
    std::fs::write(input.join("reference.c"), "#include <synthetic/crypto.h>\n").unwrap();
    std::fs::write(
        controls.join("near.c"),
        "#include <synthetic/crypto-extra.h>\n",
    )
    .unwrap();
    std::fs::write(
        controls.join("macro.c"),
        "#define HEADER <synthetic/crypto.h>\n#include HEADER\n",
    )
    .unwrap();
    let pattern = r"\bunchanged_header_matcher\b";
    std::fs::write(rules.join("test.yml"), serde_json::to_vec(&json!([{"id":"C_FAMILY_TLS_REFERENCE","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review this include reference.","pattern":pattern,"scope":"c","description":"Synthetic include registration test."}])).unwrap()).unwrap();
    let mut data = records();
    data.push(record("det:synthetic-header-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"C_FAMILY_TLS_REFERENCE","target_ref":null,"values":{"file":"header.yml","handler":"CFamilyTls","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.5","migration_hint":"Review this include reference.","description":"Synthetic include registration test."},"rule":{"id":"C_FAMILY_TLS_REFERENCE","kind":"tree_sitter","scope":"c","pattern":pattern}}),false));
    package(&root.join("a-kb"), data.clone());
    data.push(record("det:synthetic-header",json!({"kind":"detection","channel":"source_type","adapter":"lookup.v1","language":"c","key":"source.c.include:<synthetic/crypto.h>","target_ref":null,"values":{"label":"Synthetic C header reference"},"rule":null}),false));
    data.push(record("det:synthetic-header-label",json!({"kind":"detection","channel":"source_type","adapter":"lookup.v1","language":"c","key":"source.library:Synthetic C header reference","target_ref":null,"values":{"marker":"library_ref_synthetic_header"},"rule":null}),false));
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
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    for path in ["a-out/report.json", "controls-out/report.json"] {
        assert!(read(path)["findings"].as_array().unwrap().is_empty());
    }
    let inventory = read("b-out/scan.inventory.v1.json");
    assert!(inventory["assets"]
        .as_array()
        .unwrap()
        .iter()
        .all(|a| a["kind"] != "algorithm" && a["kind"] != "dependency"));
    assert!(inventory["observations"]
        .as_array()
        .unwrap()
        .iter()
        .any(
            |o| o["evidence"]["marker_kind"] == "library_ref_synthetic_header"
                && o["assurance"] == "syntactic"
                && o["usage"] == "referenced"
        ));
    let receipt = read("b-out/scan.knowledge.v1.json");
    for id in ["det:synthetic-header", "det:synthetic-header-label"] {
        assert!(receipt["trace"]["records"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == id));
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}

#[test]
fn same_executable_adds_an_opaque_library_reference_without_a_new_rust_variant() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let controls = root.join("controls");
    let rules = root.join("rules");
    for dir in [&input, &controls, &rules] {
        std::fs::create_dir(dir).unwrap();
    }
    std::fs::write(
        input.join("reference.php"),
        r#"<?php use SyntheticVendor\CryptoBridge as Bridge; Bridge::configure($options);"#,
    )
    .unwrap();
    std::fs::write(
        controls.join("local.php"),
        r#"<?php namespace Local; class CryptoBridge {} CryptoBridge::configure($options);"#,
    )
    .unwrap();
    let pattern = r"\bunchanged_library_matcher\b";
    std::fs::write(rules.join("test.yml"),serde_json::to_vec(&json!([{"id":"PHP_CRYPTO_REFERENCE","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review this project reference.","pattern":pattern,"scope":"php","description":"Synthetic library registration test."}])).unwrap()).unwrap();
    let mut data = records();
    data.push(record("det:synthetic-library-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"PHP_CRYPTO_REFERENCE","target_ref":null,"values":{"file":"library.yml","handler":"PhpReference","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.5","migration_hint":"Review this project reference.","description":"Synthetic library registration test."},"rule":{"id":"PHP_CRYPTO_REFERENCE","kind":"tree_sitter","scope":"php","pattern":pattern}}),false));
    package(&root.join("a-kb"), data.clone());
    data.push(record("det:synthetic-library-class",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"php","key":"source.php.class:syntheticvendor\\cryptobridge","target_ref":null,"values":{"role":"reference","rule":"PHP_CRYPTO_REFERENCE","label":"Synthetic cryptographic library reference"},"rule":null}),false));
    data.push(record("det:synthetic-library-label",json!({"kind":"detection","channel":"source_type","adapter":"lookup.v1","language":"php","key":"source.library:Synthetic cryptographic library reference","target_ref":null,"values":{"marker":"library_ref_synthetic_vendor"},"rule":null}),false));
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
    assert!(read("a-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(read("controls-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    let inventory = read("b-out/scan.inventory.v1.json");
    assert!(inventory["assets"]
        .as_array()
        .unwrap()
        .iter()
        .all(|a| a["kind"] != "algorithm" && a["kind"] != "dependency"));
    assert!(inventory["observations"]
        .as_array()
        .unwrap()
        .iter()
        .any(
            |o| o["evidence"]["marker_kind"] == "library_ref_synthetic_vendor"
                && o["assurance"] == "syntactic"
                && o["usage"] == "referenced"
        ));
    assert!(std::fs::read_to_string(root.join("b-out/report.json"))
        .unwrap()
        .contains("Synthetic cryptographic library reference"));
    let receipt = read("b-out/scan.knowledge.v1.json");
    assert!(receipt["trace"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["id"] == "det:synthetic-library-label"));
}
