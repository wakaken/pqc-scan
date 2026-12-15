#[path = "support/migration/context.rs"]
mod context;
#[path = "support/migration/mod.rs"]
#[allow(dead_code)]
mod fixture;
use pqc_scan_core::migration::{self, ActionKind, InputFormat, Readiness, SavedEvidence};
use pqc_scan_knowledge::KnowledgeSnapshot;
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};
const AS_OF: &str = "2026-12-02T00:00:00Z";

fn record(id: &str, body: Value) -> Value {
    json!({"id":id,"verification":"verified","reviewed_by":"synthetic-test-only-authority","reviewed_at":"2026-12-02","evidence":if id.starts_with("src:"){json!([])}else{json!([{"source_ref":"src:fixture","locator":"controlled fixture","scope":"Synthetic integration data only; not production admission."}])},"valid_from":null,"valid_until":null,"supersedes":[],"body":body})
}
fn algorithm(id: &str, name: &str) -> Value {
    record(
        id,
        json!({"kind":"algorithm","name":name,"family_ref":null,"upstream":null,"unmapped_reason":"Synthetic fixture only.","legacy":{"namespace":"named","identifier":name,"purpose":"reference","parameters":{}},"components":[]}),
    )
}
fn claim(id: &str, target: &str, property: &str, value: Value) -> Value {
    record(
        id,
        json!({"kind":"assessment","subject_ref":target,"property":property,"value":value,"when":[]}),
    )
}
fn binding(id: &str, adapter: &str, key: &str, target: Option<&str>, values: Value) -> Value {
    record(
        id,
        json!({"kind":"detection","channel":if key.starts_with("source."){"source_api"}else{"protocol_identifier"},"adapter":adapter,"language":null,"key":key,"target_ref":target,"values":values,"rule":null}),
    )
}
fn records() -> Vec<Value> {
    vec![
        record(
            "src:fixture",
            json!({"kind":"source","authority":"synthetic_fixture","publisher":"test fixture","document":"synthetic saved evidence knowledge","edition":"1","publication_status":"test_only","uri":"https://example.invalid/test","retrieved_at":"2026-12-02","sha256":pqc_scan_knowledge::sha256(b"test"),"license":"synthetic test only"}),
        ),
        algorithm("alg:fixture-rsa", "RSA"),
        algorithm("alg:fixture-ml-dsa", "ML-DSA-65"),
        binding(
            "det:fixture-rsa",
            "identity.v1",
            "named:RSA",
            Some("alg:fixture-rsa"),
            json!({}),
        ),
        claim(
            "claim:fixture-rsa-purpose",
            "alg:fixture-rsa",
            "purpose",
            json!({"type":"text","value":"unknown"}),
        ),
        claim(
            "claim:fixture-rsa-quantum",
            "alg:fixture-rsa",
            "quantum",
            json!({"type":"text","value":"vulnerable"}),
        ),
        claim(
            "claim:fixture-rsa-parameters",
            "alg:fixture-rsa",
            "parameters_known",
            json!({"type":"boolean","value":true}),
        ),
        claim(
            "claim:fixture-ml-dsa-purpose",
            "alg:fixture-ml-dsa",
            "purpose",
            json!({"type":"text","value":"signature"}),
        ),
        record(
            "action:fixture",
            json!({"kind":"message","action_id":"fixture.migration","language":"en","fields":{},"steps":["test_verifier_compatibility"],"references":[]}),
        ),
    ]
}
fn migration() -> Value {
    record(
        "migration:fixture",
        json!({"kind":"migration","from_ref":"alg:fixture-rsa","use_case":"signature","candidate_refs":["alg:fixture-ml-dsa"],"requirements":["verifier_rollout"],"constraints":["verify_signature_encoding"],"action_ref":"action:fixture","when":[]}),
    )
}
fn snapshot(rows: Vec<Value>) -> Arc<KnowledgeSnapshot> {
    snapshot_edition(rows, None)
}
fn snapshot_edition(rows: Vec<Value>, edition: Option<&str>) -> Arc<KnowledgeSnapshot> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let mut manifest: Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    if let Some(edition) = edition {
        manifest["assessment_catalog_version"] = json!(edition);
        manifest["data_version"] = json!("0.6.1");
    }
    let mut files: BTreeMap<String, Vec<u8>> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            let name = f["path"].as_str().unwrap();
            (name.into(), std::fs::read(root.join(name)).unwrap())
        })
        .collect();
    // These controlled catalogs cannot inherit formal facts from the seed.
    for entry in manifest["files"].as_array_mut().unwrap() {
        if entry["role"] == "curated" {
            let bytes = b"[]\n".to_vec();
            let name = entry["path"].as_str().unwrap().to_owned();
            entry["sha256"] = json!(pqc_scan_knowledge::sha256(&bytes));
            files.insert(name, bytes);
        }
    }
    let path = "curated/detection/synthetic-saved.yml";
    let bytes = serde_json::to_vec(&rows).unwrap();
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
    Arc::new(KnowledgeSnapshot::from_files(files).unwrap())
}
fn evidence(kb: Arc<KnowledgeSnapshot>) -> SavedEvidence {
    SavedEvidence::from_bytes_with_knowledge(
        &serde_json::to_vec(&fixture::inventory("RSA")).unwrap(),
        InputFormat::InventoryV1,
        kb,
        AS_OF,
    )
    .unwrap()
}

#[test]
fn changed_monitor_data_preserves_bounded_assurance_and_unknown_quantum_exposure() {
    let mut rows = records();
    let mut hybrid = algorithm("construction:fixture-monitor", "SyntheticHybrid");
    hybrid["body"]["legacy"]["namespace"] = "construction".into();
    hybrid["body"]["components"] = json!([
        {"role":"classical_component","algorithm_ref":"alg:fixture-rsa"},
        {"role":"post_quantum_component","algorithm_ref":"alg:fixture-ml-dsa"}
    ]);
    rows.push(hybrid);
    for (property, value) in [
        ("construction", json!({"type":"text","value":"hybrid"})),
        (
            "purpose",
            json!({"type":"text","value":"key_establishment"}),
        ),
        ("parameters_known", json!({"type":"boolean","value":true})),
        // Arbitrary display vocabulary cannot authorize the monitor branch.
        (
            "standardization",
            json!({"type":"text","value":"fixture_status"}),
        ),
    ] {
        rows.push(claim(
            &format!("claim:monitor-{property}"),
            "construction:fixture-monitor",
            property,
            value,
        ));
    }
    rows.push(binding(
        "det:monitor-group",
        "saved-protocol.v1",
        "tls.group:4588",
        Some("construction:fixture-monitor"),
        json!({"registry_name":"X25519MLKEM768","classification":"hybrid"}),
    ));
    for variant in ["absent", "false", "true", "draft", "unknown", "expired"] {
        let mut data = rows.clone();
        if variant != "absent" {
            let mut policy = claim(
                "claim:monitor-policy",
                "construction:fixture-monitor",
                "negotiated_hybrid_monitor",
                json!({"type":"boolean","value":variant != "false"}),
            );
            if variant == "draft" {
                policy["verification"] = "draft".into();
            }
            if variant == "unknown" {
                policy["body"]["when"] =
                    json!([{"operator":"equal","field":"environment.validated","value":"yes"}]);
            }
            if variant == "expired" {
                policy["valid_until"] = "2026-12-01".into();
            }
            data.push(policy);
        }
        let kb = snapshot(data);
        let saved = SavedEvidence::from_bytes_with_knowledge(
            &serde_json::to_vec(&fixture::tls()).unwrap(),
            InputFormat::TlsV1,
            kb.clone(),
            AS_OF,
        )
        .unwrap();
        let claims = json!({"applicability":context::claim(json!("applicable")),
            "use_case":context::claim(json!("key_establishment"))});
        let context = context::parse(&context::context(&saved, claims));
        let report = migration::evaluate_with_knowledge(&saved, Some(&context), AS_OF).unwrap();
        assert_eq!(
            report.decisions()[0].action.kind == ActionKind::Monitor,
            variant == "true",
            "{variant}"
        );
        assert_eq!(
            serde_json::to_value(report.targets()[0].technical.algorithm.quantum).unwrap(),
            "unknown"
        );
        if variant == "true" {
            assert!(report
                .knowledge_record_ids()
                .contains("claim:monitor-policy"));
            let mut input = fixture::tls();
            input["details"]["handshake_kind"] = "resumed".into();
            assert!(
                SavedEvidence::from_bytes_with_knowledge(
                    &serde_json::to_vec(&input).unwrap(),
                    InputFormat::TlsV1,
                    kb,
                    AS_OF
                )
                .is_err(),
                "a resumed handshake cannot impersonate a verified full exchange"
            );
        }
    }
}

#[test]
fn mandatory_validation_actions_do_not_fabricate_support_and_new_prerequisites_remain_unknown() {
    let mut rows = records();
    rows.push(algorithm("family:fixture-mldsa", "ML-DSA"));
    rows.iter_mut()
        .find(|r| r["id"] == "alg:fixture-ml-dsa")
        .unwrap()["body"]["family_ref"] = "family:fixture-mldsa".into();
    let mut candidate = migration();
    candidate["body"]["constraints"] = json!(["implementation_validation"]);
    rows.push(candidate);
    rows.push(record("action:fixture-ja", json!({"kind":"message","action_id":"fixture.migration",
        "language":"ja","fields":{},"steps":["検証側の互換性を検証してください。"],"references":[]})));
    for (lang, description) in [
        (
            "en",
            "Validate the selected implementation before deployment.",
        ),
        ("ja", "切替え前に、選んだ実装を検証してください。"),
    ] {
        rows.push(record(
            &format!("action:procedure-{lang}"),
            json!({"kind":"message",
            "action_id":"status.implementation_validation","language":lang,
            "fields":{"description":description},"steps":[],"references":[]}),
        ));
    }
    for extra_requirement in [false, true] {
        let mut data = rows.clone();
        if extra_requirement {
            data.iter_mut()
                .find(|r| r["id"] == "migration:fixture")
                .unwrap()["body"]["requirements"]
                .as_array_mut()
                .unwrap()
                .push("fixture_future_attestation".into());
        }
        let saved = evidence(snapshot(data));
        let mut claims = context::critical_signing();
        claims["support"] = context::support();
        claims["migration_target"] = context::claim(json!({"use_case":"signature",
            "algorithm":"ML-DSA","parameters":"ML-DSA-65"}));
        let context = context::parse(&context::context(&saved, claims));
        let report = migration::evaluate_with_knowledge(&saved, Some(&context), AS_OF).unwrap();
        report.validate_for(&saved, Some(&context)).unwrap();
        let decision = &report.decisions()[0];
        assert_eq!(decision.readiness == Readiness::Ready, !extra_requirement);
        assert_eq!(
            decision.action.kind == ActionKind::Migrate,
            !extra_requirement
        );
        assert_eq!(
            decision
                .missing_inputs
                .contains(&"support.fixture_future_attestation".to_owned()),
            extra_requirement
        );
        let candidate = &report.candidates()[0];
        assert!(candidate
            .validation_steps
            .contains(&"implementation_validation".to_owned()));
        assert!(!candidate
            .prerequisites
            .iter()
            .any(|p| p.name == "implementation_validation"));
        assert!(!report
            .claims()
            .iter()
            .any(|c| c.field == "support.implementation_validation"));
        assert_eq!(
            report.knowledge_words()["implementation_validation"]["ja"],
            "切替え前に、選んだ実装を検証してください。"
        );
        assert_eq!(
            report.knowledge_words()["test_verifier_compatibility"]["ja"],
            "検証側の互換性を検証してください。"
        );
        assert!(report.knowledge_record_ids().contains("action:fixture-ja"));
        assert!(report
            .knowledge_record_ids()
            .contains("action:procedure-ja"));
        assert_eq!(
            serde_json::to_value(&report).unwrap()["targets"][0]["technical"]["quantum"],
            "vulnerable"
        );
        assert!(!serde_json::to_string(&report).unwrap().contains("切替え前"));
    }
}

#[test]
fn migration_steps_render_factual_dependencies_and_do_not_fall_back_when_expired() {
    let mut rows = records();
    rows.push(migration());
    rows.iter_mut().find(|r| r["id"] == "action:fixture").unwrap()["body"]["steps"] =
        json!(["Review documented minimum {{kb:cap:fixture-version#version_min}}; deployment remains unknown."]);
    let mut capability = record(
        "cap:fixture-version",
        json!({"kind":"capability","subject":"library:fixture","operation":"sign","algorithm_ref":"alg:fixture-ml-dsa","when":[{"operator":"version_range","field":"library.version","min":"3.5.0","max_exclusive":"4.0.0"}],"support":"supported","requirements":[]}),
    );
    capability["valid_until"] = json!("2026-12-02");
    rows.push(capability);
    let kb = snapshot(rows);
    for (date, expected) in [(AS_OF, true), ("2026-12-03T00:00:00Z", false)] {
        let saved = SavedEvidence::from_bytes_with_knowledge(
            &serde_json::to_vec(&fixture::inventory("RSA")).unwrap(),
            InputFormat::InventoryV1,
            kb.clone(),
            date,
        )
        .unwrap();
        let context = context::parse(&context::context(&saved, context::critical_signing()));
        let report = migration::evaluate_with_knowledge(&saved, Some(&context), date).unwrap();
        report.validate_for(&saved, Some(&context)).unwrap();
        assert!(report
            .knowledge_record_ids()
            .contains("cap:fixture-version"));
        if expected {
            assert_eq!(report.candidates().len(), 1);
            assert!(report.candidates()[0]
                .validation_steps
                .iter()
                .any(|step| step.contains("minimum 3.5.0;")));
            assert!(!serde_json::to_string(&report).unwrap().contains("{{kb:"));
        } else {
            assert!(report.candidates().is_empty());
        }
    }
}

#[test]
fn conditional_unknown_concerns_block_pass_without_erasing_independent_facts() {
    use pqc_scan_core::{
        assessment::QuantumExposure,
        policy::{self, AssessmentContext, Decision},
    };
    let context = AssessmentContext::from_json(r#"{"version":1,"use_case":"signature","support":{"runtime":true,"provider":true,"peer":true,"protocol":true,"parameters":true,"verifiers":true}}"#).unwrap();
    let mut base = records();
    base.push(binding(
        "det:fixture-ml-dsa-identity",
        "identity.v1",
        "named:ML-DSA-65",
        Some("alg:fixture-ml-dsa"),
        json!({}),
    ));
    base.push(claim(
        "claim:fixture-resistant",
        "alg:fixture-ml-dsa",
        "quantum",
        json!({"type":"text","value":"designed_resistant"}),
    ));
    base.push(claim(
        "claim:fixture-known-parameters",
        "alg:fixture-ml-dsa",
        "parameters_known",
        json!({"type":"boolean","value":true}),
    ));
    let assess = |kb: &KnowledgeSnapshot, premises: &BTreeMap<String, String>| {
        pqc_scan_core::knowledge::assess_algorithm_with_knowledge(
            kb,
            "named",
            "ML-DSA-65",
            premises,
            "2026-12-02",
        )
    };
    assert_eq!(
        policy::assess_primitive_policy(
            &assess(&snapshot(base.clone()), &BTreeMap::new()),
            &context
        )
        .decision,
        Decision::Pass
    );
    for property in ["classical_concerns", "standards_restrictions"] {
        let mut rows = base.clone();
        let mut concern = claim(
            "claim:conditional-concern",
            "alg:fixture-ml-dsa",
            property,
            json!({"type":"texts","value":["synthetic_scoped_note"]}),
        );
        concern["body"]["when"] =
            json!([{"operator":"equal","field":"provider","value":"review_scope"}]);
        rows.push(concern);
        let kb = snapshot(rows.clone());
        let unknown = assess(&kb, &BTreeMap::new());
        assert_eq!(unknown.quantum, QuantumExposure::DesignedResistant);
        assert!(unknown.parameters_known);
        assert_eq!(
            unknown.knowledge_uncertainty().collect::<Vec<_>>(),
            vec![property]
        );
        let decision = policy::assess_primitive_policy(&unknown, &context);
        assert_eq!(decision.decision, Decision::Indeterminate);
        assert!(decision
            .reasons
            .contains(&"knowledge_conditions_unresolved".into()));
        let json = serde_json::to_value(&unknown).unwrap();
        assert_eq!(json["classical_concerns"], json!([]));
        assert_eq!(json["knowledge_uncertainty"], json!([property]));
        let input = fixture::inventory("ML-DSA-65");
        let saved = SavedEvidence::from_bytes_with_knowledge(
            &serde_json::to_vec(&input).unwrap(),
            InputFormat::InventoryV1,
            kb.clone(),
            AS_OF,
        )
        .unwrap();
        let scoped = context::parse(&context::context(&saved, context::critical_signing()));
        let report = migration::evaluate_with_knowledge(&saved, Some(&scoped), AS_OF).unwrap();
        report.validate_for(&saved, Some(&scoped)).unwrap();
        let value = serde_json::to_value(&report).unwrap();
        let schema: Value = serde_json::from_str(include_str!(
            "../../../schemas/migration-assessment-v2.schema.json"
        ))
        .unwrap();
        let validator = jsonschema::validator_for(&schema).unwrap();
        let errors: Vec<_> = validator
            .iter_errors(&value)
            .map(|e| e.to_string())
            .collect();
        assert!(errors.is_empty(), "{errors:#?}");
        assert_eq!(
            value["targets"][0]["technical"]["knowledge_uncertainty"],
            json!([property])
        );
        let native = serde_json::from_value(input).unwrap();
        let report = policy::evaluate_with_knowledge(
            &native,
            &context,
            policy::KNOWLEDGE_PROFILE_ID,
            kb.clone(),
            "2026-12-02",
        )
        .unwrap();
        report.validate_for_inventory(&native).unwrap();
        let value = serde_json::to_value(&report).unwrap();
        let schema: Value =
            serde_json::from_str(include_str!("../../../schemas/assessment-v2.schema.json"))
                .unwrap();
        let validator = jsonschema::validator_for(&schema).unwrap();
        let errors: Vec<_> = validator
            .iter_errors(&value)
            .map(|e| e.to_string())
            .collect();
        assert!(errors.is_empty(), "{errors:#?}");
        assert_eq!(
            value["assessments"][0]["algorithm"]["knowledge_uncertainty"],
            json!([property])
        );
        let not_applicable = assess(
            &kb,
            &BTreeMap::from([("provider".into(), "other_scope".into())]),
        );
        assert_eq!(
            policy::assess_primitive_policy(&not_applicable, &context).decision,
            Decision::Pass
        );
        let applicable = assess(
            &kb,
            &BTreeMap::from([("provider".into(), "review_scope".into())]),
        );
        assert_eq!(
            policy::assess_primitive_policy(&applicable, &context).decision,
            if property == "classical_concerns" {
                Decision::Fail
            } else {
                Decision::Pass
            }
        );
        if property == "standards_restrictions" {
            let json = serde_json::to_value(&applicable).unwrap();
            assert_eq!(
                json["standards_restrictions"],
                json!(["synthetic_scoped_note"])
            );
            assert_eq!(json["classical_concerns"], json!([]));
        }
        rows.iter_mut()
            .find(|row| row["id"] == "claim:fixture-resistant")
            .unwrap()["body"]["value"]["value"] = json!("vulnerable");
        let vulnerable = assess(&snapshot(rows), &BTreeMap::new());
        assert_eq!(vulnerable.quantum, QuantumExposure::Vulnerable);
        let decision = policy::assess_primitive_policy(&vulnerable, &context);
        assert_eq!(decision.decision, Decision::Fail);
        assert!(decision
            .reasons
            .contains(&"observed_primitive_quantum_vulnerable".into()));
        assert!(!decision
            .reasons
            .contains(&"known_classical_concern_in_profile_scope".into()));
    }
}

#[test]
fn legacy_result_display_requires_exact_copy_and_rejects_ambiguous_action_variants() {
    use pqc_scan_core::knowledge::KnowledgePresentation;
    let mut rows = records();
    for (id, language, description) in [
        ("action:copy-rule-en", "en", "Exact English copy"),
        ("action:copy-rule-ja", "ja", "照合済みの日本語表示"),
    ] {
        rows.push(record(id, json!({"kind":"message","action_id":"copy.rule","language":language,"fields":{"description":description,"migration_hint":"Exact review scope"},"steps":[],"references":[]})));
    }
    let mut rule = binding("det:copy-rule", "regex.v1", "COPY_RULE", None, json!({}));
    rule["body"]["channel"] = json!("source_api");
    rule["body"]["rule"] =
        json!({"id":"COPY_RULE","kind":"regex","scope":"source","pattern":"copy"});
    rule["body"]["message_ref"] = json!("action:copy-rule-en");
    rows.push(rule);
    let english_fields = json!({"output_id":"copy.action","title":"Review this exact claim","rationale":"Exact scope","priority":"planned"});
    for (id, language, fields) in [
        ("action:copy-advice-en", "en", english_fields.clone()),
        (
            "action:copy-advice-ja",
            "ja",
            json!({"output_id":"copy.action","title":"確認済みの案内","rationale":"適用範囲","priority":"planned"}),
        ),
    ] {
        rows.push(record(id, json!({"kind":"message","action_id":"copy.action","language":language,"fields":fields,"steps":[],"references":[]})));
    }
    let action: pqc_scan_core::RecommendedAction = serde_json::from_value(json!({"action_id":"copy.action","title":"Review this exact claim","rationale":"Exact scope","priority":"planned"})).unwrap();
    let finding: pqc_scan_core::Finding = serde_json::from_value(json!({"finding_id":"copy-finding","rule_id":"COPY_RULE","category":"test","severity":"info","risk":"quantum-uncertain","confidence":0.5,"description":"Exact English copy","migration_hint":"Exact review scope","location":{"file":"test.txt","line":1,"column":1},"evidence":{"type":"regex_match","match":"copy","snippet_preview":"copy","metadata":{}},"recommended_actions":[action]})).unwrap();
    let mut result = pqc_scan_core::ScanResult {
        generated_at: AS_OF.parse().unwrap(),
        findings: vec![finding],
        cbom: vec![],
        dependency_sbom: vec![],
        summary: Default::default(),
    };
    let kb = snapshot(rows.clone());
    let display = KnowledgePresentation::from_result_with_knowledge(&result, kb.clone());
    assert!(display.rule_message("COPY_RULE", "ja").is_some());
    assert!(display.action_message(&action, "ja").is_some());
    let mut custom = action.clone();
    custom.title = "Custom author scope must survive".into();
    assert!(display.action_message(&custom, "ja").is_none());
    result.findings[0].description = "Custom author copy".into();
    let custom_display = KnowledgePresentation::from_result_with_knowledge(&result, kb);
    assert!(custom_display.rule_message("COPY_RULE", "ja").is_none());
    let mut duplicate = rows
        .iter()
        .find(|r| r["id"] == "action:copy-advice-en")
        .unwrap()
        .clone();
    duplicate["id"] = json!("action:copy-advice-alternative");
    duplicate["body"]["action_id"] = json!("copy.other-meaning");
    rows.push(duplicate);
    let ambiguous = KnowledgePresentation::from_result_with_knowledge(&result, snapshot(rows));
    assert!(ambiguous.action_message(&action, "ja").is_none());
}

#[test]
fn default_wrappers_read_v1_replay_explicit_dates_and_emit_truthful_v2() {
    let mut input = fixture::inventory("UnregisteredDefaultFamily");
    input["future_extension"] = json!("PRIVATE_REPROJECTION_BYTES_088");
    let bytes = serde_json::to_vec(&input).unwrap();
    let saved = SavedEvidence::from_bytes(&bytes, InputFormat::InventoryV1).unwrap();
    assert!(!format!("{saved:?}").contains("PRIVATE_REPROJECTION_BYTES_088"));
    assert_eq!(
        saved.knowledge().unwrap().sha256,
        pqc_scan_knowledge::bundled().digest()
    );
    // A time before the fixed KB reference date is an explicit replay, not an
    // implicit evaluation at the current clock or at the bundled reference date.
    for date in ["2026-11-17T00:00:00Z", "2026-12-03T00:00:00Z"] {
        let report = migration::evaluate(&saved, None, date).unwrap();
        report.validate_for(&saved, None).unwrap();
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(json["version"], 2);
        assert_eq!(json["as_of"], date);
        assert_eq!(json["input"]["sha256"], pqc_scan_knowledge::sha256(&bytes));
        assert_eq!(
            report.targets()[0].technical.algorithm.identifier,
            "unknown"
        );
    }
    assert!(migration::evaluate(&saved, None, "2026-11-16T23:59:59Z").is_err());
    let legacy = migration::VersionSelection {
        catalog_id: migration::CATALOG_ID,
        catalog_version: migration::CATALOG_VERSION,
        ..Default::default()
    };
    assert!(matches!(
        migration::evaluate_with_versions(&saved, None, AS_OF, legacy),
        Err(migration::Error::UnsupportedVersion)
    ));
}

#[test]
fn certificate_signature_role_is_conditional_data_and_never_supplied_by_asset_parameters() {
    use pqc_scan_core::{assessment::Purpose, identity::native_id, inventory::NativeScan};
    let mut rows = records();
    rows.push(algorithm("alg:fixture-future", "FutureAmbiguous"));
    for (id, key) in [
        ("det:future-name", "named:FutureAmbiguous"),
        ("det:future-oid", "oid:1.3.6.1.4.1.55555.99"),
    ] {
        rows.push(binding(
            id,
            "identity.v1",
            key,
            Some("alg:fixture-future"),
            json!({}),
        ));
    }
    let mut input = fixture::inventory("FutureAmbiguous");
    // Saved arbitrary parameters cannot manufacture an observed certificate role.
    input["assets"][0]["attributes"]["parameters"] =
        json!({"observed_role":"certificate_signature"});
    let alg_id = input["assets"][0]["id"].clone();
    let cert_id = native_id("asset", &["future-certificate"]);
    input["assets"].as_array_mut().unwrap().push(json!({
        "id":cert_id,"kind":"certificate","identity_basis":"public_certificate_der_sha256",
        "attributes":{"certificate_sha256":"a".repeat(64),"not_before_unix":1700000000,"not_after_unix":1900000000},
        "relations":[{"relationship":"signature_algorithm","target":alg_id}],
        "uncertainty":["trust_and_signature_not_verified"]
    }));
    input["observations"][0]["asset_ids"] = json!([alg_id, cert_id]);
    let native: NativeScan = serde_json::from_value(input.clone()).unwrap();
    let a = snapshot(rows.clone());
    let mut purpose = claim(
        "claim:future-certificate-purpose",
        "alg:fixture-future",
        "purpose",
        json!({"type":"text","value":"signature"}),
    );
    purpose["body"]["when"] =
        json!([{"operator":"equal","field":"observed_role","value":"certificate_signature"}]);
    rows.push(purpose);
    let b = snapshot(rows.clone());
    let evaluate = |kb: &KnowledgeSnapshot| {
        pqc_scan_core::knowledge::evaluate_inventory_with_knowledge(&native, kb, "2026-12-02")
            .unwrap()
    };
    let before = evaluate(&a);
    let after = evaluate(&b);
    let component = |results: &[pqc_scan_core::assessment::AssetAssessment]| {
        results
            .iter()
            .find(|a| a.asset_id == cert_id)
            .unwrap()
            .algorithm
            .components[0]
            .assessment
            .clone()
    };
    assert_eq!(component(&before).purpose, Purpose::Unknown);
    assert_eq!(component(&after).purpose, Purpose::Signature);
    assert_eq!(
        before
            .iter()
            .find(|a| a.asset_id == alg_id)
            .unwrap()
            .algorithm
            .purpose,
        Purpose::Unknown
    );
    assert_eq!(
        after
            .iter()
            .find(|a| a.asset_id == alg_id)
            .unwrap()
            .algorithm
            .purpose,
        Purpose::Unknown
    );
    assert_eq!(
        serde_json::to_value(&before[0].observations).unwrap(),
        serde_json::to_value(&after[0].observations).unwrap()
    );
    for kb in [a.clone(), b.clone()] {
        let saved = SavedEvidence::from_bytes_with_knowledge(
            &serde_json::to_vec(&input).unwrap(),
            InputFormat::InventoryV1,
            kb.clone(),
            AS_OF,
        )
        .unwrap();
        let target = saved
            .targets()
            .iter()
            .find(|t| t.source_ref.role == "certificate.signature_algorithm")
            .unwrap();
        assert_eq!(
            target.technical.algorithm.purpose,
            if Arc::ptr_eq(&kb, &a) {
                Purpose::Unknown
            } else {
                Purpose::Signature
            }
        );
        let mut tls = fixture::tls();
        tls["details"]["peer_certificates"][0]["signature_oid"] = json!("1.3.6.1.4.1.55555.99");
        let saved = SavedEvidence::from_bytes_with_knowledge(
            &serde_json::to_vec(&tls).unwrap(),
            InputFormat::TlsV1,
            kb.clone(),
            AS_OF,
        )
        .unwrap();
        let target = saved
            .targets()
            .iter()
            .find(|t| t.source_ref.role == "certificate_signature")
            .unwrap();
        assert_eq!(
            target.technical.algorithm.purpose,
            if Arc::ptr_eq(&kb, &a) {
                Purpose::Unknown
            } else {
                Purpose::Signature
            }
        );
    }
    rows.last_mut().unwrap()["body"]["value"]["value"] = json!("key_establishment");
    let mismatch = evaluate(&snapshot(rows));
    assert!(component(&mismatch)
        .classical_concerns
        .iter()
        .any(|c| c == "certificate_signature_purpose_mismatch"));
    assert!(!component(&mismatch).parameters_known);
}

#[test]
fn support_claims_for_one_configuration_never_authorize_an_added_alternative() {
    let mut rows = records();
    for (id, name) in [
        ("family:fixture-sign", "ML-DSA"),
        ("family:fixture-other", "SLH-DSA"),
    ] {
        let mut family = algorithm(id, name);
        family["body"]["legacy"]["namespace"] = json!("family");
        rows.push(family);
        rows.push(claim(
            &format!("claim:{name}-purpose"),
            id,
            "purpose",
            json!({"type":"text","value":"signature"}),
        ));
    }
    let mut choice = migration();
    choice["body"]["candidate_refs"] = json!(["family:fixture-sign", "family:fixture-other"]);
    rows.push(choice.clone());
    let kb = snapshot(rows.clone());
    let flat = pqc_scan_core::policy::AssessmentContext::from_json(
        &json!({"version":1,"use_case":"signature","support":{"verifiers":true}}).to_string(),
    )
    .unwrap();
    let native = serde_json::from_value(fixture::inventory("RSA")).unwrap();
    let flat = pqc_scan_core::policy::evaluate_with_knowledge(
        &native,
        &flat,
        pqc_scan_core::policy::KNOWLEDGE_PROFILE_ID,
        kb.clone(),
        "2026-12-02",
    )
    .unwrap();
    let alternatives = &flat.asset_policies()[0].candidates;
    assert_eq!(alternatives.len(), 2);
    assert_eq!(
        alternatives
            .iter()
            .find(|c| c.identifier == "ML-DSA")
            .unwrap()
            .prerequisites[0]
            .claimed_support,
        Some(true)
    );
    let other = &alternatives
        .iter()
        .find(|c| c.identifier == "SLH-DSA")
        .unwrap()
        .prerequisites[0];
    assert_eq!(other.claimed_support, None);
    assert_eq!(other.provenance, "candidate_outside_v1_support_claim_scope");
    let e = evidence(kb);
    let mut claims = context::critical_signing();
    claims["support"] = context::support();
    claims["migration_target"] = context::claim(
        json!({"use_case":"signature","algorithm":"ML-DSA","parameters":"ML-DSA-65"}),
    );
    let configured = context::parse(&context::context(&e, claims.clone()));
    let result = migration::evaluate_with_knowledge(&e, Some(&configured), AS_OF).unwrap();
    result.validate_for(&e, Some(&configured)).unwrap();
    assert_eq!(
        result
            .candidates()
            .iter()
            .map(|c| c.identifier.as_str())
            .collect::<Vec<_>>(),
        ["ML-DSA"]
    );
    assert_eq!(result.decisions()[0].readiness, Readiness::Ready);

    rows.last_mut().unwrap()["body"]["candidate_refs"] = json!(["family:fixture-other"]);
    let replaced = evidence(snapshot(rows));
    let result = migration::evaluate_with_knowledge(&replaced, Some(&configured), AS_OF).unwrap();
    assert!(result.candidates().is_empty());
    assert_eq!(result.decisions()[0].readiness, Readiness::Unknown);
    assert_ne!(result.decisions()[0].action.kind, ActionKind::Migrate);

    let mut rows = records();
    for (id, name) in [
        ("family:fixture-sign", "ML-DSA"),
        ("family:fixture-other", "SLH-DSA"),
    ] {
        let mut family = algorithm(id, name);
        family["body"]["legacy"]["namespace"] = json!("family");
        rows.push(family);
        rows.push(claim(
            &format!("claim:{name}-purpose"),
            id,
            "purpose",
            json!({"type":"text","value":"signature"}),
        ));
    }
    rows.push(choice);
    let e = evidence(snapshot(rows));
    claims.as_object_mut().unwrap().remove("migration_target");
    let legacy = context::parse(&context::context(&e, claims.clone()));
    let result = migration::evaluate_with_knowledge(&e, Some(&legacy), AS_OF).unwrap();
    assert_eq!(
        result
            .candidates()
            .iter()
            .map(|c| c.identifier.as_str())
            .collect::<Vec<_>>(),
        ["ML-DSA"]
    );
    claims.as_object_mut().unwrap().remove("support");
    let unknown = context::parse(&context::context(&e, claims));
    let result = migration::evaluate_with_knowledge(&e, Some(&unknown), AS_OF).unwrap();
    assert_eq!(result.candidates().len(), 2);
    assert!(result
        .candidates()
        .iter()
        .flat_map(|c| &c.prerequisites)
        .all(|p| p.claimed_support.is_none()));
    assert_eq!(result.decisions()[0].readiness, Readiness::Unknown);
}

#[test]
fn historical_inputs_keep_identity_but_kb_candidates_are_scoped_and_reproducible() {
    let mut rows = records();
    let mut family = algorithm("family:fixture-exact-sign", "ML-DSA");
    family["body"]["legacy"]["namespace"] = json!("family");
    rows.iter_mut()
        .find(|r| r["id"] == "alg:fixture-ml-dsa")
        .unwrap()["body"]["family_ref"] = json!("family:fixture-exact-sign");
    rows.push(family);
    let a = evidence(snapshot(rows.clone()));
    rows.push(migration());
    let b = evidence(snapshot(rows.clone()));
    assert_eq!(a.input(), b.input());
    assert_eq!(a.targets()[0].id, b.targets()[0].id);
    let mut claims = context::critical_signing();
    claims["support"] = context::support();
    let unscoped = context::parse(&context::context(&b, claims.clone()));
    let unscoped = migration::evaluate_with_knowledge(&b, Some(&unscoped), AS_OF).unwrap();
    assert_eq!(unscoped.decisions()[0].readiness, Readiness::Unknown);
    claims["migration_target"] = context::claim(
        json!({"use_case":"signature","algorithm":"ML-DSA","parameters":"ML-DSA-65"}),
    );
    let c = context::parse(&context::context(&b, claims.clone()));
    let ra = migration::evaluate_with_knowledge(&a, Some(&c), AS_OF).unwrap();
    assert!(ra.candidates().is_empty());
    assert_eq!(ra.decisions()[0].readiness, Readiness::Unknown);
    assert_ne!(ra.decisions()[0].action.kind, ActionKind::Migrate);
    let rb = migration::evaluate_with_knowledge(&b, Some(&c), AS_OF).unwrap();
    rb.validate_for(&b, Some(&c)).unwrap();
    assert_eq!(rb.candidates()[0].identifier, "ML-DSA-65");
    assert!(rb.candidates()[0]
        .validation_steps
        .contains(&"verify_signature_encoding".into()));
    assert_eq!(rb.decisions()[0].readiness, Readiness::Ready);
    assert!(rb.knowledge_record_ids().contains("migration:fixture"));
    assert_ne!(ra.decisions()[0].id, rb.decisions()[0].id);
    assert!(rb.validate_for(&a, Some(&c)).is_err());
    assert_eq!(
        serde_json::to_value(migration::evaluate(&b, Some(&c), AS_OF).unwrap()).unwrap(),
        serde_json::to_value(&rb).unwrap()
    );
    assert!(migration::evaluate_with_knowledge(&b, Some(&c), "2026-12-03T00:00:00Z").is_err());
    let schema: Value = serde_json::from_str(include_str!(
        "../../../schemas/migration-assessment-v2.schema.json"
    ))
    .unwrap();
    let raw = serde_json::to_value(&rb).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    assert!(
        validator.is_valid(&raw),
        "{:?}",
        validator.iter_errors(&raw).collect::<Vec<_>>()
    );
    let mut unknown_addition = migration();
    unknown_addition["id"] = json!("migration:aaa-unknown");
    unknown_addition["body"]["when"] =
        json!([{"operator":"equal","field":"provider","value":"configured"}]);
    let mut uncertain_rows = rows.clone();
    uncertain_rows.push(unknown_addition);
    let uncertain = evidence(snapshot(uncertain_rows));
    let uncertain = migration::evaluate_with_knowledge(&uncertain, Some(&c), AS_OF).unwrap();
    assert!(uncertain.candidates().is_empty());
    assert_eq!(uncertain.decisions()[0].readiness, Readiness::Unknown);
    assert!(uncertain
        .knowledge_record_ids()
        .contains("migration:aaa-unknown"));
    for consulted in [
        "migration:fixture",
        "action:fixture",
        "alg:fixture-ml-dsa",
        "claim:fixture-ml-dsa-purpose",
    ] {
        assert!(
            uncertain.knowledge_record_ids().contains(consulted),
            "{consulted}"
        );
    }
    let mut additional = migration();
    additional["id"] = json!("migration:fixture-additional-verification");
    additional["body"]["requirements"] = json!(["issuer_and_trust_store_support"]);
    additional["body"]["constraints"] = json!(["verify_issuer_rollout"]);
    let mut duplicate_rows = rows.clone();
    duplicate_rows.push(additional);
    let merged = evidence(snapshot(duplicate_rows));
    let merged = migration::evaluate_with_knowledge(&merged, Some(&c), AS_OF).unwrap();
    assert_eq!(merged.candidates().len(), 1);
    assert!(merged.candidates()[0]
        .validation_steps
        .contains(&"verify_issuer_rollout".into()));
    assert!(merged.candidates()[0]
        .prerequisites
        .iter()
        .any(|p| p.name == "pki"));
    rows.last_mut().unwrap()["body"]["when"] =
        json!([{"operator":"equal","field":"provider","value":"configured"}]);
    let conditional = evidence(snapshot(rows));
    let conditional = migration::evaluate_with_knowledge(&conditional, Some(&c), AS_OF).unwrap();
    assert!(conditional.candidates().is_empty());
    assert_eq!(conditional.decisions()[0].readiness, Readiness::Unknown);
    claims.as_object_mut().unwrap().remove("migration_target");
    claims["use_case"] = context::claim(json!("encryption"));
    let other = context::parse(&context::context(&b, claims));
    assert!(migration::evaluate_with_knowledge(&b, Some(&other), AS_OF)
        .unwrap()
        .candidates()
        .is_empty());
    let legacy = fixture::ingest(&fixture::inventory("RSA"), InputFormat::InventoryV1).unwrap();
    assert_eq!(
        serde_json::to_value(migration::evaluate(&legacy, None, AS_OF).unwrap()).unwrap()
            ["version"],
        2
    );
}

#[test]
fn missing_protocol_knowledge_stays_unknown_and_added_names_preserve_assurance() {
    let original = fixture::tls();
    let bytes = serde_json::to_vec(&original).unwrap();
    let a = SavedEvidence::from_bytes_with_knowledge(
        &bytes,
        InputFormat::TlsV1,
        snapshot(records()),
        AS_OF,
    )
    .unwrap();
    assert_eq!(a.targets()[0].technical.algorithm.identifier, "unknown");
    let mut rows = records();
    rows.push(binding(
        "det:fixture-tls-group",
        "saved-protocol.v1",
        "tls.group:4588",
        Some("alg:fixture-rsa"),
        json!({"registry_name":"X25519MLKEM768","classification":"hybrid"}),
    ));
    let kb = snapshot(rows);
    let b = SavedEvidence::from_bytes_with_knowledge(&bytes, InputFormat::TlsV1, kb.clone(), AS_OF)
        .unwrap();
    assert_eq!(b.targets()[0].technical.algorithm.identifier, "RSA");
    assert_eq!(a.targets()[0].observation, b.targets()[0].observation);
    let report = migration::evaluate_with_knowledge(&b, None, AS_OF).unwrap();
    report.validate_for(&b, None).unwrap();
    assert!(report
        .knowledge_record_ids()
        .contains("det:fixture-tls-group"));
    let mut contradictory = original;
    for p in [
        "/details/client_profile/key_exchange_groups/0/name",
        "/details/negotiated/key_exchange_group/name",
    ] {
        *contradictory.pointer_mut(p).unwrap() = json!("different-name");
    }
    assert!(SavedEvidence::from_bytes_with_knowledge(
        &serde_json::to_vec(&contradictory).unwrap(),
        InputFormat::TlsV1,
        kb,
        AS_OF
    )
    .is_err());
}

#[test]
fn component_parameters_come_from_their_identity_and_conflicts_remain_visible() {
    let mut rows = records();
    rows.iter_mut()
        .find(|r| r["id"] == "alg:fixture-rsa")
        .unwrap()["body"]["legacy"]["parameters"] = json!({"key_bits":"2048"});
    rows.iter_mut()
        .find(|r| r["id"] == "claim:fixture-rsa-parameters")
        .unwrap()["body"]["value"]["value"] = json!(false);
    rows.push(claim(
        "claim:fixture-rsa-parameter-rule",
        "alg:fixture-rsa",
        "parameter_rule",
        json!({"type":"fields","value":{"interpret_key_bits":"true","expected_key_bits":"2048"}}),
    ));
    let mut composite = algorithm("construction:fixture", "SyntheticHybrid");
    composite["body"]["components"] = json!([{"role":"classical_component","algorithm_ref":"alg:fixture-rsa"},{"role":"post_quantum_component","algorithm_ref":"alg:fixture-ml-dsa"}]);
    rows.push(composite);
    rows.push(binding(
        "det:fixture-construction",
        "identity.v1",
        "named:SyntheticHybrid",
        Some("construction:fixture"),
        json!({}),
    ));
    let kb = snapshot(rows);
    let assess = |name: &str, parameters: &BTreeMap<String, String>| {
        pqc_scan_core::knowledge::assess_algorithm_with_knowledge(
            &kb,
            "named",
            name,
            parameters,
            "2026-12-02",
        )
    };
    let hybrid = assess("SyntheticHybrid", &BTreeMap::new());
    assert!(hybrid.components[0].assessment.parameters_known);
    let conflict = assess("RSA", &BTreeMap::from([("key_bits".into(), "3072".into())]));
    assert!(!conflict.parameters_known);
    assert!(conflict
        .classical_concerns
        .contains(&"contradictory_parameters".into()));
    assert_eq!(
        conflict.quantum,
        pqc_scan_core::assessment::QuantumExposure::Vulnerable
    );
}

#[test]
fn source_parameters_and_assessment_share_the_admitted_curve_descriptor() {
    let mut rows = records();
    rows.push(algorithm("alg:fixture-ec", "EC"));
    let mut curve = algorithm("curve:fixture", "SyntheticCurve");
    curve["body"]["legacy"]["namespace"] = json!("curve");
    rows.push(curve);
    rows.push(binding(
        "det:fixture-ec-source",
        "lookup.v1",
        "source.source_api:EC",
        Some("alg:fixture-ec"),
        json!({"allow.key_bits":"true","allow.named_curve_oid":"true"}),
    ));
    rows.push(record("det:fixture-curve",json!({"kind":"detection","channel":"public_identifier","adapter":"public-der.v1","language":null,"key":"der.curve:1.2.3.4","target_ref":"curve:fixture","values":{},"rule":null})));
    rows.push(claim(
        "claim:fixture-curve-bits",
        "curve:fixture",
        "field_bits",
        json!({"type":"integer","value":256}),
    ));
    rows.push(claim("claim:fixture-ec-parameters","alg:fixture-ec","parameter_rule",json!({"type":"fields","value":{"interpret_key_bits":"true","interpret_named_curve":"true","max_key_bits":"1024"}})));
    rows.push(claim(
        "claim:fixture-ec-quantum",
        "alg:fixture-ec",
        "quantum",
        json!({"type":"text","value":"vulnerable"}),
    ));
    let before = snapshot(rows.clone());
    let parameters = BTreeMap::from([
        ("key_bits".into(), "256".into()),
        ("named_curve_oid".into(), "1.2.3.4".into()),
    ]);
    let spec = |kb: &KnowledgeSnapshot| {
        pqc_scan_core::observation::AlgorithmSpec::source_api_with_knowledge("EC", &parameters, kb)
    };
    assert!(spec(&before).is_some());
    let assess = |kb: &KnowledgeSnapshot| {
        pqc_scan_core::knowledge::assess_algorithm_with_knowledge(
            kb,
            "named",
            "EC",
            &parameters,
            "2026-12-02",
        )
    };
    assert!(assess(&before).parameters_known);
    rows.iter_mut()
        .find(|r| r["id"] == "claim:fixture-curve-bits")
        .unwrap()["body"]["value"]["value"] = json!(384);
    let after = snapshot(rows);
    let unresolved = spec(&after).expect("known family must survive unavailable parameters");
    assert_eq!(
        serde_json::to_value(unresolved).unwrap()["parameters"]["parameter_interpretation"],
        "not_available"
    );
    let assessed = assess(&after);
    assert!(!assessed.parameters_known);
    assert!(assessed
        .classical_concerns
        .contains(&"contradictory_parameters".into()));
    assert_eq!(
        assessed.quantum,
        pqc_scan_core::assessment::QuantumExposure::Vulnerable
    );
}

#[test]
fn a_language_scoped_normalizer_requires_the_actual_source_language() {
    let mut rows = records();
    for (id, key) in [
        ("det:fixture-language-token", "source.recognized:RSA"),
        ("det:fixture-language-api", "source.source_api:RSA"),
    ] {
        let mut r = binding(id, "lookup.v1", key, Some("alg:fixture-rsa"), json!({}));
        r["body"]["language"] = json!("java");
        rows.push(r);
    }
    let kb = snapshot(rows);
    use pqc_scan_core::observation::AlgorithmSpec;
    assert!(AlgorithmSpec::recognized_with_knowledge("RSA", &kb).is_none());
    assert!(
        AlgorithmSpec::recognized_with_knowledge_for_language("RSA", &kb, Some("ruby")).is_none()
    );
    assert!(
        AlgorithmSpec::recognized_with_knowledge_for_language("RSA", &kb, Some("java")).is_some()
    );
    assert!(AlgorithmSpec::source_api_with_knowledge("RSA", &BTreeMap::new(), &kb).is_none());
    assert!(AlgorithmSpec::source_api_with_knowledge_for_language(
        "RSA",
        &BTreeMap::new(),
        &kb,
        Some("ruby")
    )
    .is_none());
    assert!(AlgorithmSpec::source_api_with_knowledge_for_language(
        "RSA",
        &BTreeMap::new(),
        &kb,
        Some("java")
    )
    .is_some());
}

#[test]
fn changed_catalog_edition_keeps_input_identity_but_binds_new_decisions() {
    let mut rows = records();
    rows.iter_mut()
        .find(|r| r["id"] == "alg:fixture-ml-dsa")
        .unwrap()["body"]["legacy"]["identifier"] = json!("ML-DSA");
    rows.push(migration());
    let a = evidence(snapshot(rows.clone()));
    let b = evidence(snapshot_edition(rows, Some("3.4.5")));
    assert_eq!(a.input(), b.input());
    assert_eq!(a.targets(), b.targets());
    let mut claims = context::critical_signing();
    claims["support"] = context::support();
    let context = context::parse(&context::context(&a, claims));
    let ra = migration::evaluate_with_knowledge(&a, Some(&context), AS_OF).unwrap();
    let rb = migration::evaluate_with_knowledge(&b, Some(&context), AS_OF).unwrap();
    assert_eq!(ra.catalog().version, "2.0.0");
    assert_eq!(rb.catalog().version, "3.4.5");
    assert_eq!(ra.policy(), rb.policy());
    assert_eq!(ra.model(), rb.model());
    assert_eq!(rb.knowledge().unwrap().catalog_version, "3.4.5");
    assert!(!ra.candidates().is_empty());
    assert!(!rb.candidates().is_empty());
    assert_ne!(
        serde_json::to_value(ra.candidates()).unwrap()[0]["id"],
        serde_json::to_value(rb.candidates()).unwrap()[0]["id"]
    );
    rb.validate_for(&b, Some(&context)).unwrap();
    assert!(rb.validate_for(&a, Some(&context)).is_err());
    let schema: Value = serde_json::from_slice(
        &std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../schemas/migration-assessment-v2.schema.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert!(jsonschema::validator_for(&schema)
        .unwrap()
        .is_valid(&serde_json::to_value(rb).unwrap()));
}

#[test]
fn metadata_projection_uses_the_earliest_valid_whole_second_after_collection() {
    for (collected, expected) in [
        ("2026-11-17T00:00:00Z", "2026-11-17T00:00:00Z"),
        ("2026-11-17T00:00:00.123456789Z", "2026-11-17T00:00:01Z"),
        ("2026-11-17T09:00:00.001+09:00", "2026-11-17T00:00:01Z"),
        ("2026-11-17T23:59:59.999Z", "2026-11-18T00:00:00Z"),
    ] {
        let mut input = fixture::inventory("RSA");
        input["run"]["generated_at"] = json!(collected);
        let bytes = serde_json::to_vec(&input).unwrap();
        let metadata = SavedEvidence::from_bytes(&bytes, InputFormat::InventoryV1).unwrap();
        assert_eq!(metadata.collection_as_of().unwrap(), expected);
        let evidence = SavedEvidence::from_bytes_with_knowledge(
            &bytes,
            InputFormat::InventoryV1,
            snapshot(records()),
            expected,
        )
        .unwrap();
        assert_eq!(evidence.input().collection_time, collected);
    }
}

#[test]
fn scoped_standards_restrictions_preserve_independent_quantum_exposure() {
    let mut rows = records();
    let mut restriction = claim(
        "claim:fixture-standard-restriction",
        "alg:fixture-rsa",
        "standards_restrictions",
        json!({"type":"texts","value":["synthetic_signature_policy_review"]}),
    );
    restriction["body"]["when"] = json!([{"operator":"equal","field":"standards_profile","value":"synthetic_review_profile"}]);
    rows.push(restriction);
    let kb = snapshot(rows);
    let assess = |premises| {
        pqc_scan_core::knowledge::assess_algorithm_with_knowledge(
            &kb,
            "named",
            "RSA",
            &premises,
            "2026-12-02",
        )
    };
    let unknown = assess(BTreeMap::new());
    assert!(unknown.classical_concern_codes().next().is_none());
    assert_eq!(
        unknown.knowledge_uncertainty().collect::<Vec<_>>(),
        vec!["standards_restrictions"]
    );
    assert_eq!(
        unknown.quantum,
        pqc_scan_core::assessment::QuantumExposure::Vulnerable
    );
    let applicable = assess(BTreeMap::from([(
        "standards_profile".into(),
        "synthetic_review_profile".into(),
    )]));
    assert_eq!(
        applicable.standards_restriction_codes().collect::<Vec<_>>(),
        vec!["synthetic_signature_policy_review"]
    );
    assert!(applicable.classical_concern_codes().next().is_none());
    assert_eq!(
        applicable.quantum,
        pqc_scan_core::assessment::QuantumExposure::Vulnerable
    );
}

#[test]
fn conditional_parameter_rules_preserve_uncertainty_and_known_failures() {
    use pqc_scan_core::{
        knowledge::assess_algorithm_with_knowledge,
        policy::{assess_primitive_policy, AssessmentContext, Decision},
    };
    let context = AssessmentContext::from_json(r#"{"version":1,"use_case":"signature","support":{"runtime":true,"provider":true,"peer":true,"protocol":true,"parameters":true,"verifiers":true}}"#).unwrap();
    let mut rows = records();
    rows.push(binding(
        "det:fixture-dsa",
        "identity.v1",
        "named:ML-DSA-65",
        Some("alg:fixture-ml-dsa"),
        json!({}),
    ));
    rows.push(claim(
        "claim:resistant",
        "alg:fixture-ml-dsa",
        "quantum",
        json!({"type":"text","value":"designed_resistant"}),
    ));
    rows.push(claim(
        "claim:known",
        "alg:fixture-ml-dsa",
        "parameters_known",
        json!({"type":"boolean","value":true}),
    ));
    let assess = |rows: Vec<Value>, provider: Option<&str>, bits: &str| {
        let mut p = BTreeMap::from([("key_bits".into(), bits.into())]);
        if let Some(provider) = provider {
            p.insert("provider".into(), provider.into());
        }
        assess_algorithm_with_knowledge(&snapshot(rows), "named", "ML-DSA-65", &p, "2026-12-03")
    };
    assert_eq!(
        assess_primitive_policy(&assess(rows.clone(), None, "256"), &context).decision,
        Decision::Pass
    );
    let mut rule = claim(
        "claim:conditional-parameters",
        "alg:fixture-ml-dsa",
        "parameter_rule",
        json!({"type":"fields","value":{"expected_key_bits":"128","interpret_key_bits":"true"}}),
    );
    rule["body"]["when"] = json!([{"operator":"equal","field":"provider","value":"review_scope"}]);
    rows.push(rule);
    let missing = assess(rows.clone(), None, "256");
    assert_eq!(
        missing.knowledge_uncertainty().collect::<Vec<_>>(),
        vec!["parameter_rule"]
    );
    assert!(missing.parameters_known);
    assert_eq!(
        assess_primitive_policy(&missing, &context).decision,
        Decision::Indeterminate
    );
    assert_eq!(
        assess_primitive_policy(&assess(rows.clone(), Some("other_scope"), "256"), &context)
            .decision,
        Decision::Pass
    );
    assert_eq!(
        assess_primitive_policy(&assess(rows.clone(), Some("review_scope"), "128"), &context)
            .decision,
        Decision::Pass
    );
    let contradictory = assess(rows.clone(), Some("review_scope"), "256");
    assert!(contradictory
        .classical_concerns
        .contains(&"contradictory_parameters".into()));
    assert_eq!(
        assess_primitive_policy(&contradictory, &context).decision,
        Decision::Fail
    );
    rows.iter_mut()
        .find(|r| r["id"] == "claim:resistant")
        .unwrap()["body"]["value"]["value"] = json!("vulnerable");
    let independent = assess(rows, None, "256");
    assert_eq!(
        independent.knowledge_uncertainty().collect::<Vec<_>>(),
        vec!["parameter_rule"]
    );
    assert_eq!(
        assess_primitive_policy(&independent, &context).decision,
        Decision::Fail
    );
}

#[test]
fn applicability_precedes_both_violation_and_incomplete_evidence() {
    use pqc_scan_core::policy::{self, AssessmentContext, Decision};
    let algorithm = pqc_scan_core::assessment::assess_algorithm("RSA", &BTreeMap::new());
    assert_eq!(
        policy::assess_primitive_policy(&algorithm, &AssessmentContext::default()).decision,
        Decision::Fail
    );
    for (state, decision, reason) in [
        (
            "not_applicable",
            Decision::NotApplicable,
            "operator_excluded_local_profile",
        ),
        (
            "unknown",
            Decision::Indeterminate,
            "profile_applicability_unknown",
        ),
    ] {
        let input = json!({"version":1,"applicability":state});
        let context = AssessmentContext::from_json(&input.to_string()).unwrap();
        let result = policy::assess_primitive_policy(&algorithm, &context);
        assert_eq!(result.decision, decision);
        assert_eq!(result.reasons, [reason]);
        assert_eq!(
            result,
            policy::summarize(&[Decision::Fail], false, false, &context)
        );
    }
}
