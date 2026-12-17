//! Static, self-contained graph. Render only validated document data.
use crate::ReportLanguage;
use pqc_scan_core::assessment::{Purpose, QuantumExposure};
use pqc_scan_core::crypto_graph::Document;
use pqc_scan_knowledge::{Body, KnowledgeSnapshot, Resolution};
use std::collections::{BTreeMap, BTreeSet};

pub const JSON: &str = "crypto-graph.v1.json";
pub const HTML: &str = "crypto-graph.html";

pub fn artifacts(
    graph: &Document,
    language: ReportLanguage,
) -> anyhow::Result<[(&'static str, Vec<u8>); 2]> {
    scan_artifacts(graph, language, false)
}

pub fn scan_artifacts(
    graph: &Document,
    language: ReportLanguage,
    with_report: bool,
) -> anyhow::Result<[(&'static str, Vec<u8>); 2]> {
    let kb = pqc_scan_knowledge::bundled();
    artifacts_with_knowledge(
        graph,
        language,
        with_report,
        kb,
        &kb.manifest().reference_date,
    )
}

pub fn artifacts_with_knowledge(
    graph: &Document,
    language: ReportLanguage,
    with_report: bool,
    kb: &KnowledgeSnapshot,
    date: &str,
) -> anyhow::Result<[(&'static str, Vec<u8>); 2]> {
    let json = graph.bytes()?;
    let mut hints = graph.inventory_hints();
    let mut guide = BTreeMap::new();
    for label in graph.scheme_labels() {
        if guide.len() == 512 && !guide.contains_key(label) {
            hints["guideLimited"] = true.into();
            break;
        }
        guide
            .entry(label)
            .or_insert_with(|| guidance(kb, label, date));
    }
    hints["guide"] = serde_json::to_value(guide)?;
    hints["date"] = date.into();
    let lang = if language == ReportLanguage::Ja {
        "ja"
    } else {
        "en"
    };
    // Substitute the untrusted data last. A literal '<' can end a script element.
    let embedded = format!(
        r#"{}</script><script id="hints" type="application/json">{}"#,
        std::str::from_utf8(&json)?.replace('<', r"\u003c"),
        hints.to_string().replace('<', r"\u003c")
    );
    let html = include_str!("crypto_graph.html")
        .replace("@LANG@", lang)
        .replace(
            "@REPORT@",
            if with_report {
                r#"<a id="scanReport" href="report.html"></a>"#
            } else {
                ""
            },
        )
        .replace("@THEME@", include_str!("theme-init.js"))
        .replace("@STYLE@", include_str!("crypto_graph.css"))
        .replace("@SCRIPT@", include_str!("crypto_graph.js"))
        .replace("@DATA@", &embedded);
    Ok([(JSON, json), (HTML, html.into_bytes())])
}

// Project only verified named identities. Display families never substitute
// for exact knowledge matches, and a key type does not determine its use.
fn guidance(kb: &KnowledgeSnapshot, label: &str, date: &str) -> serde_json::Value {
    let id = match label {
        "RSASSA-PSS" => "RSA-PSS",
        "SHA256withRSA" => "RSA-SHA256",
        "SHA384withRSA" => "RSA-SHA384",
        "SHA512withRSA" => "RSA-SHA512",
        "sha1" | "SHA1" => "SHA-1",
        "sha256" | "SHA256" => "SHA-256",
        "sha384" | "SHA384" => "SHA-384",
        "sha512" | "SHA512" => "SHA-512",
        other => other,
    };
    let Resolution::Known(record) = kb.identify_at("named", id, date) else {
        return serde_json::Value::Null;
    };
    let a = pqc_scan_core::knowledge::assess_algorithm_with_knowledge(
        kb,
        "named",
        id,
        &Default::default(),
        date,
    );
    let purpose = if matches!(id, "RSA" | "EC") {
        Purpose::Unknown
    } else {
        a.purpose
    };
    let mut candidates = BTreeSet::new();
    let usage = match purpose {
        Purpose::Signature => Some("signature"),
        Purpose::KeyEstablishment => Some("key_establishment"),
        _ => None,
    };
    if let (QuantumExposure::Vulnerable, Some(usage)) = (a.quantum, usage) {
        if let Resolution::Known(records) =
            kb.migrations(&record.id, usage, &Default::default(), date)
        {
            for migration in records {
                let Body::Migration { candidate_refs, .. } = &migration.body else {
                    continue;
                };
                for candidate in candidate_refs {
                    let Some(target) = kb.verified_at(candidate, date) else {
                        continue;
                    };
                    let Body::Algorithm { name, .. } = &target.body else {
                        continue;
                    };
                    if matches!(
                        (purpose, candidate.as_str(), name.as_str()),
                        (Purpose::Signature, "alg:ml-dsa", "ML-DSA")
                            | (Purpose::Signature, "alg:slh-dsa", "SLH-DSA")
                            | (Purpose::KeyEstablishment, "alg:ml-kem", "ML-KEM")
                    ) {
                        candidates.insert(name);
                    }
                }
            }
        }
    }
    serde_json::json!({"risk":a.quantum,"purpose":purpose,"candidates":candidates})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_kb_identity_and_use_constrain_guidance() {
        let kb = pqc_scan_knowledge::bundled();
        let at = |id| guidance(kb, id, &kb.manifest().reference_date);
        for label in ["RSA", "EC"] {
            assert_eq!(at(label)["risk"], "vulnerable");
            assert_eq!(at(label)["purpose"], "unknown");
            assert_eq!(at(label)["candidates"], serde_json::json!([]));
        }
        for label in ["RSASSA-PSS", "RS256"] {
            assert_eq!(
                at(label)["candidates"],
                serde_json::json!(["ML-DSA", "SLH-DSA"])
            );
        }
        assert_eq!(at("ECDH")["candidates"], serde_json::json!(["ML-KEM"]));
        assert!(at("RSA-custom").is_null());
    }
}
