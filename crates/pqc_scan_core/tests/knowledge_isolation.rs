#[path = "support/migration/mod.rs"]
#[allow(dead_code)]
mod fixture;

#[test]
fn selected_saved_evaluation_never_initializes_unrelated_bundled_knowledge() {
    let run = |force: bool| {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "selected_snapshot_isolation_worker",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("PQC_SELECTED_ISOLATION_WORKER", "1");
        if force {
            command.env("PQC_SELECTED_ISOLATION_FORCE_BUNDLE", "1");
        } else {
            command.env_remove("PQC_SELECTED_ISOLATION_FORCE_BUNDLE");
        }
        command.output().unwrap()
    };
    let positive = run(false);
    assert!(
        positive.status.success(),
        "{}",
        String::from_utf8_lossy(&positive.stderr)
    );
    let negative = run(true);
    assert!(
        !negative.status.success(),
        "negative control must observe the actual bundled initializer"
    );
    assert!(String::from_utf8_lossy(&negative.stderr)
        .contains("unrelated bundled knowledge was initialized"));
}

#[test]
fn selected_snapshot_isolation_worker() {
    if std::env::var_os("PQC_SELECTED_ISOLATION_WORKER").is_none() {
        return;
    }
    use pqc_scan_core::migration::{evaluate_with_knowledge, InputFormat, SavedEvidence};
    assert!(!pqc_scan_knowledge::bundled_is_initialized());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let selected = std::sync::Arc::new(pqc_scan_knowledge::KnowledgeSnapshot::load(&root).unwrap());
    if std::env::var_os("PQC_SELECTED_ISOLATION_FORCE_BUNDLE").is_some() {
        pqc_scan_knowledge::bundled();
    }
    for (value, format) in [
        (fixture::inventory("RSA"), InputFormat::InventoryV1),
        (fixture::tls(), InputFormat::TlsV1),
        (fixture::offers(), InputFormat::SshOffersV1),
        (fixture::kex(), InputFormat::SshKexV1),
    ] {
        let bytes = serde_json::to_vec(&value).unwrap();
        let evidence = SavedEvidence::from_bytes_with_knowledge(
            &bytes,
            format,
            selected.clone(),
            "2026-12-03T00:00:00Z",
        )
        .unwrap();
        let result = evaluate_with_knowledge(&evidence, None, "2026-12-03T00:00:00Z").unwrap();
        result.validate_for(&evidence, None).unwrap();
        assert_eq!(result.knowledge().unwrap().sha256, selected.digest());
    }
    assert!(pqc_scan_core::migration::source("F14").is_some());
    assert!(
        !pqc_scan_knowledge::bundled_is_initialized(),
        "unrelated bundled knowledge was initialized"
    );
}

#[test]
fn protocol_construction_facts_do_not_invent_resistance_or_readiness() {
    use pqc_scan_core::assessment::{Purpose, QuantumExposure};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge");
    let kb = pqc_scan_knowledge::KnowledgeSnapshot::load(&root).unwrap();
    for (identifier, construction) in [
        ("X448", "classical_public_key"),
        ("sntrup761x25519-sha512", "hybrid"),
    ] {
        let a = pqc_scan_core::knowledge::assess_algorithm_with_knowledge(
            &kb,
            "named",
            identifier,
            &Default::default(),
            "2026-12-03",
        );
        assert_eq!(a.construction, construction);
        assert_eq!(a.quantum, QuantumExposure::Unknown);
        assert_eq!(a.purpose, Purpose::Unknown);
        assert!(!a.parameters_known);
    }
    let old = pqc_scan_core::migration::source("F07").unwrap();
    assert_eq!(old.edition, "RFC9846 July2026");
    assert_eq!(
        kb.source_projection("F07", "2026-12-03").unwrap().edition,
        "RFC8446 August2018"
    );
}
