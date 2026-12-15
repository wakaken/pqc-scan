//! Changed YAML selectors, not copied implementation lists, define allowed references.
use super::{context::Context, javascript, python, Facts};
use pqc_scan_rules::RuleSet;
use std::sync::atomic::{AtomicU64, Ordering};

fn selector_knowledge(
    rule: &pqc_scan_rules::Rule,
) -> std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot> {
    use serde_json::{json, Value};
    use std::collections::BTreeMap;
    let kb = pqc_scan_knowledge::bundled();
    let mut rows: Vec<Value> = kb
        .records()
        .map(|r| serde_json::to_value(r).unwrap())
        .collect();
    let row = rows
        .iter_mut()
        .find(|r| r["body"]["rule"]["id"] == rule.id && r["body"]["adapter"] == "source-facts.v1")
        .unwrap();
    row["reviewed_by"] = "synthetic-selector-fixture-not-production-admission".into();
    row["evidence"] = json!([{"source_ref":"src:selector-fixture","locator":"controlled matcher",
        "scope":"Unit selector authorization only; no new API, algorithm or accuracy assertion."}]);
    row["body"]["message_ref"] = Value::Null;
    row["body"]["rule"]["pattern"] = rule.pattern.clone().into();
    row["body"]["rule"]["scope"] = rule.scope.clone().into();
    let values = row["body"]["values"].as_object_mut().unwrap();
    values.insert("category".into(), rule.category.clone().into());
    values.insert("severity".into(), rule.severity.as_str().into());
    values.insert("risk".into(), rule.risk.as_str().into());
    values.insert("confidence".into(), rule.confidence.to_string().into());
    values.insert("migration_hint".into(), rule.migration_hint.clone().into());
    values.remove("description");
    rows.push(json!({"id":"src:selector-fixture","verification":"verified",
        "reviewed_by":"synthetic-selector-fixture-not-production-admission","reviewed_at":"2026-12-02",
        "evidence":[],"valid_from":null,"valid_until":null,"supersedes":[],
        "body":{"kind":"source","authority":"synthetic_fixture","publisher":"test fixture",
            "document":"Controlled selector fixture","edition":"1","publication_status":"test_only",
            "uri":"https://example.invalid/selector-fixture","retrieved_at":"2026-12-02",
            "sha256":pqc_scan_knowledge::sha256(b"selector fixture"),"license":"test fixture"}}));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let mut manifest = serde_json::to_value(kb.manifest()).unwrap();
    let mut files = BTreeMap::new();
    for entry in manifest["files"].as_array_mut().unwrap() {
        let bytes = if entry["role"] == "curated" {
            b"[]\n".to_vec()
        } else {
            std::fs::read(root.join(entry["path"].as_str().unwrap())).unwrap()
        };
        entry["sha256"] = pqc_scan_knowledge::sha256(&bytes).into();
        files.insert(entry["path"].as_str().unwrap().to_owned(), bytes);
    }
    let path = "curated/detection/selector-fixture.yml";
    let bytes = serde_json::to_vec(&rows).unwrap();
    manifest["files"]
        .as_array_mut()
        .unwrap()
        .push(json!({"path":path,
        "sha256":pqc_scan_knowledge::sha256(&bytes),"role":"curated"}));
    manifest["files"]
        .as_array_mut()
        .unwrap()
        .sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    files.insert(path.into(), bytes);
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    std::sync::Arc::new(pqc_scan_knowledge::KnowledgeSnapshot::from_files(files).unwrap())
}

fn inspect(language: &str, pattern: &str, text: &str) -> Facts {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "pqc043-selector-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&root).unwrap();
    let id = if language == "python" {
        "PQC_PYTHON_API"
    } else {
        "PQC_NODE_API"
    };
    let raw = serde_json::json!([{"id":id,"kind":"tree_sitter","category":"test","severity":"info","risk":"quantum-uncertain","confidence":0.5,"migration_hint":"Synthetic selector control, not a supported real algorithm","pattern":pattern,"scope":language}]);
    std::fs::write(root.join("test.yml"), raw.to_string()).unwrap();
    let rules = RuleSet::load_from_dir(&root).unwrap();
    let knowledge = selector_knowledge(rules.get(id).unwrap());
    let rules = rules.with_knowledge(knowledge);
    std::fs::remove_dir_all(&root).unwrap();
    let mut parser = tree_sitter::Parser::new();
    let grammar = if language == "python" {
        tree_sitter_python::LANGUAGE
    } else {
        tree_sitter_javascript::LANGUAGE
    };
    parser.set_language(&grammar.into()).unwrap();
    let tree = parser.parse(text, None).unwrap();
    let mut ctx = Context::new(
        tree.root_node(),
        text,
        language,
        crate::DetectorBudget::default(),
    );
    ctx.knowledge = rules.shared_knowledge().cloned();
    let mut facts = Facts {
        partial_causes: if tree.root_node().has_error() {
            super::PartialCauses::from(super::PartialCause::ParserRecovery)
        } else {
            super::PartialCauses::default()
        },
        ..Facts::default()
    };
    if language == "python" {
        python::inspect(
            &mut ctx,
            &mut facts,
            &super::SourceRules {
                full: &rules,
                extra: None,
            },
        );
    } else {
        javascript::inspect(
            &mut ctx,
            &mut facts,
            &super::SourceRules {
                full: &rules,
                extra: None,
            },
        );
    }
    facts
}
fn count(facts: &Facts, id: &str) -> usize {
    facts.hits.get(id).map_or(0, Vec::len)
}
#[test]
fn jwt_option_analysis_charges_argument_bytes_and_keeps_truncation_visible() {
    let rules = RuleSet::load_from_dir(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules/default"),
    )
    .unwrap();
    let text = format!(
        "import * as jwt from 'jsonwebtoken'; jwt.sign({{data:'{}'}}, key, {{algorithm:'RS256'}});",
        "x".repeat(1024)
    );
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .unwrap();
    let tree = parser.parse(&text, None).unwrap();
    let full = super::inspect(
        tree.root_node(),
        &text,
        "javascript",
        &rules,
        crate::DetectorBudget::default(),
    );
    assert_eq!(count(&full, "TS_NODE_JOSE_USAGE"), 1);
    assert!(!full.truncated);
    let limited = super::inspect(
        tree.root_node(),
        &text,
        "javascript",
        &rules,
        crate::DetectorBudget {
            max_ast_match_bytes: 256,
            ..Default::default()
        },
    );
    assert!(limited.truncated);
    assert_eq!(count(&limited, "TS_NODE_JOSE_USAGE"), 0);
}
#[test]
fn node_alias_and_literal_loop_follow_the_supplied_selector() {
    // Select an admitted API value; YAML alone cannot register new knowledge.
    let pattern = r#"\bgenerateKeyPairSync\(\s*['"]ml-dsa-65['"]"#;
    let facts=inspect("javascript",pattern,"import {generateKeyPairSync as build} from 'node:crypto'; build('ml-dsa-65'); for(const choice of ['ml-dsa-65','ordinary']) { build(choice); }");
    assert_eq!(count(&facts, "PQC_NODE_API"), 2);
    assert_eq!(
        count(
            &inspect("javascript", pattern, "generateKeyPairSync('ml-kem-768');"),
            "PQC_NODE_API"
        ),
        0
    );
}
#[test]
fn python_import_alias_and_recovery_follow_the_supplied_selector() {
    let pattern = r"\b(?:mlkem\.)?MLKEM768PrivateKey\.generate\(";
    for text in ["from cryptography.hazmat.primitives.asymmetric.mlkem import MLKEM768PrivateKey as Key\nk = Key.generate()\n", "from cryptography.hazmat.primitives.asymmetric.mlkem import MLKEM768PrivateKey\nk = MLKEM768PrivateKey.generate(\n"] {
        assert_eq!(count(&inspect("python",pattern,text),"PQC_PYTHON_API"),2);
    }
    assert_eq!(count(&inspect("python",pattern,"from cryptography.hazmat.primitives.asymmetric.mlkem import MLKEM1024PrivateKey\nk = MLKEM1024PrivateKey.generate()\n"),"PQC_PYTHON_API"),0);
}
#[test]
fn quoting_and_partial_algorithm_names_do_not_forge_a_selected_argument() {
    let pattern = r#"\bgenerateKeyPairSync\(\s*['"]ml-kem-768['"]"#;
    for text in [
        r#"generateKeyPairSync("ml-kem-768' + unknown");"#,
        r#"generateKeyPairSync('ml-kem-768" + unknown');"#,
        "generateKeyPairSync('ml-kem-768-extra');",
    ] {
        assert_eq!(
            count(&inspect("javascript", pattern, text), "PQC_NODE_API"),
            0
        );
    }
}

#[test]
fn rust_tls_only_selection_does_not_consume_disabled_pqc_candidate_budget() {
    let rules = RuleSet::load_from_dir(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules/default"),
    )
    .unwrap();
    let root = std::env::temp_dir().join(format!("pqc-tls-budget-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("tls.yml"),
        serde_json::to_vec(&vec![rules.get("API_RUST_OPENSSL_TLS").unwrap()]).unwrap(),
    )
    .unwrap();
    let rules = RuleSet::load_from_dir(&root).unwrap();
    let text = "use ml_kem::MlKem768; fn setup() { openssl::ssl::SslMethod::tls(); }";
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .unwrap();
    let tree = parser.parse(text, None).unwrap();
    let facts = super::inspect(
        tree.root_node(),
        text,
        "rust",
        &rules,
        crate::DetectorBudget {
            max_ast_candidates: 1,
            ..Default::default()
        },
    );
    assert!(!facts.truncated);
    assert_eq!(count(&facts, "API_RUST_OPENSSL_TLS"), 1);
    assert_eq!(count(&facts, "PQC_RUST_API"), 0);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_authorized_matcher_does_not_invent_unregistered_algorithm_knowledge() {
    let node = inspect(
        "javascript",
        r#"\bgenerateKeyPairSync\(\s*['"]future-kem['"]"#,
        "import {generateKeyPairSync} from 'node:crypto'; generateKeyPairSync('future-kem');",
    );
    assert_eq!(count(&node, "PQC_NODE_API"), 0);
    let python = inspect("python", r"\b(?:mlkem\.)?FuturePrivateKey\.generate\(",
        "from cryptography.hazmat.primitives.asymmetric.mlkem import FuturePrivateKey\nk=FuturePrivateKey.generate()\n");
    // The existing Python adapter can retain nominal import/call references;
    // neither reference establishes a registered algorithm or supported API.
    assert_eq!(count(&python, "PQC_PYTHON_API"), 2);
    assert!(python
        .hits
        .values()
        .flatten()
        .all(|hit| hit.algorithm_references.is_empty()));
}

#[test]
fn mismatched_language_records_only_the_consulted_descriptor() {
    use pqc_scan_knowledge::Body;
    let kb = pqc_scan_knowledge::bundled_shared();
    let (id, key) = kb
        .records()
        .find_map(|record| {
            let Body::Detection {
                adapter,
                language: Some(language),
                key,
                ..
            } = &record.body
            else {
                return None;
            };
            (adapter == "lookup.v1"
                && language != "javascript"
                && kb
                    .detection(adapter, key)
                    .is_some_and(|found| found.id == record.id))
            .then_some((&record.id, key))
        })
        .unwrap();
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .unwrap();
    let tree = parser.parse("", None).unwrap();
    let ctx = Context::new(
        tree.root_node(),
        "",
        "javascript",
        crate::DetectorBudget::default(),
    );
    assert!(ctx.knowledge_values(key).is_none());
    assert_eq!(
        ctx.knowledge_record_ids.take(),
        std::collections::BTreeSet::from([id.clone()])
    );
    assert!(ctx.knowledge_target(key).is_none());
    assert_eq!(
        *ctx.knowledge_record_ids.borrow(),
        std::collections::BTreeSet::from([id.clone()])
    );
}
