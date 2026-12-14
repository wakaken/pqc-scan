//! Explicit-snapshot assessment bridge. KB-based results require the v2 envelope.
mod presentation;
pub mod public;
use crate::assessment::{
    AlgorithmAssessment, AttackModel, ComponentAssessment, Purpose, QuantumExposure,
};
use pqc_scan_knowledge::{Body, FactValue, KnowledgeSnapshot, Premises, Record, Resolution};
pub(crate) use presentation::action_from_message;
pub use presentation::KnowledgePresentation;
use std::collections::BTreeSet;

pub const CATALOG_ID: &str = "cryptographic-knowledge";

/// Reuse existing public-object, certificate-time and assurance evaluation logic.
pub fn evaluate_inventory_with_knowledge(
    native: &crate::inventory::NativeScan,
    knowledge: &KnowledgeSnapshot,
    as_of: &str,
) -> anyhow::Result<Vec<crate::assessment::AssetAssessment>> {
    Ok(evaluate_inventory_with_knowledge_and_trace(native, knowledge, as_of)?.0)
}

/// IDs of records consulted by this evaluation, including inapplicable claims.
/// A consulted record is not necessarily an applied assertion.
pub fn evaluate_inventory_with_knowledge_and_trace(
    native: &crate::inventory::NativeScan,
    knowledge: &KnowledgeSnapshot,
    as_of: &str,
) -> anyhow::Result<(Vec<crate::assessment::AssetAssessment>, BTreeSet<String>)> {
    let trace = std::cell::RefCell::new(BTreeSet::new());
    let catalog = format!(
        "{CATALOG_ID}:{}:{}:{as_of}",
        knowledge.manifest().assessment_catalog_version,
        knowledge.digest()
    );
    let assessments =
        crate::assessment::evaluate_inventory_using(native, &catalog, &|asset, extra| {
            let mut parameters: Premises = asset.attributes["parameters"]
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                .collect();
            parameters.remove("observed_role");
            if let Some(extra) = extra {
                if let Some(bits) = extra["key_bits"].as_u64().filter(|b| *b > 0 && *b <= 65536) {
                    parameters.insert("key_bits".into(), bits.to_string());
                }
                if let Some(oid) = extra["named_curve_oid"].as_str().filter(|s| s.len() <= 64) {
                    parameters.insert("named_curve_oid".into(), oid.into());
                }
                if extra["observed_role"] == "certificate_signature" {
                    parameters.insert("observed_role".into(), "certificate_signature".into());
                }
            }
            assess_algorithm_traced(
                knowledge,
                asset.attributes["namespace"].as_str().unwrap_or(""),
                asset.attributes["identifier"].as_str().unwrap_or(""),
                &parameters,
                as_of,
                &mut trace.borrow_mut(),
            )
        })?;
    Ok((assessments, trace.into_inner()))
}

pub fn assess_algorithm_with_knowledge(
    knowledge: &KnowledgeSnapshot,
    namespace: &str,
    identifier: &str,
    parameters: &Premises,
    as_of: &str,
) -> AlgorithmAssessment {
    assess_algorithm_traced(
        knowledge,
        namespace,
        identifier,
        parameters,
        as_of,
        &mut BTreeSet::new(),
    )
}

pub(crate) fn assess_algorithm_traced(
    knowledge: &KnowledgeSnapshot,
    namespace: &str,
    identifier: &str,
    parameters: &Premises,
    as_of: &str,
    trace: &mut BTreeSet<String>,
) -> AlgorithmAssessment {
    if identifier.len() > 4096
        || parameters.len() > 32
        || parameters
            .iter()
            .any(|(k, v)| k.len() > 128 || v.len() > 512)
    {
        return unknown();
    }
    if let Some(binding) =
        knowledge.detection_at("identity.v1", &format!("{namespace}:{identifier}"), as_of)
    {
        trace.insert(binding.id.clone());
    }
    match knowledge.identify_at(namespace, identifier, as_of) {
        Resolution::Known(record) => assess_record(knowledge, record, parameters, as_of, 0, trace),
        _ => unknown(),
    }
}

fn unknown() -> AlgorithmAssessment {
    let mut a = AlgorithmAssessment::unknown();
    a.source_ids.clear();
    a
}

fn text<'a>(
    kb: &'a KnowledgeSnapshot,
    id: &str,
    property: &str,
    p: &Premises,
    date: &str,
) -> Option<&'a str> {
    match kb.assessment(id, property, p, date) {
        Resolution::Known(FactValue::Text(value)) => Some(value),
        _ => None,
    }
}

pub(crate) fn assess_record(
    kb: &KnowledgeSnapshot,
    r: &Record,
    p: &Premises,
    date: &str,
    depth: usize,
    trace: &mut BTreeSet<String>,
) -> AlgorithmAssessment {
    if depth > 8 {
        return unknown();
    }
    let Body::Algorithm {
        legacy, components, ..
    } = &r.body
    else {
        return unknown();
    };
    let conflicting_identity_parameters = p.iter().any(|(key, value)| {
        legacy
            .parameters
            .get(key)
            .is_some_and(|expected| expected != value)
    });
    let mut parameters = legacy.parameters.clone();
    parameters.extend(p.clone());
    let p = &parameters;
    trace.insert(r.id.clone());
    let mut a = unknown();
    a.identifier = legacy.identifier.clone();
    a.construction = text(kb, &r.id, "construction", p, date)
        .unwrap_or("unknown")
        .into();
    a.standardization = text(kb, &r.id, "standardization", p, date)
        .unwrap_or("unknown")
        .into();
    a.purpose = match text(kb, &r.id, "purpose", p, date) {
        Some("key_establishment") => Purpose::KeyEstablishment,
        Some("signature") => Purpose::Signature,
        Some("encryption") => Purpose::Encryption,
        Some("hash") => Purpose::Hash,
        _ => Purpose::Unknown,
    };
    a.quantum = match text(kb, &r.id, "quantum", p, date) {
        Some("vulnerable") => QuantumExposure::Vulnerable,
        Some("designed_resistant") => QuantumExposure::DesignedResistant,
        Some("generic_search") => QuantumExposure::GenericSearch,
        _ => QuantumExposure::Unknown,
    };
    a.parameters_known = matches!(
        kb.assessment(&r.id, "parameters_known", p, date),
        Resolution::Known(FactValue::Boolean(true))
    );
    for (property, prefix) in [
        ("classical_concerns", ""),
        ("standards_restrictions", "standards_restriction:"),
    ] {
        match kb.assessment(&r.id, property, p, date) {
            Resolution::Known(FactValue::Texts(values)) => a
                .classical_concerns
                .extend(values.iter().map(|value| format!("{prefix}{value}"))),
            // An absent optional catalog category is different from a known
            // conditional claim whose applicability could not be established.
            Resolution::Unknown("knowledge_unavailable") | Resolution::NotApplicable => {}
            _ => a
                .classical_concerns
                .push(format!("knowledge_unknown:{property}")),
        }
    }
    match kb.assessment(&r.id, "parameter_rule", p, date) {
        Resolution::Known(FactValue::Fields(rule)) => {
            let curve_bits = if rule
                .get("interpret_named_curve")
                .is_some_and(|v| v == "true")
            {
                p.get("named_curve_oid")
                    .and_then(|oid| curve_bits(kb, oid, date, trace))
            } else {
                None
            };
            apply_parameters(&mut a, rule, p, curve_bits);
        }
        Resolution::Unknown("knowledge_unavailable") | Resolution::NotApplicable => {}
        _ => a
            .classical_concerns
            .push("knowledge_unknown:parameter_rule".into()),
    }
    if p.get("parameter_interpretation")
        .is_some_and(|v| v == "not_available")
    {
        a.parameters_known = false;
    }
    if conflicting_identity_parameters {
        a.parameters_known = false;
        a.classical_concerns.push("contradictory_parameters".into());
    }
    if a.quantum == QuantumExposure::DesignedResistant && !a.parameters_known {
        a.quantum = QuantumExposure::Unknown;
    }
    let mut sources = BTreeSet::new();
    for (claim, applicability) in kb.claims_for(&r.id, p, date) {
        trace.insert(claim.id.clone());
        if applicability != pqc_scan_knowledge::Applicability::Applicable {
            continue;
        }
        let Body::Assessment {
            subject_ref,
            property,
            value,
            ..
        } = &claim.body
        else {
            continue;
        };
        if subject_ref != &r.id {
            continue;
        }
        sources.extend(claim.evidence.iter().map(|e| e.source_ref.clone()));
        if property.starts_with("attack_model.") {
            if let FactValue::Fields(model) = value {
                let item = (|| {
                    Some(AttackModel {
                        attack: model.get("attack")?.clone(),
                        exponent_numerator: model.get("exponent_numerator")?.parse().ok()?,
                        exponent_denominator: model.get("exponent_denominator")?.parse().ok()?,
                        assumption: model.get("assumption")?.clone(),
                    })
                })();
                if let Some(item) =
                    item.filter(|i| i.exponent_numerator > 0 && i.exponent_denominator > 0)
                {
                    a.attack_models.push(item);
                }
            }
        }
    }
    for component in components {
        let child = kb
            .verified_at(&component.algorithm_ref, date)
            .map(|r| assess_record(kb, r, &component.parameters, date, depth + 1, trace))
            .unwrap_or_else(unknown);
        sources.extend(child.source_ids.iter().cloned());
        a.components.push(ComponentAssessment {
            role: component.role.clone(),
            assessment: child,
        });
    }
    a.combiner_assessment = text(kb, &r.id, "combiner_assessment", p, date).map(str::to_owned);
    a.source_ids = sources.into_iter().collect();
    a.classical_concerns.sort();
    a.classical_concerns.dedup();
    a
}

fn curve_bits(
    kb: &KnowledgeSnapshot,
    oid: &str,
    date: &str,
    trace: &mut BTreeSet<String>,
) -> Option<u64> {
    if let Some(binding) = kb.detection_at("public-der.v1", &format!("der.curve:{oid}"), date) {
        trace.insert(binding.id.clone());
    }
    let Resolution::Known(curve) = kb.curve_for_oid(oid, date) else {
        return None;
    };
    trace.insert(curve.id.clone());
    let premises = Premises::new();
    trace.extend(kb.claims_for(&curve.id, &premises, date).filter(|(r, _)| matches!(&r.body, Body::Assessment { property, .. } if property == "field_bits")).map(|(r,_)|r.id.clone()));
    match kb.assessment(&curve.id, "field_bits", &premises, date) {
        Resolution::Known(FactValue::Integer(bits)) => Some(*bits),
        _ => None,
    }
}

fn apply_parameters(
    a: &mut AlgorithmAssessment,
    rule: &Premises,
    p: &Premises,
    curve: Option<u64>,
) {
    let limit = rule.get("max_key_bits").and_then(|s| s.parse::<u64>().ok());
    let bits = p.get("key_bits").and_then(|v| {
        if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        v.parse::<u64>()
            .ok()
            .filter(|n| *n > 0 && limit.is_none_or(|max| *n <= max))
    });
    if p.contains_key("key_bits") && bits.is_none() {
        a.parameters_known = false;
        return;
    }
    if p.contains_key("named_curve_oid") && curve.is_none() {
        a.parameters_known = false;
        return;
    }
    let fixed_expected = rule
        .get("expected_key_bits")
        .and_then(|v| v.parse::<u64>().ok());
    let expected = fixed_expected.or(curve);
    if fixed_expected
        .zip(curve)
        .is_some_and(|(fixed, actual)| fixed != actual)
    {
        a.parameters_known = false;
        a.classical_concerns.push("contradictory_parameters".into());
        return;
    }
    if bits
        .zip(expected)
        .is_some_and(|(actual, expected)| actual != expected)
    {
        a.parameters_known = false;
        a.classical_concerns.push("contradictory_parameters".into());
        return;
    }
    if let Some(bits) = bits.or(curve) {
        if rule.get("interpret_key_bits").is_some_and(|v| v == "true") {
            a.parameters_known = true;
        }
        if rule
            .get("min_key_bits")
            .and_then(|v| v.parse::<u64>().ok())
            .is_some_and(|min| bits < min)
        {
            a.classical_concerns.push(
                rule.get("below_minimum_concern")
                    .cloned()
                    .unwrap_or_else(|| "public_key_below_local_minimum".into()),
            );
        }
    }
    if rule
        .get("parameters_kind")
        .zip(p.get("parameters_kind"))
        .is_some_and(|(expected, actual)| expected != actual)
    {
        a.parameters_known = false;
        a.classical_concerns
            .push("unexpected_parameters_for_parameterless_algorithm".into());
    }
}
