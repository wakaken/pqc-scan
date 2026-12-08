//! Owned synthetic source is statically inspected only, never executed here.
use pqc_scan_core::{Detector, ScannableFile};
use pqc_scan_detectors::tree_sitter_detector::TreeSitterDetector;
use pqc_scan_knowledge::{KnowledgeSnapshot, Premises};
use pqc_scan_rules::RuleSet;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
fn knowledge() -> Arc<KnowledgeSnapshot> {
    match std::env::var_os("PQC_TASK097_DRAFT") {
        Some(path) => Arc::new(KnowledgeSnapshot::load(&PathBuf::from(path)).unwrap()),
        None => pqc_scan_knowledge::bundled_shared(),
    }
}
fn inspect(ext: &str, source: &str) -> pqc_scan_core::DetectorOutcome {
    let rules =
        RuleSet::load_matchers_from_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"))
            .unwrap()
            .with_knowledge(knowledge());
    TreeSitterDetector
        .detect_detailed(
            &ScannableFile::from_bytes(format!("owned.{ext}").into(), source.as_bytes().to_vec()),
            &rules,
        )
        .unwrap()
}
fn known(out: &pqc_scan_core::DetectorOutcome) -> Vec<&Premises> {
    out.source_occurrences()
        .iter()
        .map(|o| o.premises())
        .filter(|p| {
            p.get("occurrence.api").is_some_and(|a| {
                a == "rsa.generate_private_key" || a == "System.Security.Cryptography.RSA.SignData"
            })
        })
        .collect()
}
const PY: &str = include_str!("fixtures/task097/before.py");
const CS: &str = include_str!("fixtures/task097/before.cs");
#[test]
fn signature_source_preserves_detection_identity_and_binds_actual_family_and_purpose() {
    for (ext, source, library, operation) in [
        ("py", PY, "cryptography", "generate_keypair"),
        ("cs", CS, "dotnet", "sign"),
    ] {
        let out = inspect(ext, source);
        let selected = known(&out);
        assert!(
            !selected.is_empty(),
            "{ext}: {:?}",
            out.source_occurrences()
        );
        for p in selected {
            assert_eq!(p["occurrence.purpose"], "signature");
            assert_eq!(p["occurrence.library"], library);
            assert_eq!(p["occurrence.operation"], operation);
            assert_eq!(p["occurrence.algorithm_ref"], "alg:rsa");
        }
    }
    let inferred = CS.replace("using RSA signer", "using var signer");
    assert!(!known(&inspect("cs", &inferred)).is_empty());
}
#[test]
fn python_ambiguous_or_non_signature_bindings_do_not_select_code() {
    for source in [
    PY.replace("cryptography.hazmat.primitives.asymmetric", "other.primitives.asymmetric"),
    PY.replace("import padding, rsa", "import padding, rsa as custom"),
    PY.replace("private_key.sign(", "private_key.encrypt("),
    PY.replace("private_key.sign(", "other.sign("),
    PY.replace("signature =", "private_key = other\nsignature ="),
    PY.replace("signature =", "alias = private_key\nsignature ="),
    PY.replace("signature =", "rsa.generate_private_key = other\nsignature ="),
    PY.replace("signature =", "padding.PSS = other\nsignature ="),
    PY.replace("signature =", "padding = other\nsignature ="),
    PY.replace("signature =", "from other import rsa\nsignature ="),
    PY.replace("signature =", "from other import *\nsignature ="),
    PY.replace("signature =", "exec('rsa = other')\nsignature ="),
    PY.replace("signature =", "eval('override()')\nsignature ="),
    PY.replace("signature =", "globals().update({'rsa': other})\nsignature ="),
    PY.replace("signature =", "locals().update({'padding': other})\nsignature ="),
    PY.replace("signature =", "e = exec\ne('rsa = other')\nsignature ="),
    PY.replace("signature =", "mutate_namespaces()\nsignature ="),
    PY.replace("signature =", "hashes = other\nsignature ="),
    PY.replace("signature = private_key.sign(", "signature = fake.sign("),
    PY.replace("padding.PSS(mgf=", "fake.PSS(mgf="),
    format!("def nested():\n{}",PY.lines().map(|s|format!("    {s}\n")).collect::<String>()),
    format!("# {}",PY.replace('\n',"\n# ")),
    format!("text = {:?}",PY),
    "from cryptography.hazmat.primitives.asymmetric import padding, rsa\nprivate_key = rsa.generate_private_key(public_exponent=65537, key_size=3072)\n".into(),
 ] {assert!(known(&inspect("py",&source)).is_empty(),"{source}");}
}
#[test]
fn dotnet_wrong_operation_library_or_shadowed_receiver_does_not_select_code() {
    for source in [
        CS.replace("signer.SignData", "signer.Encrypt"),
        CS.replace("signer.SignData", "unknown.SignData"),
        CS.replace("RSA.Create(3072)", "GetImportedKey()"),
        CS.replace("RSA.Create(3072)", "RSA.Create<int>(3072)"),
        CS.replace("RSA.Create(3072)", "(RSA.Create(3072))"),
        CS.replace("signer.SignData", "RSA.Create(3072).SignData"),
        CS.replace(
            "byte[] signature =",
            "var alias = signer;\nbyte[] signature =",
        )
        .replace("signer.SignData", "alias.SignData"),
        CS.replace(
            "byte[] signature =",
            "signer = RSA.Create(3072);\nbyte[] signature =",
        ),
        CS.replace("byte[] signature =", "Mutate();\nbyte[] signature ="),
        CS.replace(
            "using System.Security.Cryptography;",
            "using Other.Security.Cryptography;",
        ),
        CS.replace("using RSA signer", "using Other signer"),
        CS.replace(
            "byte[] signature =",
            "signer = Unknown();\nbyte[] signature =",
        ),
        CS.replace("using System;", "using RSA = Other.RSA;\nusing System;"),
        format!("{CS}\nclass RSA {{ public static object Create(int n) => new object(); }}"),
        "using System.Security.Cryptography;\nusing RSA key = RSA.Create(3072);".into(),
        format!("/* {CS} */"),
    ] {
        assert!(known(&inspect("cs", &source)).is_empty(), "{source}");
    }
}

#[test]
fn guidance_preserves_legacy_detections_and_inspection_at_budget_boundaries() {
    use pqc_scan_core::DetectorStatus;
    use pqc_scan_detectors::DetectorBudget;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules");
    let rules = RuleSet::load_from_dir(&root).unwrap();
    let input = ScannableFile::from_bytes(
        "owned.cs".into(),
        include_bytes!("fixtures/task097/budget.cs").to_vec(),
    );
    // Independent routing-disabled comparison retained in task097 established
    // these legacy boundaries. Guidance must neither spend fuel nor raise it.
    for (budget, count, status) in [
        (465, 4, DetectorStatus::Truncated),
        (526, 6, DetectorStatus::Complete),
        (538, 6, DetectorStatus::Complete),
    ] {
        let out = TreeSitterDetector::with_budget(DetectorBudget {
            max_ast_candidates: budget,
            ..Default::default()
        })
        .detect_observed(&input, &rules)
        .unwrap();
        assert_eq!(out.detections().len(), count, "budget {budget}");
        assert_eq!(out.status(), status, "budget {budget}");
        assert!(out.detections().iter().any(|d| d.location.line == 4));
        if budget == 465 {
            assert!(out.diagnostic_message().unwrap().contains("limit=465"));
        } else {
            assert!(out.diagnostic_message().is_none());
        }
    }
}
