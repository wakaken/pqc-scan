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
    if let Some(record) = pqc_scan_knowledge::bundled().verified(id) {
        if let pqc_scan_knowledge::Body::Source {
            edition,
            document,
            uri,
            ..
        } = &record.body
        {
            return Some(TechnicalSource {
                id: &record.id,
                edition,
                clause: document,
                uri,
                scope_limit:
                    "Scoped knowledge record evidence; not deployment or cryptographic verification",
            });
        }
    }
    let (id, edition, clause, uri, scope_limit) = match id {
        "LOCAL026" => ("LOCAL026", "local-assessment-1", "finite vocabulary and evidence limits", "docs/architecture/LOCAL-ASSESSMENT-V1.md", "advisory facts; no deployment or cryptographic verification"),
        "S203" => ("S203", "FIPS203 Final 2024-08-13", "1.1; 3.1; 7; 8 Table2", "https://csrc.nist.gov/pubs/fips/203/final", "KEM parameter names/purpose only"),
        "S204" => ("S204", "FIPS204 Final 2024-08-13", "1.1; 4 Table1", "https://csrc.nist.gov/pubs/fips/204/final", "pure signature names/purpose; no prehash equivalence"),
        "S205" => ("S205", "FIPS205 Final 2024-08-13", "10.2.1; 10.2.2; 11 Table2", "https://csrc.nist.gov/pubs/fips/205/final", "exact pure signature names/purpose only"),
        "CSOR" => ("CSOR", "task056 pinned CSOR snapshot", "pure PQC OID namespaces", "https://csrc.nist.gov/projects/computer-security-objects-register/algorithm-registration", "OID identity is not parameter-encoding validation"),
        "S131A2" => ("S131A2", "SP800-131A Rev2 2019", "3; 5; 6", "https://csrc.nist.gov/pubs/sp/800/131/a/r2/final", "local reference thresholds; not current legal compliance"),
        "NIST-PQ-FAQ" => ("NIST-PQ-FAQ", "task056 pinned FAQ snapshot", "quantum public-key and generic-search models", "https://csrc.nist.gov/projects/post-quantum-cryptography/faqs", "not quantum arrival, probability or operational security bits"),
        "BHT1997" => ("BHT1997", "1997", "ideal quantum collision-query model", "https://arxiv.org/abs/quant-ph/9705002", "oracle queries only; circuit and memory cost excluded"),
        "R6151" => ("R6151", "RFC6151 2011", "2", "https://www.rfc-editor.org/rfc/rfc6151.html", "MD5 collision-sensitive use; not every hash use"),
        "R4055" => ("R4055", "RFC4055 2005", "1.2; 3", "https://www.rfc-editor.org/rfc/rfc4055.html", "PSS is signature-only; saved attributes do not verify parameters"),
        "F06" => ("F06", "RFC10024 August2026; RFC9954 July2026", "10024:4.1-4.3,7.1-7.4; 9954:3.1-3.3,6", "https://www.rfc-editor.org/rfc/rfc10024.html", "specified components/combiner; implementation unverified; obsolete Kyber IDs are separate"),
        "F07" => ("F07", "RFC9846 July2026", "4.2; 4.3.7; 4.3.8; 4.5.1-4.5.3", "https://www.rfc-editor.org/rfc/rfc9846.html", "collector-reported full session only; suite is not KEX; CertificateVerify scheme absent"),
        "F08" => ("F08", "RFC5280 2008; RFC4055 2005", "5280:4.1.1.2,4.1.2.5,4.1.2.7; 4055:1.2,3", "https://www.rfc-editor.org/rfc/rfc5280.html", "parsed subject/signature/time facts; no offline trust, revocation or encoding re-verification"),
        "F09" => ("F09", "RFC4253 2006", "7.1", "https://www.rfc-editor.org/rfc/rfc4253.html", "ordered unauthenticated offers; markers are not algorithms"),
        "F10" => ("F10", "RFC10042 August2026", "2.3.1-2.3.3; 2.4; 2.5; 5", "https://www.rfc-editor.org/rfc/rfc10042.html", "specified hybrid SSH KEX, not user authentication or verified combiner implementation"),
        "R8731" => ("R8731", "RFC8731 2020", "3; 4", "https://www.rfc-editor.org/rfc/rfc8731.html", "SSH curve25519/448 key establishment only"),
        "R8332" => ("R8332", "RFC8332 2018", "3", "https://www.rfc-editor.org/rfc/rfc8332.html", "RSA host signatures; no selected key size inference"),
        "F12" => ("F12", "task066 adopted contract 2026-11-18", "technical dispatch and ingestion invariants; FACT-SOURCE-MAPPING F12", "docs/architecture/MIGRATION-ASSESSMENT-V1.md", "saved claims preserve assurance; digest does not attest collector truth"),
        "F13" => ("F13", "task066 adopted time contract 2026-11-18", "time and policy semantics; FACT-SOURCE-MAPPING F13", "docs/architecture/MIGRATION-ASSESSMENT-V1.md", "scoped declared lifetimes/deadlines; no quantum forecast or universal deadline"),
        "F14" => ("F14", "migration-decision-v1 1.0.0; adopted 2026-11-18", "P1-P8; readiness and action precedence", "docs/architecture/MIGRATION-ASSESSMENT-V1.md", "local advisory policy; conformance is not practitioner usefulness"),
        "R8725" => ("R8725", "RFC8725 2020", "3.1; 3.3; 3.4; 3.8", "https://www.rfc-editor.org/rfc/rfc8725.html", "JWT algorithm, input and key binding prerequisites; no invented PQC JOSE identifier"),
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
