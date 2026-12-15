use super::*;
use pqc_scan_knowledge::{GuidanceApplicability as State, KnowledgeSnapshot, Premises, Record};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn finding() -> Finding {
    Finding {
        finding_id: "test094".into(),
        rule_id: "TEST094".into(),
        category: "test094".into(),
        risk: pqc_scan_rules::Risk::QuantumVulnerable,
        severity: pqc_scan_rules::Severity::High,
        confidence: 0.9,
        description: String::new(),
        migration_hint: String::new(),
        location: crate::Location {
            file: "app.txt".into(),
            line: 1,
            column: 1,
        },
        evidence: crate::Evidence {
            r#type: "ast".into(),
            r#match: "RSA".into(),
            snippet_preview: String::new(),
            metadata: BTreeMap::new(),
        },
        recommended_actions: vec![],
        source_snippet: None,
    }
}
fn source() -> Premises {
    [
        ("binding", "known"),
        ("kind", "api_call_reference"),
        ("language", "javascript"),
        ("library", "test094"),
        ("api", "test.sign"),
        ("operation", "sign"),
        ("purpose", "signature"),
        ("algorithm_ref", "alg:rsa"),
    ]
    .into_iter()
    .map(|(k, v)| (format!("occurrence.{k}"), v.into()))
    .collect()
}
fn record(id: &str, body: Value) -> Value {
    json!({"id":id,"verification":"verified","reviewed_by":"synthetic test-only selection authority","reviewed_at":"2026-12-06","valid_from":null,"valid_until":null,"supersedes":[],"evidence":[{"source_ref":"src:task094","locator":"synthetic selection contract, never executable text","scope":"Test-only routing"}],"body":body})
}
fn package(admitted: bool, duplicate: bool, terminal: bool) -> KnowledgeSnapshot {
    package_scoped(admitted, duplicate, terminal, false)
}
fn package_scoped(
    admitted: bool,
    duplicate: bool,
    terminal: bool,
    scoped: bool,
) -> KnowledgeSnapshot {
    package_edited(admitted, duplicate, terminal, scoped, |_| {})
}
fn package_edited(
    admitted: bool,
    duplicate: bool,
    terminal: bool,
    scoped: bool,
    edit: impl FnOnce(&mut Vec<Value>),
) -> KnowledgeSnapshot {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let mut manifest: Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    let mut files: BTreeMap<String, Vec<u8>> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let p = e["path"].as_str().unwrap();
            (p.into(), std::fs::read(root.join(p)).unwrap())
        })
        .collect();
    let mut rows = vec![
        json!({"id":"src:task094","verification":"verified","reviewed_by":"test-only authority","reviewed_at":"2026-12-06","valid_from":null,"valid_until":null,"supersedes":[],"evidence":[],"body":{"kind":"source","authority":"synthetic_fixture","publisher":"test","document":"Synthetic selection contract; not a working recipe","edition":"1","publication_status":"test_only","uri":"https://example.invalid/task094","retrieved_at":"2026-12-06","sha256":pqc_scan_knowledge::sha256(b"test-only"),"license":"test"}}),
    ];
    let mut receipt = rows[0].clone();
    receipt["id"] = json!("src:task094-receipt");
    receipt["body"]["authority"] = json!("implementation_evidence");
    receipt["body"]["document"] = json!("Remediation execution receipt v1");
    rows.push(receipt);
    rows.push(record("cap:task094",json!({"kind":"capability","subject":"library:task094","operation":"sign","algorithm_ref":"alg:ml-dsa-65","support":"supported","when":[{"operator":"version_range","field":"library.version","min":"2.0","max_exclusive":"3.0"},{"operator":"equal","field":"provider","value":"test"}],"requirements":[]})));
    for locale in ["en", "ja"] {
        let mut msg = record(
            &format!("action:task094-{locale}"),
            json!({"kind":"message","action_id":"advice.task094","language":locale,"fields":{"title":"test recipe","rationale":"test-only","priority":"advisory","output_id":"test.recipe","remediation.kind":"code","remediation.capability.sign":"cap:task094","remediation.prerequisites":"Library {{kb:cap:task094#version_min}}; token = 'synthetic-094-canary'","remediation.validation":"Test only; no execution admission","example.language":"text","example.before":"synthetic before","example.after":"synthetic after"},"steps":[],"references":[]}),
        );
        if admitted {
            let r: Record = serde_json::from_value(msg.clone()).unwrap();
            msg["evidence"].as_array_mut().unwrap().push(json!({"source_ref":"src:task094-receipt","locator":"Synthetic selection test only","scope":format!("remediation.execution.v1:{}",pqc_scan_knowledge::recipe_digest(&r).unwrap())}));
        }
        rows.push(msg);
        rows.push(record(&format!("action:task094-fallback-{locale}"),json!({"kind":"message","action_id":"advice.task094.fallback","language":locale,"fields":{"title":"Assess compatibility","rationale":"Do not use unavailable APIs","priority":"advisory","output_id":"test.fallback","remediation.kind":"strategy"},"steps":["Assess the upgrade and protocol"],"references":[]})));
    }
    let when: Vec<_> = source()
        .into_iter()
        .map(|(k, v)| json!({"operator":"equal","field":k,"value":v}))
        .collect();
    let first = record(
        "guidance:task094-a",
        json!({"kind":"recommendation","match_field":"finding.rule_id","match_value":"TEST094","when":when,"order":1,"terminal":terminal,"action_ref":"action:task094-en"}),
    );
    rows.push(first.clone());
    if duplicate {
        let mut r = first;
        r["id"] = json!("guidance:task094-b");
        r["body"]["order"] = json!(2);
        r["body"]["terminal"] = json!(true);
        rows.push(r);
    }
    rows.push(record("guidance:task094-z",json!({"kind":"recommendation","match_field":"finding.rule_id","match_value":"TEST094","when":[],"order":3,"terminal":false,"action_ref":"action:task094-fallback-en"})));
    if scoped {
        for row in &mut rows {
            if row["body"]["kind"] == "capability" {
                row["body"]["when"].as_array_mut().unwrap().push(json!({"operator":"version_range","field":"project.library.test094.declared_version","min":"2.0","max_exclusive":"3.0"}));
            }
        }
    }
    edit(&mut rows);
    let path = "curated/messages/task094-test.yml";
    let bytes = serde_json::to_vec(&rows).unwrap();
    manifest["files"]
        .as_array_mut()
        .unwrap()
        .push(json!({"path":path,"role":"curated","sha256":pqc_scan_knowledge::sha256(&bytes)}));
    manifest["files"]
        .as_array_mut()
        .unwrap()
        .sort_by_key(|v| v["path"].as_str().unwrap().to_owned());
    files.insert(path.into(), bytes);
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    KnowledgeSnapshot::from_files(files).unwrap()
}
fn run(
    kb: &KnowledgeSnapshot,
    facts: Premises,
) -> (
    Finding,
    guidance::GuidanceMap,
    BTreeMap<String, Option<String>>,
) {
    let mut f = finding();
    let id = f.finding_id.clone();
    let (variants, map) = knowledge::annotate(
        std::slice::from_mut(&mut f),
        &RuntimeProfile::default(),
        kb,
        &mut BTreeSet::new(),
        &BTreeMap::from([(id, facts)]),
    );
    (f, map, variants)
}
#[test]
fn truthful_selection_controls_code_terminal_dedup_locales_and_payload_binding() {
    let kb = package(true, false, true);
    let facts = source();
    let (f, map, _) = run(&kb, facts.clone());
    assert_eq!(
        f.recommended_actions
            .iter()
            .map(|a| a.action_id.as_str())
            .collect::<Vec<_>>(),
        ["test.recipe", "test.fallback", "plan.hybrid-migration"]
    );
    let bound = &map[&(f.finding_id.clone(), "test.recipe".into())];
    assert_eq!(bound.guidance.applicability, State::Conditional);
    assert!(bound
        .guidance
        .prerequisites
        .as_ref()
        .unwrap()
        .contains("2.0"));
    assert!(!bound
        .guidance
        .prerequisites
        .as_ref()
        .unwrap()
        .contains("synthetic-094-canary"));
    assert!(bound.matches(&f.recommended_actions[0]));
    let result = crate::ScanResult {
        generated_at: chrono::Utc::now(),
        findings: vec![f.clone()],
        cbom: vec![],
        dependency_sbom: vec![],
        summary: Default::default(),
    };
    let mut document = crate::ScanDocument::new(
        result,
        vec![],
        crate::diagnostic::CoverageSummary::new(),
        crate::InspectionScope::new(
            crate::ScanConfig::default().max_file_size_bytes,
            Default::default(),
        ),
    );
    document.remediation_guidance = map.clone();
    assert_eq!(
        document
            .remediation_guidance(&f.finding_id, &f.recommended_actions[0])
            .unwrap()
            .applicability,
        State::Conditional
    );
    assert!(document
        .remediation_guidance("another finding", &f.recommended_actions[0])
        .is_none());
    let mut changed = f.recommended_actions[0].clone();
    changed.title.push('!');
    assert!(!bound.matches(&changed));
    assert!(document
        .remediation_guidance(&f.finding_id, &changed)
        .is_none());
    let mut facts = facts;
    facts.insert("library.version".into(), "2.0".into());
    facts.insert("provider".into(), "test".into());
    let (f, map, _) = run(&kb, facts.clone());
    assert_eq!(f.recommended_actions.len(), 1);
    assert_eq!(
        map.values().next().unwrap().guidance.applicability,
        State::Matched
    );
    let kb = package(true, true, false);
    let (f, _, _) = run(&kb, facts.clone());
    assert_eq!(
        f.recommended_actions
            .iter()
            .map(|a| a.action_id.as_str())
            .collect::<Vec<_>>(),
        ["test.recipe", "test.fallback", "plan.hybrid-migration"],
        "duplicate does not terminate"
    );
    facts.insert("library.version".into(), "1.9".into());
    let (f, _, _) = run(&kb, facts);
    assert_eq!(f.recommended_actions[0].action_id, "test.fallback");
    let kb = package(false, false, true);
    let (f, _, _) = run(&kb, source());
    assert_eq!(f.recommended_actions[0].action_id, "test.fallback");
    let mut facts = source();
    facts.remove("occurrence.purpose");
    let (f, _, _) = run(&kb, facts);
    assert_eq!(f.recommended_actions[0].action_id, "test.fallback");
    // All new bundled strategy candidates and migrated Java/JWT remain code-free.
    for (file, category) in [
        ("a.java", "JWT"),
        ("a.js", "JWT"),
        ("a.php", "CryptoAPI"),
        ("a.cs", "CryptoAPI"),
        ("a.rs", "CryptoAPI"),
    ] {
        let mut f = finding();
        f.category = category.into();
        f.location.file = file.into();
        annotate_findings(std::slice::from_mut(&mut f), &RuntimeProfile::default());
        assert!(f
            .recommended_actions
            .iter()
            .all(|a| a.code_examples.is_empty()));
    }
}

#[test]
fn bundled_strategies_cover_frameworks_and_configuration_without_effective_setting_claims() {
    for (file, category, id, keyword) in [
        ("app.php", "CryptoAPI", "strategy.php", "phpseclib"),
        ("app.java", "JWT", "strategy.java", "Nimbus"),
        ("app.js", "JWT", "strategy.node", "jsonwebtoken"),
        ("app.ts", "JWT", "strategy.node", "TypeScript"),
        ("app.py", "CryptoAPI", "strategy.python", "Paramiko"),
        ("app.go", "CryptoAPI", "strategy.go", "CIRCL"),
        ("app.rs", "CryptoAPI", "strategy.rust", "russh"),
        ("app.c", "CryptoAPI", "strategy.native", "BoringSSL"),
        ("app.cpp", "CryptoAPI", "strategy.native", "liboqs"),
        ("app.cs", "CryptoAPI", "strategy.dotnet", "identity"),
        ("app.rb", "CryptoAPI", "strategy.ruby", "net-ssh"),
        ("infra/main.tf", "TLS", "strategy.terraform", "saved plan"),
        ("helm/values.yaml", "TLS", "strategy.helm", "rendered"),
    ] {
        let mut f = finding();
        f.location.file = file.into();
        f.category = category.into();
        annotate_findings(std::slice::from_mut(&mut f), &RuntimeProfile::default());
        let action = f
            .recommended_actions
            .iter()
            .find(|a| a.action_id == id)
            .unwrap_or_else(|| panic!("missing {id} for {file}"));
        assert!(action.code_examples.is_empty());
        assert!(
            format!("{} {:?}", action.title, action.steps).contains(keyword),
            "{keyword}"
        );
        let presentation = crate::knowledge::KnowledgePresentation::from_result_with_knowledge(
            &crate::ScanResult {
                generated_at: chrono::Utc::now(),
                findings: vec![f.clone()],
                cbom: vec![],
                dependency_sbom: vec![],
                summary: Default::default(),
            },
            pqc_scan_knowledge::bundled_shared(),
        );
        assert!(presentation.action_message(action, "ja").is_some());
        f.risk = pqc_scan_rules::Risk::QuantumSafe;
        f.category = "PQC".into();
        annotate_findings(std::slice::from_mut(&mut f), &RuntimeProfile::default());
        assert!(!f.recommended_actions.iter().any(|a| a.action_id == id));
    }
    for (rule, id) in [
        ("HTTPD_SSLPROTOCOL_LEGACY", "strategy.apache"),
        ("HAPROXY_BIND_TLSV1", "strategy.haproxy"),
        ("ENVOY_TLS_MIN_VERSION_LEGACY", "strategy.envoy"),
        ("K8S_INGRESS_SSL_PROTOCOLS_LEGACY", "strategy.kubernetes"),
    ] {
        let mut f = finding();
        f.rule_id = rule.into();
        f.category = "TLS".into();
        annotate_findings(std::slice::from_mut(&mut f), &RuntimeProfile::default());
        assert!(f.recommended_actions.iter().any(|a| a.action_id == id));
    }
    for rule in ["TS_JWT_EDDSA_ALG", "API_CIPHER_RSA", "TS_JAVA_RSA_API"] {
        let mut f = finding();
        f.rule_id = rule.into();
        f.category = "CryptoAPI".into();
        f.location.file = "app.ts".into();
        annotate_findings(std::slice::from_mut(&mut f), &RuntimeProfile::default());
        assert_eq!(
            f.recommended_actions.last().unwrap().action_id,
            "crypto.review-reference"
        );
    }
}

#[test]
fn scoped_declarations_constrain_candidates_but_do_not_establish_installation() {
    let kb = package_scoped(true, false, true, true);
    let root = std::env::temp_dir().join(format!("pqc-task094-scoped-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let manifest = root.join("package.json");
    std::fs::write(&manifest, "{}").unwrap();
    for (version, expected) in [
        ("1.9.0", State::Strategy),
        ("2.0.0", State::Conditional),
        ("2.9.0", State::Conditional),
        ("3.0.0", State::Strategy),
        ("^2.0", State::Conditional),
    ] {
        let mut declaration =
            project::ProjectManifest::new(&manifest, crate::DetectorStatus::Complete).unwrap();
        declaration.library(
            "test094",
            Some(version),
            true,
            crate::observation::DependencyOrigin::Manifest,
        );
        let mut index =
            project::ProjectIndex::new(&root, std::slice::from_ref(&manifest), vec![declaration]);
        let f = finding();
        let mut facts = source();
        facts.extend(index.for_finding(&f, &facts));
        let (found, map, _) = run(&kb, facts);
        let state = map
            .get(&(f.finding_id, "test.recipe".into()))
            .map(|b| b.guidance.applicability)
            .unwrap_or(State::Strategy);
        assert_eq!(state, expected, "{version}");
        if expected == State::Strategy {
            assert!(found
                .recommended_actions
                .iter()
                .all(|a| a.action_id != "test.recipe"));
        }
    }
    let mut a = project::ProjectManifest::new(&manifest, crate::DetectorStatus::Complete).unwrap();
    a.library(
        "test094",
        Some("2.0.0"),
        true,
        crate::observation::DependencyOrigin::Manifest,
    );
    a.library(
        "test094",
        Some("2.1.0"),
        true,
        crate::observation::DependencyOrigin::Manifest,
    );
    let mut index = project::ProjectIndex::new(&root, std::slice::from_ref(&manifest), vec![a]);
    let f = finding();
    let mut facts = source();
    facts.extend(index.for_finding(&f, &facts));
    assert_eq!(facts["project.library.test094.kind"], "conflict");
    let (found, _, _) = run(&kb, facts);
    assert!(found
        .recommended_actions
        .iter()
        .all(|a| a.action_id != "test.recipe"));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn bundled_node_jwt_guidance_uses_scoped_declarations_without_borrowing_global_versions() {
    for file in ["app.js", "app.ts"] {
        for global in ["20.0.0", "25.9.0"] {
            let mut f = finding();
            f.location.file = file.into();
            f.category = "JWT".into();
            let profile = RuntimeProfile {
                node_version: Some(global.into()),
                ..Default::default()
            };
            knowledge::annotate(
                std::slice::from_mut(&mut f),
                &profile,
                pqc_scan_knowledge::bundled(),
                &mut BTreeSet::new(),
                &BTreeMap::new(),
            );
            assert!(
                !f.recommended_actions
                    .iter()
                    .any(|a| a.action_id == "node.webcrypto.pqc"),
                "global {global} has no project scope"
            );
            for (kind, declared, priority, wording) in [
                ("missing", None, "near-term", "Check"),
                ("constraint_or_unresolved", None, "near-term", "Check"),
                ("exact_declaration", Some("20.0.0"), "planned", "declared"),
                ("exact_declaration", Some("24.7.0"), "near-term", "Check"),
            ] {
                let mut facts = Premises::from([("project.runtime.node.kind".into(), kind.into())]);
                if let Some(version) = declared {
                    facts.insert(
                        "project.runtime.node.declared_version".into(),
                        version.into(),
                    );
                }
                let id = f.finding_id.clone();
                knowledge::annotate(
                    std::slice::from_mut(&mut f),
                    &profile,
                    pqc_scan_knowledge::bundled(),
                    &mut BTreeSet::new(),
                    &BTreeMap::from([(id, facts)]),
                );
                let action = f
                    .recommended_actions
                    .iter()
                    .find(|a| a.action_id == "node.webcrypto.pqc")
                    .expect("scoped Node checking strategy");
                assert_eq!(action.priority, priority);
                assert!(action.title.contains(wording));
                assert!(action.code_examples.is_empty());
                if priority == "planned" {
                    assert!(
                        action.rationale.contains("scoped")
                            && action.rationale.contains("actual runtime")
                    );
                }
            }
            let facts = Premises::from([("project.runtime.node.kind".into(), "conflict".into())]);
            let id = f.finding_id.clone();
            knowledge::annotate(
                std::slice::from_mut(&mut f),
                &profile,
                pqc_scan_knowledge::bundled(),
                &mut BTreeSet::new(),
                &BTreeMap::from([(id, facts)]),
            );
            assert!(!f
                .recommended_actions
                .iter()
                .any(|a| a.action_id == "node.webcrypto.pqc"));
            assert!(f
                .recommended_actions
                .iter()
                .any(|a| a.action_id == "strategy.node"));
        }
    }
}

#[test]
fn document_locale_provenance_is_occurrence_bound_even_for_identical_english_actions() {
    let kb = std::sync::Arc::new(package_edited(true, false, false, false, |rows| {
        let mut extra = Vec::new();
        for row in rows.iter_mut() {
            if row["body"]["kind"] == "message"
                && row["body"]["action_id"] == "advice.task094.fallback"
            {
                row["body"]["fields"]["remediation.prerequisites"] = json!("Shared conditions");
                let mut other = row.clone();
                let locale = row["body"]["language"].as_str().unwrap();
                other["id"] = json!(format!("action:task100-other-{locale}"));
                other["body"]["action_id"] = json!("advice.task100-other");
                if locale == "ja" {
                    other["body"]["fields"]["remediation.prerequisites"] =
                        json!("Distinct other locale conditions");
                }
                extra.push(other);
            }
        }
        rows.extend(extra);
    }));
    let mut facts = source();
    facts.insert("library.version".into(), "2.0".into());
    facts.insert("provider".into(), "test".into());
    let (f, map, _) = run(&kb, facts);
    let result = crate::ScanResult {
        generated_at: chrono::Utc::now(),
        findings: vec![f.clone()],
        cbom: vec![],
        dependency_sbom: vec![],
        summary: Default::default(),
    };
    let mut doc = crate::ScanDocument::new(
        result.clone(),
        vec![],
        crate::CoverageSummary::new(),
        crate::InspectionScope::new(
            crate::ScanConfig::default().max_file_size_bytes,
            Default::default(),
        ),
    );
    doc.remediation_guidance = map;
    let matched_action = &f.recommended_actions[0];
    assert_eq!(
        doc.remediation_guidance(&f.finding_id, matched_action)
            .unwrap()
            .applicability,
        State::Matched
    );
    let action = &f.recommended_actions[1];
    // Missing captured snapshot cannot invent locale or remediation provenance.
    assert!(doc
        .remediation_message(&f.finding_id, action, "en")
        .is_none());
    doc.knowledge_presentation = Some(
        crate::knowledge::KnowledgePresentation::from_result_with_knowledge(
            &result,
            std::sync::Arc::clone(&kb),
        ),
    );
    assert!(
        doc.knowledge_presentation()
            .unwrap()
            .action_message(action, "ja")
            .is_none(),
        "legacy payload lookup must remain ambiguous"
    );
    let ja = doc
        .remediation_message(&f.finding_id, action, "ja")
        .unwrap();
    assert_eq!(ja.id, "action:task094-fallback-ja");
    assert_eq!(
        doc.remediation_message(&f.finding_id, matched_action, "en")
            .unwrap()
            .id,
        "action:task094-en"
    );

    assert!(!serde_json::to_string(&ja)
        .unwrap()
        .contains("Distinct other locale conditions"));
    assert!(!serde_json::to_string(&ja)
        .unwrap()
        .contains("synthetic-094-canary"));
    assert_eq!(
        doc.remediation_guidance(&f.finding_id, action)
            .unwrap()
            .applicability,
        State::Strategy
    );
    let message = doc
        .remediation_message(&f.finding_id, matched_action, "en")
        .unwrap();
    let mut no_examples = matched_action.clone();
    no_examples.code_examples.clear();
    doc.remediation_guidance.insert(
        (f.finding_id.clone(), no_examples.action_id.clone()),
        guidance::BoundGuidance::new(
            "guidance:task094-a",
            &message,
            pqc_scan_knowledge::RecipeSelection {
                applicability: State::Strategy,
                unresolved_conditions: Default::default(),
                capability_refs: Default::default(),
            },
            &no_examples,
        ),
    );
    let suppressed = doc
        .remediation_message(&f.finding_id, &no_examples, "ja")
        .unwrap();
    assert!(
        matches!(suppressed.body,pqc_scan_knowledge::Body::Message {fields,..} if !fields.keys().any(|k|k.starts_with("example.")))
    );
    // A malformed/missing action payload binding cannot acquire a locale record.
    doc.remediation_guidance.clear();
    assert!(doc
        .remediation_message(&f.finding_id, action, "ja")
        .is_none());
    assert!(doc.remediation_guidance(&f.finding_id, action).is_none());
}
