use super::*;

fn read(path: PathBuf) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}
fn export(knowledge: &Path, destination: &Path) {
    let output = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .args(["kb", "export-rules", "--kb-dir"])
        .arg(knowledge)
        .arg("--out-dir")
        .arg(destination)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn same_executable_registers_a_new_go_import_without_parser_changes() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    for (name, text) in [
        ("yes.go", "package example\nimport alias `crypto/ecdh`\n"),
        (
            "no.go",
            "package example\n// import \"crypto/ecdh\"\nvar path = \"crypto/ecdh\"\n",
        ),
        ("no.txt", "import \"crypto/ecdh\"\n"),
    ] {
        std::fs::write(input.join(name), text).unwrap();
    }
    let base = records();
    let mut added = base.clone();
    added.push(record("det:synthetic-go-import", json!({
        "kind":"detection", "channel":"lexical", "adapter":"regex.v1", "language":null,
        "key":"REGISTERED_GO_ECDH_IMPORT", "target_ref":null,
        "values":{"file":"go.yml","selector":"go_import"},
        "message_ref":"action:synthetic-java-en",
        "rule":{"id":"REGISTERED_GO_ECDH_IMPORT","kind":"regex","scope":"code","pattern":"crypto/ecdh"}
    }), false));
    let digest =
        pqc_scan_knowledge::sha256(&std::fs::read(env!("CARGO_BIN_EXE_pqc-scan")).unwrap());
    for (name, rows, count) in [("a", base, 0), ("b", added, 1)] {
        let kb = root.join(format!("{name}-kb"));
        let rules = root.join(format!("{name}-rules"));
        let output = root.join(format!("{name}-out"));
        package(&kb, rows);
        export(&kb, &rules);
        scan(&input, &kb, &rules, &output);
        let report = read(output.join("report.json"));
        let findings = report["findings"].as_array().unwrap();
        assert_eq!(findings.len(), count);
        if count > 0 {
            assert_eq!(findings[0]["rule_id"], "REGISTERED_GO_ECDH_IMPORT");
            assert!(findings[0]["location"]["file"]
                .as_str()
                .unwrap()
                .ends_with("yes.go"));
        }
    }
    assert_eq!(
        digest,
        pqc_scan_knowledge::sha256(&std::fs::read(env!("CARGO_BIN_EXE_pqc-scan")).unwrap())
    );
}

#[test]
fn same_executable_registers_a_new_rule_id_for_an_existing_handler() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("Example.java"), "import java.security.Signature; class Example { void f() throws Exception { Signature.getInstance(\"Ed448\"); } }").unwrap();
    let base = records();
    let mut added = base
        .iter()
        .find(|r| r["id"] == "det:synthetic-java-handler")
        .unwrap()
        .clone();
    added["id"] = json!("det:registered-java-handler");
    added["body"]["key"] = json!("REGISTERED_JAVA_SIGNATURE");
    added["body"]["rule"]["id"] = json!("REGISTERED_JAVA_SIGNATURE");
    let mut both = base.clone();
    both.push(added.clone());
    let mut only_added: Vec<_> = base
        .iter()
        .filter(|r| r["id"] != "det:synthetic-java-handler")
        .cloned()
        .collect();
    only_added.push(added);
    for (name, rows) in [("a", base), ("b", both), ("c", only_added)] {
        package(&root.join(format!("{name}-kb")), rows);
        export(
            &root.join(format!("{name}-kb")),
            &root.join(format!("{name}-rules")),
        );
    }
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let digest = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for (name, count) in [("a", 1), ("b", 2), ("c", 1)] {
        scan(
            &input,
            &root.join(format!("{name}-kb")),
            &root.join(format!("{name}-rules")),
            &root.join(format!("{name}-out")),
        );
        let report = read(root.join(format!("{name}-out/report.json")));
        let findings = report["findings"].as_array().unwrap();
        assert_eq!(findings.len(), count);
        for finding in findings {
            assert!(finding["evidence"]["metadata"]["source_resolution"].is_string());
        }
        if name != "a" {
            assert!(findings
                .iter()
                .any(|f| f["rule_id"] == "REGISTERED_JAVA_SIGNATURE"));
        }
    }
    // An equal custom ID/pattern without an admitted registration stays generic.
    let custom = root.join("custom-rules");
    std::fs::create_dir(&custom).unwrap();
    let known_rules = pqc_scan_rules::RuleSet::load_from_dir(&root.join("a-rules")).unwrap();
    let mut rule = serde_json::to_value(known_rules.get("PQC_JAVA_API").unwrap()).unwrap();
    rule["id"] = json!("REGISTERED_JAVA_SIGNATURE");
    std::fs::write(
        custom.join("custom.yml"),
        serde_json::to_vec(&json!([rule])).unwrap(),
    )
    .unwrap();
    scan(
        &input,
        &root.join("a-kb"),
        &custom,
        &root.join("custom-out"),
    );
    let report = read(root.join("custom-out/report.json"));
    assert!(report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .all(|f| f["evidence"]["metadata"].get("source_resolution").is_none()));
    assert_eq!(
        digest,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}
