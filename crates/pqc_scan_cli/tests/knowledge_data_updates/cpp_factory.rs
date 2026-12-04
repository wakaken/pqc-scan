use super::*;

#[test]
fn same_executable_registers_cpp_factory_and_keeps_namespace_redefinitions_unknown() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let controls = root.join("controls");
    let rules = root.join("rules");
    for path in [&input, &controls, &rules] {
        std::fs::create_dir(path).unwrap();
    }
    // The API is synthetic. Only the existing bounded constructor/receiver
    // analysis is exercised; no claim about a real installed library is made.
    std::fs::write(
        input.join("reference.cpp"),
        r#"void f() { pqcfixture::Signer signer("Ed448"); signer.sign(private_input); }"#,
    )
    .unwrap();
    std::fs::write(
        input.join("allocation.cpp"),
        r#"void f() { auto *signer = new pqcfixture::Signer("Ed448"); }"#,
    )
    .unwrap();
    for (file, source) in [
        (
            "redefined.cpp",
            r#"namespace pqcfixture { class Signer {}; } void f() { pqcfixture::Signer signer("Ed448"); signer.sign(data); }"#,
        ),
        (
            "aliased.cpp",
            r#"namespace pqcfixture = custom; void f() { pqcfixture::Signer signer("Ed448"); signer.sign(data); }"#,
        ),
        (
            "parameter.cpp",
            r#"void f(int pqcfixture) { pqcfixture::Signer signer("Ed448"); signer.sign(data); }"#,
        ),
    ] {
        std::fs::write(controls.join(file), source).unwrap();
    }
    let pattern = r"\bunchanged_synthetic_matcher\b";
    std::fs::write(rules.join("test.yml"),serde_json::to_vec(&json!([{"id":"C_FAMILY_CRYPTO_API","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review the source reference.","pattern":pattern,"scope":"cpp","description":"Synthetic C++ descriptor registration."}])).unwrap()).unwrap();
    let mut data = records();
    data.push(record("det:synthetic-cpp-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"C_FAMILY_CRYPTO_API","target_ref":null,"values":{"file":"cpp.yml","handler":"CFamilyClassical","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.5","migration_hint":"Review the source reference.","description":"Synthetic C++ descriptor registration."},"rule":{"id":"C_FAMILY_CRYPTO_API","kind":"tree_sitter","scope":"cpp","pattern":pattern}}),false));
    data.push(record("det:synthetic-cpp-normalize",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"cpp","key":"source.source_api:Ed448","target_ref":"alg:synthetic-ed448","values":{},"rule":null}),false));
    package(&root.join("a-kb"), data.clone());
    for (id, key, target, values) in [
        (
            "factory",
            "source.c.constructor:pqcfixture::Signer",
            None,
            json!({"input":"selector","role":"cpp_sig","index":"0","selector_kind":"oqs_sig"}),
        ),
        (
            "selector",
            "source.c.selector:oqs_sig:literal:Ed448",
            Some("alg:synthetic-ed448"),
            json!({}),
        ),
        (
            "receiver",
            "source.cpp.operation:signature:sign",
            None,
            json!({}),
        ),
    ] {
        data.push(record(&format!("det:synthetic-cpp-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"cpp","key":key,"target_ref":target,"values":values,"rule":null}),false));
    }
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
    assert!(read("controls-out/scan.inventory.v1.json")["assets"]
        .as_array()
        .unwrap()
        .iter()
        .all(|a| a["kind"] != "algorithm"));
    let report = read("b-out/report.json");
    assert!(report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["location"]["file"] == "reference.cpp"
            && f["evidence"]["metadata"]["source_resolution"] == "bounded_cpp_receiver"));
    assert!(report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["location"]["file"] == "allocation.cpp"));
    assert!(read("b-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "Ed448"
            && a["algorithm"]["quantum"] == "vulnerable"));
    let receipt = read("b-out/scan.knowledge.v1.json");
    for id in ["factory", "selector", "receiver"] {
        assert!(receipt["trace"]["records"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == format!("det:synthetic-cpp-{id}")));
    }
}
