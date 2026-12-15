use std::fmt;

use super::knowledge::DerKnowledge;

use pqc_scan_core::DetectorStatus;
use sha2::{Digest, Sha256};
use x509_parser::asn1_rs::{Any, Class, FromDer, Tag};
use x509_parser::der_parser::der::{parse_der_integer, parse_der_sequence_defined_g};
use x509_parser::der_parser::error::{BerError, BerResult};
use x509_parser::prelude::{SubjectPublicKeyInfo, X509Certificate};

/// Public facts only. No raw key/parameter bytes, names or private material.
#[derive(Debug, Clone)]
pub struct PublicKeyAttributes {
    pub algorithm_oid: String,
    pub algorithm: String,
    /// RSA modulus bits or known EC field bits; never encoded size/security strength.
    pub key_bits: Option<usize>,
    pub key_size_kind: &'static str,
    pub named_curve_oid: Option<String>,
    pub named_curve: Option<&'static str>,
    pub parameters_kind: &'static str,
    pub parameters_oid: Option<String>,
    /// Digest of parameter content, excluding its ASN.1 tag/length.
    pub parameters_content_sha256: Option<String>,
    pub encoded_bytes: usize,
    pub spki_der_bytes: usize,
    pub spki_sha256: String,
    /// Completeness of supported attribute extraction, not cryptographic validation.
    pub status: DetectorStatus,
}

#[derive(Debug, Clone)]
pub struct CertificateAttributes {
    pub signature_oid: String,
    pub signature_algorithm: String,
    pub public_key: PublicKeyAttributes,
    pub certificate_der_bytes: usize,
    pub certificate_sha256: String,
    pub not_before_unix: i64,
    pub not_after_unix: i64,
    /// Existing representation retained for legacy certificate rule inputs.
    pub expires_at: String,
    pub status: DetectorStatus,
}

/// Fixed safe error: never includes input bytes or upstream parser diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicDerParseError;

impl fmt::Display for PublicDerParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Public DER object could not be parsed completely.")
    }
}

impl std::error::Error for PublicDerParseError {}

/// Parse exactly one certificate. Does not verify its signature or trust chain.
pub fn parse_certificate_der(der: &[u8]) -> Result<CertificateAttributes, PublicDerParseError> {
    let mut out = parse_certificate_der_with_knowledge(der, pqc_scan_knowledge::bundled())?;
    out.public_key.named_curve = out
        .public_key
        .named_curve_oid
        .as_deref()
        .and_then(bundled_curve_name);
    Ok(out)
}

pub fn parse_certificate_der_with_knowledge(
    der: &[u8],
    knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
) -> Result<CertificateAttributes, PublicDerParseError> {
    parse_certificate_der_with_knowledge_traced(der, knowledge).0
}

/// Includes every consulted descriptor/claim even when public parsing is incomplete.
pub fn parse_certificate_der_with_knowledge_traced(
    der: &[u8],
    knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
) -> (
    Result<CertificateAttributes, PublicDerParseError>,
    std::collections::BTreeSet<String>,
) {
    let selected = DerKnowledge::new(knowledge);
    let result = parse_certificate_der_in(der, Some(&selected));
    (result, selected.into_consulted())
}

pub(super) fn parse_certificate_der_in(
    der: &[u8],
    knowledge: Option<&DerKnowledge<'_>>,
) -> Result<CertificateAttributes, PublicDerParseError> {
    let (rest, cert) = x509_parser::parse_x509_certificate(der).map_err(|_| PublicDerParseError)?;
    if !rest.is_empty() {
        return Err(PublicDerParseError);
    }
    certificate_attributes(&cert, der, knowledge)
}

/// Parse exactly one SubjectPublicKeyInfo, not PKCS#1/private-key/container DER.
/// Attribute status must be checked: a parsed OID does not validate key material.
pub fn parse_public_key_der(der: &[u8]) -> Result<PublicKeyAttributes, PublicDerParseError> {
    let mut out = parse_public_key_der_with_knowledge(der, pqc_scan_knowledge::bundled())?;
    out.named_curve = out.named_curve_oid.as_deref().and_then(bundled_curve_name);
    Ok(out)
}

pub fn parse_public_key_der_with_knowledge(
    der: &[u8],
    knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
) -> Result<PublicKeyAttributes, PublicDerParseError> {
    parse_public_key_der_in(der, Some(&DerKnowledge::new(knowledge)))
}

fn parse_public_key_der_in(
    der: &[u8],
    knowledge: Option<&DerKnowledge<'_>>,
) -> Result<PublicKeyAttributes, PublicDerParseError> {
    validate_spki_layout(der)?;
    let (rest, spki) = SubjectPublicKeyInfo::from_der(der).map_err(|_| PublicDerParseError)?;
    if !rest.is_empty() || spki.raw != der {
        return Err(PublicDerParseError);
    }
    Ok(public_key_attributes(&spki, knowledge))
}

pub(super) fn certificate_attributes(
    cert: &X509Certificate<'_>,
    der: &[u8],
    knowledge: Option<&DerKnowledge<'_>>,
) -> Result<CertificateAttributes, PublicDerParseError> {
    let bundled;
    let knowledge = match knowledge {
        Some(selected) => selected,
        None => {
            bundled = DerKnowledge::new(pqc_scan_knowledge::bundled());
            &bundled
        }
    };
    let spki_der = validate_certificate_layout(der)?;
    if cert.public_key().raw != spki_der {
        return Err(PublicDerParseError);
    }
    let signature_oid = cert.signature_algorithm.algorithm.to_id_string();
    let public_key = public_key_attributes(cert.public_key(), Some(knowledge));
    let signature_complete = signature_shape(
        knowledge,
        &signature_oid,
        cert.signature_algorithm.parameters.as_ref(),
        cert.signature_value.data.len(),
    );
    let status = if public_key.status != DetectorStatus::Complete
        || cert.signature_algorithm != cert.tbs_certificate.signature
        || cert.signature_value.unused_bits != 0
        || !signature_complete
    {
        DetectorStatus::Partial
    } else {
        DetectorStatus::Complete
    };
    Ok(CertificateAttributes {
        signature_algorithm: knowledge
            .name("signature", &signature_oid)
            .unwrap_or_else(|| signature_oid.clone()),
        signature_oid,
        public_key,
        certificate_der_bytes: der.len(),
        certificate_sha256: fingerprint(der),
        not_before_unix: cert.validity().not_before.timestamp(),
        not_after_unix: cert.validity().not_after.timestamp(),
        expires_at: format!("{:?}", cert.validity().not_after),
        status,
    })
}

// The pinned x509/DER container parser discards inner remainders. Check the
// bounded, expected envelope fields using its existing shallow ASN.1 decoder;
// otherwise an ignored field can also shorten SPKI::raw and its fingerprint.
fn sequence_fields(der: &[u8], max: usize) -> Result<Vec<&[u8]>, PublicDerParseError> {
    let (rest, sequence) = Any::from_der(der).map_err(|_| PublicDerParseError)?;
    if !rest.is_empty()
        || sequence.class() != Class::Universal
        || sequence.tag() != Tag::Sequence
        || !sequence.header.is_constructed()
    {
        return Err(PublicDerParseError);
    }
    let mut fields = Vec::new();
    let mut input = sequence.as_bytes();
    while !input.is_empty() {
        if fields.len() == max {
            return Err(PublicDerParseError);
        }
        let (rest, _) = Any::from_der(input).map_err(|_| PublicDerParseError)?;
        fields.push(&input[..input.len() - rest.len()]);
        input = rest;
    }
    Ok(fields)
}

fn validate_algorithm_identifier(der: &[u8]) -> Result<(), PublicDerParseError> {
    let fields = sequence_fields(der, 2)?;
    let first = fields.first().ok_or(PublicDerParseError)?;
    let (_, oid) = Any::from_der(first).map_err(|_| PublicDerParseError)?;
    oid.as_oid().map_err(|_| PublicDerParseError)?;
    Ok(())
}

fn validate_spki_layout(der: &[u8]) -> Result<(), PublicDerParseError> {
    let fields = sequence_fields(der, 2)?;
    if fields.len() != 2 {
        return Err(PublicDerParseError);
    }
    validate_algorithm_identifier(fields[0])
}

fn validate_certificate_layout(der: &[u8]) -> Result<&[u8], PublicDerParseError> {
    let certificate = sequence_fields(der, 3)?;
    if certificate.len() != 3 {
        return Err(PublicDerParseError);
    }
    validate_algorithm_identifier(certificate[1])?;
    let tbs = sequence_fields(certificate[0], 10)?;
    let base = usize::from(tbs.first().is_some_and(|v| v.first() == Some(&0xa0)));
    if tbs.len() < base + 6 {
        return Err(PublicDerParseError);
    }
    if base == 1 {
        let (_, version) = Any::from_der(tbs[0]).map_err(|_| PublicDerParseError)?;
        let (rest, _) = Any::from_der(version.as_bytes()).map_err(|_| PublicDerParseError)?;
        if !rest.is_empty() {
            return Err(PublicDerParseError);
        }
    }
    validate_algorithm_identifier(tbs[base + 1])?;
    if sequence_fields(tbs[base + 3], 2)?.len() != 2 {
        return Err(PublicDerParseError);
    }
    let spki = tbs[base + 5];
    validate_spki_layout(spki)?;
    let mut previous = 0;
    for optional in &tbs[base + 6..] {
        let tag = match optional.first() {
            Some(0x81) => 1,
            Some(0x82) => 2,
            Some(0xa3) => 3,
            _ => return Err(PublicDerParseError),
        };
        if tag <= previous {
            return Err(PublicDerParseError);
        }
        previous = tag;
    }
    Ok(spki)
}

fn universal_shape(value: &Any<'_>, tag: Tag, constructed: bool) -> bool {
    value.class() == Class::Universal
        && value.tag() == tag
        && value.header.is_constructed() == constructed
}

fn public_key_attributes(
    spki: &SubjectPublicKeyInfo<'_>,
    knowledge: Option<&DerKnowledge<'_>>,
) -> PublicKeyAttributes {
    let bundled;
    let knowledge = match knowledge {
        Some(selected) => selected,
        None => {
            bundled = DerKnowledge::new(pqc_scan_knowledge::bundled());
            &bundled
        }
    };
    let oid = spki.algorithm.algorithm.to_id_string();
    let parameters = spki.algorithm.parameters.as_ref();
    // Any::as_oid casts content without checking the ASN.1 tag in the
    // pinned library. Only an actual universal primitive OID is an OID fact.
    let parameters_oid = parameters
        .filter(|p| universal_shape(p, Tag::Oid, false))
        .and_then(|p| p.as_oid().ok())
        .map(|o| o.to_id_string());
    let mut out = initial_key_attributes(spki, knowledge, oid, parameters, parameters_oid);
    if spki.subject_public_key.unused_bits != 0 {
        out.status = DetectorStatus::Partial;
        return out;
    }
    let data = spki.subject_public_key.data.as_ref();
    inspect_key_with_knowledge(knowledge, &mut out, parameters, data);
    out
}

fn initial_key_attributes(
    spki: &SubjectPublicKeyInfo<'_>,
    knowledge: &DerKnowledge<'_>,
    oid: String,
    parameters: Option<&Any<'_>>,
    parameters_oid: Option<String>,
) -> PublicKeyAttributes {
    PublicKeyAttributes {
        algorithm: knowledge
            .name("public_key", &oid)
            .unwrap_or_else(|| oid.clone()),
        algorithm_oid: oid.clone(),
        key_bits: None,
        key_size_kind: "unknown",
        named_curve_oid: None,
        named_curve: None,
        parameters_kind: match parameters {
            None => "absent",
            Some(p) if universal_shape(p, Tag::Null, false) && p.as_null().is_ok() => "null",
            Some(_) if parameters_oid.is_some() => "oid",
            Some(_) => "other",
        },
        parameters_oid,
        parameters_content_sha256: parameters.map(|p| fingerprint(p.as_bytes())),
        encoded_bytes: spki.subject_public_key.data.len(),
        spki_der_bytes: spki.raw.len(),
        spki_sha256: fingerprint(spki.raw),
        status: DetectorStatus::Unsupported,
    }
}

fn bundled_curve_name(oid: &str) -> Option<&'static str> {
    let kb = pqc_scan_knowledge::bundled();
    let pqc_scan_knowledge::Resolution::Known(record) =
        kb.curve_for_oid(oid, &kb.manifest().reference_date)
    else {
        return None;
    };
    let pqc_scan_knowledge::Body::Algorithm { name, .. } = &record.body else {
        return None;
    };
    Some(name)
}

fn signature_shape(
    kb: &DerKnowledge<'_>,
    oid: &str,
    parameters: Option<&Any<'_>>,
    bytes: usize,
) -> bool {
    use pqc_scan_knowledge::Body;
    let Some(binding) = kb.binding("signature", oid) else {
        return false;
    };
    let Some(target) = kb.target(binding) else {
        return false;
    };
    let Body::Detection { values, .. } = &binding.body else {
        return false;
    };
    let parameters_ok = match values.get("parameters").map(String::as_str) {
        Some("absent") => parameters.is_none(),
        Some("absent_or_null") => absent_or_null(parameters),
        Some("absent_or_sequence") => absent_or_sequence(parameters),
        Some("opaque") => true,
        _ => false,
    };
    valid_signature_shape(kb, bytes, target, values, parameters_ok)
}

fn valid_signature_shape(
    kb: &DerKnowledge<'_>,
    bytes: usize,
    target: &pqc_scan_knowledge::Record,
    values: &std::collections::BTreeMap<String, String>,
    parameters_ok: bool,
) -> bool {
    parameters_ok
        && match values.get("encoding").map(String::as_str) {
            Some("raw_fixed") => kb.integer(target, "signature_bytes") == Some(bytes),
            // Existing classical signature handling only observes the envelope.
            Some("opaque") => true,
            _ => false,
        }
}

fn absent_or_null(parameters: Option<&Any<'_>>) -> bool {
    parameters.is_none()
        || parameters.is_some_and(|p| universal_shape(p, Tag::Null, false) && p.as_null().is_ok())
}

fn absent_or_sequence(parameters: Option<&Any<'_>>) -> bool {
    parameters.is_none()
        || parameters
            .is_some_and(|p| universal_shape(p, Tag::Sequence, true) && p.as_sequence().is_ok())
}

fn inspect_key_with_knowledge(
    kb: &DerKnowledge<'_>,
    out: &mut PublicKeyAttributes,
    parameters: Option<&Any<'_>>,
    data: &[u8],
) {
    use pqc_scan_knowledge::Body;
    let Some(binding) = kb.binding("public_key", &out.algorithm_oid) else {
        return;
    };
    let Some(target) = kb.target(binding) else {
        return;
    };
    let Body::Detection { values, .. } = &binding.body else {
        return;
    };
    out.status = DetectorStatus::Partial;
    let parameters_ok = match values.get("parameters").map(String::as_str) {
        Some("absent") => parameters.is_none(),
        Some("absent_or_null") => parameters.is_none() || out.parameters_kind == "null",
        Some("absent_or_sequence") => absent_or_sequence(parameters),
        Some("oid") => out.parameters_kind == "oid",
        Some("dsa_sequence") => parameters.is_some_and(|p| integer_parameter_fields(p).is_ok()),
        _ => false,
    };
    if !parameters_ok {
        return;
    }
    match values.get("encoding").map(String::as_str) {
        Some("rsa_integers") => {
            parse_key_bits(out, data);
        }
        Some("ec_point") => {
            out.named_curve_oid = out.parameters_oid.clone();
            let Some(curve) = out
                .named_curve_oid
                .as_deref()
                .and_then(|oid| kb.binding("curve", oid))
                .and_then(|b| kb.target(b))
            else {
                return;
            };
            let Some(bits) = kb.integer(curve, "field_bits").filter(|n| *n <= 32768) else {
                return;
            };
            // The legacy static label field cannot borrow a runtime snapshot.
            // Keep the exact OID; report projection retrieves its owned label.
            let coordinate_bytes = bits.div_ceil(8);
            let shape_ok = valid_key_shape(data, coordinate_bytes);
            if shape_ok {
                out.key_bits = Some(bits);
                out.key_size_kind = "ec_field";
                out.status = DetectorStatus::Complete;
            }
        }
        Some("raw_fixed") => {
            if kb.integer(target, "public_key_bytes") == Some(data.len()) {
                out.status = DetectorStatus::Complete;
            }
        }
        Some("dsa_integers") => {
            let fields = parameters.and_then(|p| integer_parameter_fields(p).ok());
            let valid = valid_fields(fields);
            check_der(out, data, valid);
        }
        _ => {}
    }
}

fn check_der(out: &mut PublicKeyAttributes, data: &[u8], valid: bool) {
    if valid
        && Any::from_der(data).ok().is_some_and(|(rest, y)| {
            rest.is_empty()
                && universal_shape(&y, Tag::Integer, false)
                && positive_integer_bits(y.as_bytes()).is_some()
        })
    {
        out.status = DetectorStatus::Complete;
    }
}

fn parse_key_bits(out: &mut PublicKeyAttributes, data: &[u8]) {
    if let Ok((rest, bits)) = parse_rsa_modulus_bits(data) {
        if rest.is_empty() {
            out.key_bits = Some(bits);
            out.key_size_kind = "rsa_modulus";
            out.status = DetectorStatus::Complete;
        }
    }
}

fn valid_fields(fields: Option<Vec<&[u8]>>) -> bool {
    fields.is_some_and(|fields| {
        fields.len() == 3
            && fields.iter().all(|f| {
                Any::from_der(f).ok().is_some_and(|(rest, v)| {
                    rest.is_empty()
                        && universal_shape(&v, Tag::Integer, false)
                        && positive_integer_bits(v.as_bytes()).is_some()
                })
            })
    })
}

fn valid_key_shape(data: &[u8], coordinate_bytes: usize) -> bool {
    match data.first() {
        Some(4) => data.len() == 1 + 2 * coordinate_bytes,
        Some(2 | 3) => data.len() == 1 + coordinate_bytes,
        _ => false,
    }
}

fn parse_rsa_modulus_bits(bytes: &[u8]) -> BerResult<'_, usize> {
    parse_der_sequence_defined_g(|input, _| {
        let (rest, modulus) = parse_der_integer(input)?;
        let (rest, exponent) = parse_der_integer(rest)?;
        let modulus = modulus.as_slice().map_err(x509_parser::nom::Err::Error)?;
        let exponent = exponent.as_slice().map_err(x509_parser::nom::Err::Error)?;
        let bits = positive_integer_bits(modulus);
        if !rest.is_empty() || bits.is_none() || positive_integer_bits(exponent).is_none() {
            return Err(x509_parser::nom::Err::Error(BerError::InvalidValue {
                tag: x509_parser::asn1_rs::Tag::Integer,
                msg: "Invalid RSA public integer structure".into(),
            }));
        }
        Ok((rest, bits.unwrap()))
    })(bytes)
}

fn positive_integer_bits(bytes: &[u8]) -> Option<usize> {
    let (&first, rest) = bytes.split_first()?;
    if first & 0x80 != 0 {
        return None;
    }
    let value = if first == 0 {
        if rest.first().is_none_or(|v| v & 0x80 == 0) {
            return None;
        }
        rest
    } else {
        bytes
    };
    Some(value.len() * 8 - value[0].leading_zeros() as usize)
}

fn fingerprint(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn integer_parameter_fields<'a>(p: &Any<'a>) -> Result<Vec<&'a [u8]>, PublicDerParseError> {
    if !universal_shape(p, Tag::Sequence, true) {
        return Err(PublicDerParseError);
    }
    let mut input = p.as_bytes();
    let mut fields = Vec::new();
    while !input.is_empty() {
        if fields.len() == 3 {
            return Err(PublicDerParseError);
        }
        let (rest, _) = Any::from_der(input).map_err(|_| PublicDerParseError)?;
        fields.push(&input[..input.len() - rest.len()]);
        input = rest;
    }
    Ok(fields)
}

// RFC 9881 and RFC 9909 fixed signature encodings; no signature verification.
#[cfg(test)]
#[path = "../../tests/support/certificate_quality.rs"]
mod individual_quality;
