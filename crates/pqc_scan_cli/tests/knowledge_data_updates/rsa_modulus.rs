use super::*;

#[test]
fn same_executable_uses_registered_rsa_decoder_without_an_oid_allowlist() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rules = root.join("rules");
    std::fs::create_dir(&input).unwrap();
    std::fs::create_dir(&rules).unwrap();
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../pqc_scan_detectors/tests/fixtures/certificates");
    let original = std::fs::read(fixtures.join("rsa1024.der")).unwrap();
    std::fs::write(input.join("control.der"), &original).unwrap();
    std::fs::copy(fixtures.join("ed25519.der"), input.join("non-rsa.der")).unwrap();
    // Public SPKI metadata mutation only; the signature is not recomputed.
    // This tests static extraction, never certificate validity or trust.
    let oid = [
        0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 1, 1, 1, 5, 0,
    ];
    let offset = original.windows(oid.len()).position(|b| b == oid).unwrap();
    assert_eq!(original.windows(oid.len()).filter(|b| *b == oid).count(), 1);
    let mut oaep = original.clone();
    oaep[offset + 10] = 7;
    oaep[offset + 11] = 0x30;
    std::fs::write(input.join("registered.der"), &oaep).unwrap();
    let modulus = [0x30, 0x81, 0x89, 0x02, 0x81, 0x81];
    let offset = oaep
        .windows(modulus.len())
        .position(|b| b == modulus)
        .unwrap();
    let mut malformed = oaep;
    malformed[offset + 3] = 4;
    std::fs::write(input.join("malformed.der"), malformed).unwrap();
    std::fs::write(
        rules.join("test.yml"),
        serde_json::to_vec(&json!([{
            "id":"CERT_RSA_1024","kind":"certificate","scope":"rsa_modulus_bits",
            "pattern":"^1024$","category":"Certificate","severity":"high",
            "risk":"quantum-vulnerable","confidence":0.9,"migration_hint":"Review public key size."
        }]))
        .unwrap(),
    )
    .unwrap();
    let mut base = records();
    base.push(record("alg:synthetic-rsa", json!({"kind":"algorithm","name":"RSA","family_ref":null,"upstream":null,"unmapped_reason":"Synthetic static DER test only.","legacy":{"namespace":"named","identifier":"RSA","purpose":"reference","parameters":{}},"components":[]}),false));
    for (id, oid, parameters) in [
        ("control", "1.2.840.113549.1.1.1", "absent_or_null"),
        ("added", "1.2.840.113549.1.1.7", "absent_or_sequence"),
    ] {
        if id == "added" {
            package(&root.join("a-kb"), base.clone());
        }
        base.push(record(&format!("det:synthetic-rsa-{id}"), json!({"kind":"detection","channel":"public_identifier","adapter":"public-der.v1","language":null,"key":format!("der.public_key:{oid}"),"target_ref":"alg:synthetic-rsa","values":{"encoding":"rsa_integers","parameters":parameters},"rule":null}),false));
    }
    package(&root.join("b-kb"), base);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    let read = |variant: &str| -> Value {
        serde_json::from_slice(
            &std::fs::read(root.join(format!("{variant}-out/report.json"))).unwrap(),
        )
        .unwrap()
    };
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
    let a = read("a");
    let b = read("b");
    let files = |r: &Value| {
        r["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["location"]["file"].as_str().unwrap().to_owned())
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(
        files(&a),
        std::collections::BTreeSet::from(["control.der".into()])
    );
    assert_eq!(
        files(&b),
        std::collections::BTreeSet::from(["control.der".into(), "registered.der".into()])
    );
    assert_eq!(
        a["findings"][0],
        *b["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["location"]["file"] == "control.der")
            .unwrap()
    );
    let hit = b["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["location"]["file"] == "registered.der")
        .unwrap();
    assert_eq!(hit["evidence"]["metadata"]["key_bits"], "1024");
    assert_eq!(hit["evidence"]["metadata"]["key_size_kind"], "rsa_modulus");
}
