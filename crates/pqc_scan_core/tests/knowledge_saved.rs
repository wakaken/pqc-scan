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
    assert!(migration::evaluate(&b, Some(&c), AS_OF).is_err());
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
    unknown_addition["id"] = json!("migration:fixture-additional-condition");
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
        .contains("migration:fixture-additional-condition"));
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
        1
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
    assert!(unknown.classical_concerns.is_empty());
    assert_eq!(
        unknown.quantum,
        pqc_scan_core::assessment::QuantumExposure::Vulnerable
    );
    let applicable = assess(BTreeMap::from([(
        "standards_profile".into(),
        "synthetic_review_profile".into(),
    )]));
    assert!(applicable
        .classical_concerns
        .contains(&"synthetic_signature_policy_review".into()));
    assert_eq!(
        applicable.quantum,
        pqc_scan_core::assessment::QuantumExposure::Vulnerable
    );
}
