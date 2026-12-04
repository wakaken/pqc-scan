use super::*;

#[test]
fn same_executable_registers_python_alias_modules_without_weakening_binding_rules() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rules = root.join("rules");
    std::fs::create_dir(&input).unwrap();
    std::fs::create_dir(&rules).unwrap();
    // Synthetic API to prove an unseen module can use the existing parser.
    for (file, source) in [
        ("accepted.py", "from syntheticcrypto.public import RSA as Key\nKey.generate()\n"),
        ("child.py", "import syntheticcrypto.public.keys as keys\nkeys.RSA.generate()\n"),
        ("untrusted.py", "from syntheticcrypto.publication import RSA as Key\nKey.generate()\n"),
        ("write.py", "from syntheticcrypto.public import RSA as Key\nKey = custom\nKey.generate()\n"),
        ("parameter.py", "from syntheticcrypto.public import RSA as Key\ndef f(Key):\n    Key.generate()\n"),
        ("wildcard.py", "from syntheticcrypto.public import RSA as Key\nfrom unrelated import *\nKey.generate()\n"),
    ] { std::fs::write(input.join(file), source).unwrap(); }
    std::fs::write(rules.join("test.yml"), serde_json::to_vec(&json!([{
        "id":"CUSTOM_ALIAS_REFERENCE","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review the referenced API.",
        "pattern":r"^syntheticcrypto\.public(?:\.keys)?\.RSA\.generate$","scope":"python","description":"Synthetic module registration; no installed capability claim."
    }])).unwrap()).unwrap();
    package(&root.join("a-kb"), records());
    let mut updated = records();
    updated.push(record("det:synthetic-python-alias-module", json!({"kind":"detection","channel":"source_type","adapter":"lookup.v1","language":"python","key":"source.python.alias_module:syntheticcrypto.public","target_ref":null,"values":{"descendants":"true"},"rule":null}),false));
    package(&root.join("b-kb"), updated);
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
    let report = read("b-out/report.json");
    let files = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["location"]["file"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        files,
        std::collections::BTreeSet::from(["accepted.py", "child.py"])
    );
    assert!(read("b-out/scan.knowledge.v1.json")["trace"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["id"] == "det:synthetic-python-alias-module"));
}
