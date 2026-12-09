//! Human guidance contracts driven through the real static scanner and writers.
use pqc_scan_core::{scan_repository_native, NativeOptions, ScanConfig, ScanDocument, ScanResult};
use pqc_scan_report::{write_document_reports, ReportFormat, ReportLanguage};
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
            "pqc101-{}-{}",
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
            &NativeOptions::new(Some("guidance/static")).unwrap(),
        )
        .unwrap()
    }
    fn human(&self, document: &ScanDocument, name: &str, lang: ReportLanguage) -> (String, String) {
        let dir = self.0.join(name);
        write_document_reports(document, None, false, &dir, ReportFormat::Html, lang).unwrap();
        write_document_reports(document, None, false, &dir, ReportFormat::Markdown, lang).unwrap();
        (
            fs::read_to_string(dir.join("report.html")).unwrap(),
            fs::read_to_string(dir.join("report.md")).unwrap(),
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
fn source_reference_conditions_and_links_are_aligned_in_both_human_formats() {
    let scratch = Scratch::new();
    scratch.input(
        "nginx.conf",
        "# password = 'SOURCE101_CANARY'\nhttp {\n server {\n ssl_protocols TLSv1.1;\n }\n}\n",
    );
    let doc = scratch.document();
    let original = serde_json::to_value(doc.legacy()).unwrap();
    let f = doc
        .legacy()
        .findings
        .iter()
        .find(|f| {
            f.recommended_actions
                .iter()
                .any(|a| !a.code_examples.is_empty())
        })
        .unwrap();
    let a = f
        .recommended_actions
        .iter()
        .find(|a| !a.code_examples.is_empty())
        .unwrap();
    for (name, lang, source, before, after, conditions) in [
        (
            "en",
            ReportLanguage::En,
            "Detected source (redacted)",
            "Reference before",
            "Reference after",
            "Prerequisites",
        ),
        (
            "ja",
            ReportLanguage::Ja,
            "検出した実ソース（保護処理済み）",
            "参考例：変更前",
            "参考例：変更後",
            "前提条件",
        ),
    ] {
        let (html, md) = scratch.human(&doc, name, lang);
        for output in [&html, &md] {
            for phrase in [source, before, after, conditions] {
                assert!(output.contains(phrase), "{name}: {phrase}");
            }
            for private in [
                "SOURCE101_CANARY",
                "cap:task099",
                "migration.upgrade_or_configuration_not_attested",
            ] {
                assert!(!output.contains(private), "{private}");
            }
        }
        assert!(html.find(source).unwrap() < html.find("class=\"reference-example\"").unwrap());
        assert!(html.contains("data-copy-after="));
        assert!(html.contains("role=\"status\" aria-live=\"polite\" aria-atomic=\"true\""));
        assert!(html.contains(
            &a.code_examples[0]
                .after
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
                .replace('\'', "&#39;")
        ));
        assert!(md.contains(&a.code_examples[0].after.replace('\n', "\n    ")));
        assert!(md.contains("](#action-"));
        assert!(md.contains("<a id=\"action-"));
    }
    assert_eq!(serde_json::to_value(doc.legacy()).unwrap(), original);
}

#[test]
fn same_action_different_private_prerequisites_remain_at_each_occurrence() {
    let scratch = Scratch::new();
    let input = "import * as c from 'node:crypto'; const p=c.generateKeyPairSync('rsa',{modulusLength:2048}); const s=c.createSign('SHA256'); s.sign(p.privateKey);";
    scratch.input("old/app.js", input);
    scratch.input("new/app.js", input);
    scratch.input("old/package.json", "{\"engines\":{\"node\":\"20.0.0\"}}");
    scratch.input("new/package.json", "{\"engines\":{\"node\":\"25.9.0\"}}");
    let doc = scratch.document();
    let variants: Vec<_> = doc
        .legacy()
        .findings
        .iter()
        .filter_map(|f| {
            let a = f
                .recommended_actions
                .iter()
                .find(|a| a.action_id == "reference.node-crypto-js")?;
            Some((f, a, doc.migration_guidance(&f.finding_id, a).unwrap()))
        })
        .collect();
    assert_eq!(variants.len(), 4);
    assert_ne!(
        variants
            .iter()
            .find(|(f, _, _)| f.location.file.starts_with("old/"))
            .unwrap()
            .2
            .declared_version,
        variants
            .iter()
            .find(|(f, _, _)| f.location.file.starts_with("new/"))
            .unwrap()
            .2
            .declared_version
    );
    for (name, lang) in [("en", ReportLanguage::En), ("ja", ReportLanguage::Ja)] {
        let (html, md) = scratch.human(&doc, name, lang);
        // Different supplements must not be replaced by a single common copy.
        let active = html
            .split("<template data-report-translation")
            .next()
            .unwrap();
        assert_eq!(
            active.matches("class=\"reference-example\"").count(),
            variants.len()
        );
        assert_eq!(
            md.matches(if lang == ReportLanguage::En {
                "Reference before"
            } else {
                "参考例：変更前"
            })
            .count(),
            2
        );
        assert!(md.contains("old/app.js"));
        assert!(md.contains("new/app.js"));
        let guide = fs::read_to_string(scratch.0.join(name).join("report.rules.html")).unwrap();
        let guide_active = guide
            .split("<template data-report-translation")
            .next()
            .unwrap();
        for section in guide_active.split("class=\"rule-explanation\"").skip(1) {
            let code = section
                .split("<code>")
                .nth(1)
                .unwrap()
                .split("</code>")
                .next()
                .unwrap();
            let target = section
                .split("#rule-")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            let target_start = active
                .find(&format!("id=\"rule-{target}\" data-rule"))
                .unwrap();
            let target_end = active[target_start..]
                .find("<details class=\"rule-card\"")
                .map_or(active.len(), |i| target_start + i);
            assert!(
                active[target_start..target_end].contains(code),
                "{code} return target {target}"
            );
        }
        assert!(html.contains("20.0.0"));
        assert!(html.contains("25.9.0"));
    }
}

#[test]
fn hostile_localized_supplements_and_reference_code_are_display_data() {
    let scratch = Scratch::new();
    scratch.input(
        "nginx.conf",
        "http {\n server {\n ssl_protocols TLSv1.1;\n }\n}\n",
    );
    let kb = modified_kb(|_, rows| {
        for row in rows {
            if row["body"]["kind"] == "message"
                && row["body"]["fields"]["output_id"] == "reference.nginx-tls"
            {
                row["body"]["fields"]["remediation.prerequisites"]=json!("Check backend; password = 'META101_CANARY'\n<img src=x onerror=DISPLAY101_ONLY>");
                row["body"]["fields"]["remediation.validation"] =
                    json!("```\r<script>DISPLAY101_ONLY</script>\r[bad](javascript:alert(1))");
            }
        }
    });
    let doc = scratch.document_with(kb);
    for (name, lang) in [("en", ReportLanguage::En), ("ja", ReportLanguage::Ja)] {
        let (html, md) = scratch.human(&doc, name, lang);
        assert!(!html.contains("META101_CANARY"));
        assert!(!md.contains("META101_CANARY"));
        assert!(!html.contains("<img src=x"));
        assert!(!html.contains("<script>DISPLAY101_ONLY"));
        assert!(!md.contains("<script>DISPLAY101_ONLY"));
        assert!(html.contains("DISPLAY101_ONLY"));
        assert!(md.contains("DISPLAY101_ONLY"));
    }
}

#[test]
fn custom_reference_fallback_and_unavailable_source_do_not_gain_applicability() {
    let scratch = Scratch::new();
    scratch.input(
        "nginx.conf",
        "http {\n server {\n ssl_protocols TLSv1.1;\n }\n}\n",
    );
    let doc = scratch.document();
    let mut legacy: ScanResult = doc.legacy().clone();
    legacy.findings.retain(|f| {
        f.recommended_actions
            .iter()
            .any(|a| !a.code_examples.is_empty())
    });
    let first = &mut legacy.findings[0];
    first.source_snippet = None;
    for a in &mut first.recommended_actions {
        a.title = "Custom untranslated guidance".into();
    }
    for lang in [ReportLanguage::En, ReportLanguage::Ja] {
        let out = scratch.0.join(format!("custom-{lang:?}"));
        pqc_scan_report::write_reports_with_language(&legacy, &out, ReportFormat::All, lang)
            .unwrap();
        let html = fs::read_to_string(out.join("report.html")).unwrap();
        let md = fs::read_to_string(out.join("report.md")).unwrap();
        assert!(html.contains("Custom untranslated guidance"));
        assert!(md.contains("Custom untranslated guidance"));
        assert!(html.contains("Applicability unconfirmed"));
        assert!(html.contains("適用条件は未確認"));
        assert!(html.contains("Source context unavailable"));
        assert!(!html.contains("Static applicability matched"));
    }
}

#[test]
fn identical_english_actions_preserve_selected_locale_at_each_occurrence() {
    let scratch = Scratch::new();
    let input="import * as c from 'node:crypto'; const p=c.generateKeyPairSync('rsa',{modulusLength:2048}); const s=c.createSign('SHA256'); s.sign(p.privateKey);";
    for (dir, version) in [("old", "20.0.0"), ("new", "25.9.0")] {
        scratch.input(&format!("{dir}/app.js"), input);
        scratch.input(
            &format!("{dir}/package.json"),
            &format!(r#"{{"engines":{{"node":"{version}"}}}}"#),
        );
    }
    let kb = modified_kb(|_, rows| {
        let mut extra = Vec::new();
        for row in rows.iter_mut() {
            if row["id"] == "guidance:alternative-node-crypto-js" {
                let mut other = row.clone();
                row["body"]["when"].as_array_mut().unwrap().push(json!({"operator":"equal","field":"project.runtime.node.declared_version","value":"20.0.0"}));
                other["id"] = json!("guidance:locale-other-node");
                other["body"]["action_ref"] = json!("action:locale-other-node-en");
                other["body"]["when"].as_array_mut().unwrap().push(json!({"operator":"equal","field":"project.runtime.node.declared_version","value":"25.9.0"}));
                extra.push(other);
            }
            if row["body"]["kind"] == "message"
                && row["body"]["action_id"] == "advice.alternative.node-crypto-js"
            {
                let locale = row["body"]["language"].as_str().unwrap().to_owned();
                row["body"]["fields"]["remediation.prerequisites"] = json!(if locale == "ja" {
                    "旧環境の確認条件"
                } else {
                    "Shared English prerequisites"
                });
                let mut other = row.clone();
                other["id"] = json!(format!("action:locale-other-node-{locale}"));
                other["body"]["action_id"] = json!("advice.locale-other-node");
                if locale == "ja" {
                    other["body"]["fields"]["remediation.prerequisites"] =
                        json!("新環境の確認条件");
                }
                extra.push(other);
            }
        }
        rows.extend(extra);
    });
    let doc = scratch.document_with(kb);
    let variants: Vec<_> = doc
        .legacy()
        .findings
        .iter()
        .filter_map(|f| {
            let a = f
                .recommended_actions
                .iter()
                .find(|a| a.action_id == "alternative.node-crypto-js")?;
            Some((f, a))
        })
        .collect();
    assert_eq!(variants.len(), 4);
    assert_eq!(
        serde_json::to_value(variants[0].1).unwrap(),
        serde_json::to_value(variants[1].1).unwrap(),
        "full English actions must be identical"
    );
    for (name, lang) in [("en", ReportLanguage::En), ("ja", ReportLanguage::Ja)] {
        let (html, md) = scratch.human(&doc, name, lang);
        if lang == ReportLanguage::Ja {
            for marker in ["旧環境の確認条件", "新環境の確認条件"] {
                assert!(html.contains(marker));
                assert!(md.contains(marker));
            }
            let active = html
                .split("<template data-report-translation")
                .next()
                .unwrap();
            for (f, _) in &variants {
                let start = active
                    .find(&format!("data-finding-id=\"{}\"", f.finding_id))
                    .unwrap();
                let end = active[start..]
                    .find("<details class=\"occurrence\"")
                    .map_or(active.len(), |i| start + i);
                let block = &active[start..end];
                let (own, other) = if f.location.file.starts_with("old/") {
                    ("旧環境の確認条件", "新環境の確認条件")
                } else {
                    ("新環境の確認条件", "旧環境の確認条件")
                };
                assert!(block.contains(own));
                assert!(!block.contains(other));
            }
        }
        assert_eq!(
            md.matches("Shared English prerequisites").count(),
            if lang == ReportLanguage::En { 2 } else { 0 }
        );
    }
}

#[test]
fn identical_actions_with_different_unresolved_subsets_are_not_shared() {
    let scratch = Scratch::new();
    let input="import * as c from 'node:crypto'; const p=c.generateKeyPairSync('rsa',{modulusLength:2048}); const s=c.createSign('SHA256'); s.sign(p.privateKey);";
    scratch.input("unknown/app.js", input);
    scratch.input("declared/app.js", input);
    scratch.input("declared/package.json", r#"{"engines":{"node":"25.9.0"}}"#);
    let mut capability = String::new();
    for r in pqc_scan_knowledge::bundled().records() {
        if r.id == "action:reference-node-crypto-js-en" {
            if let pqc_scan_knowledge::Body::Message { fields, .. } = &r.body {
                capability = fields
                    .iter()
                    .find(|(k, _)| k.starts_with("remediation.capability."))
                    .unwrap()
                    .1
                    .clone();
            }
        }
    }
    assert!(!capability.is_empty());
    let kb = modified_kb(|_, rows| {
        for row in rows {
            if row["id"] == capability {
                row["body"]["when"].as_array_mut().unwrap().push(json!({"operator":"equal","field":"project.runtime.node.declared_version","value":"25.9.0"}));
            }
            if row["body"]["kind"] == "message"
                && row["body"]["fields"]["output_id"] == "reference.node-crypto-js"
            {
                row["body"]["fields"]
                    .as_object_mut()
                    .unwrap()
                    .retain(|k, _| !k.starts_with("remediation.migration."));
                // Synthetic selection test, not real recipe admission. Keep original
                // execution records unchanged and bind this test-only recipe digest.
                let record: pqc_scan_knowledge::Record =
                    serde_json::from_value(row.clone()).unwrap();
                let digest = pqc_scan_knowledge::recipe_digest(&record).unwrap();
                for e in row["evidence"].as_array_mut().unwrap() {
                    if e["scope"]
                        .as_str()
                        .unwrap_or("")
                        .starts_with("remediation.execution.v1:")
                    {
                        e["scope"] = json!(format!("remediation.execution.v1:{digest}"));
                    }
                }
            }
        }
    });
    let doc = scratch.document_with(kb);
    let find = |dir: &str| {
        doc.legacy()
            .findings
            .iter()
            .filter(|f| f.location.file.starts_with(dir))
            .find_map(|f| {
                let a = f
                    .recommended_actions
                    .iter()
                    .find(|a| a.action_id == "reference.node-crypto-js")?;
                Some((f, a))
            })
            .unwrap()
    };
    let (unknown, ua) = find("unknown/");
    let (declared, da) = find("declared/");
    assert_eq!(
        serde_json::to_value(ua).unwrap(),
        serde_json::to_value(da).unwrap()
    );
    let ug = doc.remediation_guidance(&unknown.finding_id, ua).unwrap();
    let dg = doc.remediation_guidance(&declared.finding_id, da).unwrap();
    assert_ne!(ug.unresolved_conditions, dg.unresolved_conditions);
    assert_eq!(
        ug.unresolved_conditions.len(),
        dg.unresolved_conditions.len() + 1
    );
    for (name, lang) in [("en", ReportLanguage::En), ("ja", ReportLanguage::Ja)] {
        let (html, md) = scratch.human(&doc, name, lang);
        let active = html
            .split("<template data-report-translation")
            .next()
            .unwrap();
        // No common reference can absorb either occurrence's distinct condition.
        for block in active.split("class=\"shared\"").skip(1) {
            let end = block.find("</details>").unwrap();
            assert!(!block[..end].contains("class=\"reference-example\""));
        }
        assert_eq!(
            md.matches(if lang == ReportLanguage::En {
                "Reference before"
            } else {
                "参考例：変更前"
            })
            .count(),
            2
        );
        assert!(!html.contains("project.runtime.node.declared_version"));
    }
}

#[test]
fn structured_condition_details_preserve_ranges_fields_scopes_and_public_sources() {
    let scratch = Scratch::new();
    scratch.input("app.py",include_str!("../../../.agents/skills/verify-pqc-scan/fixtures/remediation/positive/python-dotnet/py-exact/app.py"));
    scratch.input("requirements.txt", "cryptography==48.0.0\n");
    let original = scratch.document();
    let (finding, action) = original
        .legacy()
        .findings
        .iter()
        .find_map(|f| {
            f.recommended_actions
                .iter()
                .find(|a| a.action_id == "reference.pyca-mldsa")
                .map(|a| (f, a))
        })
        .unwrap();
    let capability = original
        .remediation_guidance(&finding.finding_id, action)
        .unwrap()
        .capability_refs
        .iter()
        .next()
        .unwrap()
        .clone();
    let kb = modified_kb(|_, records| {
        for row in records {
            if row["id"] == capability {
                let checks = row["body"]["when"].as_array_mut().unwrap();
                checks.push(json!({"operator":"equal","field":"custom.a_b","value":"requires authenticated provisioning"}));
                checks.push(json!({"operator":"equal","field":"custom.a.b","value":"requires hostname validation"}));
                checks.push(json!({"operator":"version_range","field":"backend.version","min":"3.5.0","max_exclusive":"4.0.0"}));
                checks.push(json!({"operator":"version_range","field":"backend.version","min":"4.0.0","max_exclusive":"5.0.0"}));
            }
        }
    });
    let document = scratch.document_with(kb);
    for (name, lang) in [
        ("scoped-en", ReportLanguage::En),
        ("scoped-ja", ReportLanguage::Ja),
    ] {
        let (html, _) = scratch.human(&document, name, lang);
        let active = html
            .split("<template data-report-translation")
            .next()
            .unwrap();
        assert!(active.contains("custom.a_b"));
        assert!(active.contains("custom.a.b"));
        assert!(active.contains("requires authenticated provisioning"));
        assert!(active.contains("requires hostname validation"));
        assert!(active.contains("[3.5.0, 4.0.0)"));
        assert!(active.contains("[4.0.0, 5.0.0)"));
        assert!(active.contains("condition-citation"));
        assert!(active.contains("SHA256"));
        assert!(!active.contains(&capability));
        assert!(active.contains("data-occ-panel=\"technical\""));
        assert!(active.contains("data-reference-action=\"reference.pyca-mldsa\""));
        let evidence = active
            .split("class=\"action-evidence\"")
            .skip(1)
            .map(|s| s.split("</section>").next().unwrap())
            .find(|s| s.contains("custom.a_b"))
            .unwrap();
        let source_items: Vec<_> = evidence
            .split("<li class=\"condition-citation\">")
            .skip(1)
            .map(|s| s.split("</li>").next().unwrap())
            .collect();
        assert!(!source_items.is_empty());
        assert!(!evidence.contains("<dt>Unconfirmed prerequisite</dt>"));
        assert!(!evidence.contains("<dt>未確認の条件（原文）</dt>"));
        for row in evidence
            .split("<tr>")
            .skip(1)
            .map(|s| s.split("</tr>").next().unwrap())
            .filter(|s| s.contains("colspan="))
        {
            assert!(row.contains("colspan=\"3\""));
            assert!(
                row.ends_with("</td><td>—</td>"),
                "unknown state must occupy the State column, not Sources"
            );
        }

        assert_eq!(
            source_items
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            source_items.len()
        );
        assert!(
            evidence.contains("<td>custom.a_b</td>")
                || evidence.contains("<code>custom.a_b</code>")
        );
        // Every numbered source body is rendered once, while every row retains
        // the sources for its own exact capability scope.
        let kb = document.knowledge_presentation().unwrap();
        let (f, a) = document
            .legacy()
            .findings
            .iter()
            .find_map(|f| {
                f.recommended_actions
                    .iter()
                    .find(|a| a.action_id == "reference.pyca-mldsa")
                    .map(|a| (f, a))
            })
            .unwrap();
        let guidance = document.remediation_guidance(&f.finding_id, a).unwrap();
        for (scope, id) in guidance.capability_refs.iter().enumerate() {
            let record = kb.record(id).unwrap();
            let expected: std::collections::BTreeSet<_> = record
                .evidence
                .iter()
                .filter_map(|e| {
                    kb.record(&e.source_ref)
                        .and_then(|r| pqc_scan_core::knowledge::public::citation(r, &e.locator))
                })
                .map(|c| {
                    source_items
                        .iter()
                        .position(|body| {
                            body.contains(&c.sha256)
                                && body.contains(c.locator.as_deref().unwrap_or(""))
                        })
                        .unwrap()
                        + 1
                })
                .collect();
            let scope_label = format!(
                "{} {}",
                if lang == ReportLanguage::Ja {
                    "適用範囲"
                } else {
                    "Scope"
                },
                scope + 1
            );
            for row in evidence
                .split("<tr>")
                .skip(1)
                .filter(|row| row.split("</tr>").next().unwrap().contains(&scope_label))
            {
                let row = row.split("</tr>").next().unwrap();
                let cells: Vec<_> = row
                    .split("<td>")
                    .skip(1)
                    .map(|s| s.split("</td>").next().unwrap())
                    .collect();
                assert_eq!(cells.len(), 6);
                for n in &expected {
                    assert!(
                        cells[5].contains(&format!("[{n}]")),
                        "scope source association lost"
                    );
                }
                let actual = cells[5]
                    .split('[')
                    .skip(1)
                    .map(|s| s.split(']').next().unwrap().parse::<usize>().unwrap())
                    .collect::<std::collections::BTreeSet<_>>();
                assert_eq!(
                    actual, expected,
                    "sources from different capability scopes must not leak into this row"
                );
            }
        }
    }
}

#[test]
fn reviewed_compact_copy_never_overrides_custom_or_updated_message_constraints() {
    let scratch = Scratch::new();
    scratch.input(
        "nginx.conf",
        "http {\n server {\n ssl_protocols TLSv1.1;\n }\n}\n",
    );
    let original = scratch.document();
    let (html, _) = scratch.human(&original, "reviewed-compact", ReportLanguage::En);
    assert!(html
        .split("<template")
        .next()
        .unwrap()
        .contains("class=\"material-constraints\""));
    let kb = modified_kb(|_, rows| {
        for row in rows {
            if row["body"]["kind"] == "message"
                && row["body"]["language"] == "en"
                && row["body"]["fields"]["output_id"] == "reference.nginx-tls"
            {
                let text = row["body"]["fields"]["remediation.prerequisites"]
                    .as_str()
                    .unwrap()
                    .to_owned();
                row["body"]["fields"]["remediation.prerequisites"] =
                    json!(format!("{text} CUSTOM103_AUTHENTICATION_CONSTRAINT"));
            }
        }
    });
    let doc = scratch.document_with(kb);
    let (html, _) = scratch.human(&doc, "updated-original", ReportLanguage::En);
    let active = html.split("<template").next().unwrap();
    assert!(!active.contains("class=\"material-constraints\""));
    let guide = active
        .split("data-occ-panel=\"guidance\"")
        .nth(1)
        .unwrap()
        .split("data-occ-panel=\"technical\"")
        .next()
        .unwrap();
    assert!(guide.contains("CUSTOM103_AUTHENTICATION_CONSTRAINT"));
}

#[test]
fn hidden_plans_preserve_canonical_localized_payloads() {
    let scratch = Scratch::new();
    scratch.input("py/app.py",include_str!("../../../.agents/skills/verify-pqc-scan/fixtures/remediation/positive/python-dotnet/py-exact/app.py"));
    scratch.input("py/requirements.txt", "cryptography==48.0.0\n");
    scratch.input("node/app.cjs",include_str!("../../../.agents/skills/verify-pqc-scan/fixtures/remediation/positive/java-node/crypto-js/app.cjs"));
    scratch.input("dotnet/app.cs",include_str!("../../../.agents/skills/verify-pqc-scan/fixtures/remediation/positive/python-dotnet/cs-exact/app.cs"));
    let kb = modified_kb(|_, records| {
        for r in records {
            if matches!(
                r["id"].as_str(),
                Some("action:legacy-advice-31-en" | "action:legacy-advice-35-en")
            ) {
                r["body"]["fields"] = json!({"output_id":"runtime.verify-pqc-capabilities","title":"Same English runtime plan","priority":"planned","rationale":"Same English reason"});
                r["body"]["steps"] = json!(["Same English check"]);
                r["body"]["references"] = json!([]);
            }
        }
    });
    let doc = scratch.document_with(kb);
    let runtime = |prefix: &str| {
        doc.legacy()
            .findings
            .iter()
            .filter(|f| f.location.file.starts_with(prefix))
            .find_map(|f| {
                f.recommended_actions
                    .iter()
                    .find(|a| a.title == "Same English runtime plan")
                    .map(|a| (f, a))
            })
            .unwrap()
    };
    let (py, pa) = runtime("py/");
    let (node, na) = runtime("node/");
    assert_eq!(
        serde_json::to_value(pa).unwrap(),
        serde_json::to_value(na).unwrap(),
        "the entire canonical English payload must match"
    );
    assert_eq!(pa.priority, na.priority);
    let localized = |(f, a): (&pqc_scan_core::Finding, &pqc_scan_core::RecommendedAction)| {
        doc.remediation_message(&f.finding_id, a, "ja")
            .or_else(|| {
                doc.knowledge_presentation()
                    .unwrap()
                    .action_message(a, "ja")
            })
            .unwrap()
    };
    let pyja = localized((py, pa));
    let nodeja = localized((node, na));
    match (&pyja.body, &nodeja.body) {
        (
            pqc_scan_knowledge::Body::Message { steps: ps, .. },
            pqc_scan_knowledge::Body::Message { steps: ns, .. },
        ) => assert_ne!(ps, ns, "Japanese steps differ"),
        _ => panic!("expected actual localized messages"),
    }
    for (name, lang) in [
        ("hidden-plan-en", ReportLanguage::En),
        ("hidden-plan-ja", ReportLanguage::Ja),
    ] {
        let (html, markdown) = scratch.human(&doc, name, lang);
        let active = html
            .split("<template data-report-translation")
            .next()
            .unwrap();
        assert!(!active.contains("<h3>Same English runtime plan</h3>"));
        assert!(!active.contains("class=\"migration-plan\""));
        assert!(!active.contains("class=\"plan-navigation\""));
        if lang == ReportLanguage::En {
            assert!(markdown.matches("Same English runtime plan").count() >= 2);
            assert!(markdown.contains("Same English check"));
        } else {
            for message in [&pyja, &nodeja] {
                if let pqc_scan_knowledge::Body::Message { steps, .. } = &message.body {
                    for step in steps {
                        assert!(markdown.contains(step), "Japanese plan step was lost");
                    }
                }
            }
        }
    }
}
