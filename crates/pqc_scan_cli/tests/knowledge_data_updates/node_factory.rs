use super::*;

#[test]
fn node_factory_additions_are_api_scoped_and_digest_aliases_do_not_identify_keys() {
    factory_updates("tree_sitter");
}

#[test]
fn regex_node_factory_preserves_typed_digest_references_and_private_argument_protection() {
    factory_updates("regex");
}

fn factory_updates(kind: &str) {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rule_dir = root.join("rules");
    for dir in [&input, &rule_dir] {
        std::fs::create_dir(dir).unwrap();
    }
    for (file, source) in [
        ("old.js", "const crypto=require('synthetic:crypto'); crypto.makeSigner('old-key');"),
        ("new.js", "const crypto=require('synthetic:crypto'); crypto.makeSigner('new-ed448');"),
        ("second.js", "const crypto=require('synthetic:crypto'); crypto.makeSecondSigner('PQC_NODE_FACTORY_OPTIONS_PRIVATE_CANARY', 'new-ed448');"),
        ("spread-selector.js", "const crypto=require('synthetic:crypto'); crypto.makeSecondSigner(...unknown, 'new-ed448');"),
        ("other-api.js", "const crypto=require('synthetic:crypto'); crypto.makeOtherSigner('old-key');"),
        ("digest.js", "const crypto=require('node:crypto'); crypto.createSign('RSA-SHA256'); crypto.createSign('RSA'); crypto.createSign('RSA-SHA256-extra');"),
    ] { std::fs::write(input.join(file), source).unwrap(); }
    let pattern = r"\bunchanged_factory_matcher\b";
    std::fs::write(rule_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"API_NODE_CRYPTO_SIGN_RSA","kind":kind,"category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review this signature API reference.","pattern":pattern,"scope":"javascript","description":"Synthetic factory selector registration test."}])).unwrap()).unwrap();
    let mut data = records();
    data.push(record("det:synthetic-node-factory-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"API_NODE_CRYPTO_SIGN_RSA","target_ref":null,"values":{"file":"node-factory.yml","handler":"NodeRsaSign","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.5","migration_hint":"Review this signature API reference.","description":"Synthetic factory selector registration test."},"rule":{"id":"API_NODE_CRYPTO_SIGN_RSA","kind":kind,"scope":"javascript","pattern":pattern}}),false));
    for (id, name) in [
        ("other", "AlternateKey"),
        ("rsa", "RSA"),
        ("hash", "SHA-256"),
    ] {
        data.push(record(&format!("alg:factory-{id}"),json!({"kind":"algorithm","name":name,"family_ref":null,"upstream":null,"unmapped_reason":"Synthetic isolated reference fixture, not a production mapping.","legacy":{"namespace":"named","identifier":name,"purpose":"reference","parameters":{}},"components":[]}),false));
        data.push(record(&format!("det:factory-normalize-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":format!("source.source_api:{name}"),"target_ref":format!("alg:factory-{id}"),"values":{},"rule":null}),false));
        data.push(record(&format!("det:factory-recognize-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":format!("source.recognized:{name}"),"target_ref":format!("alg:factory-{id}"),"values":{},"rule":null}),false));
    }
    for (id, key, target, values) in [
        (
            "module-synthetic",
            "source.node.module:synthetic:crypto",
            None,
            json!({}),
        ),
        (
            "module-node",
            "source.node.module:node:crypto",
            None,
            json!({}),
        ),
        (
            "factory",
            "source.node.api:makeSigner",
            None,
            json!({"role":"signer_factory","selector_index":"0","operation":"sign"}),
        ),
        (
            "other-factory",
            "source.node.api:makeOtherSigner",
            None,
            json!({"role":"signer_factory","selector_index":"0","operation":"sign"}),
        ),
        (
            "second-factory",
            "source.node.api:makeSecondSigner",
            None,
            json!({"role":"signer_factory","selector_index":"1","operation":"sign"}),
        ),
        (
            "node-factory",
            "source.node.api:createSign",
            None,
            json!({"role":"signer_factory","selector_index":"0","operation":"sign"}),
        ),
        (
            "old-prefix",
            "source.node.factory_prefix:makeSigner:old-",
            Some("alg:factory-other"),
            json!({}),
        ),
        (
            "digest-prefix",
            "source.node.factory_prefix:createSign:RSA",
            None,
            json!({"reference_only":"true"}),
        ),
        (
            "ed-normalize",
            "source.source_api:Ed448",
            Some("alg:synthetic-ed448"),
            json!({}),
        ),
    ] {
        data.push(record(&format!("det:synthetic-node-factory-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":key,"target_ref":target,"values":values,"rule":null}),false));
    }
    package(&root.join("a-kb"), data.clone());
    data.push(record("det:synthetic-node-factory-new-prefix",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.node.factory_prefix:makeSigner:new-","target_ref":"alg:synthetic-ed448","values":{},"rule":null}),false));
    data.push(record("det:synthetic-node-factory-second-prefix",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.node.factory_prefix:makeSecondSigner:new-","target_ref":"alg:synthetic-ed448","values":{},"rule":null}),false));
    package(&root.join("b-kb"), data.clone());
    let mut literal = data.clone();
    literal.push(record("det:synthetic-node-factory-exact-digest",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.node.factory_literal:createSign:RSA-SHA256","target_ref":"alg:factory-hash","values":{},"rule":null}),false));
    package(&root.join("literal-kb"), literal);
    let mut ambiguous = data.clone();
    ambiguous.push(record("det:synthetic-node-factory-ambiguous",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.node.factory_prefix:makeSigner:new-ed","target_ref":"alg:factory-other","values":{},"rule":null}),false));
    package(&root.join("ambiguous-kb"), ambiguous);
    data.push(record("det:synthetic-node-factory-opaque-overlap",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.node.factory_prefix:makeSigner:new","target_ref":null,"values":{"reference_only":"true"},"rule":null}),false));
    package(&root.join("opaque-kb"), data);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b", "ambiguous", "opaque", "literal"] {
        scan(
            &input,
            &root.join(format!("{variant}-kb")),
            &rule_dir,
            &root.join(format!("{variant}-out")),
        );
    }
    let read =
        |p: &str| serde_json::from_slice::<Value>(&std::fs::read(root.join(p)).unwrap()).unwrap();
    for variant in ["a", "b", "ambiguous", "opaque", "literal"] {
        let report = read(&format!("{variant}-out/report.json"));
        assert!(report["findings"].as_array().unwrap().iter().all(|f| ![
            "other-api.js",
            "spread-selector.js"
        ]
        .iter()
        .any(|p| f["location"]["file"] == *p)));
        let inventory = read(&format!("{variant}-out/scan.inventory.v1.json"));
        let algorithm_ids: Vec<_> = inventory["assets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["kind"] == "algorithm")
            .map(|a| a["id"].clone())
            .collect();
        let observations = inventory["observations"].as_array().unwrap();
        let digest: Vec<_> = observations
            .iter()
            .filter(|o| o["target"]["path"] == "digest.js")
            .collect();
        assert!(!digest.is_empty());
        let has_hash = digest.iter().any(|o| {
            inventory["assets"].as_array().unwrap().iter().any(|a| {
                a["kind"] == "algorithm"
                    && a["attributes"]["identifier"] == "SHA-256"
                    && o["asset_ids"].as_array().unwrap().contains(&a["id"])
            })
        });
        assert_eq!(has_hash, variant == "literal");
        let digest_source = std::fs::read_to_string(input.join("digest.js")).unwrap();
        let exact_start = digest_source
            .find("crypto.createSign('RSA-SHA256')")
            .unwrap();
        assert!(
            digest
                .iter()
                .filter(|o| variant != "literal" || o["target"]["byte_start"] != exact_start)
                .all(|o| o["asset_ids"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|id| !algorithm_ids.contains(id))),
            "digest alias incorrectly identified a key in {variant}"
        );
        let has_ed448 = observations
            .iter()
            .filter(|o| o["target"]["path"] == "new.js")
            .any(|o| {
                inventory["assets"].as_array().unwrap().iter().any(|a| {
                    a["kind"] == "algorithm"
                        && a["attributes"]["identifier"] == "Ed448"
                        && o["asset_ids"].as_array().unwrap().contains(&a["id"])
                })
            });
        assert_eq!(has_ed448, ["b", "opaque", "literal"].contains(&variant));
        assert_eq!(
            observations
                .iter()
                .any(|o| o["target"]["path"] == "second.js"),
            variant != "a"
        );
        assert!(observations.iter().any(|o| o["target"]["path"] == "old.js"));
        for entry in std::fs::read_dir(root.join(format!("{variant}-out"))).unwrap() {
            let path = entry.unwrap().path();
            if path.is_file() {
                assert!(!String::from_utf8_lossy(&std::fs::read(path).unwrap())
                    .contains("PQC_NODE_FACTORY_OPTIONS_PRIVATE_CANARY"));
            }
        }
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}
