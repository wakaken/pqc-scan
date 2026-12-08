use super::*;

fn guidance() -> Vec<Value> {
    let mut data = records();
    // Synthetic contract data only. This does not admit an executable recipe.
    data.push(record("cap:remediation-sign", json!({"kind":"capability","subject":"library:synthetic","operation":"sign","algorithm_ref":"alg:synthetic-ed448","when":[{"operator":"version_range","field":"library.version","min":"2.0","max_exclusive":"3.0"}],"support":"supported","requirements":[]}), false));
    for locale in ["en", "ja"] {
        data.push(record(&format!("action:remediation-{locale}"), json!({"kind":"message","action_id":"synthetic.remediation","language":locale,"fields":{"title":format!("Synthetic strategy {locale}"),"rationale":"Test-only, no claim of deployment support.","priority":"advisory","output_id":"synthetic.remediation","remediation.kind":"strategy","remediation.cautions":"Review key and protocol compatibility.","remediation.capability.sign":"cap:remediation-sign"},"steps":["Validate using a separately reviewed fixture."],"references":["https://example.invalid/synthetic-test"]}),false));
    }
    data.push(record("guidance:remediation", json!({"kind":"recommendation","match_field":"finding.rule_id","match_value":"PQC_JAVA_API","when":[],"order":1,"terminal":false,"action_ref":"action:remediation-en"}), false));
    data
}

#[test]
fn remediation_same_binary_external_kb_diff_receipt_and_admission() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let a = root.join("a-kb");
    let b = root.join("b-kb");
    let data = guidance();
    package(&a, data.clone());
    let mut updated = data;
    updated
        .iter_mut()
        .find(|r| r["id"] == "cap:remediation-sign")
        .unwrap()["body"]["when"][0]["min"] = json!("2.5");
    package(&b, updated);
    let binary = env!("CARGO_BIN_EXE_pqc-scan");
    let binary_hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for kb in [&a, &b] {
        let validate = Command::new(binary)
            .args(["kb", "validate"])
            .arg(kb)
            .output()
            .unwrap();
        assert!(
            validate.status.success(),
            "{}",
            String::from_utf8_lossy(&validate.stderr)
        );
        let publishable = Command::new(binary)
            .args(["kb", "validate"])
            .arg(kb)
            .arg("--publishable")
            .output()
            .unwrap();
        assert!(!publishable.status.success());
        assert!(
            String::from_utf8_lossy(&publishable.stderr).contains("knowledge_admission_incomplete")
        );
    }
    let diff = Command::new(binary)
        .args(["kb", "diff"])
        .arg(&a)
        .arg(&b)
        .output()
        .unwrap();
    assert!(diff.status.success());
    let diff: Value = serde_json::from_slice(&diff.stdout).unwrap();
    let affected = diff["directly_affected_records"].as_array().unwrap();
    for id in ["action:remediation-en", "action:remediation-ja"] {
        assert!(affected.contains(&json!(id)));
    }
    // There is no version template: direct operation references alone must trace.
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("Example.java"), "import java.security.Signature; class Example { void request() throws Exception { Signature.getInstance(\"Ed448\"); } }\n").unwrap();
    let rules_dir = root.join("rules");
    rules(&rules_dir, true);
    for (edition, kb) in [("a", &a), ("b", &b)] {
        let output = root.join(edition);
        let result = Command::new(binary)
            .arg("scan")
            .arg(&input)
            .arg("--kb-dir")
            .arg(kb)
            .arg("--rules-dir")
            .arg(&rules_dir)
            .arg("--out-dir")
            .arg(&output)
            .args([
                "--format",
                "json",
                "--inventory-json",
                "--repository-scope",
                "synthetic/remediation",
            ])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let receipt: Value =
            serde_json::from_slice(&std::fs::read(output.join("scan.knowledge.v2.json")).unwrap())
                .unwrap();
        eprintln!(
            "task092_remediation_proof={}",
            json!({
                "edition":edition,"binary_sha256":binary_hash,
                "input_sha256":pqc_scan_knowledge::sha256(&std::fs::read(input.join("Example.java")).unwrap()),
                "kb_manifest_sha256":pqc_scan_knowledge::sha256(&std::fs::read(kb.join("manifest.json")).unwrap()),
                "kb_sha256":receipt["knowledge"]["sha256"],
                "rules_file_sha256":pqc_scan_knowledge::sha256(&std::fs::read(rules_dir.join("test.yml")).unwrap()),
                "rules":receipt["rules"],"sources":receipt["trace"]["sources"],"artifacts":receipt["artifacts"]
            })
        );
        let ids = trace_records(&receipt, root);
        for id in [
            "cap:remediation-sign",
            "action:remediation-en",
            "action:remediation-ja",
        ] {
            assert!(ids.iter().any(|r| r["id"] == id), "{id}: {ids:?}");
        }
    }
    let read = |edition: &str, file: &str| -> Value {
        serde_json::from_slice(&std::fs::read(root.join(edition).join(file)).unwrap()).unwrap()
    };
    let mut a_report = read("a", "report.json");
    let mut b_report = read("b", "report.json");
    a_report.as_object_mut().unwrap().remove("generated_at");
    b_report.as_object_mut().unwrap().remove("generated_at");
    assert_eq!(a_report, b_report);
    let a_inventory = read("a", "scan.inventory.v1.json");
    let b_inventory = read("b", "scan.inventory.v1.json");
    let assets = |value: &Value| value["assets"].as_array().expect("native assets").clone();
    assert!(!assets(&a_inventory).is_empty());
    assert_eq!(assets(&a_inventory), assets(&b_inventory));
    let before = a_inventory["observations"]
        .as_array()
        .expect("native observations");
    let after = b_inventory["observations"]
        .as_array()
        .expect("native observations");
    assert!(!before.is_empty());
    assert_eq!(before.len(), after.len());
    assert_ne!(a_inventory["run"]["id"], b_inventory["run"]["id"]);
    for (a, b) in before.iter().zip(after) {
        // Observation IDs intentionally include run.id; occurrence keys, asset
        // references and every other observation field must remain identical.
        assert!(a["id"].as_str().unwrap().starts_with("observation-v1-"));
        assert!(b["id"].as_str().unwrap().starts_with("observation-v1-"));
        assert_ne!(a["id"], b["id"]);
        let mut a = a.clone();
        let mut b = b.clone();
        a.as_object_mut().unwrap().remove("id");
        b.as_object_mut().unwrap().remove("id");
        assert_eq!(a, b);
    }
    assert_eq!(
        binary_hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    // An explicitly selected corrupt package fails without bundled fallback or
    // disclosing the injected value in its diagnostic.
    let manifest = a.join("manifest.json");
    let mut value: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    value["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|c| c != "remediation-guidance.v1");
    std::fs::write(&manifest, serde_json::to_vec(&value).unwrap()).unwrap();
    let output = root.join("rejected");
    let result = Command::new(binary)
        .arg("scan")
        .arg(&input)
        .arg("--kb-dir")
        .arg(&a)
        .arg("--rules-dir")
        .arg(&rules_dir)
        .arg("--out-dir")
        .arg(&output)
        .args(["--format", "json"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(
        String::from_utf8_lossy(&result.stderr).contains("knowledge_unsupported_capability"),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(!output.join("report.json").exists());
}

#[test]
fn remediation_receipt_authority_preserves_existing_publication_policy() {
    // Schema/admission-policy mechanics only. No fixture execution or real
    // cryptographic example is admitted by this synthetic test.
    let fixture = Fixture::new();
    let mut data = guidance();
    data.iter_mut()
        .find(|r| r["id"] == "src:synthetic-ed448")
        .unwrap()["body"]["authority"] = json!("primary");
    let mut receipt = data[0].clone();
    receipt["id"] = json!("src:execution-receipt-test");
    receipt["body"]["authority"] = json!("implementation_evidence");
    receipt["body"]["document"] = json!("Remediation execution receipt v1");
    // data[0] is the source in records(); keep its source-only shape.
    assert_eq!(receipt["body"]["kind"], "source");
    data.push(receipt);
    for row in data.iter_mut().filter(|r| {
        r["id"]
            .as_str()
            .is_some_and(|id| id.starts_with("action:remediation-"))
    }) {
        let fields = row["body"]["fields"].as_object_mut().unwrap();
        fields.insert("remediation.kind".into(), json!("code"));
        fields.insert(
            "remediation.prerequisites".into(),
            json!("Synthetic library 2; test-only"),
        );
        fields.insert(
            "remediation.validation".into(),
            json!("Test-only publication-policy check"),
        );
        fields.insert("example.language".into(), json!("text"));
        fields.insert("example.before".into(), json!("synthetic before"));
        fields.insert("example.after".into(), json!("synthetic after"));
        let message: pqc_scan_knowledge::Record = serde_json::from_value(row.clone()).unwrap();
        row["evidence"].as_array_mut().unwrap().push(json!({"source_ref":"src:execution-receipt-test","locator":"synthetic policy test","scope":format!("remediation.execution.v1:{}",pqc_scan_knowledge::recipe_digest(&message).unwrap())}));
    }
    let a = fixture.0.join("implementation-receipt");
    package(&a, data.clone());
    let binary = env!("CARGO_BIN_EXE_pqc-scan");
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    let result = Command::new(binary)
        .args(["kb", "validate"])
        .arg(&a)
        .arg("--publishable")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    data.iter_mut()
        .find(|r| r["id"] == "src:execution-receipt-test")
        .unwrap()["body"]["authority"] = json!("synthetic_fixture");
    let b = fixture.0.join("synthetic-receipt");
    package(&b, data);
    let result = Command::new(binary)
        .args(["kb", "validate"])
        .arg(&b)
        .arg("--publishable")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("knowledge_admission_incomplete"));
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}
