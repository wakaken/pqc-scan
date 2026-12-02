use super::*;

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
