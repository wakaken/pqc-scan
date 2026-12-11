use pqc_scan_core::probe::{
    ProbeDiagnostic, ProbeOutcome, ProbeProtocol, ProbeReport, ProbeTarget,
};
use pqc_scan_core::target_policy::ProbeLimits;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SshOffers {
    pub kex_algorithms: Vec<String>,
    pub server_host_key_algorithms: Vec<String>,
    pub encryption_algorithms_client_to_server: Vec<String>,
    pub encryption_algorithms_server_to_client: Vec<String>,
    pub mac_algorithms_client_to_server: Vec<String>,
    pub mac_algorithms_server_to_client: Vec<String>,
    pub compression_algorithms_client_to_server: Vec<String>,
    pub compression_algorithms_server_to_client: Vec<String>,
    pub languages_client_to_server: Vec<String>,
    pub languages_server_to_client: Vec<String>,
}
impl SshOffers {
    pub(crate) fn lists(&self) -> [&[String]; 10] {
        [
            &self.kex_algorithms,
            &self.server_host_key_algorithms,
            &self.encryption_algorithms_client_to_server,
            &self.encryption_algorithms_server_to_client,
            &self.mac_algorithms_client_to_server,
            &self.mac_algorithms_server_to_client,
            &self.compression_algorithms_client_to_server,
            &self.compression_algorithms_server_to_client,
            &self.languages_client_to_server,
            &self.languages_server_to_client,
        ]
    }
    pub fn extension_markers(&self) -> Vec<String> {
        self.kex_algorithms
            .iter()
            .filter(|name| is_marker_with_knowledge(name, pqc_scan_knowledge::bundled()))
            .cloned()
            .collect()
    }
    pub fn kex_candidates(&self) -> Vec<AlgorithmCandidate> {
        self.kex_algorithms
            .iter()
            .filter(|name| !is_marker_with_knowledge(name, pqc_scan_knowledge::bundled()))
            .map(|name| classify(name, false))
            .collect()
    }
    pub fn host_key_candidates(&self) -> Vec<AlgorithmCandidate> {
        self.server_host_key_algorithms
            .iter()
            .map(|name| classify(name, true))
            .collect()
    }
}
fn is_marker_with_knowledge(name: &str, kb: &pqc_scan_knowledge::KnowledgeSnapshot) -> bool {
    kb.detection("saved-protocol.v1", &format!("ssh.marker:{name}"))
        .is_some()
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AlgorithmCandidate {
    pub name: String,
    pub construction: &'static str,
    pub namespace: &'static str,
    pub provenance: &'static str,
    pub reference: Option<&'static str>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KnowledgeAlgorithmCandidate<'a> {
    pub name: String,
    pub construction: &'a str,
    pub namespace: &'static str,
    pub provenance: &'a str,
    pub reference: Option<&'a str>,
}
fn classify_with_knowledge<'a>(
    name: &str,
    host_key: bool,
    kb: &'a pqc_scan_knowledge::KnowledgeSnapshot,
) -> KnowledgeAlgorithmCandidate<'a> {
    let metadata = kb.protocol_identity(
        if host_key {
            "ssh.host_signature"
        } else {
            "ssh.kex"
        },
        name,
        None,
        &kb.manifest().reference_date,
    );
    KnowledgeAlgorithmCandidate {
        name: name.into(),
        construction: metadata
            .as_ref()
            .map(|m| m.classification)
            .unwrap_or("unknown"),
        namespace: if name.contains('@') {
            "vendor_namespaced"
        } else {
            "unqualified"
        },
        provenance: metadata.as_ref().map(|m| m.provenance).unwrap_or("unknown"),
        reference: metadata.as_ref().and_then(|m| m.reference),
    }
}
fn classify(name: &str, host_key: bool) -> AlgorithmCandidate {
    let c = classify_with_knowledge(name, host_key, pqc_scan_knowledge::bundled());
    AlgorithmCandidate {
        name: c.name,
        construction: c.construction,
        namespace: c.namespace,
        provenance: c.provenance,
        reference: c.reference,
    }
}
impl SshOffers {
    pub fn extension_markers_with_knowledge(
        &self,
        kb: &pqc_scan_knowledge::KnowledgeSnapshot,
    ) -> Vec<String> {
        self.kex_algorithms
            .iter()
            .filter(|name| is_marker_with_knowledge(name, kb))
            .cloned()
            .collect()
    }
    pub fn kex_candidates_with_knowledge<'a>(
        &self,
        kb: &'a pqc_scan_knowledge::KnowledgeSnapshot,
    ) -> Vec<KnowledgeAlgorithmCandidate<'a>> {
        self.kex_algorithms
            .iter()
            .filter(|name| !is_marker_with_knowledge(name, kb))
            .map(|name| classify_with_knowledge(name, false, kb))
            .collect()
    }
    pub fn host_key_candidates_with_knowledge<'a>(
        &self,
        kb: &'a pqc_scan_knowledge::KnowledgeSnapshot,
    ) -> Vec<KnowledgeAlgorithmCandidate<'a>> {
        self.server_host_key_algorithms
            .iter()
            .map(|name| classify_with_knowledge(name, true, kb))
            .collect()
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct SshClientProfile {
    pub identification: String,
    pub purpose: &'static str,
    pub offers: SshOffers,
    pub first_kex_packet_follows: bool,
    pub reserved: u32,
}
#[derive(Debug, Clone, Serialize)]
pub struct SshObservation {
    pub client_profile: SshClientProfile,
    pub assurance: &'static str,
    pub server_identification: Option<String>,
    pub offers: Option<SshOffers>,
    pub first_kex_packet_follows: Option<bool>,
    pub kex_candidates: Vec<AlgorithmCandidate>,
    pub host_key_candidates: Vec<AlgorithmCandidate>,
    pub extension_markers: Vec<String>,
    pub pre_identification_lines: usize,
    pub early_messages: usize,
}
/// Immutable selected metadata view with the same serialized v1 details shape.
#[derive(Debug, Clone)]
pub struct SelectedSshObservation {
    observation: SshObservation,
    knowledge: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
}
impl SshObservation {
    pub fn with_knowledge(
        self,
        knowledge: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
    ) -> SelectedSshObservation {
        SelectedSshObservation {
            observation: self,
            knowledge,
        }
    }
}
impl SelectedSshObservation {
    pub fn knowledge_record_ids(&self) -> std::collections::BTreeSet<String> {
        let mut ids = std::collections::BTreeSet::new();
        if let Some(offers) = &self.observation.offers {
            let kb = &self.knowledge;
            for (ns, names) in [
                ("ssh.kex", &offers.kex_algorithms),
                ("ssh.host_signature", &offers.server_host_key_algorithms),
            ] {
                for name in names {
                    if let Some(record) = (ns == "ssh.kex")
                        .then(|| kb.detection("saved-protocol.v1", &format!("ssh.marker:{name}")))
                        .flatten()
                    {
                        ids.insert(record.id.clone());
                    }
                    if let Some(m) =
                        kb.protocol_identity(ns, name, None, &kb.manifest().reference_date)
                    {
                        ids.extend(m.consulted.into_iter().map(|r| r.id.clone()));
                    }
                }
            }
        }
        ids
    }
}
impl Serialize for SelectedSshObservation {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let d = &self.observation;
        let mut out = serializer.serialize_struct("SshObservation", 10)?;
        out.serialize_field("client_profile", &d.client_profile)?;
        out.serialize_field("assurance", &d.assurance)?;
        out.serialize_field("server_identification", &d.server_identification)?;
        out.serialize_field("offers", &d.offers)?;
        out.serialize_field("first_kex_packet_follows", &d.first_kex_packet_follows)?;
        out.serialize_field(
            "kex_candidates",
            &d.offers
                .as_ref()
                .map(|o| o.kex_candidates_with_knowledge(&self.knowledge))
                .unwrap_or_default(),
        )?;
        out.serialize_field(
            "host_key_candidates",
            &d.offers
                .as_ref()
                .map(|o| o.host_key_candidates_with_knowledge(&self.knowledge))
                .unwrap_or_default(),
        )?;
        out.serialize_field(
            "extension_markers",
            &d.offers
                .as_ref()
                .map(|o| o.extension_markers_with_knowledge(&self.knowledge))
                .unwrap_or_default(),
        )?;
        out.serialize_field("pre_identification_lines", &d.pre_identification_lines)?;
        out.serialize_field("early_messages", &d.early_messages)?;
        out.end()
    }
}
#[derive(Debug, Clone)]
pub struct SshProbe {
    pub(crate) profile: SshClientProfile,
}
impl Default for SshProbe {
    fn default() -> Self {
        Self::new()
    }
}
impl SshProbe {
    pub fn new() -> Self {
        let names = |values: &[&str]| values.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let ciphers = names(&[
            "chacha20-poly1305@openssh.com",
            "aes256-gcm@openssh.com",
            "aes128-gcm@openssh.com",
            "aes256-ctr",
            "aes128-ctr",
        ]);
        let macs = names(&[
            "hmac-sha2-256-etm@openssh.com",
            "hmac-sha2-512-etm@openssh.com",
            "hmac-sha2-256",
        ]);
        Self {
            profile: SshClientProfile {
                identification: format!("SSH-2.0-pqc_scan_{}", env!("CARGO_PKG_VERSION")),
                purpose: "diagnostic_proposal_only",
                offers: SshOffers {
                    kex_algorithms: names(&[
                        "mlkem768x25519-sha256",
                        "sntrup761x25519-sha512",
                        "sntrup761x25519-sha512@openssh.com",
                        "curve25519-sha256",
                        "curve25519-sha256@libssh.org",
                    ]),
                    server_host_key_algorithms: names(&[
                        "ssh-ed25519",
                        "ecdsa-sha2-nistp256",
                        "rsa-sha2-512",
                        "rsa-sha2-256",
                    ]),
                    encryption_algorithms_client_to_server: ciphers.clone(),
                    encryption_algorithms_server_to_client: ciphers,
                    mac_algorithms_client_to_server: macs.clone(),
                    mac_algorithms_server_to_client: macs,
                    compression_algorithms_client_to_server: names(&["none"]),
                    compression_algorithms_server_to_client: names(&["none"]),
                    languages_client_to_server: vec![],
                    languages_server_to_client: vec![],
                },
                first_kex_packet_follows: false,
                reserved: 0,
            },
        }
    }
    pub fn profile(&self) -> &SshClientProfile {
        &self.profile
    }
    pub fn failed(
        &self,
        target: ProbeTarget,
        limits: &ProbeLimits,
        diagnostic: ProbeDiagnostic,
    ) -> ProbeReport<SshObservation> {
        let mut report = ProbeReport::new(
            ProbeProtocol::SshOffers,
            target,
            limits,
            SshObservation {
                client_profile: self.profile.clone(),
                assurance: "not_observed",
                server_identification: None,
                offers: None,
                first_kex_packet_follows: None,
                kex_candidates: vec![],
                host_key_candidates: vec![],
                extension_markers: vec![],
                pre_identification_lines: 0,
                early_messages: 0,
            },
        );
        report.set_outcome(ProbeOutcome::Failed, vec![diagnostic]);
        report
    }
}
