use super::*;

#[test]
fn parser_selected_public_literal_survives_masking_without_preserving_payload_vocabulary() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rule_dir = root.join("rules");
    std::fs::create_dir(&input).unwrap();
    std::fs::create_dir(&rule_dir).unwrap();
    let source = "import jwt from 'jsonwebtoken'; jwt.sign('PS256','PQC_SELECTOR_PRIVATE_CANARY',{algorithm:'PS256'});";
    std::fs::write(input.join("direct.js"), source).unwrap();
    let pattern = r"\bjwt\.sign\b";
    let api_rule = json!({"id":"TS_NODE_JOSE_USAGE","kind":"tree_sitter","category":"JWT","severity":"medium","risk":"quantum-uncertain","confidence":0.55,"migration_hint":"Review the explicit signature and library conditions.","pattern":pattern,"scope":"javascript,typescript","description":"Synthetic public selector test."});
    let literal_rule = json!({"id":"SELECTOR_LITERAL","kind":"regex","category":"JWT","severity":"medium","risk":"quantum-uncertain","confidence":0.4,"migration_hint":"Review this lexical reference.","pattern":"PS256","scope":"code","description":"Synthetic lexical occurrence."});
    std::fs::write(
        rule_dir.join("test.yml"),
        serde_json::to_vec(&json!([api_rule, literal_rule])).unwrap(),
    )
    .unwrap();
    let mut data = records();
    data.push(record("alg:public-ps256",json!({"kind":"algorithm","name":"PS256","family_ref":null,"upstream":null,"unmapped_reason":"Synthetic selector fixture, not production admission.","legacy":{"namespace":"named","identifier":"PS256","purpose":"reference","parameters":{}},"components":[]}),false));
    data.push(record("det:public-jose-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"TS_NODE_JOSE_USAGE","target_ref":null,"values":{"file":"jose.yml","handler":"NodeJose","category":"JWT","severity":"medium","risk":"quantum-uncertain","confidence":"0.55","migration_hint":"Review the explicit signature and library conditions.","description":"Synthetic public selector test."},"rule":{"id":"TS_NODE_JOSE_USAGE","kind":"tree_sitter","scope":"javascript,typescript","pattern":pattern}}),false));
    for (i, key, target, values) in [
        (0, "source.jose.module:jsonwebtoken", None, json!({})),
        (1, "source.jose.method:sign", None, json!({})),
        (
            2,
            "source.jose.options",
            None,
            json!({"algorithm":"algorithm","header":"header","header_algorithm":"alg"}),
        ),
        (
            3,
            "source.jose.algorithm:PS256",
            Some("alg:public-ps256"),
            json!({}),
        ),
        (
            5,
            "source.recognized:PS256",
            Some("alg:public-ps256"),
            json!({}),
        ),
    ] {
        data.push(record(&format!("det:public-selector-{i}"), json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":key,"target_ref":target,"values":values,"rule":null}),false));
    }
    package(&root.join("kb"), data);
    let out = root.join("out");
    scan(&input, &root.join("kb"), &rule_dir, &out);
    let inventory: Value =
        serde_json::from_slice(&std::fs::read(out.join("scan.inventory.v1.json")).unwrap())
            .unwrap();
    let observations = inventory["observations"].as_array().unwrap();
    let algorithm = inventory["assets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["kind"] == "algorithm" && a["attributes"]["identifier"] == "PS256")
        .unwrap();
    let public = observations
        .iter()
        .find(|o| {
            o["rule_id"] == "SELECTOR_LITERAL"
                && o["target"]["byte_start"] == source.rfind("PS256").unwrap()
        })
        .unwrap();
    assert_eq!(public["assurance"], "lexical");
    assert_eq!(public["usage"], "referenced");
    assert!(public["asset_ids"]
        .as_array()
        .unwrap()
        .contains(&algorithm["id"]));
    let private = observations
        .iter()
        .find(|o| {
            o["rule_id"] == "SELECTOR_LITERAL"
                && o["target"]["byte_start"] == source.find("PS256").unwrap()
        })
        .unwrap();
    assert!(!private["asset_ids"]
        .as_array()
        .unwrap()
        .contains(&algorithm["id"]));
    assert!(observations
        .iter()
        .any(|o| o["rule_id"] == "TS_NODE_JOSE_USAGE"
            && o["asset_ids"]
                .as_array()
                .unwrap()
                .contains(&algorithm["id"])));
    for entry in std::fs::read_dir(out).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            assert!(!String::from_utf8_lossy(&std::fs::read(path).unwrap())
                .contains("PQC_SELECTOR_PRIVATE_CANARY"));
        }
    }
}

#[test]
fn same_executable_adds_jose_algorithm_through_pure_relative_wrappers() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let unknown = root.join("unknown");
    let rules_dir = root.join("rules");
    for dir in [&input, &unknown, &rules_dir] {
        std::fs::create_dir(dir).unwrap();
    }
    std::fs::write(input.join("direct.js"),"import jwt from 'jsonwebtoken';\nconst material='PQC_KB_JOSE_PRIVATE_SENTINEL';\njwt.sign(payload,material,{algorithm:'PS256'});\n").unwrap();
    std::fs::write(input.join("config.js"), "export const ALG='PS256';\n").unwrap();
    std::fs::write(input.join("wrapper.js"),"import jwt from 'jsonwebtoken'; import {ALG} from './config'; export function issueToken(payload,key) { return jwt.sign(payload,key,{algorithm:ALG}); }\n").unwrap();
    std::fs::write(input.join("caller.js"),"import {issueToken as issue} from './wrapper'; issue(payload,'PQC_KB_JOSE_WRAPPER_SENTINEL');\n").unwrap();
    std::fs::write(unknown.join("conflict.js"),"import jwt from 'jsonwebtoken'; jwt.sign(payload,'PQC_KB_JOSE_CONFLICT_SENTINEL',{algorithm:'PS256',header:{alg:'RS256'}});\n").unwrap();
    std::fs::write(unknown.join("unsupported.js"),"import jwt from 'jsonwebtoken'; jwt.sign(payload,'PQC_KB_JOSE_UNSUPPORTED_SENTINEL',{algorithm:'EdDSA'});\n").unwrap();
    std::fs::write(
        unknown.join("untrusted.js"),
        "import jwt from 'unrelated'; jwt.sign(payload,key,{algorithm:'PS256'});\n",
    )
    .unwrap();
    let pattern = r"\b(?:jwt\.sign|issue)\b";
    std::fs::write(rules_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"TS_NODE_JOSE_USAGE","kind":"tree_sitter","category":"JWT","severity":"medium","risk":"quantum-uncertain","confidence":0.55,"migration_hint":"Review the explicit signature and library conditions.","pattern":pattern,"scope":"javascript,typescript","description":"Synthetic JOSE registration test."}])).unwrap()).unwrap();
    let mut common = records();
    common.push(record("det:synthetic-jose-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"TS_NODE_JOSE_USAGE","target_ref":null,"values":{"file":"jose.yml","handler":"NodeJose","category":"JWT","severity":"medium","risk":"quantum-uncertain","confidence":"0.55","migration_hint":"Review the explicit signature and library conditions.","description":"Synthetic JOSE registration test."},"rule":{"id":"TS_NODE_JOSE_USAGE","kind":"tree_sitter","scope":"javascript,typescript","pattern":pattern}}),false));
    for (id, key, values) in [
        ("module", "source.jose.module:jsonwebtoken", json!({})),
        ("method", "source.jose.method:sign", json!({})),
        (
            "options",
            "source.jose.options",
            json!({"algorithm":"algorithm","header":"header","header_algorithm":"alg"}),
        ),
    ] {
        common.push(record(&format!("det:synthetic-jose-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":key,"target_ref":null,"values":values,"rule":null}),false));
    }
    package(&root.join("a-kb"), common.clone());
    common.push(record("alg:synthetic-jose-ps256",json!({"kind":"algorithm","name":"PS256","family_ref":null,"upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"named","identifier":"PS256","purpose":"reference","parameters":{}},"components":[]}),false));
    for (id, key) in [
        ("algorithm", "source.jose.algorithm:PS256"),
        ("normalize", "source.recognized:PS256"),
    ] {
        common.push(record(&format!("det:synthetic-jose-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":key,"target_ref":"alg:synthetic-jose-ps256","values":{},"rule":null}),false));
    }
    for (property, value) in [
        ("purpose", json!({"type":"text","value":"signature"})),
        ("quantum", json!({"type":"text","value":"vulnerable"})),
    ] {
        common.push(record(&format!("claim:synthetic-jose-{property}"),json!({"kind":"assessment","subject_ref":"alg:synthetic-jose-ps256","property":property,"value":value,"when":[]}),false));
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
        &unknown,
        &root.join("b-kb"),
        &rules_dir,
        &root.join("unknown-out"),
    );
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    assert!(read("a-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .all(|a| a["algorithm"]["identifier"] != "PS256"));
    assert!(read("b-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "PS256"
            && a["algorithm"]["quantum"] == "vulnerable"));
    assert!(read("unknown-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .all(|a| a["algorithm"]["identifier"] != "PS256"
            && a["algorithm"]["identifier"] != "Ed25519"
            && a["algorithm"]["identifier"] != "Ed448"));
    let report = read("b-out/report.json");
    assert!(report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["location"]["file"] == "caller.js"
            && f["evidence"]["metadata"]["source_resolution"]
                == "bounded_relative_esm_signing_reference"));
    let receipt = read("b-out/scan.knowledge.v1.json");
    for id in ["module", "method", "options", "algorithm", "normalize"] {
        assert!(
            receipt["trace"]["records"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["id"] == format!("det:synthetic-jose-{id}")),
            "missing {id}"
        );
    }
    for dir in ["a-out", "b-out", "unknown-out"] {
        for file in std::fs::read_dir(root.join(dir)).unwrap() {
            let bytes = std::fs::read(file.unwrap().path()).unwrap();
            let text = String::from_utf8_lossy(&bytes);
            for value in [
                "PQC_KB_JOSE_PRIVATE_SENTINEL",
                "PQC_KB_JOSE_WRAPPER_SENTINEL",
                "PQC_KB_JOSE_CONFLICT_SENTINEL",
                "PQC_KB_JOSE_UNSUPPORTED_SENTINEL",
            ] {
                assert!(!text.contains(value), "leaked {value} in {dir}");
            }
        }
    }
}
