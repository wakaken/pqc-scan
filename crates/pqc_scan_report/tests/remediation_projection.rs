//! Document-aware machine guidance and legacy reader contracts; inputs stay static.
use pqc_scan_core::{scan_repository_native, NativeOptions, ScanConfig, ScanDocument, ScanResult};
use pqc_scan_report::{write_document_reports, write_reports, ReportFormat, ReportLanguage};
use pqc_scan_rules::RuleSet;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pqc100-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(dir.join("input")).unwrap();
        Self(dir)
    }
    fn input(&self, path: &str, text: &str) {
        let path = self.0.join("input").join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fn document(&self) -> ScanDocument {
        self.document_with(pqc_scan_knowledge::bundled_shared())
    }
    fn document_with(
        &self,
        kb: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
    ) -> ScanDocument {
        let rules = RuleSet::load_matchers_from_dir(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"),
        )
        .unwrap()
        .with_knowledge(kb);
        scan_repository_native(
            &ScanConfig {
                root: self.0.join("input"),
                threads: 1,
                ..Default::default()
            },
            &rules,
            &pqc_scan_detectors::default_detectors(),
            &NativeOptions::new(Some("task100/static")).unwrap(),
        )
        .unwrap()
    }
    fn report(&self, document: &ScanDocument, name: &str, lang: ReportLanguage) -> (Value, Value) {
        let dir = self.0.join(name);
        write_document_reports(document, None, false, &dir, ReportFormat::Json, lang).unwrap();
        write_document_reports(document, None, false, &dir, ReportFormat::Sarif, lang).unwrap();
        (
            load(&dir.join("report.json")),
            load(&dir.join("report.sarif")),
        )
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn load(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn schema() -> jsonschema::Validator {
    jsonschema::validator_for(
        &serde_json::from_str(include_str!("../../../schemas/remediation-v2.schema.json")).unwrap(),
    )
    .unwrap()
}
fn strip_metadata(value: &mut Value) {
    for finding in value["findings"].as_array_mut().unwrap() {
        if let Some(actions) = finding
            .get_mut("recommended_actions")
            .and_then(Value::as_array_mut)
        {
            for action in actions {
                action.as_object_mut().unwrap().remove("remediation");
            }
        }
    }
}

#[test]
fn complete_occurrence_guidance_is_canonical_schema_valid_and_legacy_readable() {
    let scratch = Scratch::new();
    scratch.input(
        "nginx/nginx.conf",
        "http {\n server {\n  ssl_protocols TLSv1.1;\n }\n}\n",
    );
    scratch.input(
        "client/ssh_config",
        "KexAlgorithms diffie-hellman-group1-sha1\n",
    );
    scratch.input(
        "server/sshd_config",
        "KexAlgorithms diffie-hellman-group1-sha1\n",
    );
    scratch.input(
        "apache/httpd.conf",
        "<VirtualHost 127.0.0.1:443>\n SSLEngine on\n SSLProtocol -all +TLSv1.0\n</VirtualHost>\n",
    );
    scratch.input(
        "front/haproxy.cfg",
        "frontend ingress\n bind 127.0.0.1:443 ssl crt cert.pem force-tlsv10\n",
    );
    scratch.input("back/haproxy.cfg", "backend origin\n server dedicated 127.0.0.1:444 ssl ca-file ca.pem verify required verifyhost localhost ssl-min-ver TLSv1.0\n");
    scratch.input(
        "unknown/ssh_config",
        "Include unknown\nKexAlgorithms diffie-hellman-group1-sha1\n",
    );
    let document = scratch.document();
    let original_native = serde_json::to_value(document.native().unwrap()).unwrap();
    let (mut en, sarif) = scratch.report(&document, "en", ReportLanguage::En);
    let (ja, ja_sarif) = scratch.report(&document, "ja", ReportLanguage::Ja);
    assert_eq!(en, ja);
    assert_eq!(sarif, ja_sarif);
    let kb = pqc_scan_knowledge::bundled();
    let mut concrete = std::collections::BTreeSet::new();
    for (finding, result) in en["findings"]
        .as_array()
        .unwrap()
        .iter()
        .zip(sarif["runs"][0]["results"].as_array().unwrap())
    {
        let actions = finding["recommended_actions"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert_eq!(result["properties"]["guidance"], json!(actions));
        for action in actions {
            let Some(meta) = action.get("remediation") else {
                continue;
            };
            assert!(schema().is_valid(meta), "{meta}");
            assert_eq!(meta["schema_version"], 2);
            for key in [
                "recipe_id",
                "message_id",
                "message_identity",
                "capability_refs",
                "evidence",
            ] {
                assert!(meta.get(key).is_none(), "private key {key}");
            }
            let model = document
                .legacy()
                .findings
                .iter()
                .find(|f| f.finding_id == finding["finding_id"])
                .unwrap();
            let selected = model
                .recommended_actions
                .iter()
                .find(|a| a.action_id == action["action_id"])
                .unwrap();
            let private = document
                .remediation_guidance(&model.finding_id, selected)
                .unwrap();
            let message = document
                .remediation_message(&model.finding_id, selected, "en")
                .unwrap();
            assert!(document.knowledge_record_ids().contains(&private.recipe_id));
            assert!(document.knowledge_record_ids().contains(&message.id));
            for capability in meta["capabilities"].as_array().unwrap() {
                assert!(!capability.as_str().unwrap().contains("cap:"));
            }
            for source in meta["sources"].as_array().unwrap() {
                assert!(kb.records().any(|r|matches!(&r.body,pqc_scan_knowledge::Body::Source{sha256,..} if *sha256==source["sha256"])));
                assert!(source.get("id").is_none() && source.get("source_ref").is_none());
            }
            let raw = serde_json::to_string(meta).unwrap();
            for token in [
                "task099",
                "tasks/099/",
                "cap:",
                "action:",
                "guidance:",
                "project.library",
            ] {
                assert!(!raw.contains(token), "leaked {token}");
            }
            if action
                .get("code_examples")
                .is_some_and(|v| !v.as_array().unwrap().is_empty())
            {
                concrete.insert(action["action_id"].as_str().unwrap().to_owned());
                assert_eq!(meta["applicability"], "conditional");
                assert_eq!(meta["role"], "primary");
                assert_eq!(meta["migration"]["stage"], "after_upgrade");
                assert!(!meta["prerequisites"].as_str().unwrap().is_empty());
                assert!(!meta["cautions"].as_str().unwrap().is_empty());
                assert!(!meta["validation"].as_str().unwrap().is_empty());
            }
        }
        assert!(result.get("fixes").is_none());
        assert!(result.get("artifactChanges").is_none());
    }
    assert_eq!(concrete.len(), 6);
    let sarif_schema: Value =
        serde_json::from_str(include_str!("schema/sarif-schema-2.1.0.json")).unwrap();
    assert!(jsonschema::options()
        .should_validate_formats(true)
        .build(&sarif_schema)
        .unwrap()
        .is_valid(&sarif));
    // Existing ScanResult deserialization ignores the optional supplement.
    let old_reader: ScanResult = serde_json::from_value(en.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(old_reader).unwrap(),
        serde_json::to_value(document.legacy()).unwrap()
    );
    write_reports(document.legacy(), &scratch.0.join("old"), ReportFormat::All).unwrap();
    let old = load(&scratch.0.join("old/report.json"));
    strip_metadata(&mut en);
    assert_eq!(en, old);
    let mut stripped_sarif = sarif;
    for rule in stripped_sarif["runs"][0]["tool"]["driver"]["rules"]
        .as_array_mut()
        .unwrap()
    {
        rule.as_object_mut().unwrap().remove("help");
    }
    for result in stripped_sarif["runs"][0]["results"].as_array_mut().unwrap() {
        result["properties"]
            .as_object_mut()
            .unwrap()
            .remove("guidance");
    }
    assert_eq!(stripped_sarif, load(&scratch.0.join("old/report.sarif")));
    for name in ["cbom.json", "dependency-sbom.json"] {
        assert_eq!(
            load(&scratch.0.join("en").join(name)),
            load(&scratch.0.join("old").join(name))
        );
    }
    assert_eq!(
        serde_json::to_value(document.native().unwrap()).unwrap(),
        original_native
    );
}

#[test]
fn absent_and_malformed_metadata_remain_distinct_from_matched() {
    let scratch = Scratch::new();
    scratch.input(
        "nginx.conf",
        "http {\n server {\n ssl_protocols TLSv1.1;\n }\n}\n",
    );
    let doc = scratch.document();
    let (value, _) = scratch.report(&doc, "valid", ReportLanguage::En);
    let meta = value["findings"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|f| f["recommended_actions"].as_array().unwrap())
        .find_map(|a| {
            a.get("remediation")
                .filter(|m| m["kind"] == "configuration")
        })
        .unwrap();
    assert!(schema().is_valid(meta));
    let mut boundary = meta.clone();
    boundary["unresolved_conditions"] = json!((0..258)
        .map(|i| format!("Confirm additional deployment prerequisite {i}."))
        .collect::<Vec<_>>());
    assert!(schema().is_valid(&boundary));
    boundary["unresolved_conditions"]
        .as_array_mut()
        .unwrap()
        .push(json!("one_too_many"));
    assert!(!schema().is_valid(&boundary));
    let roundtrip: Value = serde_json::from_str(&serde_json::to_string(meta).unwrap()).unwrap();
    assert_eq!(roundtrip, *meta);

    for (key, wrong) in [
        ("schema_version", json!(3)),
        ("reference_only", json!(false)),
        ("language", json!("ja")),
        ("applicability", json!("matched")),
        ("capabilities", json!([])),
        ("kind", json!("patch")),
        ("prerequisites", Value::Null),
    ] {
        let mut invalid = meta.clone();
        invalid[key] = wrong;
        assert!(!schema().is_valid(&invalid), "{key}");
    }
    for key in [
        "capabilities",
        "sources",
        "unresolved_conditions",
        "validation",
    ] {
        let mut invalid = meta.clone();
        invalid.as_object_mut().unwrap().remove(key);
        assert!(!schema().is_valid(&invalid), "{key}");
    }
    let mut invalid = meta.clone();
    invalid["fixes"] = json!([]);
    assert!(!schema().is_valid(&invalid));
    // An old reader can read an unknown/broken extension without changing legacy fields.
    let mut future = value.clone();
    future["findings"][0]["recommended_actions"][0]["remediation"] = json!({"schema_version":999});
    assert!(serde_json::from_value::<ScanResult>(future).is_ok());
    let finding = &doc.legacy().findings[0];
    let action = &finding.recommended_actions[0];
    assert!(doc.remediation_guidance("wrong-finding", action).is_none());
    assert!(doc
        .remediation_message("wrong-finding", action, "ja")
        .is_none());
    for part in 0..7 {
        let mut changed = action.clone();
        match part {
            0 => changed.action_id.push('!'),
            1 => changed.title.push('!'),
            2 => changed.priority.push('!'),
            3 => changed.rationale.push('!'),
            4 => changed.steps.push("custom".into()),
            5 => changed
                .references
                .push("https://example.invalid/custom".into()),
            _ => changed.code_examples.clear(),
        }
        assert!(doc
            .remediation_guidance(&finding.finding_id, &changed)
            .is_none());
        assert!(doc
            .remediation_message(&finding.finding_id, &changed, "en")
            .is_none());
    }
    assert!(doc
        .remediation_message(&finding.finding_id, action, "unsupported")
        .is_none());
}

fn modified_kb(
    mut edit: impl FnMut(&str, &mut Vec<Value>),
) -> std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let mut manifest = load(&root.join("manifest.json"));
    let mut files = std::collections::BTreeMap::new();
    for entry in manifest["files"].as_array_mut().unwrap() {
        let name = entry["path"].as_str().unwrap().to_owned();
        let mut bytes = fs::read(root.join(&name)).unwrap();
        if name.starts_with("curated/") {
            let mut rows: Vec<Value> = serde_json::from_slice(&bytes).unwrap();
            edit(&name, &mut rows);
            bytes = serde_json::to_vec(&rows).unwrap();
            entry["sha256"] = json!(pqc_scan_knowledge::sha256(&bytes));
        }
        files.insert(name, bytes);
    }
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    std::sync::Arc::new(pqc_scan_knowledge::KnowledgeSnapshot::from_files(files).unwrap())
}

#[test]
fn external_kb_long_citations_and_secrets_are_safe_without_narrowing_old_bounds() {
    let scratch = Scratch::new();
    scratch.input(
        "nginx.conf",
        "# password = 'SOURCE100_CANARY'\nhttp {\n server {\n ssl_protocols TLSv1.1;\n }\n}\n",
    );
    let long = "L".repeat(4097);
    let kb = modified_kb(|_, rows| {
        for row in rows {
            if row["body"]["kind"] == "message"
                && row["body"]["fields"]["output_id"] == "reference.nginx-tls"
            {
                row["body"]["fields"]["remediation.prerequisites"] = json!("Check backend; password = 'META100_CANARY'\n<img src=x onerror='DISPLAY100_ONLY'>");
                row["body"]["fields"]["remediation.cautions"] =
                    json!("token = 'CAUTION100_CANARY'");
                row["evidence"][0]["locator"] = json!(long.clone());
                row["evidence"][0]["scope"] =
                    json!(format!("{} password = 'EVIDENCE100_CANARY'", long));
            }
        }
    });
    let doc = scratch.document_with(kb);
    let (value, sarif) = scratch.report(&doc, "safe", ReportLanguage::En);
    let raw = serde_json::to_string(&json!([value, sarif])).unwrap();
    for secret in [
        "SOURCE100_CANARY",
        "META100_CANARY",
        "CAUTION100_CANARY",
        "EVIDENCE100_CANARY",
    ] {
        assert!(!raw.contains(secret), "{secret}");
    }
    assert!(raw.contains("DISPLAY100_ONLY")); // JSON data, never executable HTML.
    let action = value["findings"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|f| f["recommended_actions"].as_array().unwrap())
        .find(|a| a["action_id"] == "reference.nginx-tls")
        .unwrap();
    assert!(schema().is_valid(&action["remediation"]));
    assert_eq!(action["remediation"]["sources"][0]["locator"], long);
    assert!(action["remediation"]["sources"][0].get("scope").is_none());
    let finding = doc
        .legacy()
        .findings
        .iter()
        .find(|f| {
            f.recommended_actions
                .iter()
                .any(|a| a.action_id == "reference.nginx-tls")
        })
        .unwrap();
    let own = finding
        .recommended_actions
        .iter()
        .find(|a| a.action_id == "reference.nginx-tls")
        .unwrap();
    for lang in ["en", "ja"] {
        let message = doc
            .remediation_message(&finding.finding_id, own, lang)
            .unwrap();
        assert!(!serde_json::to_string(&message)
            .unwrap()
            .contains("META100_CANARY"));
    }
}

#[test]
fn common_help_does_not_merge_same_id_different_occurrence_conditions() {
    let scratch = Scratch::new();
    let input = "http {\n server {\n ssl_protocols TLSv1.1;\n }\n}\n";
    scratch.input("unknown/nginx.conf", input);
    scratch.input("declared/nginx.conf", input);
    scratch.input(
        "declared/package.json",
        "{\"dependencies\":{\"nginx\":\"1.28.1\"}}",
    );
    let js="import * as c from 'node:crypto'; const p=c.generateKeyPairSync('rsa',{modulusLength:2048}); const s=c.createSign('SHA256'); s.sign(p.privateKey);";
    scratch.input("old-node/app.js", js);
    scratch.input("new-node/app.js", js);
    scratch.input(
        "old-node/package.json",
        "{\"engines\":{\"node\":\"20.0.0\"}}",
    );
    scratch.input(
        "new-node/package.json",
        "{\"engines\":{\"node\":\"25.9.0\"}}",
    );
    // Unrelated declarations must not change nginx's scoped version.
    let doc = scratch.document();
    let (_, sarif) = scratch.report(&doc, "grouped", ReportLanguage::En);
    let results = sarif["runs"][0]["results"].as_array().unwrap();
    assert!(results.len() >= 4);
    let variants: Vec<_> = results
        .iter()
        .flat_map(|r| r["properties"]["guidance"].as_array().unwrap())
        .filter(|a| {
            a["remediation"]["migration"]["component"]
                .as_str()
                .is_some_and(|s| s.contains("node"))
        })
        .collect();
    assert!(variants
        .iter()
        .any(|a| a["remediation"]["migration"]["declared_version"]["state"] == "below"));
    assert!(variants
        .iter()
        .any(|a| a["remediation"]["migration"]["declared_version"]["state"] == "at_or_above"));
    for rule in sarif["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap()
    {
        let same: Vec<_> = results
            .iter()
            .filter(|r| r["ruleId"] == rule["id"])
            .collect();
        let text = rule["help"]["text"].as_str().unwrap();
        assert!(text.contains("advisory reference material"));
        assert!(text.contains("properties.guidance"));
        for a in &variants {
            if same
                .iter()
                .any(|r| r["properties"]["guidance"].as_array().unwrap().contains(a))
                && !same
                    .iter()
                    .all(|r| r["properties"]["guidance"].as_array().unwrap().contains(a))
            {
                assert!(!text.contains(&serde_json::to_string_pretty(a).unwrap()));
            }
        }
        if let Some((_, shared)) = text.split_once("reference examples):\n") {
            let actions: Vec<Value> = serde_json::from_str(shared).unwrap();
            assert!(actions.iter().all(|a| same
                .iter()
                .all(|r| r["properties"]["guidance"].as_array().unwrap().contains(a))));
        }
    }
    // Enough repeated occurrences to exercise deterministic bounded projection.
    for index in 0..24 {
        scratch.input(&format!("repeated/{index}/nginx.conf"), input);
    }
    let repeated = scratch.document();
    let (en, s) = scratch.report(&repeated, "repeat", ReportLanguage::En);
    assert_eq!(
        en["findings"].as_array().unwrap().len(),
        s["runs"][0]["results"].as_array().unwrap().len()
    );
    assert!(serde_json::to_vec(&s).unwrap().len() < 4 * 1024 * 1024);
}

#[test]
fn external_unknown_checks_remain_distinct_and_never_expose_their_private_keys() {
    let scratch = Scratch::new();
    scratch.input(
        "nginx.conf",
        "http {\n server {\n ssl_protocols TLSv1.1;\n }\n}\n",
    );
    let kb = modified_kb(|_, rows| {
        for row in rows {
            if row["id"] == "cap:task099-nginx-tls-configure_groups" {
                for name in ["feature.extra_a", "feature.extra_b"] {
                    row["body"]["when"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!({"operator":"equal","field":name,"value":"true"}));
                }
            }
        }
    });
    let doc = scratch.document_with(kb);
    let (json, sarif) = scratch.report(&doc, "unknown", ReportLanguage::En);
    let meta = json["findings"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|f| f["recommended_actions"].as_array().unwrap())
        .find_map(|a| {
            a.get("remediation")
                .filter(|m| m["kind"] == "configuration")
        })
        .unwrap();
    assert!(schema().is_valid(meta));
    let checks = meta["unresolved_conditions"].as_array().unwrap();
    let extra: Vec<_> = checks
        .iter()
        .filter_map(Value::as_str)
        .filter(|s| s.contains("additional environment prerequisite"))
        .collect();
    assert_eq!(extra.len(), 2);
    assert_ne!(extra[0], extra[1]);
    let public = serde_json::to_string(&json!([json, sarif])).unwrap();
    for key in ["feature.extra_a", "feature.extra_b", "cap:task099"] {
        assert!(!public.contains(key));
    }
}
