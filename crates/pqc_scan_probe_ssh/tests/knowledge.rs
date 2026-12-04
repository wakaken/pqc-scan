use pqc_scan_probe_ssh::SshProbe;
use serde_json::Value;

#[test]
fn legacy_and_selected_candidates_preserve_all_old_known_and_unknown_metadata() {
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/legacy-candidates.json")).unwrap();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let kb = pqc_scan_knowledge::KnowledgeSnapshot::load(&path).unwrap();
    for case in expected["cases"].as_array().unwrap() {
        let mut offers = SshProbe::new().profile().offers.clone();
        let name = case["name"].as_str().unwrap().to_owned();
        let (legacy, selected) = if case["role"] == "host_key" {
            offers.server_host_key_algorithms = vec![name];
            (
                serde_json::to_value(offers.host_key_candidates()).unwrap(),
                serde_json::to_value(offers.host_key_candidates_with_knowledge(&kb)).unwrap(),
            )
        } else {
            offers.kex_algorithms = vec![name];
            (
                serde_json::to_value(offers.kex_candidates()).unwrap(),
                serde_json::to_value(offers.kex_candidates_with_knowledge(&kb)).unwrap(),
            )
        };
        assert_eq!(legacy[0], case["expected"], "{}", case["name"]);
        assert_eq!(selected, legacy);
    }
}

#[test]
fn selected_details_keep_the_exact_legacy_envelope_and_wire_field_order() {
    use pqc_scan_core::{
        probe::{ProbeDiagnostic, ProbeTarget},
        target_policy::{ProbeLimits, TargetRequest},
    };
    let probe = SshProbe::new();
    let report = probe.failed(
        ProbeTarget::requested(&TargetRequest::new("localhost", 22).unwrap()),
        &ProbeLimits::default(),
        ProbeDiagnostic::AddressDenied,
    );
    let raw = serde_json::to_vec_pretty(&report).unwrap();
    let selected = report.map_details(|d| d.with_knowledge(pqc_scan_knowledge::bundled_shared()));
    let selected_bytes = serde_json::to_vec_pretty(&selected).unwrap();
    assert!(
        raw == selected_bytes,
        "wire bytes differ at {:?}",
        raw.iter().zip(&selected_bytes).position(|(a, b)| a != b)
    );
    assert!(selected.details.knowledge_record_ids().is_empty());
}
