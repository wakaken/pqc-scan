use super::*;

#[test]
fn same_executable_protects_extra_and_named_slots_of_a_registered_public_key_import() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rules = root.join("rules");
    for path in [&input, &rules] {
        std::fs::create_dir(path).unwrap();
    }
    for (file, expression) in [
        (
            "ordinary.php",
            r#"VK::fromBytes("PUBLIC_STATIC_IMPORT_SLOT")"#,
        ),
        (
            "extra.php",
            r#"VK::fromBytes("PUBLIC_STATIC_IMPORT_SLOT", "PQC_KB_IMPORT_EXTRA_PRIVATE")"#,
        ),
        (
            "named.php",
            r#"VK::fromBytes(extra:"PQC_KB_IMPORT_NAMED_PRIVATE")"#,
        ),
        (
            "mixed.php",
            r#"VK::fromBytes(bytes:"PQC_KB_IMPORT_NAMED_BYTES_PRIVATE", extra:"PQC_KB_IMPORT_NAMED_EXTRA_PRIVATE")"#,
        ),
    ] {
        std::fs::write(
            input.join(file),
            format!("<?php use Fixture\\PublicKey as VK; $key={expression};\n"),
        )
        .unwrap();
    }
    let pattern = r"\bfromBytes\b";
    std::fs::write(rules.join("test.yml"), serde_json::to_vec(&json!([{
        "id":"PHP_PQC_API","kind":"tree_sitter","category":"PQC","severity":"info",
        "risk":"quantum-uncertain","confidence":0.8,"migration_hint":"Review the imported public key.",
        "pattern":pattern,"scope":"php","description":"Synthetic public-key import boundary."
    }])).unwrap()).unwrap();
    let mut data = records();
    data.push(record("det:public-import-handler", json!({"kind":"detection","channel":"source_api",
        "adapter":"source-facts.v1","language":null,"key":"PHP_PQC_API","target_ref":null,
        "values":{"file":"php.yml","handler":"PhpPqc","category":"PQC","severity":"info",
            "risk":"quantum-uncertain","confidence":"0.8","migration_hint":"Review the imported public key.",
            "description":"Synthetic public-key import boundary."},
        "rule":{"id":"PHP_PQC_API","kind":"tree_sitter","scope":"php","pattern":pattern}}), false));
    package(&root.join("a-kb"), data.clone());
    for (id, key, target, values) in [
        (
            "class",
            r"source.php.class:fixture\publickey",
            Some("alg:synthetic-ed448"),
            json!({"role":"verify","rule":"PHP_PQC_API","label":"Synthetic public key import"}),
        ),
        (
            "method",
            r"source.php.static:fixture\publickey::frombytes",
            None,
            json!({"operation":"import"}),
        ),
        (
            "normalization",
            "source.source_api:Ed448",
            Some("alg:synthetic-ed448"),
            json!({}),
        ),
    ] {
        data.push(record(&format!("det:public-import-{id}"), json!({"kind":"detection","channel":"source_api",
            "adapter":"lookup.v1","language":"php","key":key,"target_ref":target,"values":values,"rule":null}), false));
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
            if variant == "a" { 0 } else { 4 }
        );
        if variant == "b" {
            assert!(report.to_string().contains("PUBLIC_STATIC_IMPORT_SLOT"));
        }
        for entry in std::fs::read_dir(out).unwrap() {
            let bytes = std::fs::read(entry.unwrap().path()).unwrap();
            assert!(!String::from_utf8_lossy(&bytes).contains("PQC_KB_IMPORT_"));
        }
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}

#[test]
fn same_executable_retains_compat_keygen_reference_without_fabricating_key_positions() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rules_dir = root.join("rules");
    std::fs::create_dir(&input).unwrap();
    std::fs::create_dir(&rules_dir).unwrap();
    std::fs::write(input.join("named.php"), "<?php\nuse ParagonIE\\PQCrypto\\Compat;\n[$sk,$vk]=Compat::mldsa44_keygen();\n$sk->sign($message);\n$pair=Compat::mldsa44_keygen();\n$sk2=$pair[0];$sk2->sign($message);\n$named=Compat::mldsa44_keygen();\n$sk3=$named['signingKey'];$sk3->sign($message);\n").unwrap();
    let pattern = r"(?:Compat|mldsa44_keygen|sign)";
    std::fs::write(rules_dir.join("test.yml"), serde_json::to_vec(&json!([{
        "id":"PHP_PQC_API","kind":"tree_sitter","category":"PQC","severity":"info",
        "risk":"quantum-uncertain","confidence":0.8,"migration_hint":"Review the call and unknown return shape.",
        "pattern":pattern,"scope":"php","description":"Synthetic reference-only Compat registration."
    }])).unwrap()).unwrap();
    let mut common = records();
    common.push(record("alg:synthetic-reference-mldsa44", json!({
        "kind":"algorithm","name":"ML-DSA-44","family_ref":null,"upstream":null,
        "unmapped_reason":"Synthetic transport test, not production admission.",
        "legacy":{"namespace":"named","identifier":"ML-DSA-44","purpose":"reference","parameters":{}},"components":[]
    }), false));
    common.push(record(
        "det:synthetic-reference-php-handler",
        json!({
            "kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,
            "key":"PHP_PQC_API","target_ref":null,"values":{
                "handler":"PhpPqc","category":"PQC","severity":"info","risk":"quantum-uncertain",
                "confidence":"0.8","migration_hint":"Review the call and unknown return shape.",
                "description":"Synthetic reference-only Compat registration."
            },
            "rule":{"id":"PHP_PQC_API","kind":"tree_sitter","scope":"php","pattern":pattern}
        }),
        false,
    ));
    for (id, adapter, key, target, values) in [
        (
            "alias",
            "identity.v1",
            "named:ML-DSA-44",
            Some("alg:synthetic-reference-mldsa44"),
            json!({}),
        ),
        (
            "class",
            "lookup.v1",
            "source.php.class:paragonie\\pqcrypto\\compat",
            None,
            json!({"role":"compat","rule":"PHP_PQC_API","label":"Synthetic Compat request"}),
        ),
        (
            "sign",
            "lookup.v1",
            "source.php.member:sign",
            None,
            json!({"role":"sign"}),
        ),
    ] {
        common.push(record(
            &format!("det:synthetic-reference-{id}"),
            json!({
                "kind":"detection","channel":"source_api","adapter":adapter,
                "language":if adapter=="identity.v1" {Value::Null} else {json!("php")},
                "key":key,"target_ref":target,"values":values,"rule":null
            }),
            false,
        ));
    }
    package(&root.join("a-kb"), common.clone());
    common.push(record(
        "det:synthetic-reference-compat-keygen",
        json!({
            "kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"php",
            "key":"source.php.compat:mldsa44_keygen","target_ref":"alg:synthetic-reference-mldsa44",
            "values":{"operation":"keygen"},"rule":null
        }),
        false,
    ));
    package(&root.join("b-kb"), common);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let before = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b"] {
        scan(
            &input,
            &root.join(format!("{variant}-kb")),
            &rules_dir,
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
    assert!(read("a-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    let report = read("b-out/report.json");
    let lines: Vec<_> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["location"]["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, vec![3, 5, 7]);
    let native = read("b-out/scan.inventory.v1.json");
    assert!(native["assets"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["kind"] == "algorithm" && a["attributes"]["identifier"] == "ML-DSA-44"));
    assert_eq!(native["observations"].as_array().unwrap().len(), 3);
}

#[test]
fn same_executable_adds_php_factory_import_and_tuple_key_roles() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let shadow = root.join("shadow");
    let rules_dir = root.join("rules");
    for dir in [&input, &shadow, &rules_dir] {
        std::fs::create_dir(dir).unwrap();
    }
    std::fs::write(input.join("accepted.php"), "<?php\nuse PQCrypto\\MLKem768 as Kem;\n[$dk,$ek]=Kem::generateKeypair();\n$ek->encapsulate();\n$dk->decapsulate($ciphertext);\n$dk->encapsulate();\n$ek=untrusted();\n$ek->encapsulate();\n$material='PQC_KB_PHP_IMPORT_SENTINEL';\n$restored=\\PQCrypto\\MLKem768\\DecapsulationKey::fromBytes($material);\n$restored->decapsulate($ciphertext);\nfunction f($restored) { $restored->decapsulate($ciphertext); }\n").unwrap();
    std::fs::write(shadow.join("local.php"),"<?php namespace Example; class MLKem768 { static function generateKeypair(){} } MLKem768::generateKeypair();\n").unwrap();
    std::fs::write(
        shadow.join("import.php"),
        "<?php use unrelated\\MLKem768 as Kem; Kem::generateKeypair();\n",
    )
    .unwrap();
    let pattern = r"(?:pqcrypto\\|generatekeypair|frombytes|encapsulate|decapsulate)";
    std::fs::write(rules_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"PHP_PQC_API","kind":"tree_sitter","category":"PQC","severity":"info","risk":"quantum-uncertain","confidence":0.8,"migration_hint":"Review the referenced PHP API and key role.","pattern":pattern,"scope":"php","description":"Synthetic PHP factory registration test."}])).unwrap()).unwrap();
    let mut common = records();
    common.push(record("det:synthetic-php-factory-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"PHP_PQC_API","target_ref":null,"values":{"file":"php.yml","handler":"PhpPqc","category":"PQC","severity":"info","risk":"quantum-uncertain","confidence":"0.8","migration_hint":"Review the referenced PHP API and key role.","description":"Synthetic PHP factory registration test."},"rule":{"id":"PHP_PQC_API","kind":"tree_sitter","scope":"php","pattern":pattern}}),false));
    package(&root.join("a-kb"), common.clone());
    common.push(record("alg:synthetic-php-factory-768",json!({"kind":"algorithm","name":"ML-KEM-768","family_ref":null,"upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"named","identifier":"ML-KEM-768","purpose":"reference","parameters":{}},"components":[]}),false));
    for (id, key, target, values) in [
        (
            "type",
            "source.php.class:pqcrypto\\mlkem768",
            Some("alg:synthetic-php-factory-768"),
            json!({"role":"factory","rule":"PHP_PQC_API","label":"PHP ParagonIE key generation"}),
        ),
        (
            "generate",
            "source.php.static:pqcrypto\\mlkem768::generatekeypair",
            None,
            json!({"operation":"generate","first_role":"decap","second_role":"encap"}),
        ),
        (
            "key",
            "source.php.class:pqcrypto\\mlkem768\\decapsulationkey",
            Some("alg:synthetic-php-factory-768"),
            json!({"role":"decap","rule":"PHP_PQC_API","label":"PHP ParagonIE key import"}),
        ),
        (
            "import",
            "source.php.static:pqcrypto\\mlkem768\\decapsulationkey::frombytes",
            None,
            json!({"operation":"import"}),
        ),
        (
            "encapsulate",
            "source.php.member:encapsulate",
            None,
            json!({"role":"encapsulate"}),
        ),
        (
            "decapsulate",
            "source.php.member:decapsulate",
            None,
            json!({"role":"decapsulate"}),
        ),
        (
            "source",
            "source.source_api:ML-KEM-768",
            Some("alg:synthetic-php-factory-768"),
            json!({}),
        ),
    ] {
        common.push(record(&format!("det:synthetic-php-factory-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"php","key":key,"target_ref":target,"values":values,"rule":null}),false));
    }
    for (property, value) in [
        (
            "purpose",
            json!({"type":"text","value":"key_establishment"}),
        ),
        (
            "quantum",
            json!({"type":"text","value":"designed_resistant"}),
        ),
        ("parameters_known", json!({"type":"boolean","value":true})),
    ] {
        common.push(record(&format!("claim:synthetic-php-factory-{property}"),json!({"kind":"assessment","subject_ref":"alg:synthetic-php-factory-768","property":property,"value":value,"when":[]}),false));
    }
    package(&root.join("b-kb"), common);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let before = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b"] {
        scan(
            &input,
            &root.join(format!("{variant}-kb")),
            &rules_dir,
            &root.join(format!("{variant}-out")),
        );
    }
    scan(
        &shadow,
        &root.join("b-kb"),
        &rules_dir,
        &root.join("shadow-out"),
    );
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    assert!(read("a-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(read("shadow-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    let report = read("b-out/report.json");
    let findings = report["findings"].as_array().unwrap();
    for line in [3, 4, 5, 10, 11] {
        assert!(
            findings.iter().any(|f| f["location"]["line"] == line),
            "missing line {line}"
        );
    }
    for line in [6, 8, 12] {
        assert!(
            !findings.iter().any(|f| f["location"]["line"] == line),
            "unresolved/wrong key at {line}"
        );
    }
    assert!(read("b-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "ML-KEM-768"
            && a["algorithm"]["quantum"] == "designed_resistant"));
    for file in std::fs::read_dir(root.join("b-out")).unwrap() {
        assert!(
            !String::from_utf8_lossy(&std::fs::read(file.unwrap().path()).unwrap())
                .contains("PQC_KB_PHP_IMPORT_SENTINEL")
        );
    }
}
