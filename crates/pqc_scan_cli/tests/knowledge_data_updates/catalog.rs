use super::*;

#[test]
fn same_executable_records_the_data_catalog_edition_without_changing_model_or_assets() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("Example.java"),"import java.security.Signature; class Example { void request() throws Exception { Signature.getInstance(\"Ed448\"); } }\n").unwrap();
    let rule_dir = root.join("rules");
    rules(&rule_dir, true);
    package(&root.join("a-kb"), records());
    package_edition(&root.join("b-kb"), records(), Some("3.4.5"));
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let before = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b"] {
        scan(
            &input,
            &root.join(format!("{variant}-kb")),
            &rule_dir,
            &root.join(format!("{variant}-out")),
        );
    }
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    let a = read("a-out/scan.assessment.v2.json");
    let b = read("b-out/scan.assessment.v2.json");
    assert_eq!(a["schema_version"], 2);
    assert_eq!(b["schema_version"], 2);
    assert_eq!(a["catalog_version"], "2.0.0");
    assert_eq!(b["catalog_version"], "3.4.5");
    assert_eq!(a["knowledge"]["catalog_version"], a["catalog_version"]);
    assert_eq!(b["knowledge"]["catalog_version"], b["catalog_version"]);
    assert_ne!(a["knowledge"]["sha256"], b["knowledge"]["sha256"]);
    assert_eq!(a["profile"], b["profile"]);
    let aa = a["assessments"].as_array().unwrap();
    let bb = b["assessments"].as_array().unwrap();
    assert!(!aa.is_empty());
    assert_eq!(aa.len(), bb.len());
    for (a, b) in aa.iter().zip(bb) {
        assert_eq!(a["asset_id"], b["asset_id"]);
        assert_eq!(a["algorithm"], b["algorithm"]);
        assert_ne!(a["id"], b["id"]);
    }
    let receipt = read("b-out/scan.knowledge.v1.json");
    assert_eq!(receipt["evaluation"]["catalog_version"], "3.4.5");
    for (schema, value) in [
        ("assessment-v2.schema.json", b),
        ("knowledge-v1.schema.json", receipt),
    ] {
        let schema: Value = serde_json::from_slice(
            &std::fs::read(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../schemas")
                    .join(schema),
            )
            .unwrap(),
        )
        .unwrap();
        assert!(jsonschema::validator_for(&schema).unwrap().is_valid(&value));
    }
}
