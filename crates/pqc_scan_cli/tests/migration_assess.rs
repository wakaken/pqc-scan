#[path = "../../pqc_scan_core/tests/support/migration/context.rs"]
mod ctx;
#[path = "../../pqc_scan_core/tests/support/migration/mod.rs"]
mod fixture;
use pqc_scan_core::migration::{InputFormat, SavedEvidence};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};
struct Files(PathBuf);
impl Files {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "pqc-assess069-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
    fn put(&self, name: &str, value: &Value) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, serde_json::to_vec(value).unwrap()).unwrap();
        p
    }
    fn run(
        &self,
        input: &Path,
        format: &str,
        context: Option<&Path>,
        out: &Path,
        clock: &str,
    ) -> Output {
        let mut c = Command::new(env!("CARGO_BIN_EXE_pqc-scan"));
        c.arg("assess")
            .arg(input)
            .args(["--input-format", format, "--as-of", clock, "--out-dir"])
            .arg(out);
        if let Some(context) = context {
            c.arg("--context").arg(context);
        }
        c.output().unwrap()
    }
}
impl Drop for Files {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn rsa() -> Value {
    let mut v = fixture::inventory("RSA");
    v["assets"][0]["attributes"]["parameters"] = json!({"key_bits":"2048"});
    v
}
fn report(out: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(out.join("migration.assessment.v2.json")).unwrap())
        .unwrap()
}
fn assert_ok(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
}
fn assert_error(output: &Output, code: &str) {
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn actual_cli_reassesses_same_input_with_paired_contexts_and_validates_full_schema() {
    let f = Files::new();
    let input = f.put("saved.inventory.json", &rsa());
    let bytes = std::fs::read(&input).unwrap();
    let evidence = SavedEvidence::from_bytes(&bytes, InputFormat::InventoryV1).unwrap();
    let mut critical = ctx::critical_signing();
    critical["support"] = ctx::support();
    let mut ordinary = ctx::ordinary_signing();
    ordinary["support"] = ctx::support();
    let a = f.put("context-a.json", &ctx::context(&evidence, critical));
    let b = f.put("context-b.json", &ctx::context(&evidence, ordinary));
    for (context, name, urgency, action) in [
        (&a, "a", "urgent", "migrate"),
        (&b, "b", "plan", "plan"),
        (&a, "repeat", "urgent", "migrate"),
    ] {
        let out = f.0.join(name);
        assert_ok(&f.run(&input, "inventory-v1", Some(context), &out, ctx::AS_OF));
        let value = report(&out);
        assert_eq!(value["decisions"][0]["urgency"], urgency);
        assert_eq!(value["decisions"][0]["action"]["kind"], action, "{value:#}");
        assert_eq!(value["input"]["sha256"], evidence.input().sha256);
        let schema: Value = serde_json::from_str(include_str!(
            "../../../schemas/migration-assessment-v2.schema.json"
        ))
        .unwrap();
        let validator = jsonschema::validator_for(&schema).unwrap();
        let errors = validator
            .iter_errors(&value)
            .map(|e| e.to_string())
            .collect::<Vec<_>>();
        assert!(errors.is_empty(), "{errors:?}");
        assert!(!out.join("report.json").exists());
        assert!(!out.join("report.html").exists());
        assert!(!out.join("cbom.json").exists());
        let mut bad = value.clone();
        bad["decisions"][0]["readiness"] = "verified_safe".into();
        assert!(!validator.is_valid(&bad));
        let mut bad = value.clone();
        bad["policy"]["version"] = "invalid-version".into();
        assert!(!validator.is_valid(&bad));
        let mut bad = value;
        bad["claims"][0]["SECRET_CANARY_069"] = true.into();
        assert!(!validator.is_valid(&bad));
    }
    assert_eq!(report(&f.0.join("a")), report(&f.0.join("repeat")));
    assert_ne!(
        report(&f.0.join("a"))["context"]["sha256"],
        report(&f.0.join("b"))["context"]["sha256"]
    );
    assert_eq!(std::fs::read(&input).unwrap(), bytes);
}
#[test]
fn each_saved_format_works_in_the_actual_static_or_featured_binary_without_probing() {
    let f = Files::new();
    for (i, value, format) in [
        (0, fixture::inventory("RSA"), "inventory-v1"),
        (1, fixture::tls(), "tls-v1"),
        (2, fixture::failed_tls(), "tls-v1"),
        (3, fixture::offers(), "ssh-offers-v1"),
        (4, fixture::kex(), "ssh-kex-v1"),
    ] {
        let input = f.put(&format!("input{i}.json"), &value);
        let out = f.0.join(format!("out{i}"));
        assert_ok(&f.run(&input, format, None, &out, ctx::AS_OF));
        assert_eq!(report(&out)["input"]["format"], format);
        assert!(std::fs::read_to_string(out.join("migration.assessment.md"))
            .unwrap()
            .starts_with("# Organization migration review"));
        let expected = fixture::ingest(&value, format.parse().unwrap()).unwrap();
        assert_eq!(report(&out)["input"]["sha256"], expected.input().sha256);
    }
}
#[test]
fn invalid_context_versions_references_content_and_clock_fail_before_new_reports() {
    let f = Files::new();
    let input = f.put("input.json", &rsa());
    let e = SavedEvidence::read(&input, InputFormat::InventoryV1).unwrap();
    let original = ctx::context(&e, ctx::critical_signing());
    let mut wrong_digest = original.clone();
    wrong_digest["input"]["sha256"] = "a".repeat(64).into();
    let mut unknown = original.clone();
    unknown["bindings"][0]["target_id"] =
        pqc_scan_core::identity::native_id("migration_target", &["missing"]).into();
    let mut duplicate = original.clone();
    let row = duplicate["bindings"][0].clone();
    duplicate["bindings"].as_array_mut().unwrap().push(row);
    let mut invalid = original.clone();
    invalid["SECRET_CANARY_069"] = "SECRET_CANARY_069".into();
    let mut lead = original.clone();
    lead["bindings"][0]["claims"]["migration_lead_seconds"] = ctx::claim(json!(315576001));
    for (i, value, code) in [
        (0, wrong_digest, "input_binding_mismatch"),
        (1, unknown, "invalid_reference"),
        (2, duplicate, "ambiguous_binding"),
        (3, invalid, "invalid_context"),
        (4, lead, "invalid_context"),
    ] {
        let context = f.put(&format!("context{i}-SECRET_CANARY_069.json"), &value);
        let out = f.0.join(format!("bad{i}"));
        let output = f.run(&input, "inventory-v1", Some(&context), &out, ctx::AS_OF);
        assert_error(&output, code);
        assert!(!out.exists());
        assert!(!String::from_utf8_lossy(&output.stderr).contains("CANARY"));
    }
    let out = f.0.join("clock");
    assert_error(
        &f.run(&input, "inventory-v1", None, &out, "2026-11-16T00:00:00Z"),
        "invalid_time",
    );
    assert!(!out.exists());
    let out = f.0.join("format");
    assert_error(
        &f.run(&input, "SECRET_CANARY_069", None, &out, ctx::AS_OF),
        "unsupported_format",
    );
    assert!(!out.exists());
}
#[test]
fn input_context_and_hardlink_aliases_are_rejected_without_mutation() {
    let f = Files::new();
    let out = f.0.join("alias");
    std::fs::create_dir_all(&out).unwrap();
    let input = out.join("migration.assessment.v2.json");
    let bytes = serde_json::to_vec(&rsa()).unwrap();
    std::fs::write(&input, &bytes).unwrap();
    assert_error(
        &f.run(&input, "inventory-v1", None, &out, ctx::AS_OF),
        "unsafe_output",
    );
    assert_eq!(std::fs::read(&input).unwrap(), bytes);
    let input = f.put("input.json", &rsa());
    let e = SavedEvidence::read(&input, InputFormat::InventoryV1).unwrap();
    let context = out.join("migration.assessment.v2.json");
    let context_bytes = serde_json::to_vec(&ctx::context(&e, ctx::critical_signing())).unwrap();
    std::fs::write(&context, &context_bytes).unwrap();
    assert_error(
        &f.run(&input, "inventory-v1", Some(&context), &out, ctx::AS_OF),
        "unsafe_output",
    );
    assert_eq!(std::fs::read(&context).unwrap(), context_bytes);
    std::fs::remove_file(&context).unwrap();
    std::fs::hard_link(&input, &context).unwrap();
    let bytes = std::fs::read(&input).unwrap();
    assert_error(
        &f.run(&input, "inventory-v1", None, &out, ctx::AS_OF),
        "unsafe_output",
    );
    assert_eq!(std::fs::read(&input).unwrap(), bytes);
    assert_eq!(std::fs::read(&context).unwrap(), bytes);
}
#[test]
fn no_endpoint_connection_no_input_execution_and_no_raw_metadata_output() {
    let f = Files::new();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let mut value = fixture::tls();
    value["target"]["host"] = "127.0.0.1".into();
    value["target"]["port"] = address.port().into();
    value["target"]["resolved_addresses"] = json!(["127.0.0.1"]);
    value["target"]["pinned_address"] = address.to_string().into();
    value["target"]["connected_peer"] = address.to_string().into();
    let input = f.put("saved-tls.json", &value);
    let out = f.0.join("tls-out");
    let e = SavedEvidence::read(&input, InputFormat::TlsV1).unwrap();
    let mut c = ctx::context(
        &e,
        json!({"applicability":ctx::claim(json!("applicable")),"use_case":ctx::claim(json!("key_establishment"))}),
    );
    c["references"][0]["https_uri"] = format!("https://{address}/never-fetch").into();
    c["bindings"][0]["claims"]["applicability"]["provenance"]["reference_id"] =
        "org-deadline".into();
    let context = f.put("offline-context.json", &c);
    assert_ok(&f.run(&input, "tls-v1", Some(&context), &out, ctx::AS_OF));
    assert!(report(&out)["sources"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s["id"] == "context:org-deadline"));
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    let mut v = rsa();
    let marker = f.0.join("NEVER_EXECUTE_069");
    v["arbitrary_metadata"] = json!({"secret":"SECRET_CANARY_069","command":format!("/usr/bin/touch {}", marker.display())});
    let input = f.put("untrusted.json", &v);
    let out = f.0.join("untrusted-out");
    let output = f.run(&input, "inventory-v1", None, &out, ctx::AS_OF);
    assert_ok(&output);
    for name in [
        "migration.assessment.v2.json",
        "migration.assessment.md",
        "migration.assessment.html",
    ] {
        assert!(!std::fs::read_to_string(out.join(name))
            .unwrap()
            .contains("CANARY"));
    }
    assert!(!f.0.join("NEVER_EXECUTE_069").exists());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("CANARY"));
}

#[test]
fn paired_markdown_language_preserves_json_and_default_reports_and_fixed_errors() {
    let f = Files::new();
    let input = f.put("input070.json", &rsa());
    let e = SavedEvidence::read(&input, InputFormat::InventoryV1).unwrap();
    let mut claims = ctx::critical_signing();
    claims["support"] = ctx::support();
    claims["support"]["peer"] = ctx::claim(json!(false));
    let context = f.put("context070.json", &ctx::context(&e, claims));
    let mut results = Vec::new();
    for lang in ["en", "ja"] {
        let out = f.0.join(lang);
        let output = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
            .arg("assess")
            .arg(&input)
            .args([
                "--input-format",
                "inventory-v1",
                "--as-of",
                ctx::AS_OF,
                "--context",
            ])
            .arg(&context)
            .arg("--out-dir")
            .arg(&out)
            .args(["--lang", lang])
            .output()
            .unwrap();
        assert_ok(&output);
        let md = std::fs::read_to_string(out.join("migration.assessment.md")).unwrap();
        if lang == "ja" {
            assert!(md.starts_with("# 組織の暗号移行レポート"));
            assert!(md.contains("早急に対応"));
            assert!(md.contains("阻害条件を解消する"));
            assert!(md.contains("接続相手の対応"));
        } else {
            assert!(md.starts_with("# Organization migration review"));
            assert!(md.contains("Urgent"));
            assert!(md.contains("Resolve blocking prerequisites"));
        }
        assert!(!out.join("report.html").exists());
        assert!(!out.join("report.rules.html").exists());
        results.push(report(&out));
    }
    assert_eq!(results[0], results[1]);
    let out = f.0.join("default070");
    assert_ok(&f.run(&input, "inventory-v1", Some(&context), &out, ctx::AS_OF));
    assert_eq!(
        std::fs::read(out.join("migration.assessment.md")).unwrap(),
        std::fs::read(f.0.join("en/migration.assessment.md")).unwrap()
    );
    let invalid = f.0.join("bad-lang070");
    let output = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("assess")
        .arg(&input)
        .args([
            "--input-format",
            "inventory-v1",
            "--as-of",
            ctx::AS_OF,
            "--out-dir",
        ])
        .arg(&invalid)
        .args(["--lang", "SECRET_CANARY_070"])
        .output()
        .unwrap();
    assert_error(&output, "unsupported_language");
    assert!(!invalid.exists());
    assert!(!String::from_utf8_lossy(&output.stderr).contains("CANARY"));
}
#[test]
fn markdown_input_and_context_aliases_reject_before_either_report_write() {
    let f = Files::new();
    let out = f.0.join("md-alias070");
    std::fs::create_dir_all(&out).unwrap();
    let input = out.join("migration.assessment.md");
    let bytes = serde_json::to_vec(&rsa()).unwrap();
    std::fs::write(&input, &bytes).unwrap();
    assert_error(
        &f.run(&input, "inventory-v1", None, &out, ctx::AS_OF),
        "unsafe_output",
    );
    assert_eq!(std::fs::read(&input).unwrap(), bytes);
    assert!(!out.join("migration.assessment.v2.json").exists());
    let input = f.put("normal070.json", &rsa());
    let e = SavedEvidence::read(&input, InputFormat::InventoryV1).unwrap();
    let context = out.join("migration.assessment.md");
    let bytes = serde_json::to_vec(&ctx::context(&e, ctx::critical_signing())).unwrap();
    std::fs::write(&context, &bytes).unwrap();
    assert_error(
        &f.run(&input, "inventory-v1", Some(&context), &out, ctx::AS_OF),
        "unsafe_output",
    );
    assert_eq!(std::fs::read(&context).unwrap(), bytes);
    assert!(!out.join("migration.assessment.v2.json").exists());
    std::fs::remove_file(&context).unwrap();
    std::fs::hard_link(&input, &context).unwrap();
    assert_error(
        &f.run(&input, "inventory-v1", None, &out, ctx::AS_OF),
        "unsafe_output",
    );
    assert_eq!(
        std::fs::read(&input).unwrap(),
        std::fs::read(&context).unwrap()
    );
    assert!(!out.join("migration.assessment.v2.json").exists());
}

#[test]
fn assess_emits_a_real_styled_html_report_and_guards_its_input_context_aliases() {
    let f = Files::new();
    let input = f.put("input-html.json", &rsa());
    let out = f.0.join("html-output");
    assert_ok(&f.run(&input, "inventory-v1", None, &out, ctx::AS_OF));
    let html = std::fs::read_to_string(out.join("migration.assessment.html")).unwrap();
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.contains("Migration response work items"));
    assert!(html.contains("data-report-translation"));
    assert!(html.contains("--card:"));
    assert!(html.contains("decision-card"));
    assert!(!html.contains("\"claimed_support\":"));
    let alias = f.0.join("html-alias");
    std::fs::create_dir_all(&alias).unwrap();
    let saved = alias.join("migration.assessment.html");
    let bytes = serde_json::to_vec(&rsa()).unwrap();
    std::fs::write(&saved, &bytes).unwrap();
    assert_error(
        &f.run(&saved, "inventory-v1", None, &alias, ctx::AS_OF),
        "unsafe_output",
    );
    assert_eq!(std::fs::read(&saved).unwrap(), bytes);
    assert!(!alias.join("migration.assessment.md").exists());
    assert!(!alias.join("migration.assessment.v2.json").exists());
    let e = SavedEvidence::read(&input, InputFormat::InventoryV1).unwrap();
    let bytes = serde_json::to_vec(&ctx::context(&e, ctx::critical_signing())).unwrap();
    std::fs::write(&saved, &bytes).unwrap();
    assert_error(
        &f.run(&input, "inventory-v1", Some(&saved), &alias, ctx::AS_OF),
        "unsafe_output",
    );
    assert_eq!(std::fs::read(&saved).unwrap(), bytes);
    assert!(!alias.join("migration.assessment.v2.json").exists());
    std::fs::remove_file(&saved).unwrap();
    std::fs::hard_link(&input, &saved).unwrap();
    assert_error(
        &f.run(&input, "inventory-v1", None, &alias, ctx::AS_OF),
        "unsafe_output",
    );
    assert_eq!(
        std::fs::read(&input).unwrap(),
        std::fs::read(&saved).unwrap()
    );
    assert!(!alias.join("migration.assessment.v2.json").exists());
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn migration_uses_are_opt_in_bound_and_published_as_one_set() {
    use pqc_scan_core::migration::uses;
    let dir = Files::new();
    let path = dir.put("inventory.json", &rsa());
    let cli = || Command::new(env!("CARGO_BIN_EXE_pqc-scan"));
    let listing = cli()
        .arg("context-template")
        .arg(&path)
        .args(["--input-format", "inventory-v1", "--list-use-evidence"])
        .output()
        .unwrap();
    assert_ok(&listing);
    let list: Value = serde_json::from_slice(&listing.stdout).unwrap();
    assert_eq!(list["total"], 1);
    let v = json!({"format":"pqc-scan.migration-uses","version":1,"input":list["input"],"scopes":[],"uses":[],"locations":[],"links":[],"evidence":[{"id":"e","observation":list["observations"][0]["observation"]}]});
    let context = dir.put("uses.json", &v);
    let run = |out: &str, args: &[&str]| {
        cli()
            .arg("assess")
            .arg(&path)
            .args([
                "--input-format",
                "inventory-v1",
                "--as-of",
                "2027-12-31T00:00:00Z",
                "--out-dir",
            ])
            .arg(dir.0.join(out))
            .args(args)
            .output()
            .unwrap()
    };
    let args = ["--use-context", context.to_str().unwrap()];
    assert_ok(&run("original", &[]));
    assert!(!dir.0.join("original").join(uses::JSON).exists());
    assert_ok(&run("review", &args));
    let out = dir.0.join("review");
    assert_eq!(report(&out), report(&dir.0.join("original")));
    for file in [
        uses::HTML,
        uses::MARKDOWN,
        uses::JSON,
        "scan.knowledge.v2.json",
    ] {
        assert!(out.join(file).is_file())
    }
    let provenance = "scan.knowledge.v2.json";
    assert!(!out.join("scan.knowledge.v1.json").exists());
    assert_eq!(
        std::fs::read(out.join(provenance)).unwrap(),
        std::fs::read(dir.0.join("original").join(provenance)).unwrap()
    );
    let before = std::fs::read(out.join(uses::JSON)).unwrap();
    let result: Value = serde_json::from_slice(&before).unwrap();
    let receipt: Value =
        serde_json::from_slice(&std::fs::read(out.join(provenance)).unwrap()).unwrap();
    assert_eq!(receipt["schema_version"], 2);
    assert!(result["basis"]["knowledge"].is_string());
    assert_eq!(result["basis"]["knowledge"], receipt["knowledge"]["sha256"]);
    assert_eq!(result["unattributed"][0]["evidence"][0], "e");
    assert!(!run("review", &args).status.success());
    assert_eq!(before, std::fs::read(out.join(uses::JSON)).unwrap());
    assert!(
        !run("bad", &["--compare-use-result", context.to_str().unwrap()])
            .status
            .success()
    );
    for raw in [
        v.to_string()
            .replace("{\"evidence\"", "{\"version\":1,\"evidence\""),
        format!("{}{}", v, " ".repeat(uses::INPUT_LIMIT)),
        v.to_string().replace("observation-v1-", "private_marker-"),
    ] {
        std::fs::write(&context, raw).unwrap();
        let output = run("bad", &args);
        assert_eq!(output.status.code(), Some(1));
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private_marker"));
        assert!(!dir.0.join("bad").exists());
    }
    assert!(!std::fs::read_dir(&dir.0).unwrap().any(|e| e
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with(".pqc-use-")));
}

#[test]
fn dt29_two_real_scans_preserve_linked_usage_across_rule_addition() {
    use pqc_scan_core::migration::uses;
    let dir = Files::new();
    let source = dir.0.join("source");
    let rules = dir.0.join("rules");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&rules).unwrap();
    std::fs::write(source.join("app.py"), "a = 'TOKEN_ONE'\nb = 'TOKEN_TWO'\n").unwrap();
    let mut definitions = vec![];
    let mut inventories = vec![];
    for n in ["ONE", "TWO", "MOVED"] {
        if n == "MOVED" {
            std::fs::write(
                source.join("app.py"),
                "\na = 'TOKEN_ONE'\nb = 'TOKEN_TWO'\n",
            )
            .unwrap();
        } else {
            definitions.push(json!({"id":format!("TEST_{n}"),"kind":"regex","category":"JWT","severity":"medium","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Review","pattern":format!("TOKEN_{n}"),"scope":"code","description":"Test rule"}));
            std::fs::write(
                rules.join("test.yml"),
                serde_json::to_vec(&definitions).unwrap(),
            )
            .unwrap();
        }
        let out = dir.0.join(n);
        assert!(Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
            .arg("scan")
            .arg(&source)
            .args([
                "--repository-scope",
                "team/project",
                "--inventory-json",
                "--format",
                "json",
                "--out-dir",
            ])
            .arg(&out)
            .arg("--rules-dir")
            .arg(&rules)
            .output()
            .unwrap()
            .status
            .success());
        let bytes = std::fs::read(out.join("scan.inventory.v1.json")).unwrap();
        inventories.push(bytes);
    }
    let last =
        SavedEvidence::from_bytes(inventories.last().unwrap(), InputFormat::InventoryV1).unwrap();
    let instant = last.collection_as_of().unwrap();
    let when = instant.as_str();
    for with_finding in [true, false] {
        let mut previous: Option<Vec<u8>> = None;
        let mut old_id = Value::Null;
        for (index, bytes) in inventories.iter().enumerate() {
            let saved = SavedEvidence::from_bytes_with_knowledge(
                bytes,
                InputFormat::InventoryV1,
                pqc_scan_knowledge::bundled_shared(),
                when,
            )
            .unwrap();
            let list = uses::list(&saved, 0, 20).unwrap();
            let obs = list["observations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|o| o["rule"] == "TEST_ONE")
                .unwrap();
            assert_ne!(obs["observation"], old_id);
            old_id = obs["observation"].clone();
            let mut v = json!({"format":"pqc-scan.migration-uses","version":2,"input":list["input"],"scopes":[{"id":"prod","environment":"prod","party":"org","configuration":"c","system":"app"}],"uses":[{"id":"a","scope":"prod","operation":"send","role":"sign"}],"locations":[],"links":[{"use":"a","evidence":["e"]}],"evidence":[{"id":"e","observation":old_id,"finding":obs["findings"][0]}]});
            let base =
                pqc_scan_core::migration::evaluate_with_knowledge(&saved, None, when).unwrap();
            let eval = |v: &Value, old: Option<&[u8]>, prior: Option<&[u8]>| {
                uses::assess(
                    &saved,
                    &base,
                    uses::UseInputs {
                        context: v.to_string().as_bytes(),
                        previous: old,
                        previous_inventory: prior,
                    },
                )
                .unwrap()
            };
            if !with_finding {
                v["evidence"][0].as_object_mut().unwrap().remove("finding");
            }
            if let Some(ref old) = previous {
                v["matches"] = json!([{"previous_result_sha256":pqc_scan_knowledge::sha256(old),"reviewer":"owner","reviewed_at":when,"previous_use":"a","current_use":"a"}]);
                let result = eval(&v, Some(old), Some(&inventories[0]));
                if index == 2 {
                    assert_eq!(result["comparison"]["uses"][0]["changed"], json!(["links"]));
                    assert_eq!(result["comparison"]["reason"], "undetermined");
                    continue;
                }
                assert_eq!(
                    result["comparison"]["reason"], "new_detections_with_rule_change",
                    "{}",
                    result["comparison"]
                );
                assert_eq!(result["comparison"]["uses"][0]["changed"], json!([]));
                assert_eq!(result["comparison"]["rules"], json!(["TEST_TWO"]));
                assert_eq!(result["scopes"][0]["confirmed"], 0);
            } else {
                previous = Some(serde_json::to_vec(&eval(&v, None, None)).unwrap());
            }
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn graph_export_and_use_overlay_are_opt_in_and_inventory_bound() {
    use std::fs;
    let dir = Files::new();
    let source = dir.0.join("payment");
    fs::create_dir(&source).unwrap();
    for (name,content) in [
        ("config.ts","/*送金*/ export const ALG='RS256';"),
        ("sign.ts","import jwt from 'jsonwebtoken';import {ALG} from './config';export function signToken(p,k){return jwt.sign(p,k,{algorithm:ALG})}"),
        ("send.ts","import {signToken} from './sign'; export function send(p,k){return signToken(p,k)}"),
        ("retry.ts","import {signToken} from './sign'; export function retry(p,k){return signToken(p,k)}\r\nconst password='SYNTHETIC_PRIVATE_CANARY';\r\n// SYNTHETIC_PRIVATE_CANARY\r\nconst outside = true;"),
        ("verify.ts","import jwt from 'jsonwebtoken'; export function check(t,k){return jwt.verify(t,k,{algorithms:['RS256']})}"),
        ("else.ts","const password='SYNTHETIC_PRIVATE_CANARY';")
    ]{fs::write(source.join(name),content).unwrap();}
    let scan = |out: &Path, flags: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
            .arg("scan")
            .arg(&source)
            .arg("--out-dir")
            .arg(out)
            .args(flags)
            .output()
            .unwrap()
    };
    let plain = dir.0.join("default");
    assert!(scan(&plain, &["--format", "all", "--inventory-json"])
        .status
        .success());
    assert!(!plain.join("crypto-graph.v1.json").exists());
    assert!(!plain.join("crypto-graph.html").exists());
    assert!(!fs::read_to_string(plain.join("report.html"))
        .unwrap()
        .contains("crypto-graph.html"));
    let out = dir.0.join("graph");
    assert!(!scan(&out, &["--crypto-graph"]).status.success());
    assert!(!out.exists());
    let flags = ["--format", "json", "--inventory-json", "--crypto-graph"];
    assert!(scan(&out, &flags).status.success());
    assert!(!fs::read_to_string(out.join("crypto-graph.html"))
        .unwrap()
        .contains("id=\"scanReport\""));
    let file = out.join("crypto-graph.v1.json");
    let inventory = out.join("scan.inventory.v1.json");
    let read = |path: &Path| serde_json::from_slice::<Value>(&fs::read(path).unwrap()).unwrap();
    let g = read(&file);
    let all = [
        "--format",
        "all",
        "--inventory-json",
        "--crypto-graph",
        "--diagnostics",
        "--cyclonedx-17",
    ];
    assert!(!scan(&out, &all).status.success());
    assert_eq!(read(&file), g);
    assert!(!fs::read_dir(&dir.0).unwrap().any(|entry| entry
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with(".pqc-use-")));
    let inv = read(&inventory);
    assert_eq!(g["coverage"], inv["coverage"]);
    assert_eq!(
        g["inventory_sha256"],
        pqc_scan_knowledge::sha256(&fs::read(&inventory).unwrap())
    );
    assert_eq!(
        g["edges"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "specifies")
            .count(),
        2
    );
    assert_eq!(
        g["edges"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "reads")
            .count(),
        1
    );
    assert!(g.get("assessment").is_none());
    for path in [&file, &out.join("crypto-graph.html")] {
        assert!(!fs::read_to_string(path)
            .unwrap()
            .contains("SYNTHETIC_PRIVATE_CANARY"));
    }
    let excerpt = g["snippets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["path"] == "retry.ts" && s["line"] == 1)
        .unwrap();
    assert_eq!(excerpt["first"], 1);
    assert!(excerpt["lines"][0]
        .as_str()
        .unwrap()
        .contains("from './sign'"));
    let signing = g["snippets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["path"] == "sign.ts")
        .unwrap();
    let imports = signing["lines"][0].as_str().unwrap();
    assert!(imports.contains("from 'jsonwebtoken'"), "{imports}");
    assert!(imports.contains("from './config'"), "{imports}");
    assert!(imports.contains("jwt.sign(p,k,{algorithm:ALG})"));
    assert_eq!(excerpt["lines"].as_array().unwrap().len(), 3);
    assert!(excerpt["lines"][0]
        .as_str()
        .unwrap()
        .contains("return signToken(p,k)"));
    assert!(excerpt["lines"][1].as_str().unwrap().contains("[masked"));
    assert!(!g["snippets"].to_string().contains("outside"));
    let binding = g["bindings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["site"]["path"] == "sign.ts")
        .unwrap();
    let mut uses = json!({
        "format":"pqc-scan.migration-uses","version":1,
        "input":{"format":"inventory-v1","sha256":g["inventory_sha256"]},
        "scopes":[{"id":"s","system":"payments","environment":"prod","configuration":"app1","party":"bank"}],
        "uses":[{"id":"USE1","operation":"send","scope":"s","role":"sign","peer":"partner"},{"id":"USE2","operation":"retry","scope":"s","role":"sign","peer":"partner"}],
        "locations":[{"id":"c1","path":"send.ts","line":1},{"id":"c2","path":"retry.ts","line":1},{"id":"l1","path":"sign.ts","line":1}],
        "evidence":[{"id":"e","observation":binding["observation"]}],
        "links":[{"use":"USE1","caller":"c1","site":"l1","evidence":["e"]},{"use":"USE2","caller":"c2","site":"l1","evidence":["e"]}],
        "records":[{"id":"r1","use":"USE1","kind":"usage","value":"active","source":"operations","actor":"owner1","reference":"log7","asserted_at":"2027-12-01T00:00:00Z","valid_until":"2028-01-01T00:00:00Z"}]
    });
    let assess_from = |inventory: &Path, dst: &str, graph: &Path, uses: &Value| {
        Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
            .arg("assess")
            .arg(inventory)
            .args([
                "--input-format",
                "inventory-v1",
                "--as-of",
                "2027-12-31T00:00:00Z",
                "--use-context",
            ])
            .arg(dir.put("uses.json", uses))
            .arg("--crypto-graph")
            .arg(graph)
            .arg("--out-dir")
            .arg(dir.0.join(dst))
            .output()
            .unwrap()
    };
    let assess = |dst: &str, graph: &Path, uses: &Value| assess_from(&inventory, dst, graph, uses);
    let mut old = g.clone();
    old.as_object_mut().unwrap().remove("snippets");
    assert_ok(&assess("legacy", &dir.put("legacy.json", &old), &uses));
    assert!(read(&dir.0.join("legacy/crypto-graph.v1.json"))
        .get("snippets")
        .is_none());
    fs::write(
        source.join("retry.ts"),
        "throw new Error('CHANGED_AFTER_SCAN');",
    )
    .unwrap();
    assert_ok(&assess("paired", &file, &uses));
    let enriched = read(&dir.0.join("paired/crypto-graph.v1.json"));
    assert_eq!(enriched["snippets"], g["snippets"]);
    let page = fs::read_to_string(dir.0.join("paired/crypto-graph.html")).unwrap();
    assert!(page.contains("return signToken(p,k)"));
    assert!(!page.contains("id=\"scanReport\""));
    assert!(!page.contains("CHANGED_AFTER_SCAN") && !page.contains("SYNTHETIC_PRIVATE_CANARY"));
    assert_eq!(enriched["assessment"]["scopes"][0]["registered"], 2);
    assert_eq!(enriched["assessment"]["scopes"][0]["confirmed"], 1);
    assert_eq!(enriched["assessment"]["uses"][1]["confirmation"], "unknown");
    assert_eq!(
        enriched["edges"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "declared")
            .count(),
        2
    );
    assert_eq!(read(&file), g);
    // A graph only projects usage records. Deployment stays in the full assessment.
    let mut mixed = uses.clone();
    mixed["version"] = json!(2);
    let mut deployment = mixed["records"][0].clone();
    deployment["kind"] = json!("deployment");
    deployment["value"] = json!("yes");
    deployment["reference"] = json!("log8");
    deployment["id"] = json!("r2");
    mixed["records"].as_array_mut().unwrap().push(deployment);
    assert_ok(&assess("mixed", &file, &mixed));
    let overlay = read(&dir.0.join("mixed/crypto-graph.v1.json"));
    assert_eq!(
        overlay["assessment"]["uses"][0]["record_ids"],
        json!(["r1"])
    );
    assert_eq!(
        overlay["assessment"]["records"],
        enriched["assessment"]["records"]
    );
    let full = read(&dir.0.join("mixed/migration.use-assessment.v1.json"));
    assert_eq!(full["uses"][0]["record_ids"], json!(["r1", "r2"]));
    let mut contrary = uses["records"][0].clone();
    contrary["id"] = json!("r2");
    contrary["value"] = json!("unused");
    contrary["reference"] = json!("log8");
    uses["records"].as_array_mut().unwrap().push(contrary);
    assert_ok(&assess("conflict", &file, &uses));
    let conflict = read(&dir.0.join("conflict/crypto-graph.v1.json"));
    assert_eq!(
        conflict["assessment"]["uses"][0]["confirmation"],
        "conflict"
    );
    assert_eq!(
        conflict["assessment"]["records"],
        json!([
            {"id":"r1","use":"USE1","value":"active","status":"active","source":"operations","reference":"log7"},
            {"id":"r2","use":"USE1","value":"unused","status":"active","source":"operations","reference":"log8"}
        ])
    );
    uses["records"] = json!([]);
    assert_ok(&assess("unconfirmed", &file, &uses));
    assert_eq!(
        read(&dir.0.join("unconfirmed/crypto-graph.v1.json"))["assessment"]["scopes"][0]
            ["confirmed"],
        0
    );
    for (pointer, invalid) in [
        ("/version", json!(2)),
        ("/inventory_sha256", json!("a".repeat(64))),
        ("/nodes/1/id", json!(0)),
        ("/edges/0/to", json!(999999)),
        ("/edges/0/evidence", json!([])),
        ("/bindings/0/observation", json!("bad")),
        ("/snippets/0/path", json!("../other.ts")),
        ("/snippets/0/first", json!(99999)),
        ("/snippets/0/lines", json!([])),
        (
            "/snippets/0/lines/0",
            json!("import x from './sign?token=SYNTHETIC_PRIVATE_CANARY';"),
        ),
        (
            "/snippets/0/lines/0",
            json!("const password='SYNTHETIC_PRIVATE_CANARY';"),
        ),
    ] {
        let mut bad = g.clone();
        *bad.pointer_mut(pointer).unwrap() = invalid;
        assert!(!assess("invalid", &dir.put("bad.json", &bad), &uses)
            .status
            .success());
        assert!(!dir.0.join("invalid").exists());
    }
    let definition = g["bindings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["site"]["path"] == "config.ts")
        .unwrap();
    assert_eq!(
        definition["site"]["byte_start"],
        "/*送金*/ export const ALG='".len()
    );
    assert_eq!(
        definition["site"]["column"],
        "/*送金*/ export const ALG='".chars().count() + 1
    );
    let id = |name: &str| {
        g["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["point"]["label"] == name)
            .unwrap()["id"]
            .clone()
    };
    let mut redirected = g.clone();
    let edge = redirected["edges"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["from"] == id("send"))
        .unwrap();
    edge["to"] = id("check");
    assert_error(
        &assess("invalid", &dir.put("redirect.json", &redirected), &uses),
        "invalid_graph_relationship",
    );
    let huge = dir.0.join("huge.json");
    fs::File::create(&huge)
        .unwrap()
        .set_len(16 * 1024 * 1024 + 1)
        .unwrap();
    assert!(!assess("invalid", &huge, &uses).status.success());
    assert!(!dir.0.join("invalid").exists());

    // Even a valid declaration for a dynamic caller cannot supply a missing static edge.
    let sibling =
        "import {signToken} from './sign'; export function one(p,k){return signToken(p,k)} ";
    let retry = "export function retry(p,k){return handlers[name](p,k)}";
    let overlap = format!("{sibling}{retry}");
    let split = overlap.replace("return handlers", "\n return handlers");
    let adjacent = split.replace("return signToken", "\n return signToken");
    for (name, text, line) in [
        ("dynamic", retry, 1),
        ("split-body", &split, 1),
        ("same-line", &overlap, 1),
        ("call-and-declaration", &adjacent, 2),
    ] {
        uses["locations"][1]["line"] = json!(line);
        fs::write(source.join("retry.ts"), text).unwrap();
        let dynamic = dir.0.join(name);
        assert!(scan(&dynamic, &flags).status.success());
        let dynamic_file = dynamic.join("crypto-graph.v1.json");
        let raw = read(&dynamic_file);
        uses["input"]["sha256"] = raw["inventory_sha256"].clone();
        uses["evidence"][0]["observation"] = raw["bindings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["site"]["path"] == "sign.ts")
            .unwrap()["observation"]
            .clone();
        assert_ok(&assess_from(
            &dynamic.join("scan.inventory.v1.json"),
            &format!("{name}-use"),
            &dynamic_file,
            &uses,
        ));
        let annotated = read(&dir.0.join(format!("{name}-use/crypto-graph.v1.json")));
        assert!(annotated["assessment"]["uses"][0]["links"][0]["target"].is_number());
        if matches!(name, "split-body" | "call-and-declaration") {
            assert!(raw["stops"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["reason"] == "ambiguous"
                    && s["site"]["path"] == "retry.ts"
                    && s["site"]["line"] == line));
        }
        if name != "dynamic" {
            assert!(raw["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|n| n["point"]["label"] == "one"));
        }
        let retry = &annotated["assessment"]["uses"][1];
        assert_eq!(retry["id"], "USE2");
        assert!(retry["links"][0]["target"].is_null());
        assert!(!annotated["edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["from"] == retry["node"]));
        for reason in ["dynamic", "unbound"] {
            assert!(annotated["stops"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["reason"] == reason && s["site"]["path"] == "retry.ts"));
        }
    }
}

#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn inventory_only_jwt_hints_are_escaped_and_do_not_invent_edges() {
    let dir = Files::new();
    let src = dir.0.join("src");
    std::fs::create_dir(&src).unwrap();
    std::fs::write(src.join("<img>.ts"), "export const ALG='RS256';").unwrap();
    let dst = dir.0.join("unlinked");
    let run = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("scan")
        .arg(src)
        .args([
            "--format",
            "json",
            "--crypto-graph",
            "--inventory-json",
            "--out-dir",
        ])
        .arg(&dst)
        .output()
        .unwrap();
    assert!(run.status.success());
    let html = std::fs::read_to_string(dst.join("crypto-graph.html")).unwrap();
    assert!(!html.contains("<img>"));
    let hints: Value = serde_json::from_str(
        html.split_once(r#"id="hints" type="application/json">"#)
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0,
    )
    .unwrap();
    let doc: Value =
        serde_json::from_slice(&std::fs::read(dst.join("crypto-graph.v1.json")).unwrap()).unwrap();
    assert!(doc.get("hints").is_none());
    assert!(doc["edges"].as_array().unwrap().is_empty());
    assert!(hints["items"]
        .as_array()
        .unwrap()
        .iter()
        .any(|h| h["algorithm"] == "RS256" && h["site"]["path"] == "<img>.ts"));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn graph_keeps_module_paths_but_protects_credentials_and_ordinary_arguments() {
    let dir = Files::new();
    let src = dir.0.join("sources");
    std::fs::create_dir(&src).unwrap();
    for (name, content) in [
        ("sign.ts", "import jwt from 'jsonwebtoken';export function signToken(p,k){return jwt.sign(p,k,{algorithm:'RS256'})}"),
        ("common.js", "const jwt = require('jsonwebtoken');\nconst config = require('./config');\nexport function issue(p,k){return jwt.sign(p,k,{algorithm:'RS256'})}"),
        ("retry.ts", "import {signToken} from './sign'; import '@scope/crypto';\nimport 'node:crypto'; const password = './PRIVATE_CANARY';\nexport function retry(p,k){return signToken(p,k)}\nimport './lib?token=PRIVATE_CANARY';\nimport 'https://user:PRIVATE_CANARY@host/module';"),
        ("shadow.ts", r"import {signToken} from './sign';
export function send(p,k,requ\u0069re){
  require('./PRIVATE_CANARY');
  return signToken(p,k)
}"),
        ("other.ts", "import {signToken} from './sign';\nexport function send(p,k,require){\n  require('./PRIVATE_CANARY');\n  return signToken(p,k)\n}"),
    ] {
        std::fs::write(src.join(name), content).unwrap();
    }
    let out = dir.0.join("report");
    let scan = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("scan")
        .arg(&src)
        .args([
            "--inventory-json",
            "--crypto-graph",
            "--format",
            "json",
            "--out-dir",
        ])
        .arg(&out)
        .output()
        .unwrap();
    assert!(scan.status.success());
    for name in ["crypto-graph.html", "crypto-graph.v1.json"] {
        let report = std::fs::read_to_string(out.join(name)).unwrap();
        assert!(!report.contains("PRIVATE_CANARY"));
    }
    let graph: Value =
        serde_json::from_slice(&std::fs::read(out.join("crypto-graph.v1.json")).unwrap()).unwrap();
    let excerpt = |file: &str, line: u64| {
        graph["snippets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["path"] == file && s["line"] == line)
            .unwrap()["lines"]
            .clone()
    };
    let common = excerpt("common.js", 3);
    assert_eq!(common[0], "const jwt = require('jsonwebtoken');");
    assert_eq!(common[1], "const config = require('./config');");
    let retry = excerpt("retry.ts", 3);
    assert_eq!(
        retry[0],
        "import {signToken} from './sign'; import '@scope/crypto';"
    );
    assert!(retry[1]
        .as_str()
        .unwrap()
        .starts_with("import 'node:crypto'; const password = [masked"));
    for path in ["other.ts", "shadow.ts"] {
        assert!(excerpt(path, 4)[1]
            .as_str()
            .unwrap()
            .contains("require([masked"));
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn graph_shows_jwt_setting_references_without_releasing_secret_arguments() {
    let dir = Files::new();
    let src = dir.0.join("sources");
    std::fs::create_dir(&src).unwrap();
    std::fs::write(src.join("config.ts"), "export const ALG='RS256';").unwrap();
    let imports = "import jwt from 'jsonwebtoken';\nimport { ALG } from './config';\n";
    for (file,body) in [
        ("params.ts", "export function signToken(p, k) {\n  return jwt.sign(p, k, { algorithm: ALG });\n}"),
        ("inline.ts", "export function inline(){return jwt.sign({id:'PRIVATE_CANARY'}, 'PRIVATE_CANARY', { algorithm: ALG, audience:'PRIVATE_CANARY' });}"),
        ("alias.ts", "const material='PRIVATE_CANARY';const alias=material;\nexport function issue(p){return jwt.sign(p,alias,{algorithm: ALG});}"),
        ("local.js", "const LOCAL='PS256'; export function local(p,k){return jwt.sign(p,k,{algorithm: LOCAL});}"),
        ("spread.ts", "export function spread(p,k){return jwt.sign(p,k,{algorithm: ALG, ...opts});}"),
        ("header.ts", "export function header(p,k){return jwt.sign(p,k,{algorithm: ALG, header:{alg:'HS256'}});}"),
        ("shadow.ts", "export function shadow(p,k,ALG){return jwt.sign(p,k,{algorithm: ALG});}"),
        ("default.ts", "export function defaults(p,k,{ALG='HS256'}){return jwt.sign(p,k,{algorithm: ALG});}"),
        ("escaped.ts", r"export function escaped(p,k,A\u004cG){
  return jwt.sign(p,k,{algorithm: ALG});}"),
        ("duplicate.ts", "export function duplicate(p,k){return jwt.sign(p,k,{algorithm: ALG,algorithm:'PS256'});}"),
        ("other.ts", "export function other(p,k){return jwt.sign(p,k,{algorithm: choose('PRIVATE_CANARY')});}"),
    ] {
        std::fs::write(src.join(file),format!("{imports}{body}")).unwrap();
    }
    let out = dir.0.join("report");
    let scan = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("scan")
        .arg(&src)
        .args([
            "--inventory-json",
            "--crypto-graph",
            "--format",
            "json",
            "--out-dir",
        ])
        .arg(&out)
        .output()
        .unwrap();
    assert!(scan.status.success());
    for name in [
        "crypto-graph.html",
        "crypto-graph.v1.json",
        "report.json",
        "scan.inventory.v1.json",
    ] {
        let report = std::fs::read_to_string(out.join(name)).unwrap();
        assert!(!report.contains("PRIVATE_CANARY"), "{name}");
    }
    let graph: Value =
        serde_json::from_slice(&std::fs::read(out.join("crypto-graph.v1.json")).unwrap()).unwrap();
    let lines = |file: &str| {
        graph["snippets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["path"] == file)
            .flat_map(|s| s["lines"].as_array().unwrap())
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert!(lines("params.ts").contains("  return jwt.sign(p, k, { algorithm: ALG });"));
    assert!(lines("local.js").contains("jwt.sign(p,k,{algorithm: LOCAL})"));
    assert!(lines("inline.ts").contains(
        "jwt.sign([masked-sensitive-value], [masked-sensitive-value], { algorithm: ALG,"
    ));
    assert!(lines("alias.ts").contains("jwt.sign(p,[masked-sensitive-value],{algorithm: ALG})"));
    for path in [
        "spread.ts",
        "header.ts",
        "shadow.ts",
        "duplicate.ts",
        "default.ts",
        "escaped.ts",
        "other.ts",
    ] {
        assert!(
            lines(path).contains("jwt.sign[masked-sensitive-value]"),
            "{path}"
        );
        assert!(!lines(path).contains("algorithm:"), "{path}");
    }
}

#[test]
fn graph_language_matrix_preserves_findings_and_reuses_protected_sources() {
    use std::fs;
    let cases: Value = serde_json::from_str(include_str!(
        "../../pqc_scan_detectors/tests/fixtures/graph-languages.json"
    ))
    .unwrap();
    let cases = cases.as_array().unwrap();
    assert_eq!(cases.len(), 9);
    let dir = Files::new();
    let source = dir.0.join("sources");
    for (i, case) in cases.iter().enumerate() {
        let root = source.join(i.to_string());
        fs::create_dir_all(&root).unwrap();
        for (path, text) in case["files"].as_object().unwrap() {
            let value = if path == &case["paths"][1] {
                &case["protected"]
            } else if path == &case["paths"][2] && case.get("cli_caller").is_some() {
                &case["cli_caller"]
            } else {
                text
            };
            fs::write(root.join(path), value.as_str().unwrap()).unwrap();
        }
    }
    let read = |out: &str, file: &str| {
        serde_json::from_slice::<Value>(&fs::read(dir.0.join(out).join(file)).unwrap()).unwrap()
    };
    for out in ["plain", "with"] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_pqc-scan"));
        cmd.arg("scan")
            .arg(&source)
            .args(["--inventory-json", "--format", "json", "--out-dir"])
            .arg(dir.0.join(out));
        if out == "with" {
            cmd.arg("--crypto-graph");
        }
        let result = cmd.output().unwrap();
        assert!(result.status.success());
        assert!(!result.stderr.is_empty()); // Independent C verification has an unknown key.
    }
    let findings = read("plain", "report.json")["findings"].clone();
    assert_eq!(findings, read("with", "report.json")["findings"]);
    let file = "crypto-graph.v1.json";
    let graph = read("with", file);
    let inv = read("with", "scan.inventory.v1.json");
    assert_eq!(graph["coverage"], inv["coverage"]);
    assert_eq!(graph["coverage"]["partial_files"], 2);
    assert_eq!(graph["stops"], json!([]));
    let mut uses = json!({"format":"pqc-scan.migration-uses","version":1,
        "input":{"format":"inventory-v1","sha256":graph["inventory_sha256"]},
        "scopes":[{"id":"s","system":"pay","environment":"prod","configuration":"default","party":"bank"}],
        "uses":[],"locations":[],"evidence":[],"links":[],"records":[]});
    for (i, case) in cases.iter().enumerate() {
        let prefix = format!("{i}/");
        let path = |index: usize| format!("{prefix}{}", case["paths"][index].as_str().unwrap());
        assert!(
            findings
                .as_array()
                .unwrap()
                .iter()
                .any(
                    |f| f["location"]["file"].as_str().unwrap().starts_with(&prefix)
                        && f["rule_id"] == case["rule"]
                ),
            "{}",
            path(2)
        );
        if case["library"] == "OpenSSL" {
            assert!(!graph["snippets"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["path"] == path(3)));
            for line in [4, 6, 7] {
                assert!(graph["snippets"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|s| s["path"] == path(1) && s["line"] == line));
            }
        }
        let mut positions = vec![];
        for kind in ["calls", "reads"] {
            let expected = if kind == "calls" {
                (path(2), path(1))
            } else {
                (path(1), path(0))
            };
            let edge = graph["edges"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| {
                    e["kind"] == kind
                        && e["evidence"][0]["path"] == expected.0
                        && e["evidence"][2]["path"] == expected.1
                })
                .unwrap_or_else(|| panic!("{} {kind}", path(2)));
            positions.push(edge["evidence"][0]["line"].clone());
        }
        let snippets = graph["snippets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["path"] == path(1))
            .collect::<Vec<_>>();
        let hit = snippets
            .iter()
            .find(|s| s["line"] == positions[1])
            .unwrap_or_else(|| panic!("missing {}", path(1)));
        let offset = (hit["line"].as_u64().unwrap() - hit["first"].as_u64().unwrap()) as usize;
        assert!(offset <= 2 && hit["lines"].as_array().unwrap().len() <= 5);
        assert!(
            hit["lines"][offset].as_str().unwrap().contains("ALG"),
            "{}",
            path(1)
        );
        assert!(hit["lines"].to_string().contains("[masked"), "{}", path(1));
        assert!(
            snippets
                .iter()
                .any(|s| s["lines"].as_array().unwrap().iter().any(|l| l
                    .as_str()
                    .unwrap()
                    .contains(case["import"].as_str().unwrap()))),
            "missing import {}",
            path(1)
        );
        let obs = inv["observations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| {
                o["target"]["path"]
                    .as_str()
                    .is_some_and(|p| p.starts_with(&prefix))
                    && o["rule_id"] == case["rule"]
            })
            .unwrap();
        let (id, caller, site, evidence) = (
            format!("u{i}"),
            format!("c{i}"),
            format!("l{i}"),
            format!("e{i}"),
        );
        uses["uses"].as_array_mut().unwrap().push(json!({"id":id,"scope":"s","operation":format!("send{i}"),"role":"sign","peer":"partner"}));
        uses["locations"].as_array_mut().unwrap().extend([
            json!({"id":caller,"path":path(2),"line":positions[0]}),
            json!({"id":site,"path":path(1),"line":positions[1]}),
        ]);
        uses["evidence"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":evidence,"observation":obs["id"]}));
        uses["links"]
            .as_array_mut()
            .unwrap()
            .push(json!({"use":id,"caller":caller,"site":site,"evidence":[evidence]}));
    }
    fs::rename(&source, dir.0.join("moved")).unwrap();
    let scan = dir.0.join("with");
    let assess = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("assess")
        .arg(scan.join("scan.inventory.v1.json"))
        .args([
            "--input-format",
            "inventory-v1",
            "--as-of",
            "2027-12-31T00:00:00Z",
            "--use-context",
        ])
        .arg(dir.put("uses.json", &uses))
        .arg("--crypto-graph")
        .arg(scan.join(file))
        .arg("--out-dir")
        .arg(dir.0.join("reused"))
        .output()
        .unwrap();
    assert_ok(&assess);
    let enriched = read("reused", file);
    assert_eq!(enriched["snippets"], graph["snippets"]);
    assert_eq!(
        enriched["edges"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["kind"] == "declared")
            .count(),
        cases.len()
    );
    for out in ["with", "reused"] {
        for name in [file, "crypto-graph.html"] {
            let data = fs::read_to_string(dir.0.join(out).join(name)).unwrap();
            assert!(
                !data.contains("GRAPH_LITERAL_CANARY")
                    && !data.contains("SYNTHETIC_PRIVATE_CANARY")
            );
        }
    }
}

#[test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn graph_navigation_distinguishes_same_line_calls_and_avoids_shared_imports() {
    use std::fs;
    let dir = Files::new();
    let src = dir.0.join("source");
    let out = dir.0.join("linked");
    fs::create_dir(&src).unwrap();
    fs::write(src.join("dual.ts"), r#"import jwt from 'jsonwebtoken';
export function issue(p,k) {return [jwt.sign(p,k,{algorithm:'RS256'}),jwt.sign(p,k,{algorithm:'ES256'})]}"#).unwrap();
    fs::write(
        src.join("sign.c"),
        r#"#include <openssl/evp.h>
int sign(void) {
    EVP_PKEY_CTX *ctx = EVP_PKEY_CTX_new_id(EVP_PKEY_RSA, NULL);
    return EVP_PKEY_keygen_init(ctx);
}"#,
    )
    .unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("scan")
        .arg(&src)
        .args([
            "--format",
            "html",
            "--inventory-json",
            "--crypto-graph",
            "--out-dir",
        ])
        .arg(&out)
        .output()
        .unwrap();
    assert!(result.status.success());
    let html = fs::read_to_string(out.join("report.html")).unwrap();
    let graph: Value =
        serde_json::from_slice(&fs::read(out.join("crypto-graph.v1.json")).unwrap()).unwrap();
    assert!(graph["stops"].as_array().unwrap().is_empty());
    let edges = graph["edges"].as_array().unwrap();
    let mut positions = std::collections::BTreeSet::new();
    let mut shared = false;
    for b in graph["bindings"].as_array().unwrap() {
        let site = &b["site"];
        let matched: Vec<_> = edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e["evidence"][0] == *site)
            .collect();
        if matched.is_empty() {
            continue;
        }
        for id in b["findings"].as_array().unwrap() {
            let marker = format!("data-finding-id=\"{}\"", id.as_str().unwrap());
            let Some((_, rest)) = html.split_once(&marker) else {
                continue;
            };
            let card = rest.split("</section>").next().unwrap();
            if site["path"] == "dual.ts" && matched[0].1["kind"] == "calls" {
                assert_eq!(matched.len(), 1);
                positions.insert((site["column"].as_u64().unwrap(), matched[0].0));
                assert!(card.contains(&format!("crypto-graph.html#edge-{}-finding-", matched[0].0)));
            } else if site["path"] == "sign.c" && site["line"] == 1 {
                assert!(matched.len() > 1);
                assert!(!card.contains("data-graph-link"));
                shared = true;
            }
        }
    }
    assert!(shared);
    assert_eq!(positions.len(), 2);
    assert_ne!(positions.first().unwrap().1, positions.last().unwrap().1);
}

#[test]
fn review_leads_are_scoped_protected_and_html_only() {
    let dir = Files::new();
    let src = dir.0.join("src");
    std::fs::create_dir_all(src.join("tests")).unwrap();
    for (file, text) in [
        ("tests/Review.java", r#"class Review {
 void run(String v){
   switch(v){case "RSA":break;}
   decodePublicKey(/* leading comment */v,"RSA");
   decodePublicKey(/* leading comment */"EC",v);
   System.out.println("PS256");
   String password="REVIEW_CANARY"; getSignature("RS512");
   // BEGIN RSA PRIVATE KEY
   getSignature("PS512");
   // END RSA PRIVATE KEY
 }
}"#),
        ("table.ts", "const data = { subtle: { name: 'RSA-OAEP' }, ignored: {name: 'RSA'} };"),
        ("registry.php", "<?php class Registry { public static $supported_algs = ['RS256'=>['openssl','SHA256']]; public $other = ['RSA'=>['fake']]; }"),
        ("noise.js", "const label='RSA'; const data={name:'RSA'}; // crypto.subtle.sign case 'ECDH':"),
    ] {
        std::fs::write(src.join(file),text).unwrap();
    }
    let out = dir.0.join("report");
    let result = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("scan")
        .arg(&src)
        .args([
            "--inventory-json",
            "--crypto-graph",
            "--format",
            "html",
            "--out-dir",
        ])
        .arg(&out)
        .output()
        .unwrap();
    assert!(result.status.success());
    let graph: Value =
        serde_json::from_slice(&std::fs::read(out.join("crypto-graph.v1.json")).unwrap()).unwrap();
    assert!(graph.get("review").is_none());
    assert!(graph["edges"]
        .as_array()
        .unwrap()
        .iter()
        .all(|e| e["kind"] != "specifies"));
    let html = std::fs::read_to_string(out.join("crypto-graph.html")).unwrap();
    assert!(!html.contains("REVIEW_CANARY"));
    let hints: Value = serde_json::from_str(
        html.split_once(r#"id="hints" type="application/json">"#)
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0,
    )
    .unwrap();
    assert_eq!(hints["tests"], json!(["tests/Review.java"]));
    let mut sites = hints["review"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| (item[0].as_str().unwrap(), item[1]["line"].as_u64().unwrap()))
        .collect::<Vec<_>>();
    sites.sort();
    assert_eq!(
        sites,
        [("RS256", 1), ("RSA", 3), ("RSA", 4), ("RSA-OAEP", 1)]
    );
}

#[test]
fn unlinked_settings_keep_protected_context_without_java_traces() {
    let dir = Files::new();
    let src = dir.0.join("src");
    std::fs::create_dir(&src).unwrap();
    std::fs::write(
        src.join("Example.java"),
        r#"import java.security.Signature;
class Example {
    void compare(){
        key.setAlgorithm("PS256");
        String password="FLOW_PRIVATE_CANARY";
        Signature.getInstance("RSASSA-PSS");
    }
    void independent(){key.setAlgorithm("PS256");}
    void ambiguous(){
        key.setAlgorithm("PS256");
        Signature.getInstance("RSASSA-PSS");
        Signature.getInstance("RSASSA-PSS");
    }
    void nested(){
        Runnable action=()->key.setAlgorithm("PS256");
        Signature.getInstance("RSASSA-PSS");
    }
    void branch(String algo){
        switch(algo){
            case "PS256": Signature.getInstance("RSASSA-PSS");break;
        }
    }
    void initializer(){
        key.setAlgorithm("PS256");
        Object value=new Object(){ Signature sig=Signature.getInstance("RSASSA-PSS"); };
    }
}"#,
    )
    .unwrap();
    let out = dir.0.join("report");
    let result = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("scan")
        .arg(src)
        .args([
            "--inventory-json",
            "--crypto-graph",
            "--format",
            "html",
            "--out-dir",
        ])
        .arg(&out)
        .output()
        .unwrap();
    assert!(result.status.success());
    let graph: Value =
        serde_json::from_slice(&std::fs::read(out.join("crypto-graph.v1.json")).unwrap()).unwrap();
    assert!(graph.get("flows").is_none() && graph.get("excerpts").is_none());
    let html = std::fs::read_to_string(out.join("crypto-graph.html")).unwrap();
    assert!(!html.contains("FLOW_PRIVATE_CANARY"));
    let hints: Value = serde_json::from_str(
        html.split_once(r#"id="hints" type="application/json">"#)
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0,
    )
    .unwrap();
    assert!(hints.get("flows").is_none());
    assert!(!html.contains("Callers and argument values"));
    let items = hints["items"].as_array().unwrap();
    for line in [4, 8, 10, 15, 20, 24] {
        let item = items
            .iter()
            .find(|h| h["site"]["line"] == line && h["algorithm"] == "PS256")
            .unwrap();
        if line == 4 {
            assert_eq!(item["compare"]["line"], 6)
        } else {
            assert!(item.get("compare").is_none())
        }
    }
    let excerpt = hints["excerpts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["path"] == "Example.java" && s["line"] == 4)
        .unwrap();
    assert_eq!(excerpt["first"], 2);
    let lines = excerpt["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 5);
    assert!(lines[2].as_str().unwrap().contains("setAlgorithm"));
}

#[test]
fn graph_additional_library_nodes_roundtrip_without_reopening_sources() {
    use std::fs;
    let dir = Files::new();
    let src = dir.0.join("src");
    fs::create_dir(&src).unwrap();
    let cases = [
        ("random.tsx","function run(){ crypto.getRandomValues(data); }","Web Crypto"),
        ("cipher.go","package x\nimport \"crypto/aes\"\nfunc run(){aes.NewCipher(k)}","crypto/aes"),
        ("cipher.py","from Crypto.Cipher import AES\ndef run(): return AES.new(k, mode)","Crypto.Cipher.AES"),
        ("mac.py","import hmac\ndef run(): return hmac.new(b'GRAPH_LITERAL_CANARY')","hmac (Python)"),
        ("key.py","from cryptography.hazmat.primitives.asymmetric import rsa\ndef run(): return rsa.generate_private_key(e,n)","cryptography.hazmat.primitives.asymmetric.rsa"),
    ];
    for (file, text, _) in cases {
        fs::write(src.join(file), text).unwrap();
    }
    fs::write(src.join("native.c"),"#include <wolfssl/openssl/evp.h>\nvoid native_run(){\n#ifdef HASH_FEATURE\n EVP_sha384();\n#endif\n}\n").unwrap();
    fs::write(src.join("native.cc"),"#include <openssl/pem.h>\nvoid setup(EVP_PKEY_CTX *ctx){EVP_PKEY_keygen_init(ctx);const char *p=\"GRAPH_LITERAL_CANARY\";}\nint bad=;").unwrap();
    fs::write(
        src.join("use.php"),
        "<?php namespace App; class X {function run($v){return hash_final($v);}}",
    )
    .unwrap();
    let scan = dir.0.join("scan");
    let result = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("scan")
        .arg(&src)
        .args([
            "--inventory-json",
            "--crypto-graph",
            "--format",
            "json",
            "--out-dir",
        ])
        .arg(&scan)
        .output()
        .unwrap();
    assert!(result.status.success());
    let file = "crypto-graph.v1.json";
    let read = |path: &Path| {
        let bytes = fs::read_to_string(path.join(file)).unwrap();
        assert!(!bytes.contains("GRAPH_LITERAL_CANARY"));
        serde_json::from_str::<Value>(&bytes).unwrap()
    };
    let graph = read(&scan);
    for label in ["EVP_sha384", "EVP_PKEY_keygen_init", "hash_final"] {
        assert!(
            graph["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|n| n["point"]["kind"] == "api" && n["point"]["label"] == label),
            "{label}"
        );
    }
    assert!(!graph["snippets"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["path"] == "native.cc" && v.to_string().contains("GRAPH_LITERAL_CANARY")));
    for (_, _, label) in cases {
        assert!(
            graph["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|n| n["point"]["kind"] == "library" && n["point"]["label"] == label),
            "{label}"
        );
    }
    fs::rename(src, dir.0.join("moved")).unwrap();
    let uses = json!({"format":"pqc-scan.migration-uses","version":1,
        "input":{"format":"inventory-v1","sha256":graph["inventory_sha256"]},
        "scopes":[{"id":"s","system":"pay","environment":"prod","configuration":"default","party":"bank"}],
        "uses":[],"locations":[],"evidence":[],"links":[],"records":[]});
    let out = dir.0.join("again");
    let result = Command::new(env!("CARGO_BIN_EXE_pqc-scan"))
        .arg("assess")
        .arg(scan.join("scan.inventory.v1.json"))
        .args([
            "--input-format",
            "inventory-v1",
            "--as-of",
            "2027-12-31T00:00:00Z",
            "--use-context",
        ])
        .arg(dir.put("uses.json", &uses))
        .arg("--crypto-graph")
        .arg(scan.join(file))
        .arg("--out-dir")
        .arg(&out)
        .output()
        .unwrap();
    assert!(result.status.success());
    let again = read(&out);
    for key in ["nodes", "edges", "stops", "snippets"] {
        assert_eq!(graph[key], again[key]);
    }
}
