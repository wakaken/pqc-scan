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
    pub(crate) fn declared(name: &str) -> Option<Self> {
        Some(match name {
            "jwt" => Self::Jwt,
            "pki" => Self::Pki,
            "signature" => Self::Signature,
            "key_establishment" => Self::KeyEstablishment,
            "encryption" => Self::Encryption,
            "hashing" => Self::Hashing,
            _ => return None,
        })
    }

    pub(crate) fn purpose(self) -> Purpose {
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
    pub(crate) fn for_use(use_case: UseCase) -> Self {
        let mut context = Self::default();
        context.input.use_case = use_case;
        context.provenance = "operator_supplied_unverified".into();
        context
    }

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
impl Support {
    // Unknown and explicitly unsupported are distinct in the public report.
    fn claim(&self, name: &str) -> Option<bool> {
        match name {
            "runtime_api" => self.runtime,
            "provider_implementation" => self.provider,
            "parameter_agreement" => self.parameters,
            "peer_capability" => self.peer,
            "protocol_binding" => self.protocol,
            "jose_identifier_and_encoding" => self.jose,
            "verifier_rollout" => self.verifiers,
            "certificate_algorithm_binding" | "issuer_and_trust_store_support" => self.pki,
            _ => None,
        }
    }

    // Called only after the use and the assessed purpose agree.
    fn complete_for(&self, usage: UseCase) -> bool {
        let required = match usage {
            UseCase::Unknown => return false,
            UseCase::Hashing => &[][..],
            UseCase::Encryption => &[self.protocol][..],
            UseCase::Signature | UseCase::KeyEstablishment => &[self.protocol, self.peer][..],
            UseCase::Jwt => &[self.protocol, self.peer, self.jose, self.verifiers][..],
            UseCase::Pki => &[self.protocol, self.peer, self.pki][..],
        };
        [self.runtime, self.provider, self.parameters]
            .iter()
            .chain(required)
            .all(|v| *v == Some(true))
    }
}

impl Applicability {
    fn profile_decision(self) -> Option<DecisionRecord> {
        match self {
            Applicability::NotApplicable => Some(record(
                Decision::NotApplicable,
                &["operator_excluded_local_profile"],
            )),
            Applicability::Unknown => Some(record(
                Decision::Indeterminate,
                &["profile_applicability_unknown"],
            )),
            Applicability::Applicable => None,
        }
    }
}
pub fn candidates(a: &AlgorithmAssessment, c: &AssessmentContext) -> Vec<MigrationCandidate> {
    let kb = pqc_scan_knowledge::bundled();
    candidates_with_knowledge(
        a,
        c,
        kb,
        &kb.manifest().reference_date,
        &mut std::collections::BTreeSet::new(),
    )
}

fn record(decision: Decision, reasons: &[&str]) -> DecisionRecord {
    DecisionRecord {
        decision,
        reasons: reasons.iter().map(|s| (*s).into()).collect(),
    }
}
pub fn assess_primitive_policy(a: &AlgorithmAssessment, c: &AssessmentContext) -> DecisionRecord {
    if let Some(result) = c.input.applicability.profile_decision() {
        return result;
    }
    if let Some(result) = profile_violation(a, c) {
        return result;
    }
    if a.quantum == QuantumExposure::Unknown || !a.parameters_known {
        return record(
            Decision::Indeterminate,
            &["algorithm_or_parameters_unresolved"],
        );
    }
    if a.knowledge_uncertainty().next().is_some() {
        return record(
            Decision::Indeterminate,
            &["knowledge_conditions_unresolved"],
        );
    }
    if a.classical_concern_codes().next().is_some() {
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
    if !c.input.support.complete_for(c.input.use_case) {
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

fn profile_violation(a: &AlgorithmAssessment, c: &AssessmentContext) -> Option<DecisionRecord> {
    let classical = a.classical_concern_codes().any(|code| match code {
        "certificate_validity_unknown" => false,
        "weak_collision_resistance" => {
            c.input.hash_collision_required == Some(true)
                || c.input.use_case.purpose() == Purpose::Signature
        }
        _ => true,
    });
    let mut reasons = Vec::new();
    if a.quantum == QuantumExposure::Vulnerable {
        reasons.push("observed_primitive_quantum_vulnerable");
    }
    if classical {
        reasons.push("known_classical_concern_in_profile_scope");
    }
    (!reasons.is_empty()).then(|| record(Decision::Fail, &reasons))
}
/// Aggregate Pass requires positive relevant results and both completeness conditions.
/// Current inventory v1 is never exhaustive; its report evaluator always passes false.
pub fn summarize(
    decisions: &[Decision],
    inspection_complete: bool,
    inventory_exhaustive: bool,
    c: &AssessmentContext,
) -> DecisionRecord {
    if let Some(result) = c.input.applicability.profile_decision() {
        return result;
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
    use pqc_scan_knowledge::{Applicability, Body, Premises, Resolution};
    let desired = c.input.use_case.purpose();
    if desired == Purpose::Unknown || ![Purpose::Unknown, desired].contains(&a.purpose) {
        return vec![];
    }
    let Resolution::Known(subject) = kb.identify_at("named", &a.identifier, date) else {
        return vec![];
    };
    trace.insert(subject.id.clone());
    trace.extend(
        kb.detection_at("identity.v1", &format!("named:{}", a.identifier), date)
            .map(|binding| binding.id.clone()),
    );
    let use_case = requested_use_case(c);
    let facts = Premises::from([("use_case".into(), use_case.into())]);
    let mut review = CandidateReview {
        kb,
        date,
        trace,
        facts: &facts,
        desired,
        context: c,
    };
    let mut out = vec![];
    let mut unknown = false;
    for (record, status) in kb.migration_claims(&subject.id, use_case, &facts, date) {
        let Body::Migration {
            from_ref,
            use_case: usage,
            ..
        } = &record.body
        else {
            continue;
        };
        if from_ref != &subject.id || usage != use_case {
            continue;
        }
        review.trace.insert(record.id.clone());
        // Keep tracing later claims even after an unresolved claim blocks publication.
        unknown |= status == Applicability::Unknown;
        if status == Applicability::Applicable {
            unknown |= review.consider(record, &mut out).is_none();
        }
    }
    if unknown {
        out.clear();
    }
    out
}

struct CandidateReview<'a> {
    kb: &'a pqc_scan_knowledge::KnowledgeSnapshot,
    date: &'a str,
    trace: &'a mut std::collections::BTreeSet<String>,
    facts: &'a pqc_scan_knowledge::Premises,
    desired: Purpose,
    context: &'a AssessmentContext,
}

impl CandidateReview<'_> {
    fn steps(&mut self, id: &str) -> Option<Vec<String>> {
        self.trace.insert(id.to_owned());
        let action = self.kb.verified_at(id, self.date)?;
        self.trace.extend(
            pqc_scan_knowledge::message_dependencies(action)
                .ok()?
                .into_iter()
                .map(str::to_owned),
        );
        let (action, used) = self.kb.render_message(action, self.date)?;
        self.trace.extend(used);
        let pqc_scan_knowledge::Body::Message { steps, .. } = action.body else {
            return None;
        };
        Some(steps)
    }

    fn identifier(&mut self, id: &str) -> Option<String> {
        use pqc_scan_knowledge::Body;
        let target = self.kb.verified_at(id, self.date)?;
        self.trace.insert(target.id.clone());
        self.trace.extend(self.kb.claims_for(id, self.facts, self.date).filter(|(r, _)| {
            matches!(&r.body, Body::Assessment { property, .. } if property == "purpose")
        }).map(|(r, _)|r.id.clone()));
        let Body::Algorithm { legacy, .. } = &target.body else {
            return None;
        };
        let purpose = crate::knowledge::purpose(self.kb, id, self.facts, self.date);
        (purpose == self.desired).then(|| legacy.identifier.clone())
    }

    fn consider(
        &mut self,
        record: &pqc_scan_knowledge::Record,
        out: &mut Vec<MigrationCandidate>,
    ) -> Option<()> {
        let pqc_scan_knowledge::Body::Migration {
            use_case,
            candidate_refs,
            requirements,
            constraints,
            action_ref,
            ..
        } = &record.body
        else {
            return None;
        };
        let steps = self.steps(action_ref)?;
        for id in candidate_refs {
            let Some(identifier) = self.identifier(id) else {
                continue;
            };
            // The flat v1 claim names a family, never every alternative in a later catalog.
            let in_scope =
                crate::migration::context_v1_configuration_allowed(use_case, &identifier);
            let prerequisites = requirements
                .iter()
                .map(|name| Prerequisite {
                    name: name.clone(),
                    claimed_support: if in_scope {
                        self.context.input.support.claim(name)
                    } else {
                        None
                    },
                    provenance: if in_scope {
                        self.context.provenance.clone()
                    } else {
                        "candidate_outside_v1_support_claim_scope".into()
                    },
                })
                .collect();
            merge_candidate(
                out,
                MigrationCandidate {
                    identifier,
                    purpose: self.desired,
                    status: "candidate_primitive_integration_unverified".into(),
                    parameter_selection: "explicit_parameter_selection_required".into(),
                    prerequisites,
                    validation_steps: steps.iter().chain(constraints).cloned().collect(),
                    source_ids: record
                        .evidence
                        .iter()
                        .map(|e| e.source_ref.clone())
                        .collect(),
                },
            );
        }
        Some(())
    }
}

fn merge_candidate(out: &mut Vec<MigrationCandidate>, candidate: MigrationCandidate) {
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

fn requested_use_case(c: &AssessmentContext) -> &str {
    match c.input.use_case {
        UseCase::Unknown => "unknown",
        UseCase::KeyEstablishment => "key_establishment",
        UseCase::Jwt => "jwt",
        UseCase::Pki => "pki",
        UseCase::Signature => "signature",
        UseCase::Encryption => "encryption",
        UseCase::Hashing => "hashing",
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
    let kb = pqc_scan_knowledge::bundled_shared();
    let date = kb.manifest().reference_date.clone();
    evaluate_with_knowledge(native, context, profile, kb, &date)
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
    let (assessments, mut knowledge_record_ids) = assess_with_trace(native, &knowledge, as_of)?;
    let asset_policies: Vec<_> = assessments
        .iter()
        .map(|a| {
            let mut p = decision_for_asset(context, a);
            if p.decision == Decision::Pass && a.certainty == "unknown" {
                p = record(
                    Decision::Indeterminate,
                    &["observation_assurance_unavailable"],
                );
            }
            let high = has_classical_risk(context, a);
            AssetPolicy {
                asset_id: a.asset_id.clone(),
                decision: p.decision,
                reasons: p.reasons,
                priority: priority_label(a, high),
                candidates: candidates_for_asset(
                    context,
                    &knowledge,
                    as_of,
                    &mut knowledge_record_ids,
                    a,
                ),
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
        catalog_version: catalog_version(&knowledge),
        knowledge: reference,
        knowledge_snapshot: knowledge.clone(),
        knowledge_record_ids,
        profile: profile_description(&knowledge),
        inventory: InventoryReference {
            file: "scan.inventory.v1.json".into(),
            run_id: native.run.id.clone(),
        },
        context: context.clone(),
        assessments,
        asset_policies,
        evaluation,
        inspection_status: inspection_status(complete),
        inventory_completeness: "not_exhaustive".into(),
    };
    include_knowledge_sources(knowledge, &mut report);
    report.validate()?;
    Ok(report)
}

fn priority_label(a: &crate::assessment::AssetAssessment, high: bool) -> String {
    if high {
        "high"
    } else if a.algorithm.quantum == QuantumExposure::Vulnerable {
        "medium"
    } else {
        "review"
    }
    .into()
}

fn candidates_for_asset(
    context: &AssessmentContext,
    knowledge: &Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
    as_of: Option<&str>,
    knowledge_record_ids: &mut std::collections::BTreeSet<String>,
    a: &crate::assessment::AssetAssessment,
) -> Vec<MigrationCandidate> {
    if ["usage", "dependency"].contains(&a.asset_kind.as_str()) {
        vec![]
    } else {
        match knowledge {
            Some(kb) => candidates_with_knowledge(
                &a.algorithm,
                context,
                kb,
                as_of.unwrap_or(&kb.manifest().reference_date),
                knowledge_record_ids,
            ),
            None => candidates(&a.algorithm, context),
        }
    }
}

fn decision_for_asset(
    context: &AssessmentContext,
    a: &crate::assessment::AssetAssessment,
) -> DecisionRecord {
    if ["usage", "dependency"].contains(&a.asset_kind.as_str()) {
        record(Decision::NotApplicable, &["not_a_primitive_policy_target"])
    } else {
        assess_primitive_policy(&a.algorithm, context)
    }
}

fn has_classical_risk(context: &AssessmentContext, a: &crate::assessment::AssetAssessment) -> bool {
    a.algorithm.classical_concern_codes().next().is_some()
        || (a.algorithm.quantum == QuantumExposure::Vulnerable
            && context.high_confidentiality_priority())
}

fn assess_with_trace(
    native: &crate::NativeScan,
    knowledge: &Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
    as_of: Option<&str>,
) -> std::result::Result<
    (
        Vec<crate::assessment::AssetAssessment>,
        std::collections::BTreeSet<String>,
    ),
    anyhow::Error,
> {
    Ok(match knowledge {
        Some(kb) => crate::knowledge::evaluate_inventory_with_knowledge_and_trace(
            native,
            kb,
            as_of.unwrap_or(&kb.manifest().reference_date),
        )?,
        None => (
            crate::assessment::evaluate_inventory(native)?,
            std::collections::BTreeSet::new(),
        ),
    })
}

fn catalog_version(
    knowledge: &Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
) -> String {
    if let Some(kb) = knowledge {
        kb.manifest().assessment_catalog_version.clone()
    } else {
        crate::assessment::CATALOG_VERSION.into()
    }
}

fn include_knowledge_sources(
    knowledge: Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
    report: &mut AssessmentReport,
) {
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
}

fn inspection_status(complete: bool) -> String {
    if complete {
        "complete_within_scope"
    } else {
        "incomplete_or_unknown"
    }
    .into()
}

fn profile_description(
    knowledge: &Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
) -> ProfileDescription {
    ProfileDescription {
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
    }
}
