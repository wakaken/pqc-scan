//! Inspect static owned text only. Dedicated protocol execution belongs to099.
use pqc_scan_core::{Detector, DetectorOutcome, ScannableFile};
use pqc_scan_detectors::{regex_detector::RegexDetector, DetectorBudget};
use pqc_scan_knowledge::KnowledgeSnapshot;
use pqc_scan_rules::RuleSet;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

fn root() -> PathBuf {
    std::env::var_os("PQC_TASK099_DRAFT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge"))
}
fn rules() -> RuleSet {
    RuleSet::load_matchers_from_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"))
        .unwrap()
        .with_knowledge(Arc::new(KnowledgeSnapshot::load(&root()).unwrap()))
}
fn envoy(upstream: bool) -> String {
    let (prefix, indent, kind) = if upstream {
        (
            " clusters:\n - name: origin\n   transport_socket:\n",
            "     ",
            "UpstreamTlsContext",
        )
    } else {
        (
            " listeners:\n - name: ingress\n   filter_chains:\n   - transport_socket:\n",
            "       ",
            "DownstreamTlsContext",
        )
    };
    format!("static_resources:\n{prefix}{indent}name: envoy.transport_sockets.tls\n{indent}typed_config:\n{indent}  '@type': type.googleapis.com/envoy.extensions.transport_sockets.tls.v3.{kind}\n{indent}  common_tls_context:\n{indent}    tls_params:\n{indent}      tls_minimum_protocol_version: TLSv1_0\n")
}
fn inputs() -> Vec<(&'static str, String, &'static str, &'static str)> {
    vec![
    ("nginx.conf","http {\n server {\n  ssl_protocols TLSv1.1;\n }\n}\n".into(),"nginx","tls_server"),
    ("ssh_config","KexAlgorithms diffie-hellman-group1-sha1\n".into(),"openssh","client"),
    ("sshd_config","KexAlgorithms diffie-hellman-group1-sha1\n".into(),"openssh","server"),
    ("httpd.conf","<VirtualHost 127.0.0.1:443>\n SSLEngine on\n SSLProtocol -all +TLSv1.0\n</VirtualHost>\n".into(),"apache","tls_server"),
    ("haproxy.cfg","frontend ingress\n bind 127.0.0.1:443 ssl crt cert.pem force-tlsv10\n".into(),"haproxy","frontend"),
    ("haproxy.cfg","backend origin\n server dedicated 127.0.0.1:444 ssl ca-file ca.pem verify required verifyhost localhost ssl-min-ver TLSv1.0\n".into(),"haproxy","backend"),
    ("envoy.yaml",envoy(false),"envoy","downstream"),
    ("envoy.yaml",envoy(true),"envoy","upstream"),
]
}
fn known(out: &DetectorOutcome, family: &str, role: &str) -> usize {
    out.source_occurrences()
        .iter()
        .filter(|o| {
            o.premises()
                .get("occurrence.library")
                .is_some_and(|v| v == family)
                && o.premises()
                    .get("occurrence.role")
                    .is_some_and(|v| v == role)
        })
        .count()
}
#[test]
fn real_matcher_occurrences_have_only_their_own_product_and_role() {
    let rules = rules();
    for (file, text, family, role) in inputs() {
        let out = RegexDetector
            .detect_detailed(
                &ScannableFile::from_bytes(file.into(), text.as_bytes().to_vec()),
                &rules,
            )
            .unwrap();
        assert!(
            known(&out, family, role) > 0,
            "{file}/{role}: {:?}",
            out.source_occurrences()
        );
        assert!(out
            .source_occurrences()
            .iter()
            .filter(|o| o.premises().contains_key("occurrence.binding"))
            .all(|o| o
                .premises()
                .get("occurrence.role")
                .is_some_and(|v| v == role)));
        let notes = RegexDetector
            .detect_detailed(
                &ScannableFile::from_bytes("notes.txt".into(), text.as_bytes().to_vec()),
                &rules,
            )
            .unwrap();
        assert_eq!(known(&notes, family, role), 0);
    }
}
#[test]
fn ambiguous_includes_wrong_roles_comments_and_duplicate_options_withhold_code_context() {
    let rules = rules();
    let examples=[
        ("httpd.conf","Include other.conf\n<VirtualHost *:443>\nSSLEngine on\nSSLProtocol TLSv1.0\n</VirtualHost>\n".into(),"apache","tls_server"),
        ("haproxy.cfg","frontend\n bind :443 ssl crt x.pem force-tlsv10\n".into(),"haproxy","frontend"),
        ("haproxy.cfg","backend origin\n server ssl :444 ssl-min-ver TLSv1.0\n".into(),"haproxy","backend"),
        ("haproxy.cfg","backend origin\n server s :444 ssl verify required verify none ssl-min-ver TLSv1.0\n".into(),"haproxy","backend"),
        ("haproxy.cfg","listen mixed\n bind :443 ssl crt x.pem force-tlsv10\n".into(),"haproxy","frontend"),
        ("envoy.yaml",envoy(false).replace("DownstreamTlsContext","UpstreamTlsContext"),"envoy","downstream"),
        ("envoy.yaml",envoy(false).replace("tls_params:","metadata:"),"envoy","downstream"),
        ("envoy.yaml",envoy(false).replace("TLSv1_0","&alias TLSv1_0"),"envoy","downstream"),
        ("ssh_config","KexAlgorithms curve25519-sha256 # diffie-hellman-group1-sha1\n".into(),"openssh","client"),
    ];
    for (file, text, family, role) in examples {
        let out = RegexDetector
            .detect_detailed(
                &ScannableFile::from_bytes(file.into(), text.into_bytes()),
                &rules,
            )
            .unwrap();
        assert_eq!(
            known(&out, family, role),
            0,
            "{file}/{role}: {:?}",
            out.source_occurrences()
        );
    }
    let text = envoy(false).replace(
        "TLSv1_0",
        "TLSv1_3 # tls_minimum_protocol_version: TLSv1_0 password=TASK099_PRIVATE_CANARY",
    );
    let out = RegexDetector
        .detect_detailed(
            &ScannableFile::from_bytes("envoy.yaml".into(), text.into_bytes()),
            &rules,
        )
        .unwrap();
    assert_eq!(known(&out, "envoy", "downstream"), 0);
    assert!(!format!("{:?}", out.source_occurrences()).contains("TASK099_PRIVATE_CANARY"));
}
#[test]
fn context_does_not_spend_shared_detection_fuel_or_change_legacy_outcomes() {
    let unbound =
        RuleSet::load_matchers_from_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"))
            .unwrap();
    let root = root();
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    manifest["files"].as_array_mut().unwrap().retain(|v| {
        !v["path"]
            .as_str()
            .unwrap()
            .ends_with("reference-middleware.yml")
    });
    manifest["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|v| v != "middleware-reference-context.v1");
    let mut files: std::collections::BTreeMap<String, Vec<u8>> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let p = v["path"].as_str().unwrap();
            (p.into(), std::fs::read(root.join(p)).unwrap())
        })
        .collect();
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    let raw = unbound.with_knowledge(Arc::new(KnowledgeSnapshot::from_files(files).unwrap()));
    let current = rules();
    for (file, text, _, _) in inputs() {
        let file = ScannableFile::from_bytes(file.into(), text.into_bytes());
        for fuel in (0..129).chain([256, 512, 1024]) {
            let budget = DetectorBudget {
                max_ast_nodes: fuel,
                max_ast_candidates: fuel,
                max_match_candidates: fuel,
                max_hits_per_rule: fuel,
                ..Default::default()
            };
            let a = RegexDetector::with_budget(budget)
                .detect_observed(&file, &raw)
                .unwrap();
            let b = RegexDetector::with_budget(budget)
                .detect_observed(&file, &current)
                .unwrap();
            assert_eq!(
                format!("{:?}", a.detections()),
                format!("{:?}", b.detections()),
                "{fuel}"
            );
            assert_eq!(a.status(), b.status(), "{fuel}");
            assert_eq!(a.diagnostic_message(), b.diagnostic_message(), "{fuel}");
        }
    }
}
