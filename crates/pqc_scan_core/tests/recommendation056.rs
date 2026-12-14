//! Regression cases derived from task056's five source-backed content findings.
use pqc_scan_core::{
    recommendation::{annotate_findings, RuntimeProfile},
    Finding, RecommendedAction,
};
use serde_json::json;

fn actions(category: &str, file: &str, java: Option<&str>) -> Vec<RecommendedAction> {
    let mut findings: Vec<Finding> = serde_json::from_value(json!([{
        "finding_id":"synthetic056", "rule_id":"SYNTHETIC056", "category":category,
        "risk":"quantum-vulnerable", "severity":"medium", "confidence":0.8,
        "description":"Synthetic reference", "migration_hint":"Review use",
        "location":{"file":file,"line":1,"column":1},
        "evidence":{"type":"regex_match","match":"reference","snippet_preview":"reference",
                    "metadata":{"scope":"config"}}
    }]))
    .unwrap();
    let mut profile = RuntimeProfile::default();
    profile.java_version = java.map(str::to_string);
    annotate_findings(&mut findings, &profile);
    findings.remove(0).recommended_actions
}
fn action<'a>(actions: &'a [RecommendedAction], id: &str) -> &'a RecommendedAction {
    actions.iter().find(|a| a.action_id == id).unwrap()
}

#[test]
fn global_java_hints_do_not_invent_scoped_source_or_installed_support() {
    let baseline = actions("CryptoAPI", "Example.java", None);
    for version in [None, Some("unresolved"), Some("23"), Some("24")] {
        let current = actions("CryptoAPI", "Example.java", version);
        assert_eq!(
            serde_json::to_value(&current).unwrap(),
            serde_json::to_value(&baseline).unwrap()
        );
        assert!(current.iter().all(|a| a.code_examples.is_empty()));
        let guidance = action(&current, "strategy.java");
        assert!(guidance.steps.join(" ").contains("JCA/BC"));
        assert!(!guidance
            .rationale
            .contains("Detected Java version appears older"));
    }
}
fn java_strategy(identity: &str) -> Vec<String> {
    let kb = pqc_scan_knowledge::bundled();
    let message = kb
        .message_at(identity, "en", &kb.manifest().reference_date)
        .unwrap();
    let (rendered, _) = kb
        .render_message(message, &kb.manifest().reference_date)
        .unwrap();
    let pqc_scan_knowledge::Body::Message { fields, steps, .. } = rendered.body else {
        panic!()
    };
    assert_eq!(fields["remediation.kind"], "strategy");
    assert!(!fields.keys().any(|k| k.starts_with("example.")));
    steps
}
#[test]
fn bc_strategy_preserves_provider_and_new_key_requirements_without_unverified_code() {
    let steps = java_strategy("advice.java.bouncycastle-pqc.variant-10").join(" ");
    assert!(steps.contains("1.85") && steps.contains("BC-provider"));
    assert!(steps.contains("verify the resolved dependency"));
    assert!(steps.contains("not an execution-verified replacement"));
    assert!(steps.contains("new algorithm-compatible keys"));
    assert!(steps.contains("never reuse RSA key material"));
    assert!(steps.contains("parameter sets") && steps.contains("public keys and encodings"));
    assert!(steps.contains("JOSE"));
}
#[test]
fn jca_strategy_preserves_new_keys_and_verifier_provisioning_without_unverified_code() {
    let steps = java_strategy("advice.java.jca-ml-dsa-ml-kem.variant-11").join(" ");
    assert!(
        steps.contains("new ML-DSA key pair") && steps.contains("never reuse RSA key material")
    );
    assert!(steps.contains("parameter set") && steps.contains("verifiers"));
    assert!(steps.contains("JOSE") && steps.contains("key-establishment primitive"));
    assert!(steps.contains("JEP 496 does not establish TLS integration"));
}

#[test]
fn certificate_pilot_requires_a_supported_construction_and_encoding() {
    let a = actions("PKI", "certificate.pem", None);
    let a = action(&a, "pki.hybrid-certificate-roadmap");
    let text = format!("{} {}", a.rationale, a.steps.join(" "));
    assert!(text.contains("construction") && text.contains("encoding"));
    assert!(text.contains("FIPS 204/205") && text.contains("not"));
    assert!(text.contains("CA") && text.contains("trust") && text.contains("provider"));
}

#[test]
fn envoy_advice_separates_static_rsa_exchange_from_rsa_authentication() {
    let a = actions("TLS", "envoy.yaml", None);
    for id in ["tls.envoy-hardening", "envoy.pqc-signature-readiness-note"] {
        let a = action(&a, id);
        let text = a.steps.join(" ");
        assert!(text.contains("static RSA") && text.contains("ECDHE_RSA"));
        assert!(text.contains("authentication"));
        assert!(text.contains("cipher_suites") && text.contains("TLS 1.0-1.2"));
        assert!(text.contains("not TLS 1.3"));
    }
}
