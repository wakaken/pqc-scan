use super::*;

#[test]
fn same_executable_adds_node_receiver_and_preserves_the_tracked_algorithm() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let controls = root.join("controls");
    let rule_dir = root.join("rules");
    for dir in [&input, &controls, &rule_dir] {
        std::fs::create_dir(dir).unwrap();
    }
    let source = "const crypto = require('synthetic:crypto');\nconst pair = crypto.makeKeys('ed448');\nconst key = pair.secretKey; const alias = key;\nconst signer = crypto.makeSigner('opaque-digest');\nconst secret = 'PQC_NODE_RECEIVER_ALIAS_PRIVATE_CANARY';\nsigner.finishSignature(alias, secret, 'PQC_NODE_RECEIVER_DIRECT_PRIVATE_CANARY');\n";
    std::fs::write(input.join("receiver.js"), source).unwrap();
    let second = "const crypto = require('synthetic:crypto'); const pair = crypto.makeKeys('ed448'); const signer=crypto.makeSigner('opaque-digest'); signer.finishWithOptions('PQC_NODE_RECEIVER_OPTIONS_PRIVATE_CANARY', pair.secretKey);";
    std::fs::write(input.join("second.js"), second).unwrap();
    for (name, source) in [
        ("key-write.js", "const crypto = require('synthetic:crypto'); let key = crypto.makeKeys('ed448').secretKey; key = unknown; const signer=crypto.makeSigner('opaque-digest'); signer.finishSignature(key);"),
        ("signer-write.js", "const crypto = require('synthetic:crypto'); const pair=crypto.makeKeys('ed448'); let signer=crypto.makeSigner('opaque-digest'); signer=custom; signer.finishSignature(pair.secretKey);"),
        ("method.js", "const crypto = require('synthetic:crypto'); const pair=crypto.makeKeys('ed448'); const signer=crypto.makeSigner('opaque-digest'); signer.unregisteredMethod(pair.secretKey);"),
        ("module.js", "const crypto = require('synthetic:other'); const pair=crypto.makeKeys('ed448'); const signer=crypto.makeSigner('opaque-digest'); signer.finishSignature(pair.secretKey);"),
        ("parameter.js", "const crypto = require('synthetic:crypto'); function f(crypto) { const pair=crypto.makeKeys('ed448'); const signer=crypto.makeSigner('opaque-digest'); signer.finishSignature(pair.secretKey); }"),
        ("unknown-key.js", "const crypto = require('synthetic:crypto'); const pair=crypto.makeKeys('ed448-extra'); const signer=crypto.makeSigner('opaque-digest'); signer.finishSignature(pair.secretKey);"),
        ("spread-key.js", "const crypto = require('synthetic:crypto'); const pair=crypto.makeKeys('ed448'); const signer=crypto.makeSigner('opaque-digest'); signer.finishWithOptions(...unknown, pair.secretKey);"),
    ] { std::fs::write(controls.join(name), source).unwrap(); }
    let pattern = r"\bunchanged_receiver_matcher\b";
    std::fs::write(rule_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"API_NODE_CRYPTO_SIGN_RSA","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review this key reference.","pattern":pattern,"scope":"javascript,typescript","description":"Synthetic Node receiver registration test."}])).unwrap()).unwrap();
    let mut data = records();
    data.push(record("det:synthetic-node-receiver-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"API_NODE_CRYPTO_SIGN_RSA","target_ref":null,"values":{"file":"node-key.yml","handler":"NodeRsaSign","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.5","migration_hint":"Review this key reference.","description":"Synthetic Node receiver registration test."},"rule":{"id":"API_NODE_CRYPTO_SIGN_RSA","kind":"tree_sitter","scope":"javascript,typescript","pattern":pattern}}),false));
    for (id, key, target, values) in [
        (
            "module",
            "source.node.module:synthetic:crypto",
            None,
            json!({}),
        ),
        (
            "key-factory",
            "source.node.api:makeKeys",
            None,
            json!({"role":"keypair","selector_index":"0","returns_keypair":"true"}),
        ),
        (
            "signer-factory",
            "source.node.api:makeSigner",
            None,
            json!({"role":"signer_factory","selector_index":"0","operation":"sign"}),
        ),
        (
            "key-property",
            "source.node.key_property:secretKey",
            None,
            json!({}),
        ),
        (
            "key-type",
            "source.node.type:ed448",
            Some("alg:synthetic-ed448"),
            json!({"tracked_key":"true"}),
        ),
        (
            "normalize",
            "source.source_api:Ed448",
            Some("alg:synthetic-ed448"),
            json!({}),
        ),
    ] {
        data.push(record(&format!("det:synthetic-node-receiver-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":key,"target_ref":target,"values":values,"rule":null}),false));
    }
    package(&root.join("a-kb"), data.clone());
    data.push(record("det:synthetic-node-receiver-method",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.node.receiver:finishSignature","target_ref":null,"values":{"operation":"sign"},"rule":null}),false));
    data.push(record("det:synthetic-node-receiver-second-method",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":"source.node.receiver:finishWithOptions","target_ref":null,"values":{"operation":"sign","key_index":"1"},"rule":null}),false));
    package(&root.join("b-kb"), data);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b"] {
        scan(
            &input,
            &root.join(format!("{variant}-kb")),
            &rule_dir,
            &root.join(format!("{variant}-out")),
        );
    }
    scan(
        &controls,
        &root.join("b-kb"),
        &rule_dir,
        &root.join("controls-out"),
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    for path in ["a-out/report.json", "controls-out/report.json"] {
        assert!(
            read(path)["findings"].as_array().unwrap().is_empty(),
            "unexpected finding in {path}"
        );
    }
    let inventory = read("b-out/scan.inventory.v1.json");
    let algorithm = inventory["assets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["kind"] == "algorithm" && a["attributes"]["identifier"] == "Ed448")
        .unwrap();
    let start = source.find("signer.finishSignature").unwrap();
    assert!(inventory["observations"]
        .as_array()
        .unwrap()
        .iter()
        .any(|o| o["target"]["path"] == "receiver.js"
            && o["target"]["byte_start"] == start
            && o["asset_ids"]
                .as_array()
                .unwrap()
                .contains(&algorithm["id"])
            && o["assurance"] == "syntactic"
            && o["usage"] == "referenced"));
    let second_start = second.find("signer.finishWithOptions").unwrap();
    assert!(inventory["observations"]
        .as_array()
        .unwrap()
        .iter()
        .any(|o| o["target"]["path"] == "second.js"
            && o["target"]["byte_start"] == second_start
            && o["asset_ids"]
                .as_array()
                .unwrap()
                .contains(&algorithm["id"])));
    let receipt = read("b-out/scan.knowledge.v1.json");
    for id in [
        "det:synthetic-node-receiver-method",
        "det:synthetic-node-receiver-key-type",
    ] {
        assert!(receipt["trace"]["records"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == id));
    }
    for entry in std::fs::read_dir(root.join("b-out")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            let text = std::fs::read_to_string(path).unwrap();
            for canary in [
                "PQC_NODE_RECEIVER_ALIAS_PRIVATE_CANARY",
                "PQC_NODE_RECEIVER_DIRECT_PRIVATE_CANARY",
                "PQC_NODE_RECEIVER_OPTIONS_PRIVATE_CANARY",
            ] {
                assert!(
                    !text.contains(canary),
                    "private receiver argument reached a report"
                );
            }
        }
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}
