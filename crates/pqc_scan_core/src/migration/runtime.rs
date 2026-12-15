use super::{
    bounded, schema, target, Error, InputFormat, InputReference, ObservationFacts, RegistryFact,
    Result, SavedEvidence, SourceReference, Target,
};
use crate::{
    assessment::{AlgorithmAssessment, Purpose},
    target_policy::{ProbeHost, TargetRequest},
};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    net::{IpAddr, SocketAddr},
};

pub(super) fn project(
    value: Value,
    format: InputFormat,
    hash: String,
    knowledge: &super::knowledge::Evaluation<'_>,
) -> Result<SavedEvidence> {
    let project_targets = validate_saved_protocol(&value, format)?;
    let input = attempt_reference(&value, format, hash)?;
    let targets = project_targets(&value, &input, knowledge)?;
    Ok(SavedEvidence {
        knowledge: None,
        reprojection: None,
        inventory_bytes: None,
        input,
        targets,
        scan_references: Default::default(),
        collection_outcome: string(&value["outcome"])?.into(),
        origin: None,
    })
}

// Keep the schema and the mapper for each saved format together.
type ProjectTargets =
    fn(&Value, &InputReference, &super::knowledge::Evaluation<'_>) -> Result<Vec<Target>>;
fn validate_saved_protocol(value: &Value, format: InputFormat) -> Result<ProjectTargets> {
    use std::sync::OnceLock;
    static TLS: OnceLock<Result<jsonschema::Validator>> = OnceLock::new();
    static OFFERS: OnceLock<Result<jsonschema::Validator>> = OnceLock::new();
    static KEX: OnceLock<Result<jsonschema::Validator>> = OnceLock::new();
    let (body, cache, project) = match format {
        InputFormat::TlsV1 => (
            include_str!("../../../../schemas/probe-tls-v1.schema.json"),
            &TLS,
            tls as ProjectTargets,
        ),
        InputFormat::SshOffersV1 => (
            include_str!("../../../../schemas/probe-ssh-offers-v1.schema.json"),
            &OFFERS,
            offers as ProjectTargets,
        ),
        InputFormat::SshKexV1 => (
            include_str!("../../../../schemas/probe-ssh-kex-v1.schema.json"),
            &KEX,
            kex as ProjectTargets,
        ),
        _ => return Err(Error::UnsupportedFormat),
    };
    // Detect contradictory success before shape rejection for a fixed error code.
    contradiction_preflight(value, format)?;
    smaller_limits(value, format)?;
    schema(value, body, cache)?;
    Ok(project)
}

fn attempt_reference(value: &Value, format: InputFormat, hash: String) -> Result<InputReference> {
    validate_outcome(value)?;
    let collection_time = string(&value["generated_at"])?;
    bounded::collection_timestamp(collection_time)?;
    Ok(InputReference {
        format,
        sha256: hash,
        schema_version: 1,
        collection_time: collection_time.into(),
        run_id: None,
        attempt_id: Some(1),
        protocol: Some(string(&value["protocol"])?.into()),
    })
}

fn string(value: &Value) -> Result<&str> {
    value.as_str().ok_or(Error::InvalidInput)
}

fn smaller_limits(v: &Value, format: InputFormat) -> Result<()> {
    let limits: &[(&str, usize)] = if format == InputFormat::TlsV1 {
        &[
            ("/diagnostics", 32),
            ("/details/peer_certificates", 16),
            ("/details/client_profile/protocol_versions", 2),
            ("/details/client_profile/cipher_suites", 256),
            ("/details/client_profile/key_exchange_groups", 64),
        ]
    } else {
        &[("/diagnostics", 32)]
    };
    if limits.iter().any(|(path, limit)| {
        v.pointer(path)
            .and_then(Value::as_array)
            .is_some_and(|items| items.len() > *limit)
    }) {
        return Err(Error::ResourceLimit);
    }
    if format == InputFormat::SshOffersV1 {
        let lists = [
            &v["details"]["offers"],
            &v["details"]["client_profile"]["offers"],
        ]
        .into_iter()
        .filter_map(Value::as_object)
        .flat_map(serde_json::Map::values)
        .filter_map(Value::as_array);
        for list in lists {
            if list.len() > 256 || list.iter().filter_map(Value::as_str).any(|s| s.len() > 64) {
                return Err(Error::ResourceLimit);
            }
        }
    }
    Ok(())
}
fn contradiction_preflight(v: &Value, format: InputFormat) -> Result<()> {
    let d = &v["details"];
    let contradiction = match format {
        InputFormat::TlsV1 => tls_contradiction(v, d),
        InputFormat::SshKexV1 => ssh_contradiction(v, d),
        _ => false,
    };
    if contradiction {
        return Err(Error::ContradictorySavedFacts);
    }
    Ok(())
}

fn tls_contradiction(v: &Value, d: &Value) -> bool {
    (!d["negotiated"].is_null() || d["handshake_complete"] == true)
        && (v["outcome"] == "failed"
            || d["handshake_complete"] != true
            || d["verification"]["certificate_chain_and_name"] != "verified"
            || !matches!(
                d["handshake_kind"].as_str(),
                Some("full" | "full_with_hello_retry_request")
            ))
}

fn ssh_contradiction(v: &Value, d: &Value) -> bool {
    (!d["negotiated_kex"].is_null()
        || !d["host_signature"].is_null()
        || d["handshake_complete"] == true
        || d["host_identity_verified"] == true)
        && (incomplete_outcome(v, d) || d["host_authentication_pqc"] != false)
}

fn incomplete_outcome(v: &Value, d: &Value) -> bool {
    v["outcome"] != "completed"
        || d["handshake_complete"] != true
        || d["host_identity_verified"] != true
        || d["user_authentication_attempted"] != false
}

struct SavedEndpoint {
    answers: Vec<IpAddr>,
    port: u16,
    pinned: Option<SocketAddr>,
    peer: Option<SocketAddr>,
}

fn socket(v: &Value) -> Result<Option<SocketAddr>> {
    if v.is_null() {
        return Ok(None);
    }
    string(v)?
        .parse()
        .map(Some)
        .map_err(|_| Error::InvalidInput)
}

impl SavedEndpoint {
    fn from_attempt(v: &Value) -> Result<Self> {
        let t = &v["target"];
        let port = t["port"].as_u64().ok_or(Error::InvalidInput)? as u16;
        TargetRequest::new(string(&t["host"])?, port).map_err(|_| Error::InvalidInput)?;
        let answers = saved_addresses(t)?;
        if answers.len()
            > v["limits"]["max_dns_answers"]
                .as_u64()
                .ok_or(Error::InvalidInput)? as usize
        {
            return Err(Error::ContradictorySavedFacts);
        }
        Ok(Self {
            port,
            answers,
            pinned: socket(&t["pinned_address"])?,
            peer: socket(&t["connected_peer"])?,
        })
    }

    fn connected(&self, completed: bool) -> Result<bool> {
        if self
            .pinned
            .is_some_and(|p| p.port() != self.port || !self.answers.contains(&p.ip()))
            || self.peer.is_some_and(|p| Some(p) != self.pinned)
            || (completed && self.peer.is_none())
        {
            return Err(Error::ContradictorySavedFacts);
        }
        Ok(self.peer.is_some())
    }
}

fn validate_outcome(v: &Value) -> Result<()> {
    let endpoint = SavedEndpoint::from_attempt(v)?;
    let completed = v["outcome"] == "completed";
    let connected = endpoint.connected(completed)?;
    if completed != v["diagnostics"].as_array().is_some_and(Vec::is_empty) {
        return Err(Error::ContradictorySavedFacts);
    }
    for (traffic, cap) in [
        ("received_bytes", "max_received_bytes"),
        ("sent_bytes", "max_sent_bytes"),
    ] {
        let count = v["traffic"][traffic].as_u64().ok_or(Error::InvalidInput)?;
        let limit = v["limits"][cap].as_u64().ok_or(Error::InvalidInput)?;
        if count > limit || (count != 0 && !connected) {
            return Err(Error::ContradictorySavedFacts);
        }
    }
    Ok(())
}

fn saved_addresses(t: &Value) -> Result<Vec<IpAddr>> {
    Ok(if let Some(values) = t["resolved_addresses"].as_array() {
        values
            .iter()
            .map(|v| {
                string(v)?
                    .parse::<IpAddr>()
                    .map_err(|_| Error::InvalidInput)
            })
            .collect::<Result<Vec<_>>>()?
    } else {
        vec![]
    })
}

fn registry(
    v: &Value,
    namespace: &str,
    knowledge: &super::knowledge::Evaluation<'_>,
) -> Result<RegistryFact> {
    let id = v["id"]
        .as_u64()
        .filter(|n| *n <= 65535)
        .ok_or(Error::InvalidInput)? as u16;
    let name = string(&v["name"])?;
    Ok(RegistryFact {
        id,
        name: knowledge
            .registry_name(namespace, id as u64, name)?
            .unwrap_or_else(|| "unknown".into()),
    })
}
fn group(
    v: &Value,
    knowledge: &super::knowledge::Evaluation<'_>,
) -> Result<(RegistryFact, super::knowledge::ProtocolFacts)> {
    let id = v["id"]
        .as_u64()
        .filter(|n| *n <= 65535)
        .ok_or(Error::InvalidInput)?;
    let name = string(&v["name"])?;
    let expected = knowledge.registry_name("tls.group", id, name)?;
    let protocol = knowledge.protocol(&format!("tls.group:{id}"));
    Ok((
        RegistryFact {
            id: id as u16,
            name: expected.unwrap_or_else(|| "unknown".into()),
        },
        protocol,
    ))
}

fn tls(
    v: &Value,
    input: &InputReference,
    knowledge: &super::knowledge::Evaluation<'_>,
) -> Result<Vec<Target>> {
    let d = &v["details"];
    let profile = &d["client_profile"];
    validate_identity(&d["verification"])?;
    validate_profile(profile, knowledge)?;
    let (verified, observation) = handshake_status(v, d)?;
    let (reference, algorithm) = negotiated(d, verified, knowledge)?;
    let mut targets = vec![target(
        input,
        reference,
        algorithm,
        observation.clone(),
        "unknown",
        knowledge.source("F07"),
        true,
    )];
    for (index, cert) in certificate_chain(d)?.iter().enumerate() {
        let certificate = SavedCertificate::parse(cert, index)?;
        for (role, field) in [
            ("certificate_signature", "signature_oid"),
            ("certificate_subject_key", "public_key_oid"),
        ] {
            let reference = certificate.reference(role, field);
            let assessment = certificate.assess(field, knowledge)?;
            certificate_facts(
                input,
                knowledge,
                &observation,
                &mut targets,
                cert,
                assessment,
                reference,
            );
        }
    }
    Ok(targets)
}

fn validate_identity(verification: &Value) -> Result<()> {
    let identity = TargetRequest::new(string(&verification["verification_name"])?, 1)
        .map_err(|_| Error::InvalidInput)?;
    let normalized = crate::probe::host_name(identity.host());
    let expected_sni = if matches!(identity.host(), ProbeHost::Dns(_)) {
        Some(normalized.as_str())
    } else {
        None
    };
    if verification["verification_name"] != normalized
        || verification["sent_sni"].as_str() != expected_sni
    {
        return Err(Error::ContradictorySavedFacts);
    }
    if (verification["trust_source"] == "bundled_mozilla")
        != (verification["trust_bundle_version"] == "1.0.11")
    {
        return Err(Error::ContradictorySavedFacts);
    }

    Ok(())
}

fn validate_profile(profile: &Value, knowledge: &super::knowledge::Evaluation<'_>) -> Result<()> {
    for (field, namespace) in [
        ("protocol_versions", "tls.version"),
        ("cipher_suites", "tls.cipher_suite"),
    ] {
        for item in profile[field].as_array().ok_or(Error::InvalidInput)? {
            registry(item, namespace, knowledge)?;
        }
    }
    for item in profile["key_exchange_groups"]
        .as_array()
        .ok_or(Error::InvalidInput)?
    {
        group(item, knowledge)?;
    }
    Ok(())
}

fn handshake_status(v: &Value, d: &Value) -> Result<(bool, ObservationFacts)> {
    let verified = verified_handshake(v, d);
    if (d["handshake_complete"] == true
        || !d["negotiated"].is_null()
        || d["verification"]["certificate_chain_and_name"] == "verified")
        && !verified
    {
        return Err(Error::ContradictorySavedFacts);
    }
    if verified
        && v["diagnostics"]
            .as_array()
            .ok_or(Error::InvalidInput)?
            .iter()
            .any(|d| {
                !matches!(
                    d.as_str(),
                    Some(
                        "group_unavailable"
                            | "certificate_parse_incomplete"
                            | "certificate_collection_limit"
                    )
                )
            })
    {
        return Err(Error::ContradictorySavedFacts);
    }
    Ok((
        verified,
        negotiation_facts(v, "tls_saved_observation", verified)?,
    ))
}

fn negotiated(
    d: &Value,
    verified: bool,
    knowledge: &super::knowledge::Evaluation<'_>,
) -> Result<(SourceReference, AlgorithmAssessment)> {
    let mut reference = SourceReference {
        attempt_id: Some(1),
        role: "negotiated_key_establishment".into(),
        detail_path: Some("/details/negotiated/key_exchange_group".into()),
        ..Default::default()
    };
    let mut algorithm = AlgorithmAssessment::unknown();
    if verified {
        let n = &d["negotiated"];
        let version = registry(&n["version"], "tls.version", knowledge)?;
        let suite = registry(&n["cipher_suite"], "tls.cipher_suite", knowledge)?;
        validate_selection(n, &d["client_profile"], &version, &suite)?;
        reference.protocol_version = Some(version);
        reference.cipher_suite = Some(suite);
        if !n["key_exchange_group"].is_null() {
            selected_group(knowledge, &mut reference, &mut algorithm, n)?;
        } else if n["group_classification"] != "unknown" {
            return Err(Error::ContradictorySavedFacts);
        }
    }
    Ok((reference, algorithm))
}

fn validate_selection(
    n: &Value,
    profile: &Value,
    version: &RegistryFact,
    suite: &RegistryFact,
) -> Result<()> {
    // This is a saved-wire consistency check for the existing TLS1.2/1.3
    // collector, independent of whether algorithm knowledge is available.
    // Frozen v1 collector wire constraints remain input validation, even
    // when no KB assertion is admitted. This grants no algorithm facts.
    const V1_TLS12_ONLY_SUITES: &[u16] = &[0xc02b, 0xc02c, 0xc02f, 0xc030, 0xcca8, 0xcca9];
    if (version.id == 772 && V1_TLS12_ONLY_SUITES.contains(&suite.id))
        || (version.id == 771 && (4865..=4867).contains(&suite.id))
    {
        return Err(Error::ContradictorySavedFacts);
    }
    for (selected, offered) in [
        ("version", "protocol_versions"),
        ("cipher_suite", "cipher_suites"),
        ("key_exchange_group", "key_exchange_groups"),
    ] {
        if !n[selected].is_null()
            && !profile[offered]
                .as_array()
                .ok_or(Error::InvalidInput)?
                .contains(&n[selected])
        {
            return Err(Error::ContradictorySavedFacts);
        }
    }
    Ok(())
}

fn certificate_chain(d: &Value) -> Result<&[Value]> {
    let certificates = d["peer_certificates"]
        .as_array()
        .ok_or(Error::InvalidInput)?;
    let collection = &d["certificate_collection"];
    let count = certificates.len() as u64;
    let presented = &collection["presented_count"];
    let counts_match =
        collection["collected_count"] == count && presented.as_u64().is_none_or(|n| n >= count);
    let coherent = if collection["status"] == "complete" {
        presented == count
            && count > 0
            && certificates
                .iter()
                .all(|c| c["attribute_status"] == "complete")
    } else {
        collection["status"] != "not_available" || count == 0
    };
    (counts_match && coherent)
        .then_some(certificates.as_slice())
        .ok_or(Error::ContradictorySavedFacts)
}

struct SavedCertificate<'a> {
    cert: &'a Value,
    index: usize,
    start: Option<i64>,
    end: Option<i64>,
}

impl<'a> SavedCertificate<'a> {
    fn parse(cert: &'a Value, index: usize) -> Result<Self> {
        let timestamp = |value: &Value| {
            if value.is_null() {
                Ok(None)
            } else {
                value.as_i64().map(Some).ok_or(Error::InvalidInput)
            }
        };
        let start = timestamp(&cert["not_before_unix"])?;
        let end = timestamp(&cert["not_after_unix"])?;
        if !cert["key_bits"].is_null() && cert["key_bits"].as_u64().is_none() {
            return Err(Error::InvalidInput);
        }
        if start.zip(end).is_some_and(|(s, e)| s > e) || !attributes_match_status(cert) {
            return Err(Error::ContradictorySavedFacts);
        }
        Ok(Self {
            cert,
            index,
            start,
            end,
        })
    }

    fn reference(&self, role: &str, field: &str) -> SourceReference {
        let cert = self.cert;
        let i = self.index;
        SourceReference {
            attempt_id: Some(1),
            role: role.into(),
            detail_path: Some(format!("/details/peer_certificates/{i}/{field}")),
            certificate_sha256: cert["certificate_der_sha256"].as_str().map(str::to_owned),
            spki_sha256: cert["spki_sha256"].as_str().map(str::to_owned),
            not_before_unix: self.start,
            not_after_unix: self.end,
            ..Default::default()
        }
    }

    fn assess(
        &self,
        field: &str,
        knowledge: &super::knowledge::Evaluation<'_>,
    ) -> Result<AlgorithmAssessment> {
        let cert = self.cert;
        let mut parameters = BTreeMap::new();
        check_public_key_oid(cert, field, &mut parameters);
        let identifier = cert[field].as_str().unwrap_or("");
        if field == "signature_oid" {
            parameters.insert("observed_role".into(), "certificate_signature".into());
        }
        let mut a = knowledge.assess("oid", identifier, &parameters);
        if a.classical_concerns
            .iter()
            .any(|c| c == "contradictory_parameters")
        {
            return Err(Error::ContradictorySavedFacts);
        }
        if field == "signature_oid" && !matches!(a.purpose, Purpose::Signature | Purpose::Unknown) {
            a.classical_concerns
                .push("certificate_signature_purpose_mismatch".into());
        }
        if let Some(source) = knowledge.source("F08") {
            a.source_ids.push(source.into());
        }
        Ok(a)
    }
}

fn attributes_match_status(cert: &Value) -> bool {
    let required = [
        "signature_oid",
        "public_key_oid",
        "spki_sha256",
        "not_before_unix",
        "not_after_unix",
    ];
    match cert["attribute_status"].as_str() {
        Some("complete") => required.iter().all(|k| !cert[k].is_null()),
        Some("unsupported_or_malformed") => required
            .into_iter()
            .chain(["key_bits", "named_curve_oid"])
            .all(|k| cert[k].is_null()),
        _ => true,
    }
}

fn selected_group(
    knowledge: &super::knowledge::Evaluation<'_>,
    reference: &mut SourceReference,
    algorithm: &mut AlgorithmAssessment,
    n: &Value,
) -> Result<()> {
    let (
        fact,
        super::knowledge::ProtocolFacts {
            class,
            algorithm: a,
            allow_legacy_unknown,
        },
    ) = group(&n["key_exchange_group"], knowledge)?;
    let legacy_draft_unknown = allow_legacy_unknown && n["group_classification"] == "unknown";
    if class != "unknown" && n["group_classification"] != class && !legacy_draft_unknown {
        return Err(Error::ContradictorySavedFacts);
    }
    if reference
        .protocol_version
        .as_ref()
        .is_some_and(|v| v.id != 772)
        && class == "hybrid"
    {
        return Err(Error::ContradictorySavedFacts);
    }
    reference.key_exchange_group = Some(fact);
    *algorithm = a;
    Ok(())
}

fn negotiation_facts(v: &Value, method: &str, verified: bool) -> Result<ObservationFacts> {
    Ok(ObservationFacts {
        method: method.into(),
        assurance: if verified {
            "collector_reported_verified_session"
        } else {
            "unverified_or_incomplete"
        }
        .into(),
        usage: if verified { "negotiated" } else { "unknown" }.into(),
        collection_outcome: string(&v["outcome"])?.into(),
    })
}

fn certificate_facts(
    input: &InputReference,
    knowledge: &super::knowledge::Evaluation<'_>,
    observation: &ObservationFacts,
    targets: &mut Vec<Target>,
    cert: &Value,
    a: AlgorithmAssessment,
    reference: SourceReference,
) {
    let mut facts = observation.clone();
    facts.method = "certificate_parse".into();
    facts.assurance = if cert["attribute_status"] == "unsupported_or_malformed" {
        "unknown"
    } else {
        "parsed"
    }
    .into();
    facts.usage = "unknown".into();
    if cert["attribute_status"] != "complete" {
        facts.collection_outcome = "partial".into();
    }
    targets.push(target(
        input,
        reference,
        a,
        facts,
        "unknown",
        knowledge.source("F08"),
        true,
    ));
}

fn check_public_key_oid(cert: &Value, field: &str, parameters: &mut BTreeMap<String, String>) {
    if field == "public_key_oid" {
        if let Some(bits) = cert["key_bits"].as_u64() {
            parameters.insert("key_bits".into(), bits.to_string());
        }
        if let Some(curve) = cert["named_curve_oid"].as_str() {
            parameters.insert("named_curve_oid".into(), curve.into());
        }
    }
}

fn verified_handshake(v: &Value, d: &Value) -> bool {
    d["handshake_complete"] == true
        && d["verification"]["certificate_chain_and_name"] == "verified"
        && matches!(
            d["handshake_kind"].as_str(),
            Some("full" | "full_with_hello_retry_request")
        )
        && !d["negotiated"].is_null()
        && v["target"]["connected_peer"].is_string()
        && matches!(v["outcome"].as_str(), Some("completed" | "partial"))
}

fn offers(
    v: &Value,
    input: &InputReference,
    knowledge: &super::knowledge::Evaluation<'_>,
) -> Result<Vec<Target>> {
    let d = &v["details"];
    let present = !d["offers"].is_null();
    if present != (d["assurance"] == "unauthenticated_advertisement")
        || (present && v["target"]["connected_peer"].is_null())
    {
        return Err(Error::ContradictorySavedFacts);
    }
    let observation = ObservationFacts {
        method: "ssh_saved_offers".into(),
        assurance: if present {
            "unauthenticated_advertisement"
        } else {
            "unverified_or_incomplete"
        }
        .into(),
        usage: "unknown".into(),
        collection_outcome: string(&v["outcome"])?.into(),
    };
    let mut targets = vec![];
    if present {
        targets = advertised_targets(d, input, knowledge, &observation)?;
    }
    if targets.is_empty() {
        targets.push(target(
            input,
            SourceReference {
                attempt_id: Some(1),
                role: "reference-only".into(),
                detail_path: Some("/details/offers".into()),
                ..Default::default()
            },
            AlgorithmAssessment::unknown(),
            observation,
            "unknown",
            knowledge.source("F09"),
            true,
        ));
    }
    Ok(targets)
}

fn advertised_targets(
    d: &Value,
    input: &InputReference,
    knowledge: &super::knowledge::Evaluation<'_>,
    observation: &ObservationFacts,
) -> Result<Vec<Target>> {
    let mut targets = vec![];
    for (field, role, host) in [
        ("kex_algorithms", "advertised_key_establishment", false),
        (
            "server_host_key_algorithms",
            "advertised_host_signature",
            true,
        ),
    ] {
        for (i, name) in d["offers"][field]
            .as_array()
            .ok_or(Error::InvalidInput)?
            .iter()
            .enumerate()
        {
            let name = string(name)?;
            if knowledge.binding(&format!("ssh.marker:{name}")).is_some() {
                continue;
            }
            let reference = SourceReference {
                attempt_id: Some(1),
                role: role.into(),
                detail_path: Some(format!("/details/offers/{field}/{i}")),
                ..Default::default()
            };
            targets.push(target(
                input,
                reference,
                ssh(name, host, knowledge),
                observation.clone(),
                "unknown",
                knowledge.source("F09"),
                true,
            ));
        }
    }
    Ok(targets)
}

fn kex(
    v: &Value,
    input: &InputReference,
    knowledge: &super::knowledge::Evaluation<'_>,
) -> Result<Vec<Target>> {
    let completed = v["outcome"] == "completed";
    let observation = negotiation_facts(v, "ssh_saved_kex", completed)?;
    let mut targets = vec![];
    for (field, role, host) in [
        ("negotiated_kex", "negotiated_key_establishment", false),
        ("host_signature", "host_signature", true),
    ] {
        let a = if completed {
            ssh(string(&v["details"][field])?, host, knowledge)
        } else {
            AlgorithmAssessment::unknown()
        };
        let reference = SourceReference {
            attempt_id: Some(1),
            role: role.into(),
            detail_path: Some(format!("/details/{field}")),
            ..Default::default()
        };
        targets.push(target(
            input,
            reference,
            a,
            observation.clone(),
            "unknown",
            knowledge.source(if host { "F09" } else { "F10" }),
            true,
        ));
    }
    Ok(targets)
}

fn ssh(
    name: &str,
    host: bool,
    knowledge: &super::knowledge::Evaluation<'_>,
) -> AlgorithmAssessment {
    knowledge
        .protocol(&format!(
            "ssh.{}:{name}",
            if host { "host_signature" } else { "kex" }
        ))
        .algorithm
}
