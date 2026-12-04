use super::*;
use serde_json::{json, Value};
use std::sync::Arc;

fn library_snapshot(labels: &[&str]) -> Arc<pqc_scan_knowledge::KnowledgeSnapshot> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let mut manifest: Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    let mut files: BTreeMap<String, Vec<u8>> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            let path = entry["path"].as_str().unwrap();
            (path.into(), std::fs::read(root.join(path)).unwrap())
        })
        .collect();
    for entry in manifest["files"].as_array().unwrap() {
        if entry["role"] == "curated" {
            files.insert(entry["path"].as_str().unwrap().into(), b"[]\n".to_vec());
        }
    }
    let record = |id: &str, body: Value, evidence: Value| {
        json!({"id":id,"verification":"verified","reviewed_by":"synthetic-test-only-authority",
            "reviewed_at":"2026-12-02","evidence":evidence,"valid_from":null,"valid_until":null,
            "supersedes":[],"body":body})
    };
    let mut records = vec![record(
        "src:library-fixture",
        json!({"kind":"source","authority":"synthetic_fixture","publisher":"test fixture",
            "document":"synthetic fixture","edition":"1","publication_status":"test_only",
            "uri":"https://example.invalid/library-fixture","retrieved_at":"2026-12-02",
            "sha256":pqc_scan_knowledge::sha256(b"synthetic library fixture"),"license":"test fixture"}),
        json!([]),
    )];
    for (index, label) in labels.iter().enumerate() {
        records.push(record(
            &format!("det:library-fixture-{index}"),
            json!({"kind":"detection","channel":"source_type","adapter":"lookup.v1",
                "language":null,"key":format!("source.library:{label}"),"target_ref":null,
                "values":{"marker":SourceLibraryReference::CLibOqsInclude.marker()},"rule":null}),
            json!([{"source_ref":"src:library-fixture","locator":"fixture",
                "scope":"Synthetic selected-library test, not production admission."}]),
        ));
    }
    files.insert(
        "curated/detection/libraries.yml".into(),
        serde_json::to_vec(&records).unwrap(),
    );
    for entry in manifest["files"].as_array_mut().unwrap() {
        let path = entry["path"].as_str().unwrap();
        entry["sha256"] = json!(pqc_scan_knowledge::sha256(&files[path]));
    }
    manifest["data_version"] = json!("0.0.0");
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    Arc::new(pqc_scan_knowledge::KnowledgeSnapshot::from_files(files).unwrap())
}

#[test]
fn legacy_library_builder_reads_selected_data_and_traces_its_record() {
    let detection = crate::Detection {
        rule_id: "CONTROL".into(),
        location: crate::Location {
            file: "case.h".into(),
            line: 1,
            column: 1,
        },
        evidence: crate::Evidence {
            r#type: "tree_sitter_match".into(),
            r#match: "reference".into(),
            snippet_preview: "reference".into(),
            metadata: BTreeMap::new(),
        },
    };
    for (labels, expected) in [
        (
            vec!["Custom admitted display reference"],
            Some("Custom admitted display reference"),
        ),
        (vec![], None),
        (vec!["Ambiguous first", "Ambiguous second"], None),
    ] {
        let rules = pqc_scan_rules::RuleSet::default().with_knowledge(library_snapshot(&labels));
        let draft = ObservationDraft::source_in_knowledge(
            &detection,
            crate::ObservationMethod::AstPattern,
            "",
            Some((0, 3)),
            &rules,
        )
        .with_source_api_references(&[])
        .with_source_library_reference(SourceLibraryReference::CLibOqsInclude);
        assert_eq!(draft.public_source_label().as_deref(), expected);
        assert_eq!(
            draft.evidence.marker_kind.as_deref(),
            expected.map(|_| SourceLibraryReference::CLibOqsInclude.marker())
        );
        assert_eq!(
            draft.knowledge_record_ids.contains("det:library-fixture-0"),
            expected.is_some()
        );
        assert!(draft.algorithms.is_empty());
    }
}

#[test]
fn explicit_source_uncertainty_preserves_risk_while_legacy_api_rejects_bad_parameters() {
    let parameters = BTreeMap::from([("private_key".into(), "DO_NOT_EXPORT_SECRET".into())]);
    assert!(AlgorithmSpec::source_api("RSA", &parameters).is_none());
    let knowledge = pqc_scan_knowledge::bundled();
    let known = AlgorithmSpec::source_api_with_knowledge("RSA", &parameters, knowledge).unwrap();
    assert_eq!(known.identifier, "RSA");
    assert_eq!(
        known
            .parameters
            .get("parameter_interpretation")
            .map(String::as_str),
        Some("not_available")
    );
    assert!(!serde_json::to_string(&known)
        .unwrap()
        .contains("DO_NOT_EXPORT_SECRET"));
    let assessment = crate::knowledge::assess_algorithm_with_knowledge(
        knowledge,
        &known.namespace,
        &known.identifier,
        &known.parameters,
        &knowledge.manifest().reference_date,
    );
    assert!(!assessment.parameters_known);
    assert_eq!(
        serde_json::to_value(assessment).unwrap()["quantum"],
        "vulnerable"
    );
}
