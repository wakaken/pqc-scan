use super::*;

#[test]
fn same_executable_updates_advice_conditions_without_treating_version_constraints_as_runtime() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    for (name, pom) in [
        ("exact", Some("24.0")),
        ("missing", None),
        ("constraint", Some("[24,30)")),
    ] {
        let input = root.join(name);
        std::fs::create_dir(&input).unwrap();
        std::fs::write(input.join("Example.java"), "import java.security.Signature; class Example { void f() throws Exception { Signature.getInstance(\"Ed448\"); } }").unwrap();
        if let Some(version) = pom {
            std::fs::write(input.join("pom.xml"), format!("<project><properties><java.version>{version}</java.version></properties></project>")).unwrap();
        }
    }
    rules(&root.join("rules"), true);
    let mut base = records();
    for (id, action, title) in [
        (
            "exact",
            "synthetic.declared-baseline",
            "Review this declared Java baseline",
        ),
        (
            "unknown",
            "synthetic.unknown-baseline",
            "Resolve the version; deployed support remains unknown",
        ),
    ] {
        base.push(record(&format!("action:advice-{id}-en"),json!({"kind":"message","action_id":format!("synthetic.variant.{id}"),"language":"en","fields":{"title":title,"priority":"planned","rationale":"Synthetic local advice, not a deployed capability assertion.","output_id":action},"steps":["Check the actual runtime and provider independently."],"references":[]}),false));
    }
    base.push(record("action:advice-exact-ja",json!({"kind":"message","action_id":"synthetic.variant.exact","language":"ja","fields":{"title":"KBで選択された版の確認事項","rationale":"宣言された版から実環境の対応状況を推測しません。"},"steps":["実環境のランタイムとプロバイダーを確認してください。"],"references":[]}),false));
    for (i, state) in ["missing", "constraint_or_unresolved"]
        .into_iter()
        .enumerate()
    {
        base.push(record(&format!("guidance:unknown-{i}"),json!({"kind":"recommendation","match_field":"source.language","match_value":"java","when":[{"operator":"equal","field":"runtime.java.hint_kind","value":state}],"order":20,"terminal":false,"action_ref":"action:advice-unknown-en"}),false));
    }
    for (variant, min) in [("a", "24.0"), ("b", "25.0")] {
        let mut data = base.clone();
        data.push(record("guidance:exact-version",json!({"kind":"recommendation","match_field":"source.language","match_value":"java","when":[{"operator":"version_range","field":"runtime.java.declared_version","min":min,"max_exclusive":"26.0"}],"order":10,"terminal":true,"action_ref":"action:advice-exact-en"}),false));
        package(&root.join(format!("{variant}-kb")), data);
    }
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for (out, input, kb) in [
        ("a", "exact", "a-kb"),
        ("b", "exact", "b-kb"),
        ("missing", "missing", "a-kb"),
        ("constraint", "constraint", "a-kb"),
    ] {
        scan(
            &root.join(input),
            &root.join(kb),
            &root.join("rules"),
            &root.join(format!("{out}-out")),
        );
    }
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    let ids = |report: Value| {
        report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|f| f["recommended_actions"].as_array().into_iter().flatten())
            .map(|a| a["action_id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert!(ids(read("a-out/report.json")).contains(&"synthetic.declared-baseline".into()));
    assert!(ids(read("b-out/report.json")).is_empty());
    for name in ["missing", "constraint"] {
        let actions = ids(read(&format!("{name}-out/report.json")));
        assert!(actions.contains(&"synthetic.unknown-baseline".into()));
        assert!(!actions.contains(&"synthetic.declared-baseline".into()));
    }
    let html = std::fs::read_to_string(root.join("a-out/report.html")).unwrap();
    assert!(html.contains("KBで選択された版の確認事項"));
    let receipt = read("a-out/scan.knowledge.v1.json");
    for id in [
        "guidance:exact-version",
        "action:advice-exact-en",
        "action:advice-exact-ja",
    ] {
        assert!(receipt["trace"]["records"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == id));
    }
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}
