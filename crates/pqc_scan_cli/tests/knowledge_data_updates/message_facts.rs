use super::*;

#[test]
fn same_executable_uses_one_changed_version_fact_for_advice_selection_and_copy() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("Example.java"), "import java.security.Signature; class Example { void f() throws Exception { Signature.getInstance(\"Ed448\"); } }").unwrap();
    std::fs::write(
        input.join("pom.xml"),
        "<project><properties><java.version>24.8</java.version></properties></project>",
    )
    .unwrap();
    rules(&root.join("rules"), true);
    for (variant, minimum, expired) in [
        ("a", "24.6", false),
        ("b", "25.0", false),
        ("expired", "25.0", true),
    ] {
        let mut data = records();
        let mut capability = record(
            "cap:synthetic-baseline",
            json!({"kind":"capability","subject":"library:synthetic","operation":"sign","algorithm_ref":"alg:synthetic-ed448","when":[{"operator":"version_range","field":"library.version","min":minimum,"max_exclusive":"30.0"},{"operator":"equal","field":"provider","value":"not_observed"}],"support":"supported","requirements":[]}),
            false,
        );
        if expired {
            capability["valid_until"] = json!("2026-12-01");
        }
        data.push(capability);
        for comparison in ["before", "at_least"] {
            for locale in ["en", "ja"] {
                data.push(record(&format!("action:synthetic-baseline-{comparison}-{locale}"), json!({"kind":"message","action_id":format!("synthetic.baseline.{comparison}"),"language":locale,"fields":{"output_id":format!("synthetic.baseline.{comparison}"),"title":format!("Catalog baseline {comparison}"),"priority":"planned","rationale":"Declared version comparison only; provider support is unknown."},"steps":[if locale=="ja" {"文書上の下限は{{kb:cap:synthetic-baseline#version_min}}です。配備先の対応は不明です。"} else {"Catalog minimum {{kb:cap:synthetic-baseline#version_min}}; deployed support is unknown."}],"references":[]}), false));
            }
            data.push(record(&format!("guidance:synthetic-baseline-{comparison}"), json!({"kind":"recommendation","match_field":"finding.rule_id","match_value":"PQC_JAVA_API","when":[{"operator":"version_baseline","field":"runtime.java.declared_version","capability_ref":"cap:synthetic-baseline","comparison":comparison}],"order":1,"terminal":true,"action_ref":format!("action:synthetic-baseline-{comparison}-en")}), false));
        }
        package(&root.join(format!("{variant}-kb")), data);
    }
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let digest = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for (variant, minimum, selected) in [
        ("a", "24.6", Some("at_least")),
        ("b", "25.0", Some("before")),
        ("expired", "25.0", None),
    ] {
        let out = root.join(format!("{variant}-out"));
        scan(
            &input,
            &root.join(format!("{variant}-kb")),
            &root.join("rules"),
            &out,
        );
        let report: Value =
            serde_json::from_slice(&std::fs::read(out.join("report.json")).unwrap()).unwrap();
        let actions: Vec<_> = report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|f| f["recommended_actions"].as_array().into_iter().flatten())
            .collect();
        if let Some(selected) = selected {
            assert!(!actions.is_empty());
            assert!(actions
                .iter()
                .all(|a| a["action_id"] == format!("synthetic.baseline.{selected}")));
            assert!(actions
                .iter()
                .all(|a| a["steps"][0].as_str().unwrap().contains(minimum)));
            let html = std::fs::read_to_string(out.join("report.html")).unwrap();
            assert!(html.contains(&format!("文書上の下限は{minimum}です")));
        } else {
            assert!(actions.is_empty());
        }
        let receipt: Value =
            serde_json::from_slice(&std::fs::read(out.join("scan.knowledge.v1.json")).unwrap())
                .unwrap();
        assert!(receipt["trace"]["records"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == "cap:synthetic-baseline"));
    }
    let diff = Command::new(binary)
        .args(["kb", "diff"])
        .arg(root.join("a-kb"))
        .arg(root.join("b-kb"))
        .output()
        .unwrap();
    assert!(diff.status.success());
    let diff: Value = serde_json::from_slice(&diff.stdout).unwrap();
    assert!(diff["directly_affected_records"]
        .as_array()
        .unwrap()
        .contains(&json!("guidance:synthetic-baseline-before")));
    assert_eq!(
        digest,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}

#[test]
fn same_executable_renders_both_locales_from_one_capability_fact_and_traces_it() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("Example.java"), "import java.security.Signature; class Example { void f() throws Exception { Signature.getInstance(\"Ed448\"); } }").unwrap();
    rules(&root.join("rules"), true);
    for (variant, minimum, expires) in [
        ("a", "41.2.0", false),
        ("b", "42.3.0", false),
        ("expired", "42.3.0", true),
    ] {
        let mut data = records();
        let mut capability = record(
            "cap:synthetic-message-version",
            json!({"kind":"capability","subject":"library:synthetic","operation":"sign","algorithm_ref":"alg:synthetic-ed448","when":[{"operator":"version_range","field":"library.version","min":minimum,"max_exclusive":"50.0.0"},{"operator":"equal","field":"provider","value":"not_observed"}],"support":"supported","requirements":["check_actual_provider"]}),
            false,
        );
        if expires {
            capability["valid_until"] = json!("2026-12-01");
        }
        data.push(capability);
        for (locale, title, step) in [
            ("en", "Review the documented version", "Catalog minimum {{kb:cap:synthetic-message-version#version_min}}; deployed support is unknown."),
            ("ja", "文書上の版を確認", "文書上の下限は{{kb:cap:synthetic-message-version#version_min}}です。配備先の対応は不明です。"),
        ] {
            data.push(record(&format!("action:synthetic-message-version-{locale}"), json!({"kind":"message","action_id":"synthetic.message.version","language":locale,"fields":{"output_id":"synthetic.message.version","title":title,"priority":"planned","rationale":"Synthetic catalog description, not deployment evidence."},"steps":[step],"references":[]}), false));
        }
        data.push(record("guidance:synthetic-message-version", json!({"kind":"recommendation","match_field":"finding.rule_id","match_value":"PQC_JAVA_API","when":[],"order":1,"terminal":true,"action_ref":"action:synthetic-message-version-en"}), false));
        package(&root.join(format!("{variant}-kb")), data);
    }
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let hash = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for (variant, minimum) in [
        ("a", Some("41.2.0")),
        ("b", Some("42.3.0")),
        ("expired", None),
    ] {
        let out = root.join(format!("{variant}-out"));
        scan(
            &input,
            &root.join(format!("{variant}-kb")),
            &root.join("rules"),
            &out,
        );
        let report: Value =
            serde_json::from_slice(&std::fs::read(out.join("report.json")).unwrap()).unwrap();
        let actions: Vec<_> = report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|f| f["recommended_actions"].as_array().into_iter().flatten())
            .collect();
        if let Some(minimum) = minimum {
            assert!(!actions.is_empty());
            assert!(actions
                .iter()
                .any(|a| a["steps"][0].as_str().unwrap().contains(minimum)));
            let html = std::fs::read_to_string(out.join("report.html")).unwrap();
            assert!(html.contains(&format!("文書上の下限は{minimum}です")));
            assert!(html.contains("配備先の対応は不明です"));
            let receipt: Value =
                serde_json::from_slice(&std::fs::read(out.join("scan.knowledge.v1.json")).unwrap())
                    .unwrap();
            assert!(receipt["trace"]["records"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["id"] == "cap:synthetic-message-version"));
        } else {
            assert!(actions.is_empty());
        }
        for entry in std::fs::read_dir(out).unwrap() {
            let path = entry.unwrap().path();
            if path.is_file() {
                assert!(!String::from_utf8_lossy(&std::fs::read(path).unwrap()).contains("{{kb:"));
            }
        }
    }
    let diff = Command::new(binary)
        .args(["kb", "diff"])
        .arg(root.join("a-kb"))
        .arg(root.join("b-kb"))
        .output()
        .unwrap();
    assert!(diff.status.success());
    let diff: Value = serde_json::from_slice(&diff.stdout).unwrap();
    assert!(diff["directly_affected_records"]
        .as_array()
        .unwrap()
        .contains(&json!("action:synthetic-message-version-ja")));
    assert_eq!(
        hash,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}
