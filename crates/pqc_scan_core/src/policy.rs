//! Offline, explicitly selected local advisory policy. Operator claims are not telemetry.
use crate::assessment::{AlgorithmAssessment, Purpose, QuantumExposure};
use serde::{Deserialize, Serialize};

pub const PROFILE_ID: &str = "migration-review-v1";
pub const PROFILE_VERSION: &str = "1.0.0";
pub const KNOWLEDGE_PROFILE_ID: &str = "migration-review-v2";
pub const KNOWLEDGE_PROFILE_VERSION: &str = "2.0.0";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Pass,
    Fail,
    Indeterminate,
    NotApplicable,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DecisionRecord {
    pub decision: Decision,
    pub reasons: Vec<String>,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Applicability {
    #[default]
    Applicable,
    Unknown,
    NotApplicable,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UseCase {
    #[default]
    Unknown,
    KeyEstablishment,
    Jwt,
    Pki,
    Signature,
    Encryption,
    Hashing,
}
impl UseCase {
    fn purpose(self) -> Purpose {
        match self {
            Self::Unknown => Purpose::Unknown,
            Self::KeyEstablishment => Purpose::KeyEstablishment,
            Self::Jwt | Self::Pki | Self::Signature => Purpose::Signature,
            Self::Encryption => Purpose::Encryption,
            Self::Hashing => Purpose::Hash,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Support {
    runtime: Option<bool>,
    provider: Option<bool>,
    peer: Option<bool>,
    protocol: Option<bool>,
    parameters: Option<bool>,
    jose: Option<bool>,
    verifiers: Option<bool>,
    pki: Option<bool>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContextInput {
    version: u32,
    #[serde(default)]
    applicability: Applicability,
    #[serde(default)]
    use_case: UseCase,
    #[serde(default)]
    support: Support,
    long_lived_confidentiality: Option<bool>,
    hash_collision_required: Option<bool>,
}
#[derive(Debug, Clone, Serialize)]
pub struct AssessmentContext {
    input: ContextInput,
    provenance: String,
}
impl Default for AssessmentContext {
    fn default() -> Self {
        Self {
            input: ContextInput {
                version: 1,
                applicability: Applicability::Applicable,
                use_case: UseCase::Unknown,
                support: Support::default(),
                long_lived_confidentiality: None,
                hash_collision_required: None,
            },
            provenance: "local_profile_default_unknown_context".into(),
        }
    }
}
impl AssessmentContext {
    pub fn from_json(input: &str) -> anyhow::Result<Self> {
        const ERROR: &str = "invalid assessment context: expected bounded v1 enum/boolean object";
        anyhow::ensure!(input.len() <= 16384, ERROR);
        let value: ContextInput =
            serde_json::from_str(input).map_err(|_| anyhow::anyhow!(ERROR))?;
        anyhow::ensure!(value.version == 1, ERROR);
        Ok(Self {
            input: value,
            provenance: "operator_supplied_unverified".into(),
        })
    }
    pub(crate) fn high_confidentiality_priority(&self) -> bool {
        self.input.long_lived_confidentiality == Some(true)
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Prerequisite {
    pub name: String,
    pub claimed_support: Option<bool>,
    pub provenance: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct MigrationCandidate {
    pub identifier: String,
    pub purpose: Purpose,
    pub status: String,
    pub parameter_selection: String,
    pub prerequisites: Vec<Prerequisite>,
    pub validation_steps: Vec<String>,
    pub source_ids: Vec<String>,
}
fn prerequisites(purpose: Purpose, c: &AssessmentContext) -> Vec<Prerequisite> {
    let relevant = c.input.use_case.purpose() == purpose && purpose != Purpose::Unknown;
    let s = &c.input.support;
    let mut values = vec![
        ("runtime_api", s.runtime),
        ("provider_implementation", s.provider),
        ("parameter_agreement", s.parameters),
    ];
    if matches!(purpose, Purpose::KeyEstablishment | Purpose::Signature) {
        values.push(("peer_capability", s.peer));
    }
    if purpose != Purpose::Hash {
        values.push(("protocol_binding", s.protocol));
    }
    if c.input.use_case == UseCase::Jwt && purpose == Purpose::Signature {
        values.extend([
            ("jose_identifier_and_encoding", s.jose),
            ("verifier_rollout", s.verifiers),
        ]);
    }
    if c.input.use_case == UseCase::Pki && purpose == Purpose::Signature {
        values.extend([
            ("certificate_algorithm_binding", s.pki),
            ("issuer_and_trust_store_support", s.pki),
        ]);
    }
    values
        .into_iter()
        .map(|(name, value)| Prerequisite {
            name: name.into(),
            claimed_support: if relevant { value } else { None },
            provenance: if relevant {
                c.provenance.clone()
            } else {
                "not_applicable_to_declared_use_case".into()
            },
        })
        .collect()
}
pub fn candidates(a: &AlgorithmAssessment, c: &AssessmentContext) -> Vec<MigrationCandidate> {
    if a.identifier == "unknown" {
        return vec![];
    }
    let desired = c.input.use_case.purpose();
    if desired != Purpose::Unknown && a.purpose != Purpose::Unknown && desired != a.purpose {
        return vec![];
    }
    let purposes = if a.purpose == Purpose::Unknown {
        if matches!(desired, Purpose::Signature | Purpose::KeyEstablishment) {
            vec![desired]
        } else if desired == Purpose::Unknown && a.quantum == QuantumExposure::Vulnerable {
            vec![Purpose::KeyEstablishment, Purpose::Signature]
        } else {
            vec![]
        }
    } else {
        vec![a.purpose]
    };
    purposes
        .into_iter()
        .filter_map(|purpose| {
            let (id, source) = match purpose {
                Purpose::KeyEstablishment => ("ML-KEM", "S203"),
                Purpose::Signature => ("ML-DSA", "S204"),
                Purpose::Hash => ("SHA-256", "S131A2"),
                Purpose::Encryption => ("AES", "NIST-PQ-FAQ"),
                Purpose::Unknown => return None,
            };
            Some(MigrationCandidate {
                identifier: id.into(),
                purpose,
                status: "candidate_primitive_integration_unverified".into(),
                parameter_selection: "explicit_parameter_selection_required".into(),
                prerequisites: prerequisites(purpose, c),
                validation_steps: vec![
                    "confirm_actual_use_and_required_purpose".into(),
                    "verify_exact_parameters_and_protocol_encoding".into(),
                    "test_runtime_provider_peer_and_rollout".into(),
                    "validate_implementation_and_interoperability_separately".into(),
                ],
                source_ids: if c.input.use_case == UseCase::Jwt && purpose == Purpose::Signature {
                    vec![source.into(), "R8725".into(), "LOCAL026".into()]
                } else {
                    vec![source.into(), "LOCAL026".into()]
                },
            })
        })
        .collect()
}
fn record(decision: Decision, reasons: &[&str]) -> DecisionRecord {
    DecisionRecord {
        decision,
        reasons: reasons.iter().map(|s| (*s).into()).collect(),
    }
}
pub fn assess_primitive_policy(a: &AlgorithmAssessment, c: &AssessmentContext) -> DecisionRecord {
    match c.input.applicability {
        Applicability::NotApplicable => {
            return record(
                Decision::NotApplicable,
                &["operator_excluded_local_profile"],
            )
        }
        Applicability::Unknown => {
            return record(Decision::Indeterminate, &["profile_applicability_unknown"])
        }
        _ => {}
    }
    let known_classical = a
        .classical_concerns
        .iter()
        .any(|s| s != "weak_collision_resistance" && s != "certificate_validity_unknown")
        || (a
            .classical_concerns
            .iter()
            .any(|s| s == "weak_collision_resistance")
            && (c.input.hash_collision_required == Some(true)
                || matches!(
                    c.input.use_case,
                    UseCase::Jwt | UseCase::Pki | UseCase::Signature
                )));
    if a.quantum == QuantumExposure::Vulnerable || known_classical {
        let mut reasons = vec![];
        if a.quantum == QuantumExposure::Vulnerable {
            reasons.push("observed_primitive_quantum_vulnerable");
        }
        if known_classical {
            reasons.push("known_classical_concern_in_profile_scope");
        }
        return record(Decision::Fail, &reasons);
    }
    if a.quantum == QuantumExposure::Unknown || !a.parameters_known {
        return record(
            Decision::Indeterminate,
            &["algorithm_or_parameters_unresolved"],
        );
    }
    if !a.classical_concerns.is_empty() {
        return record(
            Decision::Indeterminate,
            &["classical_concern_context_unresolved"],
        );
    }
    if a.purpose == Purpose::Unknown || c.input.use_case.purpose() != a.purpose {
        return record(
            Decision::Indeterminate,
            &["use_case_unknown_or_purpose_mismatch"],
        );
    }
    if prerequisites(a.purpose, c)
        .iter()
        .any(|p| p.claimed_support != Some(true))
    {
        return record(
            Decision::Indeterminate,
            &["required_support_not_declared_true"],
        );
    }
    record(
        Decision::Pass,
        &["bounded_primitive_review_only_operator_claims_unverified"],
    )
}
/// Aggregate Pass requires positive relevant results and both completeness conditions.
/// Current inventory v1 is never exhaustive; its report evaluator always passes false.
pub fn summarize(
    decisions: &[Decision],
    inspection_complete: bool,
    inventory_exhaustive: bool,
    c: &AssessmentContext,
) -> DecisionRecord {
    match c.input.applicability {
        Applicability::NotApplicable => {
            return record(
                Decision::NotApplicable,
                &["operator_excluded_local_profile"],
            )
        }
        Applicability::Unknown => {
            return record(Decision::Indeterminate, &["profile_applicability_unknown"])
        }
        _ => {}
    }
    let mut reasons = vec![];
    if !inspection_complete {
        reasons.push("inspection_incomplete_or_unknown");
    }
    if !inventory_exhaustive {
        reasons.push("inventory_not_exhaustive");
    }
    let decision = if decisions.contains(&Decision::Fail) {
        reasons.push("applicable_asset_violation");
        Decision::Fail
    } else if !decisions.contains(&Decision::Pass)
        || decisions.contains(&Decision::Indeterminate)
        || !reasons.is_empty()
    {
        reasons.push("no_complete_positive_policy_evidence");
        Decision::Indeterminate
    } else {
        reasons.push("bounded_scope_checks_passed_not_deployment_assurance");
        Decision::Pass
    };
    record(decision, &reasons)
}

#[derive(Debug, Clone, Serialize)]
pub struct AssetPolicy {
    pub asset_id: String,
    pub decision: Decision,
    pub reasons: Vec<String>,
    pub priority: String,
    pub candidates: Vec<MigrationCandidate>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ProfileDescription {
    id: String,
    version: String,
    scope: String,
    source_editions: Vec<String>,
    effective_dates: Option<String>,
    deadline_policy: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct InventoryReference {
    file: String,
    run_id: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct KnowledgeReference {
    pub data_version: String,
    pub sha256: String,
    pub reference_date: String,
    pub catalog_id: String,
    pub catalog_version: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AssessmentReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    knowledge: Option<KnowledgeReference>,
    #[serde(skip)]
    knowledge_snapshot: Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
    #[serde(skip)]
    knowledge_record_ids: std::collections::BTreeSet<String>,
    schema_version: u32,
    catalog_version: String,
    profile: ProfileDescription,
    inventory: InventoryReference,
    context: AssessmentContext,
    assessments: Vec<crate::assessment::AssetAssessment>,
    asset_policies: Vec<AssetPolicy>,
    evaluation: DecisionRecord,
    inspection_status: String,
    inventory_completeness: String,
}

pub(crate) fn candidates_with_knowledge(
    a: &AlgorithmAssessment,
    c: &AssessmentContext,
    kb: &pqc_scan_knowledge::KnowledgeSnapshot,
    date: &str,
    trace: &mut std::collections::BTreeSet<String>,
) -> Vec<MigrationCandidate> {
    use pqc_scan_knowledge::{Applicability, Body, FactValue, Premises, Resolution};
    let desired = c.input.use_case.purpose();
    if desired == Purpose::Unknown || (a.purpose != Purpose::Unknown && a.purpose != desired) {
        return vec![];
    }
    let Resolution::Known(subject) = kb.identify_at("named", &a.identifier, date) else {
        return vec![];
    };
    trace.insert(subject.id.clone());
    if let Some(binding) = kb.detection_at("identity.v1", &format!("named:{}", a.identifier), date)
    {
        trace.insert(binding.id.clone());
    }
    let use_case = match c.input.use_case {
        UseCase::Unknown => "unknown",
        UseCase::KeyEstablishment => "key_establishment",
        UseCase::Jwt => "jwt",
        UseCase::Pki => "pki",
        UseCase::Signature => "signature",
        UseCase::Encryption => "encryption",
        UseCase::Hashing => "hashing",
    };
    let facts = Premises::from([("use_case".into(), use_case.into())]);
    let mut out: Vec<MigrationCandidate> = vec![];
    let mut unknown = false;
    for (record, status) in kb.migration_claims(&subject.id, use_case, &facts, date) {
        let Body::Migration {
            from_ref,
            use_case: usage,
            candidate_refs,
            requirements,
            constraints,
            action_ref,
            ..
        } = &record.body
        else {
            continue;
        };
        if from_ref != &subject.id || usage != use_case {
            continue;
        }
        trace.insert(record.id.clone());
        unknown |= status == Applicability::Unknown;
        if status != Applicability::Applicable {
            continue;
        }
        trace.insert(action_ref.clone());
        let steps = kb
            .verified_at(action_ref, date)
            .and_then(|r| match &r.body {
                Body::Message { steps, .. } => Some(steps.clone()),
                _ => None,
            })
            .unwrap_or_default();
        for id in candidate_refs {
            let Some(target) = kb.verified_at(id, date) else {
                continue;
            };
            trace.insert(target.id.clone());
            trace.extend(kb.claims_for(id, &facts, date).filter(|(r, _)| {
                matches!(&r.body, Body::Assessment { property, .. } if property == "purpose")
            }).map(|(r, _)|r.id.clone()));
            let Body::Algorithm { legacy, .. } = &target.body else {
                continue;
            };
            let purpose = match kb.assessment(id, "purpose", &facts, date) {
                Resolution::Known(FactValue::Text(v)) => match v.as_str() {
                    "signature" => Purpose::Signature,
                    "key_establishment" => Purpose::KeyEstablishment,
                    "encryption" => Purpose::Encryption,
                    "hash" => Purpose::Hash,
                    _ => Purpose::Unknown,
                },
                _ => Purpose::Unknown,
            };
            if purpose != desired {
                continue;
            }
            let s = &c.input.support;
            // The flat v1 input cannot name a new KB alternative or parameter
            // set. Its support claims retain their original family scope.
            let support_in_scope =
                crate::migration::context_v1_configuration_allowed(use_case, &legacy.identifier);
            let prerequisites = requirements
                .iter()
                .map(|name| Prerequisite {
                    name: name.clone(),
                    claimed_support: if !support_in_scope {
                        None
                    } else {
                        match name.as_str() {
                            "runtime_api" => s.runtime,
                            "provider_implementation" => s.provider,
                            "parameter_agreement" => s.parameters,
                            "peer_capability" => s.peer,
                            "protocol_binding" => s.protocol,
                            "jose_identifier_and_encoding" => s.jose,
                            "verifier_rollout" => s.verifiers,
                            "certificate_algorithm_binding" | "issuer_and_trust_store_support" => {
                                s.pki
                            }
                            _ => None,
                        }
                    },
                    provenance: if support_in_scope {
                        c.provenance.clone()
                    } else {
                        "candidate_outside_v1_support_claim_scope".into()
                    },
                })
                .collect();
            let candidate = MigrationCandidate {
                identifier: legacy.identifier.clone(),
                purpose,
                status: "candidate_primitive_integration_unverified".into(),
                parameter_selection: "explicit_parameter_selection_required".into(),
                prerequisites,
                validation_steps: steps.iter().chain(constraints).cloned().collect(),
                source_ids: record
                    .evidence
                    .iter()
                    .map(|e| e.source_ref.clone())
                    .collect(),
            };
            if let Some(existing) = out
                .iter_mut()
                .find(|c| c.identifier == candidate.identifier && c.purpose == candidate.purpose)
            {
                for prerequisite in candidate.prerequisites {
                    if !existing
                        .prerequisites
                        .iter()
                        .any(|p| p.name == prerequisite.name)
                    {
                        existing.prerequisites.push(prerequisite);
                    }
                }
                for step in candidate.validation_steps {
                    if !existing.validation_steps.contains(&step) {
                        existing.validation_steps.push(step);
                    }
                }
                existing.source_ids.extend(candidate.source_ids);
                existing.source_ids.sort();
                existing.source_ids.dedup();
            } else {
                out.push(candidate);
            }
        }
    }
    if unknown {
        vec![]
    } else {
        out
    }
}
impl AssessmentReport {
    /// Records consulted during evaluation; not a list of only applied assertions.
    pub fn knowledge_record_ids(&self) -> &std::collections::BTreeSet<String> {
        &self.knowledge_record_ids
    }

    /// Bind advisory decisions to the actual inventory facts, not only its run ID.
    pub fn validate_for_inventory(
        &self,
        native: &crate::inventory::NativeScan,
    ) -> anyhow::Result<()> {
        self.validate()?;
        let expected = match (&self.knowledge_snapshot, &self.knowledge) {
            (Some(kb), Some(reference)) => evaluate_with_knowledge(
                native,
                &self.context,
                &self.profile.id,
                std::sync::Arc::clone(kb),
                &reference.reference_date,
            )?,
            (None, None) => evaluate(native, &self.context, &self.profile.id)?,
            _ => anyhow::bail!("knowledge_snapshot_binding_unavailable"),
        };
        anyhow::ensure!(
            serde_json::to_value(self)? == serde_json::to_value(expected)?,
            "assessment does not match inventory facts"
        );
        Ok(())
    }
    pub fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub fn profile_id(&self) -> &str {
        &self.profile.id
    }
    pub fn inventory_run_id(&self) -> &str {
        &self.inventory.run_id
    }
    pub fn evaluation(&self) -> &DecisionRecord {
        &self.evaluation
    }
    pub fn assessments(&self) -> &[crate::assessment::AssetAssessment] {
        &self.assessments
    }
    pub fn asset_policies(&self) -> &[AssetPolicy] {
        &self.asset_policies
    }
    pub fn decision(&self) -> Decision {
        self.evaluation.decision
    }
    pub fn validate(&self) -> anyhow::Result<()> {
        use std::collections::BTreeSet;
        anyhow::ensure!(
            ((self.schema_version == 1
                && self.knowledge.is_none()
                && self.knowledge_snapshot.is_none())
                || (self.schema_version == 2
                    && self
                        .knowledge
                        .as_ref()
                        .zip(self.knowledge_snapshot.as_ref())
                        .is_some_and(|(r, k)| r.sha256 == k.digest()
                            && r.data_version == k.manifest().data_version)))
                && crate::assessment::valid_id(&self.inventory.run_id, "scan"),
            "invalid assessment report version or scan"
        );
        let mut assets = BTreeSet::new();
        let mut ids = BTreeSet::new();
        for a in &self.assessments {
            anyhow::ensure!(
                crate::assessment::valid_id(&a.id, "assessment")
                    && crate::assessment::valid_id(&a.asset_id, "asset")
                    && assets.insert(&a.asset_id)
                    && ids.insert(&a.id),
                "invalid assessment references"
            );
        }
        anyhow::ensure!(
            self.asset_policies.len() == assets.len(),
            "incomplete policy references"
        );
        let mut seen = BTreeSet::new();
        for p in &self.asset_policies {
            anyhow::ensure!(
                assets.contains(&p.asset_id) && seen.insert(&p.asset_id),
                "unresolved policy reference"
            );
        }
        anyhow::ensure!(
            self.evaluation.decision != Decision::Pass,
            "inventory v1 cannot yield aggregate pass"
        );
        Ok(())
    }
}
/// Evaluate one immutable inventory. No report writer, rule mutation or hidden clock.
pub fn evaluate(
    native: &crate::inventory::NativeScan,
    context: &AssessmentContext,
    profile: &str,
) -> anyhow::Result<AssessmentReport> {
    evaluate_using(native, context, profile, None, None)
}

pub fn evaluate_with_knowledge(
    native: &crate::inventory::NativeScan,
    context: &AssessmentContext,
    profile: &str,
    knowledge: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
    as_of: &str,
) -> anyhow::Result<AssessmentReport> {
    anyhow::ensure!(
        as_of.len() == 10 && chrono::NaiveDate::parse_from_str(as_of, "%Y-%m-%d").is_ok(),
        "invalid knowledge assessment date"
    );
    evaluate_using(native, context, profile, Some(knowledge), Some(as_of))
}

fn evaluate_using(
    native: &crate::inventory::NativeScan,
    context: &AssessmentContext,
    profile: &str,
    knowledge: Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
    as_of: Option<&str>,
) -> anyhow::Result<AssessmentReport> {
    anyhow::ensure!(
        profile
            == if knowledge.is_some() {
                KNOWLEDGE_PROFILE_ID
            } else {
                PROFILE_ID
            },
        "unknown local policy profile"
    );
    let (assessments, mut knowledge_record_ids) = match &knowledge {
        Some(kb) => crate::knowledge::evaluate_inventory_with_knowledge_and_trace(
            native,
            kb,
            as_of.unwrap_or(&kb.manifest().reference_date),
        )?,
        None => (
            crate::assessment::evaluate_inventory(native)?,
            std::collections::BTreeSet::new(),
        ),
    };
    let asset_policies: Vec<_> = assessments
        .iter()
        .map(|a| {
            let mut p = if ["usage", "dependency"].contains(&a.asset_kind.as_str()) {
                record(Decision::NotApplicable, &["not_a_primitive_policy_target"])
            } else {
                assess_primitive_policy(&a.algorithm, context)
            };
            if p.decision == Decision::Pass && a.certainty == "unknown" {
                p = record(
                    Decision::Indeterminate,
                    &["observation_assurance_unavailable"],
                );
            }
            let high = !a.algorithm.classical_concerns.is_empty()
                || (a.algorithm.quantum == QuantumExposure::Vulnerable
                    && context.high_confidentiality_priority());
            AssetPolicy {
                asset_id: a.asset_id.clone(),
                decision: p.decision,
                reasons: p.reasons,
                priority: if high {
                    "high"
                } else if a.algorithm.quantum == QuantumExposure::Vulnerable {
                    "medium"
                } else {
                    "review"
                }
                .into(),
                candidates: if ["usage", "dependency"].contains(&a.asset_kind.as_str()) {
                    vec![]
                } else {
                    match &knowledge {
                        Some(kb) => candidates_with_knowledge(
                            &a.algorithm,
                            context,
                            kb,
                            as_of.unwrap_or(&kb.manifest().reference_date),
                            &mut knowledge_record_ids,
                        ),
                        None => candidates(&a.algorithm, context),
                    }
                },
            }
        })
        .collect();
    let complete = native.coverage["status"] == "complete_within_scope";
    let evaluation = summarize(
        &asset_policies
            .iter()
            .map(|p| p.decision)
            .collect::<Vec<_>>(),
        complete,
        false,
        context,
    );
    let reference = knowledge.as_ref().map(|kb| KnowledgeReference {
        data_version: kb.manifest().data_version.clone(),
        sha256: kb.digest().into(),
        reference_date: as_of.unwrap_or(&kb.manifest().reference_date).into(),
        catalog_id: crate::knowledge::CATALOG_ID.into(),
        catalog_version: kb.manifest().assessment_catalog_version.clone(),
    });
    let mut report = AssessmentReport {
        schema_version: if knowledge.is_some() { 2 } else { 1 },
        catalog_version: if let Some(kb) = &knowledge {
            kb.manifest().assessment_catalog_version.clone()
        } else {
            crate::assessment::CATALOG_VERSION.into()
        },
        knowledge: reference,
        knowledge_snapshot: knowledge.clone(),
        knowledge_record_ids,
        profile: ProfileDescription {
            id: if knowledge.is_some() {
                KNOWLEDGE_PROFILE_ID.into()
            } else {
                PROFILE_ID.into()
            },
            version: if knowledge.is_some() {
                KNOWLEDGE_PROFILE_VERSION.into()
            } else {
                PROFILE_VERSION.into()
            },
            scope: "local_advisory_candidate_review_not_compliance_or_deployment".into(),
            source_editions: vec![
                "LOCAL026:1.0.0".into(),
                "FIPS203:2024-08-13".into(),
                "FIPS204:2024-08-13".into(),
                "FIPS205:2024-08-13".into(),
                "SP800-131A:Rev2:2019".into(),
                "RFC8725:2020".into(),
                "RFC6151:2011".into(),
                "RFC4055:2005".into(),
                "NIST-PQ-FAQ:reviewed-2026-11-10".into(),
                "BHT1997:v1".into(),
                "CSOR:reviewed-2026-11-10".into(),
            ],
            effective_dates: None,
            deadline_policy: "no_universal_deadlines".into(),
        },
        inventory: InventoryReference {
            file: "scan.inventory.v1.json".into(),
            run_id: native.run.id.clone(),
        },
        context: context.clone(),
        assessments,
        asset_policies,
        evaluation,
        inspection_status: if complete {
            "complete_within_scope"
        } else {
            "incomplete_or_unknown"
        }
        .into(),
        inventory_completeness: "not_exhaustive".into(),
    };
    if let Some(kb) = &knowledge {
        report.profile.source_editions = kb
            .records()
            .filter(|r| r.verification == pqc_scan_knowledge::Verification::Verified)
            .filter_map(|r| match &r.body {
                pqc_scan_knowledge::Body::Source { edition, .. } => {
                    Some(format!("{}:{edition}", r.id))
                }
                _ => None,
            })
            .collect();
    }
    report.validate()?;
    Ok(report)
}
