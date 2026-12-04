//! Historical source descriptors and bundled-KB compatibility entry points.
use crate::assessment::{assess_algorithm, AlgorithmAssessment};
use serde::Serialize;
use std::collections::BTreeMap;

pub const CATALOG_ID: &str = "migration-facts-v1";
pub const CATALOG_VERSION: &str = "1.0.0";

#[derive(Debug, Clone, Serialize)]
pub struct TechnicalSource {
    pub id: &'static str,
    pub edition: &'static str,
    pub clause: &'static str,
    pub uri: &'static str,
    pub scope_limit: &'static str,
}
pub fn source(id: &str) -> Option<TechnicalSource> {
    if let Some(source) = local_source(id) {
        return Some(source);
    }
    let kb = pqc_scan_knowledge::bundled();
    if let Some(p) = kb.legacy_source_projection(id, &kb.manifest().reference_date) {
        return Some(TechnicalSource {
            id: p.id,
            edition: p.edition,
            clause: p.clause,
            uri: p.uri,
            scope_limit: p.scope_limit,
        });
    }
    let record = kb.verified(id)?;
    let pqc_scan_knowledge::Body::Source {
        edition,
        document,
        uri,
        ..
    } = &record.body
    else {
        return None;
    };
    Some(TechnicalSource {
        id: &record.id,
        edition,
        clause: document,
        uri,
        scope_limit:
            "Scoped knowledge record evidence; not deployment or cryptographic verification",
    })
}

pub(super) fn local_source(id: &str) -> Option<TechnicalSource> {
    let (id, edition, clause, uri, scope_limit) = match id {
        "LOCAL026" => (
            "LOCAL026",
            "local-assessment-1",
            "finite vocabulary and evidence limits",
            "docs/architecture/LOCAL-ASSESSMENT-V1.md",
            "advisory facts; no deployment or cryptographic verification",
        ),
        "F12" => (
            "F12",
            "task066 adopted contract 2026-11-18",
            "technical dispatch and ingestion invariants; FACT-SOURCE-MAPPING F12",
            "docs/architecture/MIGRATION-ASSESSMENT-V1.md",
            "saved claims preserve assurance; digest does not attest collector truth",
        ),
        "F13" => (
            "F13",
            "task066 adopted time contract 2026-11-18",
            "time and policy semantics; FACT-SOURCE-MAPPING F13",
            "docs/architecture/MIGRATION-ASSESSMENT-V1.md",
            "scoped declared lifetimes/deadlines; no quantum forecast or universal deadline",
        ),
        "F14" => (
            "F14",
            "migration-decision-v1 1.0.0; adopted 2026-11-18",
            "P1-P8; readiness and action precedence",
            "docs/architecture/MIGRATION-ASSESSMENT-V1.md",
            "local advisory policy; conformance is not practitioner usefulness",
        ),
        _ => return None,
    };
    Some(TechnicalSource {
        id,
        edition,
        clause,
        uri,
        scope_limit,
    })
}

/// Use the fixed bundled KB; unavailable facts remain unknown.
pub fn assess_primitive(
    identifier: &str,
    parameters: &BTreeMap<String, String>,
) -> AlgorithmAssessment {
    assess_algorithm(identifier, parameters)
}
