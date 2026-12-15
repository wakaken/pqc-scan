#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "knowledge_data_updates/cache_loading.rs"]
mod cache_loading;
#[path = "knowledge_data_updates/cmake_alias.rs"]
mod cmake_alias;
#[path = "knowledge_data_updates/display_text.rs"]
mod display_text;
#[path = "knowledge_data_updates/java_constructor.rs"]
mod java_constructor;
#[path = "knowledge_data_updates/protocol.rs"]
mod protocol;
#[path = "knowledge_data_updates/remediation.rs"]
mod remediation;
#[path = "knowledge_data_updates/rsa_modulus.rs"]
mod rsa_modulus;
#[path = "knowledge_data_updates/ruby_pqc.rs"]
mod ruby_pqc;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
};

// Decode a v2 integrity trace against the exact test package. Private IDs stay
// test-side; the exported receipt contains descriptions, digests and citations.
fn trace_records(receipt: &Value, root: &Path) -> Vec<Value> {
    let digest = receipt["knowledge"]["sha256"].as_str().unwrap();
    let mut candidates = Vec::new();
    for entry in std::fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() && entry.path().join("manifest.json").is_file() {
            if let Ok(kb) = pqc_scan_knowledge::KnowledgeSnapshot::load(&entry.path()) {
                candidates.push(kb);
            }
        }
    }
    let bundled = pqc_scan_knowledge::bundled();
    let kb = candidates
        .iter()
        .find(|kb| kb.digest() == digest)
        .unwrap_or_else(|| {
            assert_eq!(bundled.digest(), digest);
            bundled
        });
    let by_hash: BTreeMap<_, _> = kb
        .records()
        .map(|r| {
            (
                pqc_scan_knowledge::sha256(&serde_json::to_vec(r).unwrap()),
                r.id.clone(),
            )
        })
        .collect();
    let sources = receipt["trace"]["sources"].as_array().unwrap();
    assert!(sources
        .iter()
        .enumerate()
        .all(|(i, s)| s["number"] == i + 1 && s.get("id").is_none()));
    receipt["trace"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            assert!(r.get("id").is_none() && r.get("source_ids").is_none());
            assert!(r["description"].as_str().is_some_and(|s| !s.is_empty()));
            assert!(r["sources"].as_array().unwrap().iter().all(|n| n
                .as_u64()
                .is_some_and(|i| i >= 1 && i <= sources.len() as u64)));
            let id = by_hash
                .get(r["sha256"].as_str().unwrap())
                .expect("trace must refer to the exact selected KB record");
            let record = kb.record(id).unwrap();
            let expected: std::collections::BTreeSet<_> = record
                .evidence
                .iter()
                .map(|e| {
                    serde_json::to_value(
                        pqc_scan_core::knowledge::public::source(kb.record(&e.source_ref).unwrap())
                            .unwrap(),
                    )
                    .unwrap()
                    .to_string()
                })
                .collect();
            let actual: std::collections::BTreeSet<_> = r["sources"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| {
                    let mut source = sources[n.as_u64().unwrap() as usize - 1].clone();
                    source.as_object_mut().unwrap().remove("number");
                    // Compare the complete public citation, including title, URL,
                    // edition and authority, rather than accepting any valid number.
                    source.to_string()
                })
                .collect();
            assert_eq!(
                actual, expected,
                "trace source number must name the selected record's actual evidence"
            );
            json!({"id":id})
        })
        .collect()
}

#[test]
fn public_trace_rejects_a_valid_number_for_the_wrong_source() {
    let fixture = Fixture::new();
    let kb = pqc_scan_knowledge::bundled();
    let record = kb.records().find(|r| r.evidence.len() == 1).unwrap();
    let mut source = serde_json::to_value(
        pqc_scan_core::knowledge::public::source(
            kb.record(&record.evidence[0].source_ref).unwrap(),
        )
        .unwrap(),
    )
    .unwrap();
    source["number"] = json!(1);
    let mut receipt = json!({"knowledge":{"sha256":kb.digest()},"trace":{"records":[{"description":"Selected knowledge","sha256":pqc_scan_knowledge::sha256(&serde_json::to_vec(record).unwrap()),"sources":[1]}],"sources":[source]}});
    assert_eq!(trace_records(&receipt, &fixture.0).len(), 1);
    let mut wrong = receipt["trace"]["sources"][0].clone();
    wrong["number"] = json!(2);
    wrong["title"] = json!("A different valid document citation");
    receipt["trace"]["sources"]
        .as_array_mut()
        .unwrap()
        .push(wrong);
    receipt["trace"]["records"][0]["sources"] = json!([2]);
    assert!(std::panic::catch_unwind(|| trace_records(&receipt, &fixture.0)).is_err());
}

struct Fixture(PathBuf);
static NEXT_FIXTURE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pqc-kb-data-proof-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT_FIXTURE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn record(id: &str, body: Value, source: bool) -> Value {
    json!({"id":id,"verification":"verified","reviewed_by":"synthetic-test-only-authority","reviewed_at":"2026-12-02",
        "evidence":if source {json!([])} else {json!([{"source_ref":"src:synthetic-ed448","locator":"synthetic fixture","scope":"Test-only controlled claims; not production admission."}])},
        "valid_from":null,"valid_until":null,"supersedes":[],"body":body})
}
const ED448_PATTERN: &str = r#"Signature\s*\.\s*getInstance\(\s*"Ed448""#;

fn records() -> Vec<Value> {
    // Ed448 is a real JCA name; these synthetic claims exercise transport of
    // reviewed records, and are not an independently verified production seed.
    let mut records = vec![
        record(
            "src:synthetic-ed448",
            json!({"kind":"source","authority":"synthetic_fixture","publisher":"test fixture","document":"synthetic test data","edition":"1","publication_status":"test_only","uri":"https://example.invalid/synthetic-test","retrieved_at":"2026-12-02","sha256":pqc_scan_knowledge::sha256(b"synthetic test"),"license":"test fixture"}),
            true,
        ),
        record(
            "alg:synthetic-ed448",
            json!({"kind":"algorithm","name":"Ed448","family_ref":null,"upstream":null,"unmapped_reason":"Isolated synthetic fixture, not a production registry mapping.","legacy":{"namespace":"named","identifier":"Ed448","purpose":"reference","parameters":{}},"components":[]}),
            false,
        ),
        record(
            "det:synthetic-ed448",
            json!({"kind":"detection","channel":"source_api","adapter":"identity.v1","language":null,"key":"named:Ed448","target_ref":"alg:synthetic-ed448","values":{},"rule":null}),
            false,
        ),
        record(
            "det:synthetic-source-ed448",
            json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"java","key":"source.recognized:Ed448","target_ref":"alg:synthetic-ed448","values":{},"rule":null}),
            false,
        ),
    ];
    records.push(record("action:synthetic-java-en",json!({"kind":"message","action_id":"synthetic.java","language":"en","fields":{"category":"CryptoAPI","severity":"medium","risk":"quantum-vulnerable","confidence":"0.9","migration_hint":"Review the referenced signing algorithm.","description":"Test data-driven API registration."},"steps":[],"references":[]}),false));
    records.push(record("det:synthetic-java-handler", json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"PQC_JAVA_API","target_ref":null,
        "values":{"file":"java.yml","handler":"JavaPqc"},"message_ref":"action:synthetic-java-en",
        "rule":{"id":"PQC_JAVA_API","kind":"tree_sitter","scope":"java","pattern":ED448_PATTERN}}),false));
    for (name, value) in [
        (
            "construction",
            json!({"type":"text","value":"classical_public_key"}),
        ),
        (
            "standardization",
            json!({"type":"text","value":"classical_standard"}),
        ),
        ("purpose", json!({"type":"text","value":"signature"})),
        ("quantum", json!({"type":"text","value":"vulnerable"})),
        ("parameters_known", json!({"type":"boolean","value":true})),
        ("classical_concerns", json!({"type":"texts","value":[]})),
    ] {
        records.push(record(&format!("claim:synthetic-{name}"),json!({"kind":"assessment","subject_ref":"alg:synthetic-ed448","property":name,"value":value,"when":[]}),false));
    }
    records
}
fn package(destination: &Path, additional: Vec<Value>) {
    package_edition(destination, additional, None);
}
fn package_edition(destination: &Path, additional: Vec<Value>, catalog_edition: Option<&str>) {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let mut manifest: Value =
        serde_json::from_slice(&std::fs::read(source.join("manifest.json")).unwrap()).unwrap();
    if let Some(edition) = catalog_edition {
        manifest["assessment_catalog_version"] = json!(edition);
        manifest["data_version"] = json!("0.6.1");
    }
    let mut files: BTreeMap<String, Vec<u8>> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            let name = f["path"].as_str().unwrap();
            (name.to_owned(), std::fs::read(source.join(name)).unwrap())
        })
        .collect();
    // A synthetic A/B catalog is complete in itself. Production admissions must
    // not supply hidden identities, selectors or assessment facts to this proof.
    for entry in manifest["files"].as_array_mut().unwrap() {
        if entry["role"] == "curated" {
            let bytes = b"[]\n".to_vec();
            let name = entry["path"].as_str().unwrap().to_owned();
            entry["sha256"] = json!(pqc_scan_knowledge::sha256(&bytes));
            files.insert(name, bytes);
        }
    }
    // The synthetic package just cleared all production records, including
    // occurrence descriptors; declare only the semantics used by this fixture.
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|cap| cap != "remediation-guidance.v1");
    if additional.iter().any(|r| {
        r["body"]["fields"]
            .as_object()
            .is_some_and(|fields| fields.keys().any(|k| k.starts_with("remediation.")))
    }) {
        manifest["required_capabilities"]
            .as_array_mut()
            .unwrap()
            .push(json!("remediation-guidance.v1"));
        manifest["required_capabilities"]
            .as_array_mut()
            .unwrap()
            .sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    }
    let path = "curated/detection/synthetic-test.yml";
    let bytes = serde_json::to_vec(&additional).unwrap();
    manifest["files"]
        .as_array_mut()
        .unwrap()
        .push(json!({"path":path,"sha256":pqc_scan_knowledge::sha256(&bytes),"role":"curated"}));
    manifest["files"]
        .as_array_mut()
        .unwrap()
        .sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    files.insert(path.into(), bytes);
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    let snapshot = pqc_scan_knowledge::KnowledgeSnapshot::from_files(files.clone()).unwrap();
    if let Ok(rules) = pqc_scan_rules::RuleSet::from_knowledge(std::sync::Arc::new(snapshot)) {
        manifest["generated_rules"] = json!(rules.definitions_sha256());
        files.insert(
            "manifest.json".into(),
            serde_json::to_vec(&manifest).unwrap(),
        );
    }
    for (path, bytes) in files {
        let path = destination.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
}
fn rules(path: &Path, enabled: bool) {
    std::fs::create_dir_all(path).unwrap();
    let pattern = if enabled {
        ED448_PATTERN
    } else {
        "UNMATCHED_KB_TEST_PATTERN"
    };
    std::fs::write(path.join("test.yml"),serde_json::to_vec(&json!([{"id":"PQC_JAVA_API","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-vulnerable","confidence":0.9,"migration_hint":"Review the referenced signing algorithm.","pattern":pattern,"scope":"java","description":"Test data-driven API registration."}])).unwrap()).unwrap();
}
fn scan(input: &Path, knowledge: &Path, rules: &Path, out: &Path) {
    let output = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("scan")
        .arg(input)
        .arg("--kb-dir")
        .arg(knowledge)
        .arg("--rules-dir")
        .arg(rules)
        .arg("--out-dir")
        .arg(out)
        .args([
            "--inventory-json",
            "--policy-profile",
            "migration-review-v2",
            "--repository-scope",
            "synthetic/test",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn same_executable_consumes_added_api_identity_assessment_and_presentation_data() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(input.join("Example.java"),"import java.security.Signature; class Example { void request() throws Exception { Signature.getInstance(\"Ed448\"); } }\n").unwrap();
    package(&root.join("a-kb"), vec![]);
    package(&root.join("b-kb"), records());
    rules(&root.join("a-rules"), false);
    let generated = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .args(["kb", "export-rules", "--kb-dir"])
        .arg(root.join("b-kb"))
        .arg("--out-dir")
        .arg(root.join("b-rules"))
        .output()
        .unwrap();
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let diff = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .args(["kb", "diff"])
        .arg(root.join("a-kb"))
        .arg(root.join("b-kb"))
        .output()
        .unwrap();
    assert!(
        diff.status.success(),
        "{}",
        String::from_utf8_lossy(&diff.stderr)
    );
    let diff: Value = serde_json::from_slice(&diff.stdout).unwrap();
    assert!(diff["changes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["id"] == "alg:synthetic-ed448" && r["change"] == "added"));
    assert!(diff["directly_affected_records"]
        .as_array()
        .unwrap()
        .contains(&json!("claim:synthetic-quantum")));
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let before = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    scan(
        &input,
        &root.join("a-kb"),
        &root.join("a-rules"),
        &root.join("a-out"),
    );
    scan(
        &input,
        &root.join("b-kb"),
        &root.join("b-rules"),
        &root.join("b-out"),
    );
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    assert_eq!(
        read("a-out/report.json")["findings"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    let b = read("b-out/report.json");
    assert_eq!(b["findings"].as_array().unwrap().len(), 1);
    assert_eq!(b["findings"][0]["rule_id"], "PQC_JAVA_API");
    assert_eq!(
        b["findings"][0]["description"],
        "Test data-driven API registration."
    );
    assert_eq!(
        b["findings"][0]["evidence"]["metadata"]["source_resolution"],
        "explicit_api_request"
    );
    let inventory = read("b-out/scan.inventory.v1.json");
    assert!(inventory["assets"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["kind"] == "algorithm" && a["attributes"]["identifier"] == "Ed448"));
    let v2 = read("b-out/scan.assessment.v2.json");
    assert_eq!(v2["schema_version"], 2);
    assert!(v2["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "Ed448"
            && a["algorithm"]["quantum"] == "vulnerable"));
    let schema: Value = serde_json::from_slice(
        &std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../schemas/assessment-v2.schema.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    assert!(
        validator.is_valid(&v2),
        "{:?}",
        validator.iter_errors(&v2).collect::<Vec<_>>()
    );
    let provenance = read("b-out/scan.knowledge.v2.json");
    assert_eq!(provenance["knowledge"]["sha256"], v2["knowledge"]["sha256"]);
    assert_eq!(provenance["evaluation"]["schema_version"], 2);
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(root.join("b-kb/manifest.json")).unwrap()).unwrap();
    assert_eq!(provenance["rules"]["sha256"], manifest["generated_rules"]);
    let ids: Vec<_> = trace_records(&provenance, root)
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_owned())
        .collect();
    for id in [
        "alg:synthetic-ed448",
        "det:synthetic-ed448",
        "det:synthetic-source-ed448",
        "claim:synthetic-quantum",
        "det:synthetic-java-handler",
        "action:synthetic-java-en",
    ] {
        assert!(
            ids.iter().any(|found| found == id),
            "missing consulted knowledge record {id}"
        );
    }
    assert_eq!(
        provenance["trace"]["sources"][0]["title"],
        "Synthetic test input"
    );
    let published = provenance["artifacts"]["files"].as_object().unwrap();
    assert!(published.contains_key("scan.assessment.v2.json"));
    assert!(!published.contains_key("scan.knowledge.v2.json"));
    for (name, receipt) in published {
        let bytes = std::fs::read(root.join("b-out").join(name)).unwrap();
        assert_eq!(receipt["sha256"], pqc_scan_knowledge::sha256(&bytes));
        assert_eq!(receipt["bytes"], bytes.len());
    }
    let schema: Value = serde_json::from_slice(
        &std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../schemas/knowledge-v2.schema.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    assert!(
        validator.is_valid(&provenance),
        "{:?}",
        validator.iter_errors(&provenance).collect::<Vec<_>>()
    );
    assert!(!root.join("b-out/scan.assessment.v1.json").exists());
    assert!(std::fs::read_to_string(root.join("b-out/report.html"))
        .unwrap()
        .contains("PQC_JAVA_API"));
}

#[test]
fn same_executable_adds_cipher_selector_and_preserves_mode_without_pqc_replacement() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(
        input.join("cipher.rb"),
        "cipher = OpenSSL::Cipher.new('aes-256-ctr')\n",
    )
    .unwrap();
    std::fs::write(
        input.join("registered.rb"),
        "cipher = CipherBox::Factory.create('aes-256-ctr')\n",
    )
    .unwrap();
    let shadow = root.join("shadow");
    std::fs::create_dir(&shadow).unwrap();
    for (file, source) in [
        (
            "shadow.rb",
            "CipherBox = custom\nCipherBox::Factory.create('aes-256-ctr')\n",
        ),
        (
            "reopen.rb",
            "module CipherBox; end\nCipherBox::Factory.create('aes-256-ctr')\n",
        ),
        ("unknown.rb", "CipherBox::Factory.other('aes-256-ctr')\n"),
    ] {
        std::fs::write(shadow.join(file), source).unwrap();
    }
    let pattern = r"\b(?:OpenSSL::Cipher\.new|CipherBox::Factory\.create)";
    let metadata = json!({"id":"API_RUBY_OPENSSL_CIPHER","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.9,"migration_hint":"Review cipher parameters.","pattern":pattern,"scope":"ruby","description":"Synthetic cipher selector test."});
    let rules_dir = root.join("rules");
    std::fs::create_dir(&rules_dir).unwrap();
    std::fs::write(
        rules_dir.join("test.yml"),
        serde_json::to_vec(&json!([metadata])).unwrap(),
    )
    .unwrap();
    let mut common = records();
    common.push(record("det:synthetic-ruby-handler", json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"API_RUBY_OPENSSL_CIPHER","target_ref":null,
        "values":{"file":"ruby.yml","handler":"RubyCipher","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.9","migration_hint":"Review cipher parameters.","description":"Synthetic cipher selector test."},
        "rule":{"id":"API_RUBY_OPENSSL_CIPHER","kind":"tree_sitter","scope":"ruby","pattern":pattern}}),false));
    for (i, key) in [
        "source.ruby.namespace:OpenSSL",
        "source.ruby.class:OpenSSL::Cipher",
        "source.ruby.constructor:OpenSSL::Cipher:new",
    ]
    .iter()
    .enumerate()
    {
        common.push(record(&format!("det:synthetic-ruby-api-{i}"), json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"ruby","key":key,"target_ref":null,"values":{},"rule":null}), false));
    }
    package(&root.join("a-kb"), common.clone());
    for (i, key) in [
        "source.ruby.namespace:CipherBox",
        "source.ruby.class:CipherBox::Factory",
        "source.ruby.constructor:CipherBox::Factory:create",
    ]
    .iter()
    .enumerate()
    {
        common.push(record(&format!("det:synthetic-ruby-new-api-{i}"), json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"ruby","key":key,"target_ref":null,"values":{},"rule":null}), false));
    }
    common.push(record("alg:synthetic-aes-256",json!({"kind":"algorithm","name":"AES-256","family_ref":null,"upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"named","identifier":"AES-256","purpose":"reference","parameters":{}},"components":[]}),false));
    common.push(record("det:synthetic-aes-identity",json!({"kind":"detection","channel":"public_identifier","adapter":"identity.v1","language":null,"key":"named:AES-256","target_ref":"alg:synthetic-aes-256","values":{},"rule":null}),false));
    common.push(record("det:synthetic-cipher-ctr",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"ruby","key":"source.recognized:aes-256-ctr","target_ref":"alg:synthetic-aes-256","values":{"param.key_bits":"256","param.mode":"CTR","selector.ruby_cipher":"true"},"rule":null}),false));
    for (property, value) in [
        ("purpose", json!({"type":"text","value":"encryption"})),
        ("construction", json!({"type":"text","value":"symmetric"})),
        ("quantum", json!({"type":"text","value":"generic_search"})),
        ("parameters_known", json!({"type":"boolean","value":true})),
    ] {
        common.push(record(&format!("claim:synthetic-aes-{property}"),json!({"kind":"assessment","subject_ref":"alg:synthetic-aes-256","property":property,"value":value,"when":[]}),false));
    }
    package(&root.join("b-kb"), common);
    let context = root.join("context.json");
    std::fs::write(&context, r#"{"version":1,"use_case":"encryption"}"#).unwrap();
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let before = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b"] {
        let output = Command::new(binary)
            .arg("scan")
            .arg(&input)
            .arg("--kb-dir")
            .arg(root.join(format!("{variant}-kb")))
            .arg("--rules-dir")
            .arg(&rules_dir)
            .arg("--out-dir")
            .arg(root.join(format!("{variant}-out")))
            .args([
                "--inventory-json",
                "--policy-profile",
                "migration-review-v2",
                "--assessment-context",
            ])
            .arg(&context)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    scan(
        &shadow,
        &root.join("b-kb"),
        &rules_dir,
        &root.join("shadow-out"),
    );
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    let algorithms = |value: Value| {
        value["assets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["kind"] == "algorithm")
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(read("shadow-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    let report = read("b-out/report.json");
    let files = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["location"]["file"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        files,
        std::collections::BTreeSet::from(["cipher.rb", "registered.rb"])
    );
    assert!(algorithms(read("a-out/scan.inventory.v1.json")).is_empty());
    let found = algorithms(read("b-out/scan.inventory.v1.json"));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["attributes"]["identifier"], "AES-256");
    assert_eq!(found[0]["attributes"]["parameters"]["mode"], "CTR");
    assert_eq!(found[0]["attributes"]["parameters"]["key_bits"], "256");
    let assessment = read("b-out/scan.assessment.v2.json");
    let assessed = assessment["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["algorithm"]["identifier"] == "AES-256")
        .unwrap();
    assert_eq!(assessed["algorithm"]["purpose"], "encryption");
    assert_eq!(assessed["algorithm"]["quantum"], "generic_search");
    assert!(assessment["asset_policies"]
        .as_array()
        .unwrap()
        .iter()
        .all(|p| p["candidates"].as_array().unwrap().is_empty()));
    let receipt = read("b-out/scan.knowledge.v2.json");
    assert!(trace_records(&receipt, root)
        .iter()
        .any(|r| r["id"] == "det:synthetic-cipher-ctr"));
}

#[test]
fn same_executable_adds_a_c_api_and_keeps_shadowing_and_argument_privacy() {
    // RSA_check_key_ex is a documented, deprecated OpenSSL API, absent from
    // the baseline low-level table. The fixture asserts a source reference,
    // never execution, private-key validity, deployment or signing purpose.
    // https://docs.openssl.org/3.5/man3/RSA_check_key/
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(
        input.join("accepted.c"),
        "void inspect(void) { RSA_check_key_ex(secret_credential_input, \"PQC_KB_PRIVATE_ARG_SENTINEL\"); }\n",
    )
    .unwrap();
    let shadow = root.join("shadow");
    std::fs::create_dir(&shadow).unwrap();
    std::fs::write(shadow.join("custom.c"),"int RSA_check_key_ex(void *key, void *cb) { return 0; } void inspect(void) { RSA_check_key_ex(secret_credential_input, \"PQC_KB_PRIVATE_ARG_SENTINEL\"); }\n").unwrap();
    let rules_dir = root.join("rules");
    std::fs::create_dir(&rules_dir).unwrap();
    let pattern = r"\bRSA_(?:new|sign)\b";
    std::fs::write(rules_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"C_FAMILY_CRYPTO_API","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.9,"migration_hint":"Review the cryptographic source reference.","pattern":pattern,"scope":"c","description":"Synthetic C API registration test."}])).unwrap()).unwrap();
    let mut common = records();
    common.push(record("det:synthetic-c-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"C_FAMILY_CRYPTO_API","target_ref":null,"values":{"file":"c.yml","handler":"CFamilyClassical","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.9","migration_hint":"Review the cryptographic source reference.","description":"Synthetic C API registration test."},"rule":{"id":"C_FAMILY_CRYPTO_API","kind":"tree_sitter","scope":"c","pattern":pattern}}),false));
    common.push(record("alg:synthetic-rsa",json!({"kind":"algorithm","name":"RSA","family_ref":null,"upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"named","identifier":"RSA","purpose":"reference","parameters":{}},"components":[]}),false));
    common.push(record("det:synthetic-rsa-identity",json!({"kind":"detection","channel":"public_identifier","adapter":"identity.v1","language":null,"key":"named:RSA","target_ref":"alg:synthetic-rsa","values":{},"rule":null}),false));
    common.push(record("det:synthetic-source-rsa",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.source_api:RSA","target_ref":"alg:synthetic-rsa","values":{},"rule":null}),false));
    for (property, value) in [
        ("purpose", json!({"type":"text","value":"unknown"})),
        ("quantum", json!({"type":"text","value":"vulnerable"})),
        ("parameters_known", json!({"type":"boolean","value":false})),
    ] {
        common.push(record(&format!("claim:synthetic-rsa-{property}"),json!({"kind":"assessment","subject_ref":"alg:synthetic-rsa","property":property,"value":value,"when":[]}),false));
    }
    package(&root.join("a-kb"), common.clone());
    common.push(record("det:synthetic-c-display",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.display_api:RSA_check_key_ex","target_ref":null,"values":{"name":"RSA_check_key_ex"},"rule":null}),false));
    common.push(record("det:synthetic-c-check-key",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"c","key":"source.c.api:RSA_check_key_ex","target_ref":"alg:synthetic-rsa","values":{"role":"low_level"},"rule":null}),false));
    package(&root.join("b-kb"), common.clone());
    let mut wrong_language = common;
    wrong_language.last_mut().unwrap()["body"]["language"] = json!("cpp");
    package(&root.join("wrong-language-kb"), wrong_language);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let before = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    scan(&input, &root.join("a-kb"), &rules_dir, &root.join("a-out"));
    scan(&input, &root.join("b-kb"), &rules_dir, &root.join("b-out"));
    scan(
        &input,
        &root.join("wrong-language-kb"),
        &rules_dir,
        &root.join("wrong-language-out"),
    );
    scan(
        &shadow,
        &root.join("b-kb"),
        &rules_dir,
        &root.join("shadow-out"),
    );
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    assert!(read("a-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(read("wrong-language-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert_eq!(
        read("b-out/report.json")["findings"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(read("shadow-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    let displayed = std::fs::read_to_string(root.join("b-out/report.json")).unwrap();
    assert!(displayed.contains("RSA_check_key_ex"));
    let provenance = read("b-out/scan.knowledge.v2.json");
    assert!(trace_records(&provenance, root)
        .iter()
        .any(|r| r["id"] == "det:synthetic-c-display"));
    let receipt = read("shadow-out/scan.knowledge.v2.json");
    assert!(
        trace_records(&receipt, root)
            .iter()
            .any(|r| r["id"] == "det:synthetic-c-check-key"),
        "condition/shadowing checks must be traceable even with no retained finding"
    );
    let assessment = read("b-out/scan.assessment.v2.json");
    let rsa = assessment["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["algorithm"]["identifier"] == "RSA")
        .unwrap();
    assert_eq!(rsa["algorithm"]["purpose"], "unknown");
    assert_eq!(rsa["algorithm"]["parameters_known"], false);
    assert_eq!(rsa["algorithm"]["quantum"], "vulnerable");
    for file in std::fs::read_dir(root.join("b-out")).unwrap() {
        let bytes = std::fs::read(file.unwrap().path()).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("PQC_KB_PRIVATE_ARG_SENTINEL"));
    }
}

#[test]
fn same_executable_adds_public_der_identity_and_shape_constraints() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    let certificate = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../pqc_scan_detectors/tests/fixtures/certificates/ed25519.der");
    std::fs::copy(certificate, input.join("public.der")).unwrap();
    let rules_dir = root.join("rules");
    std::fs::create_dir(&rules_dir).unwrap();
    std::fs::write(rules_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"CERT_KB_TEST","kind":"certificate","category":"Certificate","severity":"medium","risk":"quantum-uncertain","confidence":0.9,"migration_hint":"Review the public signature algorithm.","pattern":"^1\\.3\\.101\\.112$","scope":"signature_oid","description":"Synthetic public DER knowledge test."}])).unwrap()).unwrap();
    let mut common = records();
    package(&root.join("a-kb"), common.clone());
    common.push(record("alg:synthetic-ed25519",json!({"kind":"algorithm","name":"Ed25519","family_ref":null,"upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"named","identifier":"Ed25519","purpose":"reference","parameters":{}},"components":[]}),false));
    common.push(record("det:synthetic-oid-ed25519",json!({"kind":"detection","channel":"public_identifier","adapter":"identity.v1","language":null,"key":"oid:1.3.101.112","target_ref":"alg:synthetic-ed25519","values":{},"rule":null}),false));
    for role in ["public_key", "signature"] {
        common.push(record(&format!("det:synthetic-der-{role}"),json!({"kind":"detection","channel":"public_identifier","adapter":"public-der.v1","language":null,"key":format!("der.{role}:1.3.101.112"),"target_ref":"alg:synthetic-ed25519","values":{"encoding":"raw_fixed","parameters":"absent"},"rule":null}),false));
    }
    for (property, value) in [
        ("public_key_bytes", json!({"type":"integer","value":32})),
        ("signature_bytes", json!({"type":"integer","value":64})),
        ("purpose", json!({"type":"text","value":"signature"})),
        ("quantum", json!({"type":"text","value":"vulnerable"})),
        ("parameters_known", json!({"type":"boolean","value":true})),
    ] {
        common.push(record(&format!("claim:synthetic-ed25519-{property}"),json!({"kind":"assessment","subject_ref":"alg:synthetic-ed25519","property":property,"value":value,"when":[]}),false));
    }
    package(&root.join("b-kb"), common.clone());
    let length = common
        .iter_mut()
        .find(|r| r["id"] == "claim:synthetic-ed25519-public_key_bytes")
        .unwrap();
    length["body"]["value"]["value"] = json!(33);
    package(&root.join("bad-length-kb"), common);
    let binary = Path::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let before = pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap());
    for variant in ["a", "b", "bad-length"] {
        scan(
            &input,
            &root.join(format!("{variant}-kb")),
            &rules_dir,
            &root.join(format!("{variant}-out")),
        );
    }
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |variant: &str, file: &str| {
        serde_json::from_slice::<Value>(
            &std::fs::read(root.join(format!("{variant}-out")).join(file)).unwrap(),
        )
        .unwrap()
    };
    let a = read("a", "report.json");
    let b = read("b", "report.json");
    assert_eq!(a["findings"].as_array().unwrap().len(), 1);
    assert_eq!(b["findings"].as_array().unwrap().len(), 1);
    assert_eq!(
        a["findings"][0]["evidence"]["metadata"]["public_key_algorithm"],
        "1.3.101.112"
    );
    assert_eq!(
        b["findings"][0]["evidence"]["metadata"]["public_key_algorithm"],
        "Ed25519"
    );
    let assessment = read("b", "scan.assessment.v2.json");
    assert!(assessment["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "Ed25519"
            && a["algorithm"]["quantum"] == "vulnerable"));
    let receipt = read("b", "scan.knowledge.v2.json");
    let ids: Vec<_> = trace_records(&receipt, root)
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_owned())
        .collect();
    for id in [
        "det:synthetic-der-public_key",
        "det:synthetic-der-signature",
        "claim:synthetic-ed25519-public_key_bytes",
        "claim:synthetic-ed25519-signature_bytes",
    ] {
        assert!(
            ids.iter().any(|found| found == id),
            "missing public DER query {id}"
        );
    }
    // A changed length never suppresses the public OID finding or known quantum
    // exposure. It makes extraction incomplete, not a cryptographic rejection.
    let bad = read("bad-length", "scan.assessment.v2.json");
    assert!(bad["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "Ed25519"
            && a["algorithm"]["quantum"] == "vulnerable"));
    let inventory_b = read("b", "scan.inventory.v1.json");
    let inventory_bad = read("bad-length", "scan.inventory.v1.json");
    assert_ne!(inventory_b["observations"], inventory_bad["observations"]);
    // Reinterpret the exact same v1 saved bytes with A/B knowledge. No collection
    // is repeated and no old assessment result is silently relabeled.
    for variant in ["a", "b"] {
        let out = root.join(format!("reassessed-{variant}"));
        let result = Command::new(binary)
            .arg("assess")
            .arg(root.join("b-out/scan.inventory.v1.json"))
            .args([
                "--input-format",
                "inventory-v1",
                "--as-of",
                "2027-01-01T00:00:00Z",
            ])
            .arg("--kb-dir")
            .arg(root.join(format!("{variant}-kb")))
            .arg("--out-dir")
            .arg(&out)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(!out.join("migration.assessment.v1.json").exists());
        let report: Value = serde_json::from_slice(
            &std::fs::read(out.join("migration.assessment.v2.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(report["version"], 2);
        assert_eq!(report["input"]["schema_version"], 1);
        assert_eq!(report["knowledge"]["reference_date"], "2027-01-01");
        let names: Vec<_> = report["targets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["technical"]["identifier"].as_str().unwrap())
            .collect();
        if variant == "a" {
            assert!(names.iter().all(|n| *n == "unknown"));
        } else {
            assert!(names.contains(&"Ed25519"));
        }
        let receipt: Value =
            serde_json::from_slice(&std::fs::read(out.join("scan.knowledge.v2.json")).unwrap())
                .unwrap();
        assert!(receipt["rules"].is_null());
        assert_eq!(
            receipt["trace"]["coverage"],
            "saved_observation_projection_and_migration_decisions"
        );
        for (file, receipt) in receipt["artifacts"]["files"].as_object().unwrap() {
            assert_eq!(
                receipt["sha256"],
                pqc_scan_knowledge::sha256(&std::fs::read(out.join(file)).unwrap())
            );
        }
        assert!(
            std::fs::read_to_string(out.join(pqc_scan_report::MIGRATION_HTML))
                .unwrap()
                .contains("migration.assessment.v2.json")
        );
    }
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
}

#[test]
fn same_executable_adds_python_import_resolution_and_keeps_alias_privacy() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    std::fs::create_dir(&input).unwrap();
    // Deliberately malformed API arity exercises source privacy, not execution
    // or a claim that this call can successfully generate a key.
    std::fs::write(input.join("accepted.py"),"from cryptography.hazmat.primitives.asymmetric.mlkem import MLKEM768PrivateKey as Key\nmaterial = \"PQC_KB_PY_PRIVATE_ARG_SENTINEL\"\nkey = Key.generate(material)\n").unwrap();
    let shadow = root.join("shadow");
    std::fs::create_dir(&shadow).unwrap();
    std::fs::write(
        shadow.join("untrusted.py"),
        "from unrelated import MLKEM768PrivateKey\nMLKEM768PrivateKey.generate()\n",
    )
    .unwrap();
    let rules_dir = root.join("rules");
    std::fs::create_dir(&rules_dir).unwrap();
    let pattern = r"(?:mlkem\.)?MLKEM768PrivateKey\.generate\(";
    std::fs::write(rules_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"PQC_PYTHON_API","kind":"tree_sitter","category":"PQC","severity":"info","risk":"quantum-uncertain","confidence":0.8,"migration_hint":"Verify the referenced key generation API and backend.","pattern":pattern,"scope":"python","description":"Synthetic Python module registration test."}])).unwrap()).unwrap();
    let mut common = records();
    common.push(record("det:synthetic-python-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"PQC_PYTHON_API","target_ref":null,"values":{"file":"python.yml","handler":"PythonPqc","category":"PQC","severity":"info","risk":"quantum-uncertain","confidence":"0.8","migration_hint":"Verify the referenced key generation API and backend.","description":"Synthetic Python module registration test."},"rule":{"id":"PQC_PYTHON_API","kind":"tree_sitter","scope":"python","pattern":pattern}}),false));
    package(&root.join("a-kb"), common.clone());
    common.push(record("alg:synthetic-ml-kem-768",json!({"kind":"algorithm","name":"ML-KEM-768","family_ref":null,"upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"named","identifier":"ML-KEM-768","purpose":"reference","parameters":{}},"components":[]}),false));
    for (id, adapter, key, channel, target, values) in [
        (
            "det:synthetic-python-module",
            "lookup.v1",
            "source.python.module:cryptography.hazmat.primitives.asymmetric.mlkem",
            "source_type",
            None,
            json!({"canonical_prefix":"mlkem"}),
        ),
        (
            "det:synthetic-python-generation",
            "lookup.v1",
            "source.python.generation:mlkem.MLKEM768PrivateKey.generate",
            "source_api",
            Some("alg:synthetic-ml-kem-768"),
            json!({}),
        ),
        (
            "det:synthetic-python-source",
            "lookup.v1",
            "source.source_api:ML-KEM-768",
            "source_api",
            Some("alg:synthetic-ml-kem-768"),
            json!({}),
        ),
        (
            "det:synthetic-python-identity",
            "identity.v1",
            "named:ML-KEM-768",
            "public_identifier",
            Some("alg:synthetic-ml-kem-768"),
            json!({}),
        ),
    ] {
        common.push(record(id,json!({"kind":"detection","channel":channel,"adapter":adapter,"language":if adapter=="identity.v1" {Value::Null}else{json!("python")},"key":key,"target_ref":target,"values":values,"rule":null}),false));
    }
    for (property, value) in [
        (
            "purpose",
            json!({"type":"text","value":"key_establishment"}),
        ),
        (
            "quantum",
            json!({"type":"text","value":"designed_resistant"}),
        ),
        ("parameters_known", json!({"type":"boolean","value":true})),
    ] {
        common.push(record(&format!("claim:synthetic-python-{property}"),json!({"kind":"assessment","subject_ref":"alg:synthetic-ml-kem-768","property":property,"value":value,"when":[]}),false));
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
        &shadow,
        &root.join("b-kb"),
        &rules_dir,
        &root.join("shadow-out"),
    );
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    assert!(read("a-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert_eq!(
        read("b-out/report.json")["findings"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(read("shadow-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(read("b-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "ML-KEM-768"
            && a["algorithm"]["quantum"] == "designed_resistant"));
    let receipt = read("b-out/scan.knowledge.v2.json");
    for id in [
        "det:synthetic-python-module",
        "det:synthetic-python-generation",
    ] {
        assert!(trace_records(&receipt, root).iter().any(|r| r["id"] == id));
    }
    for file in std::fs::read_dir(root.join("b-out")).unwrap() {
        assert!(
            !String::from_utf8_lossy(&std::fs::read(file.unwrap().path()).unwrap())
                .contains("PQC_KB_PY_PRIVATE_ARG_SENTINEL")
        );
    }
}

#[test]
fn same_executable_adds_node_key_selector_and_preserves_scope_and_privacy() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let shadow = root.join("shadow");
    let rules_dir = root.join("rules");
    for dir in [&input, &shadow, &rules_dir] {
        std::fs::create_dir(dir).unwrap();
    }
    // Public algorithm selectors are references, never execution/capability proof.
    std::fs::write(input.join("accepted.js"), "const crypto = require('node:crypto');\nconst material = 'PQC_KB_NODE_PRIVATE_ARG_SENTINEL';\nconst key = crypto.generateKeyPairSync('ed448', { privateKeyEncoding: { type: 'pkcs8', format: 'pem', passphrase: material } });\n").unwrap();
    std::fs::write(input.join("accepted.ts"), "import { generateKeyPairSync as makeKey } from 'node:crypto';\nmakeKey('ed448', {privateKeyEncoding: {passphrase: 'PQC_KB_NODE_PRIVATE_DIRECT_SENTINEL'}});\n").unwrap();
    for (name, source) in [
        ("import.js", "import { generateKeyPairSync } from 'unrelated'; generateKeyPairSync('ed448');"),
        ("parameter.js", "function f(crypto) { crypto.generateKeyPairSync('ed448'); }"),
        ("write.js", "let crypto = require('node:crypto'); crypto = custom; crypto.generateKeyPairSync('ed448');"),
        ("local.js", "function generateKeyPairSync(x) {} generateKeyPairSync('ed448');"),
    ] {
        std::fs::write(shadow.join(name), source).unwrap();
    }
    let pattern = r#"generateKeyPairSync\(['"]ed448['"]"#;
    std::fs::write(rules_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"PQC_NODE_API","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-vulnerable","confidence":0.8,"migration_hint":"Review the referenced signing algorithm.","pattern":pattern,"scope":"javascript,typescript","description":"Synthetic Node selector registration test."}])).unwrap()).unwrap();
    let mut common = records();
    common.push(record("det:synthetic-node-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"PQC_NODE_API","target_ref":null,"values":{"file":"node.yml","handler":"NodePqc","category":"CryptoAPI","severity":"medium","risk":"quantum-vulnerable","confidence":"0.8","migration_hint":"Review the referenced signing algorithm.","description":"Synthetic Node selector registration test."},"rule":{"id":"PQC_NODE_API","kind":"tree_sitter","scope":"javascript,typescript","pattern":pattern}}),false));
    package(&root.join("a-kb"), common.clone());
    for (id, key, target, values) in [
        ("module", "source.node.module:node:crypto", None, json!({})),
        (
            "api",
            "source.node.api:generateKeyPairSync",
            None,
            json!({"role":"keypair","selector_index":"0","returns_keypair":"true"}),
        ),
        (
            "type",
            "source.node.type:ed448",
            Some("alg:synthetic-ed448"),
            json!({}),
        ),
        (
            "source",
            "source.source_api:Ed448",
            Some("alg:synthetic-ed448"),
            json!({}),
        ),
    ] {
        common.push(record(&format!("det:synthetic-node-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":null,"key":key,"target_ref":target,"values":values,"rule":null}),false));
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
        &shadow,
        &root.join("b-kb"),
        &rules_dir,
        &root.join("shadow-out"),
    );
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    assert!(read("a-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert_eq!(
        read("b-out/report.json")["findings"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(read("shadow-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(read("b-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "Ed448"
            && a["algorithm"]["quantum"] == "vulnerable"));
    let receipt = read("b-out/scan.knowledge.v2.json");
    for id in [
        "det:synthetic-node-module",
        "det:synthetic-node-api",
        "det:synthetic-node-type",
    ] {
        assert!(trace_records(&receipt, root).iter().any(|r| r["id"] == id));
    }
    for file in std::fs::read_dir(root.join("b-out")).unwrap() {
        let bytes = std::fs::read(file.unwrap().path()).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(!text.contains("PQC_KB_NODE_PRIVATE_ARG_SENTINEL"));
        assert!(!text.contains("PQC_KB_NODE_PRIVATE_DIRECT_SENTINEL"));
    }
}

#[test]
fn same_executable_adds_rust_crate_types_and_keeps_local_names_unknown() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let shadow = root.join("shadow");
    let rules_dir = root.join("rules");
    for dir in [&input, &shadow, &rules_dir] {
        std::fs::create_dir(dir).unwrap();
    }
    std::fs::write(input.join("accepted.rs"), "use ml_kem::MlKem768 as Kem;\nfn request() { let (dk, ek) = Kem::generate(&mut rng); ek.encapsulate(&mut rng); dk.decapsulate(&ct); }\n").unwrap();
    // Deliberately invalid API argument tests protection, not execution.
    std::fs::write(input.join("privacy.rs"), "use ml_kem::MlKem768; fn request() { let material = \"PQC_KB_RUST_PRIVATE_ARG_SENTINEL\"; MlKem768::generate(material); }\n").unwrap();
    std::fs::write(shadow.join("local.rs"), "mod ml_kem { pub struct MlKem768; } fn request() { ml_kem::MlKem768::generate(&mut rng); }\n").unwrap();
    std::fs::write(
        shadow.join("untrusted.rs"),
        "use unrelated::MlKem768; fn request() { MlKem768::generate(&mut rng); }\n",
    )
    .unwrap();
    let pattern = r"(?:ml_kem::|MlKem768::generate\()";
    std::fs::write(rules_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"PQC_RUST_API","kind":"tree_sitter","category":"PQC","severity":"info","risk":"quantum-uncertain","confidence":0.8,"migration_hint":"Review the referenced Rust API.","pattern":pattern,"scope":"rust","description":"Synthetic Rust crate registration test."}])).unwrap()).unwrap();
    let mut common = records();
    common.push(record("det:synthetic-rust-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"PQC_RUST_API","target_ref":null,"values":{"file":"rust.yml","handler":"RustPqc","category":"PQC","severity":"info","risk":"quantum-uncertain","confidence":"0.8","migration_hint":"Review the referenced Rust API.","description":"Synthetic Rust crate registration test."},"rule":{"id":"PQC_RUST_API","kind":"tree_sitter","scope":"rust","pattern":pattern}}),false));
    package(&root.join("a-kb"), common.clone());
    for (id, name) in [
        ("alg:synthetic-rust-family", "ML-KEM"),
        ("alg:synthetic-rust-768", "ML-KEM-768"),
    ] {
        common.push(record(id,json!({"kind":"algorithm","name":name,"family_ref":null,"upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"named","identifier":name,"purpose":"reference","parameters":{}},"components":[]}),false));
    }
    for (id, key, target, values) in [
        (
            "crate",
            "source.rust.crate:ml_kem",
            Some("alg:synthetic-rust-family"),
            json!({"tuple_keypair":"true"}),
        ),
        (
            "type",
            "source.rust.type:ml_kem::MlKem768",
            Some("alg:synthetic-rust-768"),
            json!({}),
        ),
        (
            "generation",
            "source.rust.generation:ml_kem::generate",
            None,
            json!({}),
        ),
        (
            "encapsulate",
            "source.rust.receiver:ml_kem::encapsulate",
            None,
            json!({"tuple_index":"1"}),
        ),
        (
            "decapsulate",
            "source.rust.receiver:ml_kem::decapsulate",
            None,
            json!({"tuple_index":"0"}),
        ),
        (
            "source-family",
            "source.source_api:ML-KEM",
            Some("alg:synthetic-rust-family"),
            json!({}),
        ),
        (
            "source-768",
            "source.source_api:ML-KEM-768",
            Some("alg:synthetic-rust-768"),
            json!({}),
        ),
    ] {
        common.push(record(&format!("det:synthetic-rust-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"rust","key":key,"target_ref":target,"values":values,"rule":null}),false));
    }
    for (property, value) in [
        (
            "purpose",
            json!({"type":"text","value":"key_establishment"}),
        ),
        (
            "quantum",
            json!({"type":"text","value":"designed_resistant"}),
        ),
        ("parameters_known", json!({"type":"boolean","value":true})),
    ] {
        common.push(record(&format!("claim:synthetic-rust-{property}"),json!({"kind":"assessment","subject_ref":"alg:synthetic-rust-768","property":property,"value":value,"when":[]}),false));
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
        &shadow,
        &root.join("b-kb"),
        &rules_dir,
        &root.join("shadow-out"),
    );
    assert_eq!(
        before,
        pqc_scan_knowledge::sha256(&std::fs::read(binary).unwrap())
    );
    let read = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    assert!(read("a-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(read("shadow-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(!read("b-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(read("b-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "ML-KEM-768"
            && a["algorithm"]["quantum"] == "designed_resistant"));
    let receipt = read("b-out/scan.knowledge.v2.json");
    for id in ["crate", "type", "generation", "encapsulate", "decapsulate"] {
        assert!(
            trace_records(&receipt, root)
                .iter()
                .any(|r| r["id"] == format!("det:synthetic-rust-{id}")),
            "missing {id}"
        );
    }
    for file in std::fs::read_dir(root.join("b-out")).unwrap() {
        assert!(
            !String::from_utf8_lossy(&std::fs::read(file.unwrap().path()).unwrap())
                .contains("PQC_KB_RUST_PRIVATE_ARG_SENTINEL")
        );
    }
}

#[test]
fn same_executable_adds_csharp_types_parameter_symbols_and_receiver_operations() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let shadow = root.join("shadow");
    let unknown = root.join("unknown");
    let rules_dir = root.join("rules");
    for dir in [&input, &shadow, &unknown, &rules_dir] {
        std::fs::create_dir(dir).unwrap();
    }
    std::fs::write(input.join("Accepted.cs"), "using Kem = System.Security.Cryptography.MLKem; using Suite = System.Security.Cryptography.MLKemAlgorithm; class Example { void Request() { var key = Kem.GenerateKey(Suite.MLKem768); key.Encapsulate(new byte[1088], new byte[32]); } }\n").unwrap();
    // Invalid input to the real API exercises privacy, not execution.
    std::fs::write(input.join("Privacy.cs"), "using System.Security.Cryptography; class Example { void Request() { string material = \"PQC_KB_CSHARP_PRIVATE_ARG_SENTINEL\"; MLKem.GenerateKey(material); } }\n").unwrap();
    std::fs::write(shadow.join("Unrelated.cs"), "using Kem = Unrelated.MLKem; class Example { void Request() { Kem.GenerateKey(custom); } }\n").unwrap();
    std::fs::write(shadow.join("Local.cs"), "class MLKem { public static void GenerateKey(object x) {} } class Example { void Request() { MLKem.GenerateKey(custom); } }\n").unwrap();
    std::fs::write(unknown.join("Unknown.cs"), "using System.Security.Cryptography; class Example { void Request() { var key = MLKem.GenerateKey(dynamicAlgorithm); key.Encapsulate(buffer, secret); } }\n").unwrap();
    std::fs::write(unknown.join("Lookalike.cs"), "using System.Security.Cryptography; class Example { void Request() { var key = MLKem.GenerateKey(MLKemAlgorithm.Confusable); key.Encapsulate(buffer, secret); } }\n").unwrap();
    std::fs::write(unknown.join("WrongMethod.cs"), "using System.Security.Cryptography; class Example { void Request() { var key = MLKem.ImportMLDsaPrivateKey(MLKemAlgorithm.MLKem768, material); key.Encapsulate(buffer, secret); } }\n").unwrap();
    let pattern = r"MLKem(?:Algorithm)?";
    std::fs::write(rules_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"CSHARP_PQC_API","kind":"tree_sitter","category":"PQC","severity":"info","risk":"quantum-uncertain","confidence":0.8,"migration_hint":"Review the referenced C# API and parameters.","pattern":pattern,"scope":"csharp","description":"Synthetic C# registration test."}])).unwrap()).unwrap();
    let mut common = records();
    common.push(record("det:synthetic-csharp-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"CSHARP_PQC_API","target_ref":null,"values":{"file":"csharp.yml","handler":"CSharpPqc","category":"PQC","severity":"info","risk":"quantum-uncertain","confidence":"0.8","migration_hint":"Review the referenced C# API and parameters.","description":"Synthetic C# registration test."},"rule":{"id":"CSHARP_PQC_API","kind":"tree_sitter","scope":"csharp","pattern":pattern}}),false));
    package(&root.join("a-kb"), common.clone());
    common.push(record("family:synthetic-csharp-ml-kem",json!({"kind":"algorithm","name":"ML-KEM","family_ref":null,"upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"family","identifier":"ML-KEM","purpose":"reference","parameters":{}},"components":[]}),false));
    for (id, name) in [
        ("alg:synthetic-csharp-family", "ML-KEM"),
        ("alg:synthetic-csharp-768", "ML-KEM-768"),
    ] {
        common.push(record(id,json!({"kind":"algorithm","name":name,"family_ref":"family:synthetic-csharp-ml-kem","upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"named","identifier":name,"purpose":"reference","parameters":{}},"components":[]}),false));
    }
    common.push(record("alg:synthetic-csharp-lookalike",json!({"kind":"algorithm","name":"ML-KEM-Lookalike","family_ref":null,"upstream":null,"unmapped_reason":"Synthetic adversarial family-prefix fixture only.","legacy":{"namespace":"named","identifier":"ML-KEM-Lookalike","purpose":"reference","parameters":{}},"components":[]}),false));
    common.push(record("det:synthetic-csharp-lookalike",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"csharp","key":"source.csharp.parameter:System.Security.Cryptography.MLKemAlgorithm.Confusable","target_ref":"alg:synthetic-csharp-lookalike","values":{},"rule":null}),false));
    for (id, key, target, values) in [
        (
            "class",
            "source.csharp.class:System.Security.Cryptography.MLKem",
            Some("alg:synthetic-csharp-family"),
            json!({"role":"pqc","rule":"CSHARP_PQC_API"}),
        ),
        (
            "parameter-family",
            "source.csharp.parameter_family:System.Security.Cryptography.MLKemAlgorithm",
            Some("alg:synthetic-csharp-family"),
            json!({}),
        ),
        (
            "parameter",
            "source.csharp.parameter:System.Security.Cryptography.MLKemAlgorithm.MLKem768",
            Some("alg:synthetic-csharp-768"),
            json!({}),
        ),
        (
            "factory",
            "source.csharp.factory:pqc:ML-KEM:GenerateKey",
            None,
            json!({"selector_required":"true","selector":"argument0"}),
        ),
        (
            "operation",
            "source.csharp.operation:pqc:ML-KEM:Encapsulate",
            None,
            json!({}),
        ),
        (
            "operation-name",
            "source.csharp.crypto_operation:Encapsulate",
            None,
            json!({}),
        ),
        (
            "source-family",
            "source.source_api:ML-KEM",
            Some("alg:synthetic-csharp-family"),
            json!({}),
        ),
        (
            "source-768",
            "source.source_api:ML-KEM-768",
            Some("alg:synthetic-csharp-768"),
            json!({}),
        ),
    ] {
        common.push(record(&format!("det:synthetic-csharp-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"csharp","key":key,"target_ref":target,"values":values,"rule":null}),false));
    }
    for (property, value) in [
        (
            "purpose",
            json!({"type":"text","value":"key_establishment"}),
        ),
        (
            "quantum",
            json!({"type":"text","value":"designed_resistant"}),
        ),
        ("parameters_known", json!({"type":"boolean","value":true})),
    ] {
        common.push(record(&format!("claim:synthetic-csharp-{property}"),json!({"kind":"assessment","subject_ref":"alg:synthetic-csharp-768","property":property,"value":value,"when":[]}),false));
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
        &shadow,
        &root.join("b-kb"),
        &rules_dir,
        &root.join("shadow-out"),
    );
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
    assert!(read("a-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(read("shadow-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(!read("b-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(read("b-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "ML-KEM-768"
            && a["algorithm"]["quantum"] == "designed_resistant"));
    let unknown_report = read("unknown-out/scan.assessment.v2.json");
    assert!(unknown_report["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["algorithm"]["identifier"] == "ML-KEM"));
    assert!(unknown_report["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .all(|a| a["algorithm"]["identifier"] != "ML-KEM-768"
            && a["algorithm"]["identifier"] != "ML-KEM-Lookalike"
            && a["algorithm"]["quantum"] != "designed_resistant"));
    let receipt = read("b-out/scan.knowledge.v2.json");
    for id in ["class", "parameter", "factory", "operation"] {
        assert!(
            trace_records(&receipt, root)
                .iter()
                .any(|r| r["id"] == format!("det:synthetic-csharp-{id}")),
            "missing {id}"
        );
    }
    for file in std::fs::read_dir(root.join("b-out")).unwrap() {
        assert!(
            !String::from_utf8_lossy(&std::fs::read(file.unwrap().path()).unwrap())
                .contains("PQC_KB_CSHARP_PRIVATE_ARG_SENTINEL")
        );
    }
}

#[test]
fn same_executable_adds_php_key_type_and_preserves_unknown_signature_keys() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    let input = root.join("input");
    let shadow = root.join("shadow");
    let unknown = root.join("unknown");
    let rules_dir = root.join("rules");
    for dir in [&input, &shadow, &unknown, &rules_dir] {
        std::fs::create_dir(dir).unwrap();
    }
    std::fs::write(input.join("accepted.php"),"<?php namespace Example; use function openssl_pkey_new as make; $key=make(['private_key_type'=>OPENSSL_KEYTYPE_DSA]); openssl_sign($message,$signature,$key);\n").unwrap();
    std::fs::write(input.join("privacy.php"),"<?php $material='PQC_KB_PHP_PRIVATE_ARG_SENTINEL'; sodium_crypto_sign_detached($material,$material);\n").unwrap();
    std::fs::write(shadow.join("local.php"),"<?php namespace Example; function sodium_crypto_sign_detached($m,$k) {} sodium_crypto_sign_detached($m,$k);\n").unwrap();
    std::fs::write(shadow.join("import.php"),"<?php namespace Example; use function unrelated\\openssl_pkey_new as make; make(['private_key_type'=>OPENSSL_KEYTYPE_DSA]);\n").unwrap();
    std::fs::write(
        unknown.join("unknown.php"),
        "<?php $key=arbitrary(); openssl_sign($message,$signature,$key);\n",
    )
    .unwrap();
    let pattern = r"(?:openssl_pkey_new|openssl_sign|sodium_crypto_sign_detached)\(";
    std::fs::write(rules_dir.join("test.yml"),serde_json::to_vec(&json!([{"id":"PHP_CRYPTO_API","kind":"tree_sitter","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":0.8,"migration_hint":"Review the referenced PHP API and key type.","pattern":pattern,"scope":"php","description":"Synthetic PHP registration test."}])).unwrap()).unwrap();
    let mut common = records();
    common.push(record("det:synthetic-php-handler",json!({"kind":"detection","channel":"source_api","adapter":"source-facts.v1","language":null,"key":"PHP_CRYPTO_API","target_ref":null,"values":{"file":"php.yml","handler":"PhpClassical","category":"CryptoAPI","severity":"medium","risk":"quantum-uncertain","confidence":"0.8","migration_hint":"Review the referenced PHP API and key type.","description":"Synthetic PHP registration test."},"rule":{"id":"PHP_CRYPTO_API","kind":"tree_sitter","scope":"php","pattern":pattern}}),false));
    for name in ["DSA", "Ed25519"] {
        common.push(record(&format!("alg:synthetic-php-{name}"),json!({"kind":"algorithm","name":name,"family_ref":null,"upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"named","identifier":name,"purpose":"reference","parameters":{}},"components":[]}),false));
        common.push(record(&format!("det:synthetic-php-source-{name}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"php","key":format!("source.source_api:{name}"),"target_ref":format!("alg:synthetic-php-{name}"),"values":{},"rule":null}),false));
        for (property, value) in [
            ("purpose", json!({"type":"text","value":"signature"})),
            ("quantum", json!({"type":"text","value":"vulnerable"})),
            (
                "parameters_known",
                json!({"type":"boolean","value":name=="Ed25519"}),
            ),
        ] {
            common.push(record(&format!("claim:synthetic-php-{name}-{property}"),json!({"kind":"assessment","subject_ref":format!("alg:synthetic-php-{name}"),"property":property,"value":value,"when":[]}),false));
        }
    }
    for (id, key, target, values) in [
        (
            "generate",
            "source.php.function:openssl_pkey_new",
            None,
            json!({"role":"key_generation","rule":"PHP_CRYPTO_API","label":"PHP OpenSSL key request","options_index":"0","options_label":"options","type_option":"private_key_type"}),
        ),
        (
            "sign",
            "source.php.function:openssl_sign",
            None,
            json!({"role":"signature","rule":"PHP_CRYPTO_API","label":"PHP OpenSSL signature operation","key_index":"2","key_label":"private_key","output_index":"1","output_label":"signature"}),
        ),
        (
            "ed25519",
            "source.php.function:sodium_crypto_sign_detached",
            Some("alg:synthetic-php-Ed25519"),
            json!({"role":"fixed","rule":"PHP_CRYPTO_API","label":"PHP Sodium API request"}),
        ),
    ] {
        common.push(record(&format!("det:synthetic-php-{id}"),json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"php","key":key,"target_ref":target,"values":values,"rule":null}),false));
    }
    package(&root.join("a-kb"), common.clone());
    common.push(record("det:synthetic-php-dsa-selector",json!({"kind":"detection","channel":"source_api","adapter":"lookup.v1","language":"php","key":"source.php.key_type:OPENSSL_KEYTYPE_DSA","target_ref":"alg:synthetic-php-DSA","values":{},"rule":null}),false));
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
        &shadow,
        &root.join("b-kb"),
        &rules_dir,
        &root.join("shadow-out"),
    );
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
        .all(|a| a["algorithm"]["identifier"] != "DSA"));
    assert!(read("b-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .any(
            |a| a["algorithm"]["identifier"] == "DSA" && a["algorithm"]["quantum"] == "vulnerable"
        ));
    assert!(read("shadow-out/report.json")["findings"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(read("unknown-out/scan.assessment.v2.json")["assessments"]
        .as_array()
        .unwrap()
        .iter()
        .all(|a| a["algorithm"]["identifier"] != "DSA" && a["algorithm"]["identifier"] != "RSA"));
    let receipt = read("b-out/scan.knowledge.v2.json");
    for id in ["generate", "sign", "dsa-selector"] {
        assert!(
            trace_records(&receipt, root)
                .iter()
                .any(|r| r["id"] == format!("det:synthetic-php-{id}")),
            "missing {id}"
        );
    }
    for variant in ["a", "b"] {
        for file in std::fs::read_dir(root.join(format!("{variant}-out"))).unwrap() {
            assert!(
                !String::from_utf8_lossy(&std::fs::read(file.unwrap().path()).unwrap())
                    .contains("PQC_KB_PHP_PRIVATE_ARG_SENTINEL")
            );
        }
    }
}

#[path = "knowledge_data_updates/php.rs"]
mod php;

#[path = "knowledge_data_updates/registered_rule.rs"]
mod registered_rule;

#[path = "knowledge_data_updates/jose.rs"]
mod jose;

#[path = "knowledge_data_updates/catalog.rs"]
mod catalog;

#[path = "knowledge_data_updates/filesystem.rs"]
mod filesystem;

#[path = "knowledge_data_updates/python_alias.rs"]
mod python_alias;

#[path = "knowledge_data_updates/rule_target.rs"]
mod rule_target;

#[path = "knowledge_data_updates/configuration.rs"]
mod configuration;

#[path = "knowledge_data_updates/c_selector.rs"]
mod c_selector;

#[path = "knowledge_data_updates/cpp_factory.rs"]
mod cpp_factory;

#[path = "knowledge_data_updates/guidance.rs"]
mod guidance;
#[path = "knowledge_data_updates/library.rs"]
mod library;
#[path = "knowledge_data_updates/message_facts.rs"]
mod message_facts;
#[path = "knowledge_data_updates/node_factory.rs"]
mod node_factory;
#[path = "knowledge_data_updates/node_key.rs"]
mod node_key;
#[path = "knowledge_data_updates/presentation.rs"]
mod presentation;

#[path = "knowledge_data_updates/web.rs"]
mod web;

// The selected package has a matcher that is absent from the bundled edition.
#[test]
fn implicit_rules_follow_the_selected_knowledge_package() {
    let f = Fixture::new();
    let kb = f.0.join("selected-kb");
    let mut rows = records();
    rows.push(record("det:standalone-fixture", json!({"kind":"detection","channel":"lexical","adapter":"regex.v1","language":null,"key":"STANDALONE_FIXTURE","target_ref":null,"values":{"file":"standalone.yml"},"message_ref":"action:synthetic-java-en","rule":{"id":"STANDALONE_FIXTURE","kind":"regex","scope":"code","pattern":"STANDALONE_ONLY"}}), false));
    package(&kb, rows);
    let input = f.0.join("input");
    std::fs::create_dir(&input).unwrap();
    std::fs::write(
        input.join("main.rs"),
        "const VALUE: &str = \"STANDALONE_ONLY\";\n",
    )
    .unwrap();
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
            .args(args)
            .arg("--kb-dir")
            .arg(&kb)
            .env("PQC_SCAN_NO_KB_CACHE", "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        output
    };
    let listed = run(&["rules", "list"]);
    assert!(String::from_utf8(listed.stdout)
        .unwrap()
        .contains("STANDALONE_FIXTURE"));
    let shown = run(&["rules", "show", "STANDALONE_FIXTURE"]);
    assert!(String::from_utf8(shown.stdout)
        .unwrap()
        .contains("Test data-driven API registration."));
    let out = f.0.join("out");
    run(&[
        "scan",
        input.to_str().unwrap(),
        "--format",
        "all",
        "--out-dir",
        out.to_str().unwrap(),
    ]);
    let report: Value =
        serde_json::from_slice(&std::fs::read(out.join("report.json")).unwrap()).unwrap();
    assert!(report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|row| row["rule_id"] == "STANDALONE_FIXTURE"));
    let receipt: Value =
        serde_json::from_slice(&std::fs::read(out.join("scan.knowledge.v2.json")).unwrap())
            .unwrap();
    assert_eq!(
        receipt["knowledge"]["sha256"],
        pqc_scan_knowledge::KnowledgeSnapshot::load(&kb)
            .unwrap()
            .digest()
    );
}
