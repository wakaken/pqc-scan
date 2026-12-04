use super::*;

#[test]
fn same_executable_uses_cmake_alias_data_and_rejects_invalid_names() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rules = root.join("rules");
    std::fs::create_dir(&input).unwrap();
    std::fs::create_dir(&rules).unwrap();
    std::fs::write(
        input.join("CMakeLists.txt"),
        "target_link_libraries(app PRIVATE FixtureCrypto::Core)\n",
    )
    .unwrap();
    std::fs::write(rules.join("test.yml"), serde_json::to_vec(&json!([{"id":"DEP_FIXTURE","kind":"dependency","scope":"manifest","pattern":"fixture-crypto","category":"Dependency","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review the declared dependency."}])).unwrap()).unwrap();
    let base = records();
    package(&root.join("a-kb"), base.clone());
    for (variant, name) in [("b", "fixture-crypto"), ("invalid", "invalid::dependency")] {
        let mut rows = base.clone();
        rows.push(record("det:fixture-cmake-alias",json!({"kind":"detection","channel":"dependency","adapter":"lookup.v1","language":null,"key":"dependency.cmake.alias:fixturecrypto::core","target_ref":null,"values":{"name":name},"rule":null}),false));
        package(&root.join(format!("{variant}-kb")), rows);
    }
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b", "invalid"] {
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
            usize::from(variant == "b")
        );
        if variant == "b" {
            let receipt: Value = serde_json::from_slice(
                &std::fs::read(root.join("b-out/scan.knowledge.v1.json")).unwrap(),
            )
            .unwrap();
            assert!(receipt["trace"]["records"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["id"] == "det:fixture-cmake-alias"));
        }
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}
