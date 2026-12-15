//! Pure, versioned advisory facts. No legacy risk or cryptographic operation changes.
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const CATALOG_VERSION: &str = "local-assessment-1";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuantumExposure {
    Vulnerable,
    DesignedResistant,
    GenericSearch,
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    KeyEstablishment,
    Signature,
    Encryption,
    Hash,
    Unknown,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AttackModel {
    pub attack: String,
    pub exponent_numerator: u32,
    pub exponent_denominator: u32,
    pub assumption: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComponentAssessment {
    pub role: String,
    pub assessment: AlgorithmAssessment,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlgorithmAssessment {
    pub identifier: String,
    pub construction: String,
    pub standardization: String,
    pub quantum: QuantumExposure,
    pub purpose: Purpose,
    pub parameters_known: bool,
    /// Compatibility storage: categorized KB metadata uses reserved prefixes.
    /// Serialization and the accessors below separate its public v2 categories.
    pub classical_concerns: Vec<String>,
    pub attack_models: Vec<AttackModel>,
    pub components: Vec<ComponentAssessment>,
    pub combiner_assessment: Option<String>,
    pub source_ids: Vec<String>,
}
impl AlgorithmAssessment {
    pub fn classical_concern_codes(&self) -> impl Iterator<Item = &str> {
        self.classical_concerns
            .iter()
            .map(String::as_str)
            .filter(|value| {
                !value.starts_with("standards_restriction:")
                    && !value.starts_with("knowledge_unknown:")
            })
    }
    pub fn standards_restriction_codes(&self) -> impl Iterator<Item = &str> {
        self.classical_concerns
            .iter()
            .filter_map(|value| value.strip_prefix("standards_restriction:"))
    }
    pub fn knowledge_uncertainty(&self) -> impl Iterator<Item = &str> {
        self.classical_concerns
            .iter()
            .filter_map(|value| value.strip_prefix("knowledge_unknown:"))
    }
    pub(crate) fn unknown() -> Self {
        Self {
            identifier: "unknown".into(),
            construction: "unknown".into(),
            standardization: "unknown".into(),
            quantum: QuantumExposure::Unknown,
            purpose: Purpose::Unknown,
            parameters_known: false,
            classical_concerns: vec![],
            attack_models: vec![],
            components: vec![],
            combiner_assessment: None,
            source_ids: vec!["LOCAL026".into()],
        }
    }
}

impl Serialize for AlgorithmAssessment {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let classical: Vec<_> = self.classical_concern_codes().collect();
        let standards: Vec<_> = self.standards_restriction_codes().collect();
        let uncertainty: Vec<_> = self.knowledge_uncertainty().collect();
        let mut out = serializer.serialize_struct(
            "AlgorithmAssessment",
            11 + usize::from(!standards.is_empty()) + usize::from(!uncertainty.is_empty()),
        )?;
        out.serialize_field("identifier", &self.identifier)?;
        out.serialize_field("construction", &self.construction)?;
        out.serialize_field("standardization", &self.standardization)?;
        out.serialize_field("quantum", &self.quantum)?;
        out.serialize_field("purpose", &self.purpose)?;
        out.serialize_field("parameters_known", &self.parameters_known)?;
        out.serialize_field("classical_concerns", &classical)?;
        out.serialize_field("attack_models", &self.attack_models)?;
        out.serialize_field("components", &self.components)?;
        out.serialize_field("combiner_assessment", &self.combiner_assessment)?;
        out.serialize_field("source_ids", &self.source_ids)?;
        if !standards.is_empty() {
            out.serialize_field("standards_restrictions", &standards)?;
        }
        if !uncertainty.is_empty() {
            out.serialize_field("knowledge_uncertainty", &uncertainty)?;
        }
        out.end()
    }
}
/// Assess a named, draft or OID identifier with the fixed bundled snapshot.
/// Ambiguous namespace mappings and unverified knowledge remain unknown.
pub fn assess_algorithm(
    identifier: &str,
    parameters: &BTreeMap<String, String>,
) -> AlgorithmAssessment {
    let kb = pqc_scan_knowledge::bundled();
    let date = &kb.manifest().reference_date;
    let mut selected = None;
    for namespace in ["named", "draft", "oid"] {
        if let pqc_scan_knowledge::Resolution::Known(record) =
            kb.identify_at(namespace, identifier, date)
        {
            if selected.is_some_and(|(_, id)| id != record.id.as_str()) {
                return AlgorithmAssessment::unknown();
            }
            selected = Some((namespace, record.id.as_str()));
        }
    }
    selected
        .map(|(namespace, _)| {
            crate::knowledge::assess_algorithm_with_knowledge(
                kb, namespace, identifier, parameters, date,
            )
        })
        .unwrap_or_else(AlgorithmAssessment::unknown)
}

#[derive(Debug, Clone, Serialize)]
pub struct ObservationSupport {
    pub id: String,
    pub method: String,
    pub assurance: String,
    pub usage: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct AssetAssessment {
    pub id: String,
    pub asset_id: String,
    pub asset_kind: String,
    pub algorithm: AlgorithmAssessment,
    pub certainty: String,
    pub observations: Vec<ObservationSupport>,
    pub limitations: Vec<String>,
}
pub(crate) fn valid_id(value: &str, domain: &str) -> bool {
    value
        .strip_prefix(&format!("{domain}-v1-"))
        .is_some_and(|s| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
}
fn vocabulary(value: &str, allowed: &[&str]) -> String {
    if allowed.contains(&value) {
        value
    } else {
        "unknown"
    }
    .into()
}
fn related<'a>(
    a: &crate::inventory::CryptoAsset,
    relationship: &str,
    kind: &str,
    index: &BTreeMap<&str, &'a crate::inventory::CryptoAsset>,
) -> Option<&'a crate::inventory::CryptoAsset> {
    let targets: Vec<_> = a
        .relations
        .iter()
        .filter(|r| r.relationship == relationship)
        .collect();
    if targets.len() != 1 {
        return None;
    }
    index
        .get(targets[0].target.as_str())
        .copied()
        .filter(|a| a.kind == kind)
}
type AssetAssessor<'a> =
    dyn Fn(&crate::inventory::CryptoAsset, Option<&serde_json::Value>) -> AlgorithmAssessment + 'a;
fn key_assessment(
    a: &crate::inventory::CryptoAsset,
    index: &BTreeMap<&str, &crate::inventory::CryptoAsset>,
    from_asset: &AssetAssessor<'_>,
) -> AlgorithmAssessment {
    related(a, "algorithm", "algorithm", index)
        .map(|algorithm| from_asset(algorithm, Some(&a.attributes)))
        .unwrap_or_else(AlgorithmAssessment::unknown)
}
/// Evaluate captured facts only, with fixed output vocabulary and bounded kind-specific links.
pub fn evaluate_inventory(
    native: &crate::inventory::NativeScan,
) -> anyhow::Result<Vec<AssetAssessment>> {
    let kb = pqc_scan_knowledge::bundled();
    crate::knowledge::evaluate_inventory_with_knowledge(native, kb, &kb.manifest().reference_date)
}

pub(crate) fn evaluate_inventory_using(
    native: &crate::inventory::NativeScan,
    catalog_version: &str,
    from_asset: &AssetAssessor<'_>,
) -> anyhow::Result<Vec<AssetAssessment>> {
    native
        .validate()
        .map_err(|_| anyhow::anyhow!("invalid inventory references"))?;
    anyhow::ensure!(
        valid_id(&native.run.id, "scan")
            && native.assets.iter().all(|a| valid_id(&a.id, "asset"))
            && native
                .observations
                .iter()
                .all(|o| valid_id(&o.id, "observation")),
        "invalid inventory identities"
    );
    let index: BTreeMap<_, _> = native.assets.iter().map(|a| (a.id.as_str(), a)).collect();
    let mut support: BTreeMap<&str, Vec<&crate::observation::Observation>> = BTreeMap::new();
    for observation in &native.observations {
        for asset_id in observation.asset_ids.iter().collect::<BTreeSet<_>>() {
            support
                .entry(asset_id.as_str())
                .or_default()
                .push(observation);
        }
    }
    let now = chrono::DateTime::parse_from_rfc3339(&native.run.generated_at)
        .ok()
        .map(|t| t.timestamp());
    let mut results = vec![];
    for asset in &native.assets {
        let kind = vocabulary(
            &asset.kind,
            &[
                "algorithm",
                "public_key",
                "certificate",
                "usage",
                "dependency",
            ],
        );
        let algorithm = match kind.as_str() {
            "algorithm" => from_asset(asset, None),
            "public_key" => key_assessment(asset, &index, from_asset),
            "certificate" => {
                let mut result = AlgorithmAssessment::unknown();
                result.identifier = "certificate_roles".into();
                result.construction = "certificate".into();
                result.purpose = Purpose::Signature;
                assess_signature(from_asset, &index, asset, &mut result);
                if let Some(key) = related(asset, "subject_key", "public_key", &index) {
                    result.components.push(ComponentAssessment {
                        role: "subject_public_key".into(),
                        assessment: key_assessment(key, &index, from_asset),
                    });
                }
                result.classical_concerns = result
                    .components
                    .iter()
                    .flat_map(|c| c.assessment.classical_concerns.iter().cloned())
                    .collect();
                result.quantum = aggregate_exposure(&result);
                note_classical_concerns(&mut result);
                result.parameters_known = known_pair(&result);
                validity_period(now, asset, &mut result);
                result.source_ids.extend(
                    result
                        .components
                        .iter()
                        .flat_map(|c| c.assessment.source_ids.iter().cloned()),
                );
                result.source_ids.sort();
                result.source_ids.dedup();
                result.classical_concerns.sort();
                result.classical_concerns.dedup();
                result
            }
            _ => AlgorithmAssessment::unknown(),
        };
        let observations: Vec<_> = support
            .get(asset.id.as_str())
            .into_iter()
            .flatten()
            .map(|o| ObservationSupport {
                id: o.id.clone(),
                method: vocabulary(
                    &o.method,
                    &[
                        "lexical_match",
                        "ast_pattern",
                        "configuration_match",
                        "dependency_report",
                        "private_key_marker",
                        "certificate_parse",
                        "legacy_adapter",
                    ],
                ),
                assurance: vocabulary(&o.assurance, &["unknown", "lexical", "syntactic", "parsed"]),
                usage: vocabulary(&o.usage, &["unknown", "referenced", "configured"]),
            })
            .collect();
        results.push(AssetAssessment {
            id: crate::identity::native_id(
                "assessment",
                &[&native.run.id, &asset.id, catalog_version],
            ),
            asset_id: asset.id.clone(),
            asset_kind: kind,
            algorithm,
            certainty: observation_certainty(&observations),
            observations,
            limitations: vec![
                "references_do_not_prove_active_use".into(),
                "not_a_full_classical_security_review".into(),
                "trust_signatures_and_implementation_not_verified".into(),
            ],
        });
    }
    Ok(results)
}

fn aggregate_exposure(result: &AlgorithmAssessment) -> QuantumExposure {
    if result
        .components
        .iter()
        .any(|c| c.assessment.quantum == QuantumExposure::Vulnerable)
    {
        QuantumExposure::Vulnerable
    } else if result.components.len() == 2
        && result
            .components
            .iter()
            .all(|c| c.assessment.quantum == QuantumExposure::DesignedResistant)
    {
        QuantumExposure::DesignedResistant
    } else {
        QuantumExposure::Unknown
    }
}

fn known_pair(result: &AlgorithmAssessment) -> bool {
    result.components.len() == 2
        && result
            .components
            .iter()
            .all(|c| c.assessment.parameters_known)
}

fn assess_signature(
    from_asset: &dyn Fn(
        &crate::inventory::CryptoAsset,
        Option<&serde_json::Value>,
    ) -> AlgorithmAssessment,
    index: &BTreeMap<&str, &crate::inventory::CryptoAsset>,
    asset: &crate::inventory::CryptoAsset,
    result: &mut AlgorithmAssessment,
) {
    if let Some(sig) = related(asset, "signature_algorithm", "algorithm", index) {
        let mut a = from_asset(
            sig,
            Some(&serde_json::json!({"observed_role":"certificate_signature"})),
        );
        if a.purpose != Purpose::Unknown && a.purpose != Purpose::Signature {
            a.classical_concerns
                .push("certificate_signature_purpose_mismatch".into());
            a.parameters_known = false;
        }
        result.components.push(ComponentAssessment {
            role: "certificate_signature".into(),
            assessment: a,
        });
    }
}

fn note_classical_concerns(result: &mut AlgorithmAssessment) {
    if result
        .classical_concerns
        .iter()
        .any(|c| c == "certificate_signature_purpose_mismatch")
    {
        result.quantum = QuantumExposure::Unknown;
    }
}

fn observation_certainty(observations: &[ObservationSupport]) -> String {
    if observations.iter().all(|o| o.assurance == "unknown") {
        "unknown"
    } else {
        "uncalibrated_static_evidence"
    }
    .into()
}

fn validity_period(
    now: Option<i64>,
    asset: &crate::inventory::CryptoAsset,
    result: &mut AlgorithmAssessment,
) {
    match (
        now,
        asset.attributes["not_before_unix"].as_i64(),
        asset.attributes["not_after_unix"].as_i64(),
    ) {
        (Some(now), Some(start), Some(end)) if start <= end => {
            if now < start {
                result
                    .classical_concerns
                    .push("certificate_not_yet_valid".into());
            }
            if now > end {
                result.classical_concerns.push("certificate_expired".into());
            }
        }
        (_, Some(start), Some(end)) if start > end => result
            .classical_concerns
            .push("invalid_certificate_validity_interval".into()),
        _ => {
            result
                .classical_concerns
                .push("certificate_validity_unknown".into());
            result.parameters_known = false;
        }
    }
}
