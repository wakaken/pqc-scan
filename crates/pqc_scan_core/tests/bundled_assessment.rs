use pqc_scan_core::assessment::{assess_algorithm, QuantumExposure};
use std::collections::BTreeMap;

#[test]
fn classical_names_are_vulnerable() {
    let parameters = BTreeMap::new();
    for identifier in [
        "RSA", "EC", "DH", "DSA", "ECDH", "ECDSA", "Ed25519", "X25519",
    ] {
        let assessment = assess_algorithm(identifier, &parameters);
        assert_eq!(
            assessment.quantum,
            QuantumExposure::Vulnerable,
            "{identifier}"
        );
    }
}

#[test]
fn generic_pqc_names_need_parameters() {
    let parameters = BTreeMap::new();
    for identifier in ["ML-KEM", "ML-DSA", "SLH-DSA"] {
        let assessment = assess_algorithm(identifier, &parameters);
        assert_eq!(assessment.quantum, QuantumExposure::Unknown, "{identifier}");
        assert!(!assessment.parameters_known, "{identifier}");
    }
}

#[test]
fn short_unknown_identifiers_stay_unknown() {
    let parameters = BTreeMap::new();
    for byte in 0..=127 {
        let bytes = [b'?', byte];
        let identifier = std::str::from_utf8(&bytes).unwrap();
        let assessment = assess_algorithm(identifier, &parameters);
        assert_eq!(
            assessment.quantum,
            QuantumExposure::Unknown,
            "{identifier:?}"
        );
        assert!(!assessment.parameters_known, "{identifier:?}");
    }
}
