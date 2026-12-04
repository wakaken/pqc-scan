use super::*;

#[test]
fn same_executable_uses_selected_equivalence_data_without_merging_machine_records_or_custom_copy() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let rules = root.join("rules");
    let custom = root.join("custom");
    for path in [&input, &rules, &custom] {
        std::fs::create_dir(path).unwrap();
    }
    std::fs::write(input.join("reference.txt"), "Ed448\n").unwrap();
    let mut definitions = Vec::new();
    let mut data = records();
    for (index, description) in [
        (1, "First algorithm reference"),
        (2, "Second algorithm reference"),
    ] {
        let id = format!("KB_EQ_{index}");
        definitions.push(
            json!({"id":id,"kind":"regex","category":"CryptoAPI","severity":"medium",
            "risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review the reference.",
            "pattern":"\\bEd448\\b","scope":"all","description":description}),
        );
        data.push(record(
            &format!("det:equivalence-{index}"),
            json!({"kind":"detection","channel":"lexical",
            "adapter":"regex.v1","language":null,"key":id,"target_ref":"alg:synthetic-ed448",
            "values":{"file":"equivalence.yml"},"message_ref":format!("action:equivalence-{index}"),
            "rule":{"id":id,"kind":"regex","scope":"all","pattern":"\\bEd448\\b"}}),
            false,
        ));
        data.push(record(&format!("action:equivalence-{index}"), json!({"kind":"message",
            "action_id":format!("rule.{id}"),"language":"en","fields":{"category":"CryptoAPI",
                "severity":"medium","risk":"quantum-uncertain","confidence":"0.5",
                "description":description,"migration_hint":"Review the reference."},"steps":[],"references":[]}), false));
    }
    std::fs::write(
        rules.join("test.yml"),
        serde_json::to_vec(&definitions).unwrap(),
    )
    .unwrap();
    let mut custom_definitions = definitions;
    custom_definitions[0]["description"] = "Caller-owned description".into();
    std::fs::write(
        custom.join("test.yml"),
        serde_json::to_vec(&custom_definitions).unwrap(),
    )
    .unwrap();
    package(&root.join("a-kb"), data.clone());
    for row in data.iter_mut().filter(|r| {
        r["id"]
            .as_str()
            .is_some_and(|id| id.starts_with("action:equivalence-"))
    }) {
        row["body"]["fields"]["equivalence_group"] = "fixture.shared".into();
    }
    package(&root.join("b-kb"), data.clone());
    data.iter_mut()
        .find(|r| r["id"] == "action:equivalence-2")
        .unwrap()["body"]["fields"]["equivalence_group"] = "fixture.separate".into();
    package(&root.join("c-kb"), data);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    let mut canonical_findings = None;
    for (variant, kb, selected_rules, count) in [
        ("a", "a-kb", &rules, 2),
        ("b", "b-kb", &rules, 1),
        ("c", "c-kb", &rules, 2),
        ("custom", "b-kb", &custom, 2),
    ] {
        let out = root.join(format!("{variant}-out"));
        scan(&input, &root.join(kb), selected_rules, &out);
        let report: Value =
            serde_json::from_slice(&std::fs::read(out.join("report.json")).unwrap()).unwrap();
        assert_eq!(report["findings"].as_array().unwrap().len(), 2);
        if variant == "custom" {
            assert!(report["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["description"] == "Caller-owned description"));
        } else if let Some(previous) = &canonical_findings {
            assert_eq!(&report["findings"], previous);
        } else {
            canonical_findings = Some(report["findings"].clone());
        }
        let html = std::fs::read_to_string(out.join("report.html")).unwrap();
        assert_eq!(
            html.split("<template")
                .next()
                .unwrap()
                .matches("data-finding-id=")
                .count(),
            count,
            "{variant}"
        );
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}

#[test]
fn same_executable_adds_japanese_copy_and_preserves_custom_rule_text() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("Example.java"), "import java.security.Signature; class Example { void f() throws Exception { Signature.getInstance(\"Ed448\"); } }").unwrap();
    let base = records();
    package(&root.join("a-kb"), base.clone());
    let mut changed_copy = base.clone();
    let english = changed_copy
        .iter_mut()
        .find(|r| r["id"] == "action:synthetic-java-en")
        .unwrap();
    english["body"]["fields"]["description"] = json!("Changed English source copy");
    package(&root.join("changed-copy-kb"), changed_copy);
    let impact = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .args(["kb", "diff"])
        .arg(root.join("a-kb"))
        .arg(root.join("changed-copy-kb"))
        .output()
        .unwrap();
    assert!(impact.status.success());
    let impact: Value = serde_json::from_slice(&impact.stdout).unwrap();
    assert!(impact["directly_affected_records"]
        .as_array()
        .unwrap()
        .contains(&json!("det:synthetic-java-handler")));
    let japanese = record(
        "action:synthetic-java-ja",
        json!({"kind":"message","action_id":"synthetic.java","language":"ja","fields":{"description":"KBから追加した日本語の説明 <script>unsafe()</script>","migration_hint":"KBから追加した確認事項。"},"steps":[],"references":[]}),
        false,
    );
    let mut updated = base.clone();
    updated.push(japanese.clone());
    package(&root.join("b-kb"), updated);
    let mut draft = japanese;
    draft["verification"] = json!("draft");
    let mut candidates = base;
    candidates.push(draft);
    package(&root.join("draft-kb"), candidates);
    rules(&root.join("rules"), true);
    rules(&root.join("custom-rules"), true);
    let custom_path = root.join("custom-rules/test.yml");
    let mut custom: Value = serde_json::from_slice(&std::fs::read(&custom_path).unwrap()).unwrap();
    custom[0]["description"] = json!("Custom author description");
    custom[0]["migration_hint"] = json!("Custom author follow-up");
    std::fs::write(&custom_path, serde_json::to_vec(&custom).unwrap()).unwrap();
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for (variant, kb, rule_dir) in [
        ("a", "a-kb", "rules"),
        ("b", "b-kb", "rules"),
        ("draft", "draft-kb", "rules"),
        ("custom", "b-kb", "custom-rules"),
    ] {
        let output = Command::new(binary)
            .arg("scan")
            .arg(&input)
            .arg("--kb-dir")
            .arg(root.join(kb))
            .arg("--rules-dir")
            .arg(root.join(rule_dir))
            .arg("--out-dir")
            .arg(root.join(format!("{variant}-out")))
            .args(["--lang", "ja", "--format", "all", "--inventory-json"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    let html = read("b-out/report.html");
    assert!(html.contains("KBから追加した日本語の説明 &lt;script&gt;unsafe()&lt;/script&gt;"));
    assert!(!html.contains("<script>unsafe()</script>"));
    assert!(read("b-out/report.rules.html").contains("KBから追加した確認事項。"));
    let markdown = read("b-out/report.md");
    assert!(markdown.contains("KBから追加した日本語の説明 &lt;script&gt;unsafe()&lt;/script&gt;"));
    for variant in ["a", "draft", "custom"] {
        let markdown = read(&format!("{variant}-out/report.md"));
        assert!(!markdown.contains("KBから追加した日本語の説明"));
        assert!(markdown.contains("日本語の説明が未登録"));
    }
    assert!(read("custom-out/report.md").contains("Custom author description"));
    assert!(read("custom-out/report.md").contains("Custom author follow-up"));
    let receipt: Value = serde_json::from_str(&read("b-out/scan.knowledge.v1.json")).unwrap();
    assert!(receipt["trace"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["id"] == "action:synthetic-java-ja"));
    let custom_receipt: Value =
        serde_json::from_str(&read("custom-out/scan.knowledge.v1.json")).unwrap();
    assert!(!custom_receipt["trace"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["id"] == "action:synthetic-java-ja"));
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}
