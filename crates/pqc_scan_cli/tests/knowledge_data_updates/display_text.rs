use super::*;

#[test]
fn same_executable_adds_display_vocabulary_without_reclassifying_live_api_requests() {
    let f = Fixture::new();
    let root = &f.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("Example.java"), "// Ed448\nimport java.security.Signature; class Example { void f() throws Exception { Signature.getInstance(\"Ed448\"); } }\n").unwrap();
    let mut base = records();
    base.push(record("det:display-regex",json!({"kind":"detection","channel":"lexical","adapter":"regex.v1","language":null,"key":"DISPLAY_REFERENCE_TEST","target_ref":null,"values":{"file":"java.yml"},"message_ref":"action:synthetic-java-en","rule":{"id":"DISPLAY_REFERENCE_TEST","kind":"regex","scope":"code","pattern":"Ed448"}}),false));
    let mut extra = base.clone();
    extra.push(record("det:synthetic-display-ed448",json!({"kind":"detection","channel":"lexical","adapter":"lookup.v1","language":null,"key":"display.token:ED448","target_ref":null,"values":{"spelling":"Ed448"},"rule":null}),false));
    let binary =
        pqc_scan_knowledge::sha256(&std::fs::read(env!("CARGO_BIN_EXE_pqc-scan")).unwrap());
    let mut ids = Vec::new();
    for (name, rows, displayed) in [("before", base, false), ("after", extra, true)] {
        let kb = root.join(format!("{name}-kb"));
        let rules = root.join(format!("{name}-rules"));
        let out = root.join(format!("{name}-out"));
        package(&kb, rows);
        let r = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
            .args(["kb", "export-rules", "--kb-dir"])
            .arg(&kb)
            .arg("--out-dir")
            .arg(&rules)
            .output()
            .unwrap();
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        scan(&input, &kb, &rules, &out);
        let report: Value =
            serde_json::from_slice(&std::fs::read(out.join("report.json")).unwrap()).unwrap();
        let findings = report["findings"].as_array().unwrap();
        let comment = findings
            .iter()
            .find(|r| r["rule_id"] == "DISPLAY_REFERENCE_TEST" && r["location"]["line"] == 1)
            .unwrap();
        ids.push(comment["finding_id"].clone());
        assert_eq!(
            comment["severity"],
            if displayed { "info" } else { "medium" }
        );
        assert_eq!(
            comment["evidence"]["metadata"]["reference_kind"] == "display_text",
            displayed
        );
        let live = findings
            .iter()
            .find(|r| r["rule_id"] == "PQC_JAVA_API")
            .unwrap();
        assert_eq!(live["severity"], "medium");
        assert!(live["evidence"]["metadata"].get("reference_kind").is_none());
        let side: Value =
            serde_json::from_slice(&std::fs::read(out.join("scan.knowledge.v2.json")).unwrap())
                .unwrap();
        assert_eq!(
            trace_records(&side, root)
                .iter()
                .any(|r| r["id"] == "det:synthetic-display-ed448"),
            displayed
        );
    }
    assert_eq!(ids[0], ids[1]);
    assert_eq!(
        binary,
        pqc_scan_knowledge::sha256(&std::fs::read(env!("CARGO_BIN_EXE_pqc-scan")).unwrap())
    );
}
