use super::*;

#[test]
fn same_executable_applies_rule_targets_to_nonliteral_api_references() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rules = root.join("rules");
    let changed_rules = root.join("changed-rules");
    for path in [&input, &rules, &changed_rules] {
        std::fs::create_dir(path).unwrap();
    }
    std::fs::write(input.join("config.txt"), "example.signature_api()\n").unwrap();
    let pattern = r"example\.signature_api";
    for (directory, matcher) in [
        (&rules, pattern),
        (&changed_rules, r"example\.signature_api\(\)"),
    ] {
        std::fs::write(directory.join("test.yml"), serde_json::to_vec(&json!([{
            "id":"CUSTOM_API_REFERENCE","kind":"regex","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,
            "migration_hint":"Review the referenced API.","pattern":matcher,"scope":"all","description":"Synthetic fixed API correspondence."
        }])).unwrap()).unwrap();
    }
    for (variant, target) in [("a", Value::Null), ("b", json!("alg:synthetic-ed448"))] {
        let mut data = records();
        data.push(record("det:synthetic-rule-target", json!({
            "kind":"detection","channel":"lexical","adapter":"regex.v1","language":null,"key":"CUSTOM_API_REFERENCE","target_ref":target,
            "values":{"file":"target.yml","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.5","migration_hint":"Review the referenced API.","description":"Synthetic fixed API correspondence."},
            "rule":{"id":"CUSTOM_API_REFERENCE","kind":"regex","scope":"all","pattern":pattern}
        }),false));
        package(&root.join(format!("{variant}-kb")), data);
    }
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
        &input,
        &root.join("b-kb"),
        &changed_rules,
        &root.join("changed-out"),
    );
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    let has_ed448 = |value: Value| {
        value["assessments"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["algorithm"]["identifier"] == "Ed448")
    };
    assert!(!has_ed448(read("a-out/scan.assessment.v2.json")));
    let assessment = read("b-out/scan.assessment.v2.json");
    assert!(has_ed448(assessment.clone()));
    assert!(assessment["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "Ed448"
            && a["algorithm"]["quantum"] == "vulnerable"));
    assert!(!has_ed448(read("changed-out/scan.assessment.v2.json")));
    assert_eq!(
        read("changed-out/report.json")["findings"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    for id in ["det:synthetic-rule-target", "alg:synthetic-ed448"] {
        assert!(read("b-out/scan.knowledge.v1.json")["trace"]["records"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == id));
    }
}
