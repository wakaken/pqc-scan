use super::*;

#[test]
fn same_executable_registers_java_parameter_constructor_spelling() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rules = root.join("rules");
    std::fs::create_dir(&input).unwrap();
    std::fs::create_dir(&rules).unwrap();
    std::fs::write(
        input.join("Use.java"),
        "class Use { Object value = new FixtureSpec(1024, exponent); }\n",
    )
    .unwrap();
    std::fs::write(rules.join("test.yml"),serde_json::to_vec(&json!([{"id":"TS_RSA_KEY_SIZE_LITERAL","kind":"tree_sitter","scope":"java","pattern":"FixtureSpec\\(1024","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review the parameter reference."}])).unwrap()).unwrap();
    let mut rows = records();
    package(&root.join("a-kb"), rows.clone());
    rows.push(record("det:fixture-java-constructor",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"java","key":"source.java.parameter_constructor:FixtureSpec","target_ref":null,"values":{},"rule":null}),false));
    package(&root.join("b-kb"), rows.clone());
    let descriptor = rows
        .iter_mut()
        .find(|r| r["id"] == "det:fixture-java-constructor")
        .unwrap();
    descriptor["body"]["language"] = json!("php");
    package(&root.join("wrong-language-kb"), rows.clone());
    rows.iter_mut()
        .find(|r| r["id"] == "det:fixture-java-constructor")
        .unwrap()["body"]["language"] = Value::Null;
    package(&root.join("neutral-kb"), rows);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b", "wrong-language", "neutral"] {
        scan(
            &input,
            &root.join(format!("{variant}-kb")),
            &rules,
            &root.join(format!("{variant}-out")),
        );
        let report: Value = serde_json::from_slice(
            &std::fs::read(root.join(format!("{variant}-out/report.json"))).unwrap(),
        )
        .unwrap();
        assert_eq!(
            report["findings"].as_array().unwrap().len(),
            usize::from(matches!(variant, "b" | "neutral"))
        );
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}
