//! Adopted local P1-P8 advisory table. Not a numeric model or practitioner truth.
use super::{
    bounded, source, BoundContext, ClaimFreshness, ContextReference, Error, InputFormat,
    InputReference, MigrationContext, ResolvedClaim, Result, SavedEvidence, Target, TargetContext,
    CATALOG_ID, CATALOG_VERSION,
};
use crate::policy::UseCase;
use crate::{
    assessment::{AlgorithmAssessment, Purpose, QuantumExposure},
    identity::native_id,
};
use serde::Serialize;
#[cfg(test)]
use serde_json::json;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub const POLICY_ID: &str = "migration-decision-v1";
pub const POLICY_VERSION: &str = "1.0.0";
pub const KNOWLEDGE_POLICY_ID: &str = "migration-decision-v2";
pub const KNOWLEDGE_POLICY_VERSION: &str = "2.0.0";
const MODEL_ID: &str = "decision_table";
const MODEL_VERSION: &str = "1.0.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Urgency {
    Urgent,
    Plan,
    Monitor,
    Undetermined,
    NotApplicable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Information {
    Sufficient,
    Incomplete,
    Conflicting,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Readiness {
    Ready,
    Blocked,
    Unknown,
    NotApplicable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Investigate,
    Plan,
    Unblock,
    Migrate,
    Monitor,
    None,
}
#[derive(Debug, Clone, Serialize)]
pub struct Action {
    pub kind: ActionKind,
    pub candidate_ids: Vec<String>,
    pub blocking_prerequisites: Vec<String>,
    pub validation_steps: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Decision {
    pub id: String,
    pub target_id: String,
    pub system_id: Option<String>,
    pub urgency: Urgency,
    pub information: Information,
    pub readiness: Readiness,
    pub reason_codes: Vec<String>,
    pub missing_inputs: Vec<String>,
    pub applied_claim_ids: Vec<String>,
    pub action: Action,
    pub source_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Prerequisite {
    pub name: String,
    pub claimed_support: Option<bool>,
    pub applied_claim_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Candidate {
    pub id: String,
    pub target_id: String,
    pub identifier: String,
    pub purpose: Purpose,
    pub status: String,
    pub parameter_selection: String,
    pub prerequisites: Vec<Prerequisite>,
    pub validation_steps: Vec<String>,
    pub source_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Version {
    pub id: String,
    pub version: String,
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ContextDescriptor {
    pub format: String,
    pub version: u32,
    pub sha256: String,
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SourceRecord {
    pub id: String,
    pub edition: String,
    pub clause: String,
    pub uri: Option<String>,
    pub local_source_id: Option<String>,
    pub scope_limit: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct Coverage {
    pub collection_outcome: String,
    pub input_count: usize,
    pub target_count: usize,
    pub unknown_identity_or_parameters_targets: usize,
    pub unresolved_target_count: usize,
    pub limits: Vec<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct MigrationAssessment {
    #[serde(skip_serializing_if = "Option::is_none")]
    knowledge: Option<crate::policy::KnowledgeReference>,
    #[serde(skip)]
    knowledge_record_ids: BTreeSet<String>,
    #[serde(skip)]
    knowledge_words: BTreeMap<String, BTreeMap<String, String>>,
    format: String,
    version: u32,
    input: InputReference,
    context: Option<ContextDescriptor>,
    catalog: Version,
    policy: Version,
    model: Version,
    as_of: String,
    // Preserve the submitted calendar day for use policies without changing
    // the UTC timestamp or serialization of the existing assessment.
    #[serde(skip)]
    pub(super) use_clock: String,
    targets: Vec<Target>,
    claims: Vec<ResolvedClaim>,
    candidates: Vec<Candidate>,
    decisions: Vec<Decision>,
    sources: Vec<SourceRecord>,
    coverage: Coverage,
    limitations: Vec<String>,
}
impl MigrationAssessment {
    /// Display-only words from the same admitted snapshot; no policy facts.
    pub fn knowledge_words(&self) -> &BTreeMap<String, BTreeMap<String, String>> {
        &self.knowledge_words
    }
    pub fn knowledge(&self) -> Option<&crate::policy::KnowledgeReference> {
        self.knowledge.as_ref()
    }
    pub fn knowledge_record_ids(&self) -> &BTreeSet<String> {
        &self.knowledge_record_ids
    }
    pub fn json_file_name(&self) -> &'static str {
        if self.knowledge.is_some() {
            "migration.assessment.v2.json"
        } else {
            "migration.assessment.v1.json"
        }
    }
    pub fn catalog(&self) -> &Version {
        &self.catalog
    }
    pub fn policy(&self) -> &Version {
        &self.policy
    }
    pub fn model(&self) -> &Version {
        &self.model
    }
    pub fn input(&self) -> &InputReference {
        &self.input
    }
    pub fn context(&self) -> Option<&ContextDescriptor> {
        self.context.as_ref()
    }
    pub fn as_of(&self) -> &str {
        &self.as_of
    }
    pub fn targets(&self) -> &[Target] {
        &self.targets
    }
    pub fn claims(&self) -> &[ResolvedClaim] {
        &self.claims
    }
    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }
    pub fn decisions(&self) -> &[Decision] {
        &self.decisions
    }
    pub fn sources(&self) -> &[SourceRecord] {
        &self.sources
    }
    pub fn coverage(&self) -> &Coverage {
        &self.coverage
    }
    pub fn limitations(&self) -> &[String] {
        &self.limitations
    }

    /// Validate against the actual immutable inputs and scoped claims. Rendering
    /// does not implement policy or accept a report substituted from other facts.
    pub fn validate_for(
        &self,
        evidence: &SavedEvidence,
        context: Option<&MigrationContext>,
    ) -> Result<()> {
        if self.knowledge.is_some() || evidence.knowledge.is_some() {
            let expected = evaluate(evidence, context, &self.as_of)?;
            return validate_replay(self, expected);
        }
        let bound = self.legacy_binding(evidence, context)?;
        self.validate_references()?;
        let digest = context.map(MigrationContext::sha256).unwrap_or("absent");
        self.validate_claims(bound.as_ref(), digest)?;
        self.validate_candidates(bound.as_ref(), digest)?;
        self.validate_sources(bound.as_ref())
    }

    fn legacy_binding(
        &self,
        evidence: &SavedEvidence,
        context: Option<&MigrationContext>,
    ) -> Result<Option<BoundContext>> {
        self.validate_legacy_input(evidence, context)?;
        let bound = context.map(|c| c.bind(evidence, &self.as_of)).transpose()?;
        if super::parse_as_of(&self.as_of).map_err(|_| Error::InvalidTime)? != self.as_of
            || timestamp(&self.as_of)?
                < bounded::collection_timestamp(&evidence.input().collection_time)?
        {
            return Err(Error::InvalidTime);
        }
        Ok(bound)
    }

    fn validate_legacy_input(
        &self,
        evidence: &SavedEvidence,
        context: Option<&MigrationContext>,
    ) -> Result<()> {
        if &self.input != evidence.input()
            || self.context.as_ref().map(|c| c.sha256.as_str())
                != context.map(MigrationContext::sha256)
            || self.targets != evidence.targets()
            || (self.format.as_str(), self.version) != ("pqc-scan.migration-assessment", 1)
            || [
                (&self.catalog, CATALOG_ID, CATALOG_VERSION),
                (&self.policy, POLICY_ID, POLICY_VERSION),
                (&self.model, MODEL_ID, MODEL_VERSION),
            ]
            .iter()
            .any(|(actual, id, version)| {
                (actual.id.as_str(), actual.version.as_str()) != (*id, *version)
            })
            || self.context.as_ref().is_some_and(|c| {
                (c.format.as_str(), c.version) != ("pqc-scan.migration-context", 1)
            })
        {
            return Err(Error::InvalidReference);
        }
        Ok(())
    }

    fn validate_claims(&self, bound: Option<&BoundContext>, digest: &str) -> Result<()> {
        let claims: BTreeMap<_, _> = self.claims.iter().map(|c| (&c.id, c)).collect();
        let mut used = BTreeSet::new();
        for decision in &self.decisions {
            let actual = bound.and_then(|b| b.target(&decision.target_id));
            if (&decision.id, decision.system_id.as_ref())
                != (
                    &decision_id(&decision.target_id, digest, &self.as_of),
                    actual.map(|t| &t.system_id),
                )
            {
                return Err(Error::InvalidReference);
            }
            for id in &decision.applied_claim_ids {
                // validate_references has already checked every stored ID.
                let expected = actual
                    .into_iter()
                    .flat_map(TargetContext::claims)
                    .find(|c| &c.id == id);
                if claims.get(id).copied() != expected {
                    return Err(Error::InvalidReference);
                }
                used.insert(id);
            }
        }
        if used.len() != claims.len() {
            return Err(Error::InvalidReference);
        }
        Ok(())
    }

    fn validate_candidates(&self, bound: Option<&BoundContext>, digest: &str) -> Result<()> {
        let targets: BTreeMap<_, _> = self.targets.iter().map(|t| (&t.id, t)).collect();
        for candidate in &self.candidates {
            let actual = bound.and_then(|b| b.target(&candidate.target_id));
            let target = targets
                .get(&candidate.target_id)
                .ok_or(Error::InvalidReference)?;
            let id = candidate_id(
                &candidate.target_id,
                digest,
                &candidate.identifier,
                candidate.purpose,
            );
            if (candidate.purpose, &candidate.id) != (effective_purpose(target, actual), &id)
                || candidate
                    .prerequisites
                    .iter()
                    .map(|p| p.name.as_str())
                    .ne(requirements(target, actual, candidate.purpose))
                || !candidate
                    .prerequisites
                    .iter()
                    .all(|p| p.matches_claim(actual))
            {
                return Err(Error::InvalidReference);
            }
        }
        Ok(())
    }

    fn add_context_sources(
        &self,
        bound: Option<&BoundContext>,
        expected: &mut BTreeMap<String, SourceRecord>,
    ) -> Result<()> {
        if let Some(context) = bound {
            for claim in &self.claims {
                add_reference_sources(claim, context, expected)?;
            }
        }
        add_source("F14", expected)
    }

    fn validate_sources(&self, bound: Option<&BoundContext>) -> Result<()> {
        let mut expected = BTreeMap::new();
        for target in &self.targets {
            target_sources(target, &mut expected, None, "", &mut BTreeSet::new())?;
        }
        let options = self.candidates.iter().flat_map(|c| &c.source_ids);
        let policy = self
            .decisions
            .iter()
            .flat_map(|d| &d.source_ids)
            .filter(|id| !id.starts_with("context:"));
        for id in options.chain(policy) {
            add_source(id, &mut expected)?;
        }
        self.add_context_sources(bound, &mut expected)?;
        if self.sources.iter().ne(expected.values()) {
            return Err(Error::InvalidReference);
        }
        Ok(())
    }

    fn validate_references(&self) -> Result<()> {
        let index = References::index(self)?;
        for target in &self.targets {
            validate_algorithm_sources(&target.technical.algorithm, &index.sources)?;
            if target
                .technical
                .protocol_ref
                .as_deref()
                .is_some_and(|id| !index.sources.contains(id))
            {
                return Err(Error::InvalidReference);
            }
        }
        if !self.candidates.iter().all(|c| index.permits(c)) {
            return Err(Error::InvalidReference);
        }
        index.check_decisions(&self.decisions)
    }
}

fn validate_replay(actual: &MigrationAssessment, expected: MigrationAssessment) -> Result<()> {
    if serde_json::to_value(actual).map_err(|_| Error::InvalidInput)?
        != serde_json::to_value(expected).map_err(|_| Error::InvalidInput)?
    {
        return Err(Error::InvalidReference);
    }
    Ok(())
}

impl Prerequisite {
    fn matches_claim(&self, context: Option<&TargetContext>) -> bool {
        let field = format!("support.{}", self.name);
        let claim = context.and_then(|t| t.claim(&field));
        self.applied_claim_ids.iter().eq(claim.map(|c| &c.id))
            && self.claimed_support == boolean(context, &field)
    }
}

// References are scoped to one immutable assessment. A candidate ID is only
// usable by the decision for its own target.
struct References<'a> {
    targets: BTreeSet<&'a str>,
    claims: BTreeSet<&'a str>,
    sources: BTreeSet<&'a str>,
    candidates: BTreeMap<&'a str, &'a str>,
}
impl<'a> References<'a> {
    fn index(report: &'a MigrationAssessment) -> Result<Self> {
        let index = Self {
            targets: report.targets.iter().map(|t| t.id.as_str()).collect(),
            claims: report.claims.iter().map(|c| c.id.as_str()).collect(),
            sources: report.sources.iter().map(|s| s.id.as_str()).collect(),
            candidates: report
                .candidates
                .iter()
                .map(|c| (c.id.as_str(), c.target_id.as_str()))
                .collect(),
        };
        if index.targets.len() != report.targets.len()
            || index.claims.len() != report.claims.len()
            || index.sources.len() != report.sources.len()
            || index.candidates.len() != report.candidates.len()
            || report.decisions.len() != index.targets.len()
        {
            return Err(Error::InvalidReference);
        }
        Ok(index)
    }

    fn permits(&self, c: &Candidate) -> bool {
        self.targets.contains(c.target_id.as_str())
            && c.source_ids
                .iter()
                .all(|id| self.sources.contains(id.as_str()))
            && c.prerequisites
                .iter()
                .flat_map(|p| &p.applied_claim_ids)
                .all(|id| self.claims.contains(id.as_str()))
    }

    fn check_decisions(self, decisions: &[Decision]) -> Result<()> {
        let mut undecided = self.targets;
        let mut used = BTreeSet::new();
        for d in decisions {
            if !undecided.remove(d.target_id.as_str())
                || d.applied_claim_ids
                    .iter()
                    .any(|id| !self.claims.contains(id.as_str()))
                || d.source_ids
                    .iter()
                    .any(|id| !self.sources.contains(id.as_str()))
            {
                return Err(Error::InvalidReference);
            }
            for id in &d.action.candidate_ids {
                if self.candidates.get(id.as_str()).copied() != Some(d.target_id.as_str()) {
                    return Err(Error::InvalidReference);
                }
                used.insert(id);
            }
        }
        if used.len() != self.candidates.len() {
            return Err(Error::InvalidReference);
        }
        Ok(())
    }
}
fn validate_algorithm_sources(a: &AlgorithmAssessment, sources: &BTreeSet<&str>) -> Result<()> {
    if a.source_ids.iter().any(|id| !sources.contains(id.as_str())) {
        return Err(Error::InvalidReference);
    }
    for c in &a.components {
        validate_algorithm_sources(&c.assessment, sources)?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub struct VersionSelection<'a> {
    pub catalog_id: &'a str,
    pub catalog_version: &'a str,
    pub policy_id: &'a str,
    pub policy_version: &'a str,
    pub model_id: &'a str,
    pub model_version: &'a str,
}
impl Default for VersionSelection<'static> {
    fn default() -> Self {
        Self {
            catalog_id: crate::knowledge::CATALOG_ID,
            catalog_version: &pqc_scan_knowledge::bundled()
                .manifest()
                .assessment_catalog_version,
            policy_id: KNOWLEDGE_POLICY_ID,
            policy_version: KNOWLEDGE_POLICY_VERSION,
            model_id: MODEL_ID,
            model_version: MODEL_VERSION,
        }
    }
}
pub fn evaluate(
    evidence: &SavedEvidence,
    context: Option<&MigrationContext>,
    as_of: &str,
) -> Result<MigrationAssessment> {
    if let Some(projected) = evidence.reproject_for_evaluation(as_of)? {
        evaluate_with_knowledge(&projected, context, as_of)
    } else {
        evaluate_with_knowledge(evidence, context, as_of)
    }
}
pub fn evaluate_with_versions(
    evidence: &SavedEvidence,
    context: Option<&MigrationContext>,
    as_of: &str,
    versions: VersionSelection<'_>,
) -> Result<MigrationAssessment> {
    let knowledge = evidence
        .knowledge
        .as_ref()
        .ok_or(Error::UnsupportedVersion)?;
    if versions.catalog_id != crate::knowledge::CATALOG_ID
        || versions.catalog_version != knowledge.snapshot.manifest().assessment_catalog_version
        || versions.policy_id != KNOWLEDGE_POLICY_ID
        || versions.policy_version != KNOWLEDGE_POLICY_VERSION
        || versions.model_id != MODEL_ID
        || versions.model_version != MODEL_VERSION
    {
        return Err(Error::UnsupportedVersion);
    }
    evaluate(evidence, context, as_of)
}

/// Evaluate v1 saved inputs already projected with the exact selected KB/date.
pub fn evaluate_with_knowledge(
    evidence: &SavedEvidence,
    context: Option<&MigrationContext>,
    as_of: &str,
) -> Result<MigrationAssessment> {
    let knowledge = evidence
        .knowledge
        .as_ref()
        .ok_or(Error::UnsupportedVersion)?;
    if super::parse_as_of(as_of).map_err(|_| Error::InvalidTime)? != knowledge.as_of {
        return Err(Error::InvalidTime);
    }
    evaluate_selected(evidence, context, as_of, Some(knowledge))
}

struct Selection<'a> {
    bound: &'a Option<BoundContext>,
    digest: &'a str,
    as_of: &'a str,
    now: i64,
    snapshot: Option<&'a pqc_scan_knowledge::KnowledgeSnapshot>,
}

#[derive(Default)]
struct AssessmentFacts {
    decisions: Vec<Decision>,
    candidates: Vec<Candidate>,
    claims: BTreeMap<String, ResolvedClaim>,
    sources: BTreeMap<String, SourceRecord>,
}

impl AssessmentFacts {
    fn include(
        &mut self,
        target: &Target,
        selection: &Selection<'_>,
        trace: &mut BTreeSet<String>,
    ) -> Result<()> {
        let date = &selection.as_of[..10];
        let kb = selection.snapshot;
        target_sources(target, &mut self.sources, kb, date, trace)?;
        let context = selection.bound.as_ref().and_then(|b| b.target(&target.id));
        let (decision, options, used) = decide(
            target,
            context,
            selection.digest,
            selection.as_of,
            selection.now,
            kb,
            trace,
        )?;
        for id in &decision.source_ids {
            add_source_selected(id, &mut self.sources, kb, date, trace)?;
        }
        for claim in used {
            include_reference_sources(selection.bound, &mut self.claims, &mut self.sources, claim)?;
        }
        self.include_options(options, kb, date, trace)?;
        self.decisions.push(decision);
        Ok(())
    }

    fn include_options(
        &mut self,
        options: Vec<Candidate>,
        kb: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
        date: &str,
        trace: &mut BTreeSet<String>,
    ) -> Result<()> {
        for option in &options {
            for id in &option.source_ids {
                add_source_selected(id, &mut self.sources, kb, date, trace)?;
            }
        }
        if self.candidates.len() + options.len() > 65536 {
            return Err(Error::ResourceLimit);
        }
        self.candidates.extend(options);
        Ok(())
    }
}

struct DisplaySources<'a> {
    kb: &'a pqc_scan_knowledge::KnowledgeSnapshot,
    date: &'a str,
    sources: &'a mut BTreeMap<String, SourceRecord>,
    trace: &'a mut BTreeSet<String>,
    words: &'a mut BTreeMap<String, BTreeMap<String, String>>,
}

impl DisplaySources<'_> {
    fn cite(&mut self, ids: impl IntoIterator<Item = String>) -> Result<()> {
        for id in ids {
            self.trace.insert(id.clone());
            if let Some(record) = self.kb.verified_at(&id, self.date) {
                for evidence in &record.evidence {
                    add_source_selected(
                        &evidence.source_ref,
                        self.sources,
                        Some(self.kb),
                        self.date,
                        self.trace,
                    )?;
                }
            }
        }
        Ok(())
    }

    fn describe(&mut self, evidence: &SavedEvidence, candidates: &[Candidate]) -> Result<()> {
        let codes: BTreeSet<_> = evidence
            .targets()
            .iter()
            .flat_map(|t| &t.technical.algorithm.classical_concerns)
            .chain(candidates.iter().flat_map(|c| &c.validation_steps))
            .collect();
        for code in codes {
            if code.starts_with("knowledge_unknown:") {
                continue;
            }
            let code = code.strip_prefix("standards_restriction:").unwrap_or(code);
            let mut words = BTreeMap::new();
            for locale in ["en", "ja"] {
                if let Some((description, used)) = self.description(code, locale) {
                    words.insert(locale.into(), description);
                    self.cite(used)?;
                }
            }
            if !words.is_empty() {
                self.words.insert(code.to_owned(), words);
            }
        }
        Ok(())
    }

    fn description(&self, code: &str, locale: &str) -> Option<(String, BTreeSet<String>)> {
        let record = self
            .kb
            .message_at(&format!("status.{code}"), locale, self.date)?;
        let (message, used) = self.kb.render_message(record, self.date)?;
        let pqc_scan_knowledge::Body::Message { mut fields, .. } = message.body else {
            unreachable!()
        };
        Some((
            fields.remove("description").filter(|s| !s.is_empty())?,
            used,
        ))
    }

    fn translated_pair(&self, id: &str) -> Option<StepPair> {
        use pqc_scan_knowledge::Body::Message;
        let record = self.kb.verified_at(id, self.date)?;
        let Message {
            action_id,
            language,
            ..
        } = &record.body
        else {
            return None;
        };
        if language != "en" {
            return None;
        }
        let (english, en_used) = self.kb.render_message(record, self.date)?;
        let paired = self.kb.message_at(action_id, "ja", self.date)?;
        let (japanese, ja_used) = self.kb.render_message(paired, self.date)?;
        let (Message { steps: en, .. }, Message { steps: ja, .. }) = (english.body, japanese.body)
        else {
            return None;
        };
        (en.len() == ja.len()).then_some(StepPair {
            en,
            ja,
            en_used,
            ja_used,
        })
    }

    // A translation applies only to a complete ordered pair from the same snapshot.
    fn translate_steps(&mut self, candidates: &[Candidate]) -> Result<()> {
        let steps: BTreeSet<_> = candidates
            .iter()
            .flat_map(|c| &c.validation_steps)
            .collect();
        let mut ambiguous = BTreeSet::new();
        for id in self.trace.clone() {
            let Some(pair) = self.translated_pair(&id) else {
                continue;
            };
            if pair.apply(&steps, &mut ambiguous, self.words) {
                self.cite(pair.en_used.into_iter().chain(pair.ja_used))?;
            }
        }
        Ok(())
    }
}

struct StepPair {
    en: Vec<String>,
    ja: Vec<String>,
    en_used: BTreeSet<String>,
    ja_used: BTreeSet<String>,
}
impl StepPair {
    fn apply(
        &self,
        steps: &BTreeSet<&String>,
        ambiguous: &mut BTreeSet<String>,
        output: &mut BTreeMap<String, BTreeMap<String, String>>,
    ) -> bool {
        let mut used = false;
        for (en, ja) in self.en.iter().zip(&self.ja) {
            if !steps.contains(en) || ambiguous.contains(en) {
                continue;
            }
            let words =
                BTreeMap::from([("en".to_owned(), en.clone()), ("ja".to_owned(), ja.clone())]);
            if output.get(en).is_some_and(|previous| previous != &words) {
                output.remove(en);
                ambiguous.insert(en.clone());
            } else {
                output.insert(en.clone(), words);
            }
            used = true;
        }
        used
    }
}

fn evaluate_selected(
    evidence: &SavedEvidence,
    context: Option<&MigrationContext>,
    as_of: &str,
    knowledge: Option<&super::knowledge::KnowledgeUse>,
) -> Result<MigrationAssessment> {
    let clock = AssessmentTime::at(as_of, evidence)?;
    let bound = context
        .map(|c| c.bind(evidence, &clock.as_of))
        .transpose()?;
    let (digest, snapshot, mut trace) = selected_knowledge(context, knowledge);
    let selection = Selection {
        bound: &bound,
        digest: &digest,
        as_of: &clock.as_of,
        now: clock.now,
        snapshot,
    };
    let mut assessment = selection.assess(evidence, &mut trace)?;
    let words = assessment.presentation(evidence, snapshot, &clock.as_of[..10], &mut trace)?;
    let report = MigrationAssessment {
        use_clock: clock.use_clock,
        as_of: clock.as_of,
        knowledge_record_ids: trace,
        knowledge_words: words,
        targets: evidence.targets().to_vec(),
        coverage: evaluation_coverage(evidence),
        claims: assessment.claims.into_values().collect(),
        sources: assessment.sources.into_values().collect(),
        candidates: assessment.candidates,
        decisions: assessment.decisions,
        knowledge: knowledge.map(super::knowledge::KnowledgeUse::reference),
        format: "pqc-scan.migration-assessment".into(),
        version: if knowledge.is_some() { 2 } else { 1 },
        input: evidence.input().clone(),
        context: context.map(|c| ContextDescriptor {
            format: "pqc-scan.migration-context".into(),
            version: 1,
            sha256: c.sha256().into(),
        }),
        catalog: catalog_version(knowledge),
        policy: policy_version(knowledge),
        model: Version {
            id: MODEL_ID.into(),
            version: MODEL_VERSION.into(),
        },
        limitations: vec![
            "saved_content_not_collector_attestation".into(),
            "no_offline_cryptographic_reverification".into(),
            "local_advisory_policy_not_practitioner_validation".into(),
        ],
    };
    report.validate_references()?;
    Ok(report)
}

struct AssessmentTime {
    use_clock: String,
    as_of: String,
    now: i64,
}
impl AssessmentTime {
    fn at(as_of: &str, evidence: &SavedEvidence) -> Result<Self> {
        let use_clock = evaluation_timestamp(as_of)?;
        let as_of = super::parse_as_of(as_of).map_err(|_| Error::InvalidTime)?;
        let now = timestamp(&as_of)?;
        if now < bounded::collection_timestamp(&evidence.input().collection_time)? {
            return Err(Error::InvalidTime);
        }
        Ok(Self {
            use_clock,
            as_of,
            now,
        })
    }
}

fn selected_knowledge<'a>(
    context: Option<&MigrationContext>,
    knowledge: Option<&'a super::knowledge::KnowledgeUse>,
) -> (
    String,
    Option<&'a pqc_scan_knowledge::KnowledgeSnapshot>,
    BTreeSet<String>,
) {
    let original_digest = context.map(MigrationContext::sha256).unwrap_or("absent");
    let selected_digest = knowledge.map(|k| {
        native_id(
            "migration_evaluation_selection",
            &[
                original_digest,
                k.snapshot.digest(),
                crate::knowledge::CATALOG_ID,
                &k.snapshot.manifest().assessment_catalog_version,
                KNOWLEDGE_POLICY_ID,
                KNOWLEDGE_POLICY_VERSION,
                MODEL_ID,
                MODEL_VERSION,
            ],
        )
    });
    (
        selected_digest.unwrap_or_else(|| original_digest.into()),
        knowledge.map(|k| k.snapshot.as_ref()),
        knowledge.map(|k| k.consulted.clone()).unwrap_or_default(),
    )
}

impl Selection<'_> {
    fn assess(
        &self,
        evidence: &SavedEvidence,
        trace: &mut BTreeSet<String>,
    ) -> Result<AssessmentFacts> {
        let mut assessment = AssessmentFacts::default();
        for target in evidence.targets() {
            assessment.include(target, self, trace)?;
        }
        add_source_selected(
            "F14",
            &mut assessment.sources,
            self.snapshot,
            &self.as_of[..10],
            trace,
        )?;
        for decision in &mut assessment.decisions {
            collect_applied_claims(&assessment.claims, decision);
        }
        Ok(assessment)
    }
}
impl AssessmentFacts {
    fn presentation(
        &mut self,
        evidence: &SavedEvidence,
        snapshot: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
        date: &str,
        trace: &mut BTreeSet<String>,
    ) -> Result<BTreeMap<String, BTreeMap<String, String>>> {
        let mut knowledge_words = BTreeMap::new();
        if let Some(kb) = snapshot {
            let mut display = DisplaySources {
                kb,
                date,
                sources: &mut self.sources,
                trace,
                words: &mut knowledge_words,
            };
            display.describe(evidence, &self.candidates)?;
            display.translate_steps(&self.candidates)?;
        }
        Ok(knowledge_words)
    }
}
fn collect_applied_claims(claims: &BTreeMap<String, ResolvedClaim>, d: &mut Decision) {
    for id in &d.applied_claim_ids {
        if let Some(claim) = claims.get(id) {
            if let Some(r) = reference_id(claim) {
                d.source_ids.push(format!("context:{r}"));
            }
        }
    }
    d.source_ids.sort();
    d.source_ids.dedup();
}

fn include_reference_sources(
    bound: &Option<BoundContext>,
    claims: &mut BTreeMap<String, ResolvedClaim>,
    sources: &mut BTreeMap<String, SourceRecord>,
    claim: ResolvedClaim,
) -> Result<()> {
    if let Some(bound) = bound {
        add_reference_sources(&claim, bound, sources)?;
    }
    claims.insert(claim.id.clone(), claim);
    Ok(())
}

fn evaluation_coverage(evidence: &SavedEvidence) -> Coverage {
    Coverage {
        collection_outcome: evidence.collection_outcome().into(),
        input_count: 1,
        target_count: evidence.targets().len(),
        unknown_identity_or_parameters_targets: evidence
            .targets()
            .iter()
            .filter(|t| {
                t.technical.algorithm.identifier == "unknown"
                    || !t.technical.algorithm.parameters_known
            })
            .count(),
        unresolved_target_count: evidence.targets().iter().filter(|t| !t.bindable).count(),
        limits: if evidence.input().format == InputFormat::InventoryV1 {
            vec!["inventory_not_exhaustive".into()]
        } else {
            vec!["one_saved_attempt_not_endpoint_coverage".into()]
        },
    }
}

fn evaluation_timestamp(as_of: &str) -> Result<String> {
    Ok(chrono::DateTime::parse_from_rfc3339(as_of)
        .map_err(|_| Error::InvalidTime)?
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

fn catalog_version(knowledge: Option<&super::knowledge::KnowledgeUse>) -> Version {
    Version {
        id: if knowledge.is_some() {
            crate::knowledge::CATALOG_ID
        } else {
            CATALOG_ID
        }
        .into(),
        version: knowledge
            .map(|k| k.snapshot.manifest().assessment_catalog_version.as_str())
            .unwrap_or(CATALOG_VERSION)
            .into(),
    }
}

fn policy_version(knowledge: Option<&super::knowledge::KnowledgeUse>) -> Version {
    Version {
        id: if knowledge.is_some() {
            KNOWLEDGE_POLICY_ID
        } else {
            POLICY_ID
        }
        .into(),
        version: if knowledge.is_some() {
            KNOWLEDGE_POLICY_VERSION
        } else {
            POLICY_VERSION
        }
        .into(),
    }
}
fn timestamp(value: &str) -> Result<i64> {
    chrono::DateTime::parse_from_rfc3339(value)
        .map(|d| d.timestamp())
        .map_err(|_| Error::InvalidTime)
}
fn value<'a>(c: Option<&'a TargetContext>, field: &str) -> Option<&'a Value> {
    c?.claim(field)?.active_value()
}
fn text<'a>(c: Option<&'a TargetContext>, field: &str) -> Option<&'a str> {
    value(c, field)?.as_str()
}
fn boolean(c: Option<&TargetContext>, field: &str) -> Option<bool> {
    value(c, field)?.as_bool()
}
fn effective_purpose(t: &Target, c: Option<&TargetContext>) -> Purpose {
    if c.is_some_and(|c| c.purpose_conflicting) || t.technical.algorithm.identifier == "unknown" {
        return Purpose::Unknown;
    }
    effective_from_usage(t, text(c, "use_case"))
}
fn effective_from_usage(t: &Target, usage: Option<&str>) -> Purpose {
    let actual = t.technical.algorithm.purpose;
    let claimed = usage
        .and_then(UseCase::declared)
        .unwrap_or_default()
        .purpose();
    if actual != Purpose::Unknown {
        actual
    } else if matches!(t.technical.algorithm.identifier.as_str(), "RSA" | "EC")
        && matches!(claimed, Purpose::Signature | Purpose::KeyEstablishment)
    {
        claimed
    } else {
        Purpose::Unknown
    }
}
/// Input-question hints only. Reuse the evaluator's prerequisite vocabulary;
/// these do not establish active claims, readiness or an assessment decision.
pub fn input_support_fields(t: &Target, usage: Option<&str>) -> Result<Vec<&'static str>> {
    if usage.is_some_and(|s| UseCase::declared(s).is_none()) {
        return Err(Error::InvalidInput);
    }
    Ok(support_requirements(
        t,
        usage,
        effective_from_usage(t, usage),
    ))
}

fn requirements(t: &Target, c: Option<&TargetContext>, p: Purpose) -> Vec<&'static str> {
    support_requirements(t, text(c, "use_case"), p)
}
fn support_requirements(t: &Target, usage: Option<&str>, p: Purpose) -> Vec<&'static str> {
    let mut fields = vec!["runtime", "provider", "parameters"];
    if matches!(p, Purpose::KeyEstablishment | Purpose::Signature) {
        fields.extend(["peer", "protocol"]);
    } else if p == Purpose::Encryption {
        fields.push("protocol");
    }
    if p == Purpose::Signature && usage == Some("jwt") {
        fields.extend(["jose", "verifiers"]);
    }
    if p == Purpose::Signature
        && (usage == Some("pki") || t.source_ref.role.starts_with("certificate"))
    {
        fields.push("pki");
    }
    fields
}

fn classical_concern(t: &Target, p: Purpose) -> bool {
    t.technical
        .algorithm
        .classical_concerns
        .iter()
        .any(|s| match s.as_str() {
            "public_key_below_local_minimum" | "signature_uses_weak_collision_digest" => true,
            "weak_collision_resistance" => p == Purpose::Signature,
            _ => false,
        })
}
fn adequate_use(t: &Target, c: Option<&TargetContext>) -> bool {
    t.observation.usage == "negotiated"
        && t.observation.assurance == "collector_reported_verified_session"
        || matches!(text(c, "usage_state"), Some("active" | "planned"))
}
fn bounded_no_concern(
    t: &Target,
    knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
    date: &str,
    trace: &mut BTreeSet<String>,
) -> bool {
    let a = &t.technical.algorithm;
    if !a.parameters_known
        || a.identifier == "unknown"
        || a.classical_concern_codes().next().is_some()
        || a.knowledge_uncertainty().next().is_some()
    {
        return false;
    }
    if t.source_ref.role == "negotiated_key_establishment"
        && t.observation.assurance == "collector_reported_verified_session"
    {
        if let Some(kb) = knowledge {
            if a.quantum != QuantumExposure::Unknown {
                return true;
            }
            if a.construction != "hybrid" {
                return false;
            }
            let pqc_scan_knowledge::Resolution::Known(record) =
                kb.identify_at("construction", &a.identifier, date)
            else {
                return false;
            };
            trace.insert(record.id.clone());
            check_claims(date, trace, record, kb);
            return matches!(
                kb.assessment(
                    &record.id,
                    "negotiated_hybrid_monitor",
                    &BTreeMap::new(),
                    date
                ),
                pqc_scan_knowledge::Resolution::Known(pqc_scan_knowledge::FactValue::Boolean(true))
            );
        }
        // Frozen v1 validation retains its original local policy vocabulary.
        return has_quantum_classification(a);
    }
    known_target_exposure(t, a)
}

fn has_quantum_classification(a: &AlgorithmAssessment) -> bool {
    a.quantum != QuantumExposure::Unknown
        || a.construction == "hybrid"
            && matches!(
                a.standardization.as_str(),
                "rfc_standard" | "rfc_informational"
            )
}

fn known_target_exposure(t: &Target, a: &AlgorithmAssessment) -> bool {
    a.quantum != QuantumExposure::Unknown
        && t.observation.assurance != "unauthenticated_advertisement"
        && t.observation.assurance != "unknown"
        && matches!(
            t.observation.collection_outcome.as_str(),
            "complete" | "completed"
        )
        && (!t.source_ref.role.starts_with("certificate")
            || t.technical.encoding_assurance == "known")
}

fn check_claims(
    date: &str,
    trace: &mut BTreeSet<String>,
    record: &pqc_scan_knowledge::Record,
    kb: &pqc_scan_knowledge::KnowledgeSnapshot,
) {
    for (claim, _) in kb.claims_for(&record.id, &BTreeMap::new(), date) {
        if matches!(&claim.body, pqc_scan_knowledge::Body::Assessment { property, .. }
            if property == "negotiated_hybrid_monitor")
        {
            trace.insert(claim.id.clone());
        }
    }
}

// Ordered advisory rows P1–P8. P4 has distinct reasons and evidence sets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Advisory {
    Outside,
    Classical,
    Deadline,
    CriticalSigning,
    Protection(&'static [&'static str]),
    Refresh,
    Plan,
    Monitor,
    Unresolved,
}

impl Advisory {
    fn outcome(self) -> (Urgency, &'static str, &'static [&'static str]) {
        match self {
            Self::Outside => (
                Urgency::NotApplicable,
                "outside_declared_scope",
                &["applicability"],
            ),
            Self::Classical => (Urgency::Urgent, "known_classical_concern", &[]),
            Self::Deadline => (
                Urgency::Urgent,
                "deadline_reached_or_lead_time_boundary",
                &["deadline", "migration_lead_seconds"],
            ),
            Self::CriticalSigning => (
                Urgency::Urgent,
                "critical_use_declared",
                &["business_critical"],
            ),
            Self::Protection(fields) => (
                Urgency::Urgent,
                "long_protection_or_historical_ciphertext",
                fields,
            ),
            Self::Refresh => (
                Urgency::Urgent,
                "stale_urgent_claim_requires_refresh",
                &["deadline"],
            ),
            Self::Plan => (
                Urgency::Plan,
                "known_concern_plan",
                &["business_critical", "deadline"],
            ),
            Self::Monitor => (Urgency::Monitor, "bounded_role_no_known_concern", &[]),
            Self::Unresolved => (Urgency::Undetermined, "insufficient_information", &[]),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Deadline {
    Undeclared,
    ExplicitlyNone,
    MissingLead,
    WithinLead,
    Later,
    Unresolved,
}

fn deadline_status(c: Option<&TargetContext>, now: i64) -> Result<Deadline> {
    let horizon = value(c, "migration_lead_seconds")
        .and_then(Value::as_u64)
        .map(|lead| now.checked_add(lead as i64).ok_or(Error::InvalidTime))
        .transpose()?;
    let Some(deadline) = value(c, "deadline") else {
        return Ok(Deadline::Undeclared);
    };
    if deadline["kind"] == "none" {
        return Ok(Deadline::ExplicitlyNone);
    }
    let Some(at) = deadline["at"].as_str().filter(|_| deadline["kind"] == "at") else {
        return Ok(Deadline::Unresolved);
    };
    let due = timestamp(at)?;
    Ok(match horizon {
        None => Deadline::MissingLead,
        Some(end) if due <= end => Deadline::WithinLead,
        Some(_) => Deadline::Later,
    })
}

struct DeclaredUse<'a> {
    target: &'a Target,
    context: Option<&'a TargetContext>,
    purpose: Purpose,
    conflict: bool,
    applicable: bool,
    known: bool,
    active: bool,
    confidentiality: bool,
    deadline: Deadline,
    stale_due: bool,
    protection_until: Option<i64>,
    now: i64,
}

impl<'a> DeclaredUse<'a> {
    fn resolve(t: &'a Target, c: Option<&'a TargetContext>, now: i64) -> Result<Self> {
        let purpose = effective_purpose(t, c);
        Ok(Self {
            target: t,
            context: c,
            purpose,
            conflict: c.is_some_and(|c| c.purpose_conflicting),
            applicable: text(c, "applicability") == Some("applicable"),
            known: text(c, "use_case").is_some() && purpose != Purpose::Unknown,
            active: matches!(text(c, "usage_state"), Some("active" | "planned")),
            confidentiality: matches!(purpose, Purpose::KeyEstablishment | Purpose::Encryption),
            deadline: deadline_status(c, now)?,
            stale_due: stale_deadline_claim(c, now)?,
            protection_until: value(c, "confidentiality_until")
                .and_then(Value::as_str)
                .map(timestamp)
                .transpose()?,
            now,
        })
    }

    fn urgent_use(&self) -> Option<Advisory> {
        let c = self.context;
        if self.purpose == Purpose::Signature
            && self.active
            && boolean(c, "business_critical") == Some(true)
        {
            return Some(Advisory::CriticalSigning);
        }
        if !self.confidentiality || boolean(c, "confidential") != Some(true) {
            return None;
        }
        if boolean(c, "historical_ciphertext") == Some(true) {
            return Some(Advisory::Protection(&[
                "confidential",
                "historical_ciphertext",
            ]));
        }
        (self.active && self.protection_until.is_some_and(|d| d > self.now)).then_some(
            Advisory::Protection(&["confidential", "confidentiality_until"]),
        )
    }

    fn can_plan(&self) -> bool {
        boolean(self.context, "business_critical") == Some(false)
            && matches!(self.deadline, Deadline::ExplicitlyNone | Deadline::Later)
            && (!self.confidentiality
                || boolean(self.context, "confidential") == Some(false)
                || self.protection_until.is_some_and(|d| d <= self.now)
                    && boolean(self.context, "historical_ciphertext") == Some(false))
    }

    fn advisory(
        &self,
        classical: bool,
        concern: bool,
        knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
        date: &str,
        trace: &mut BTreeSet<String>,
    ) -> Advisory {
        if text(self.context, "applicability") == Some("not_applicable") {
            Advisory::Outside
        } else if classical {
            Advisory::Classical
        } else if concern {
            self.concern_row()
        } else if self.applicable
            && self.known
            && adequate_use(self.target, self.context)
            && bounded_no_concern(self.target, knowledge, date, trace)
        {
            Advisory::Monitor
        } else {
            Advisory::Unresolved
        }
    }
    fn concern_row(&self) -> Advisory {
        if self.applicable && self.deadline == Deadline::WithinLead {
            return Advisory::Deadline;
        }
        if self.applicable && self.known {
            if let Some(row) = self.urgent_use() {
                return row;
            }
        }
        if self.stale_due {
            Advisory::Refresh
        } else if self.applicable && self.known && self.can_plan() {
            Advisory::Plan
        } else {
            Advisory::Unresolved
        }
    }

    fn missing_policy(&self, fields: &mut Vec<&'static str>, missing: &mut BTreeSet<String>) {
        let c = self.context;
        match self.deadline {
            Deadline::Undeclared => {
                fields.push("deadline");
                missing.insert("deadline".into());
            }
            Deadline::MissingLead => {
                fields.extend(["deadline", "migration_lead_seconds"]);
                missing.insert("migration_lead_seconds".into());
            }
            _ => {}
        }
        if boolean(c, "business_critical").is_none() {
            missing.insert("business_critical".into());
            fields.push("business_critical");
        }
        if self.confidentiality {
            self.missing_protection(fields, missing);
        }
    }

    fn missing_protection(&self, fields: &mut Vec<&'static str>, missing: &mut BTreeSet<String>) {
        match boolean(self.context, "confidential") {
            None => {
                missing.insert("confidential".into());
                fields.push("confidential");
            }
            Some(true)
                if boolean(self.context, "historical_ciphertext") != Some(true)
                    && self.protection_until.is_none_or(|d| d <= self.now) =>
            {
                for field in ["confidentiality_until", "historical_ciphertext"] {
                    if value(self.context, field).is_none() {
                        missing.insert(field.into());
                    }
                    fields.push(field);
                }
            }
            _ => {}
        }
    }

    fn planning_evidence(&self, fields: &mut Vec<&'static str>) {
        if self.deadline == Deadline::Later {
            fields.push("migration_lead_seconds");
        }
        if self.confidentiality {
            fields.push("confidential");
            if boolean(self.context, "confidential") != Some(false) {
                fields.extend(["confidentiality_until", "historical_ciphertext"]);
            }
        }
    }
}

impl DecisionEvidence<'_> {
    fn record_use(&self, fields: &mut Vec<&'static str>, missing: &mut BTreeSet<String>) {
        if self.context.is_none() {
            missing.insert("context.binding".into());
        }
        for field in ["applicability", "use_case"] {
            if value(self.context, field).is_none() {
                missing.insert(field.into());
            }
            fields.push(field);
        }
        if !adequate_use(self.target, self.context)
            && self.row != Advisory::Refresh
            && text(self.context, "usage_state").is_none()
        {
            missing.insert("usage_state".into());
        }
        if value(self.context, "usage_state").is_some() {
            fields.push("usage_state");
        }
        if self.purpose == Purpose::Signature
            && value(self.context, "signature_verification_until").is_some()
        {
            fields.push("signature_verification_until");
        }
        self.record_technical_gaps(missing);
    }

    fn action(
        &self,
        usage: &DeclaredUse<'_>,
        stale: bool,
        urgency: Urgency,
        readiness: Readiness,
    ) -> ActionKind {
        match self.row {
            Advisory::Outside => ActionKind::None,
            Advisory::Monitor => ActionKind::Monitor,
            _ if self.requires_investigation(usage.conflict, usage.applicable, stale) => {
                ActionKind::Investigate
            }
            _ => match (readiness, urgency) {
                (Readiness::Blocked, _) => ActionKind::Unblock,
                (Readiness::Ready, Urgency::Urgent) => ActionKind::Migrate,
                (Readiness::Ready, Urgency::Plan) => ActionKind::Plan,
                _ => ActionKind::Investigate,
            },
        }
    }
}

#[derive(Default)]
struct SupportReview {
    missing: BTreeSet<String>,
    used: BTreeMap<String, ResolvedClaim>,
    blockers: Vec<String>,
    candidates: Vec<Candidate>,
}

impl SupportReview {
    fn assess(
        &mut self,
        usage: &DeclaredUse<'_>,
        digest: &str,
        knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
        date: &str,
        trace: &mut BTreeSet<String>,
        concern: bool,
    ) -> Result<Readiness> {
        let c = usage.context;
        let t = usage.target;
        let mut required: Vec<String> = requirements(t, c, usage.purpose)
            .into_iter()
            .map(str::to_owned)
            .collect();
        if concern && usage.purpose != Purpose::Unknown {
            self.candidates = make_candidates(t, c, digest, &mut required, knowledge, date, trace)?;
        }
        let lacks_candidate = knowledge.is_some() && concern && self.candidates.is_empty();
        if lacks_candidate {
            self.missing.insert("migration.candidate".into());
        }
        let complete = required_claims(
            c,
            &mut self.missing,
            &mut self.used,
            &mut self.blockers,
            &required,
        );
        Ok(
            match (
                self.blockers.is_empty(),
                lacks_candidate,
                usage.known,
                complete,
            ) {
                (false, ..) => Readiness::Blocked,
                (true, false, true, true) => Readiness::Ready,
                _ => Readiness::Unknown,
            },
        )
    }
}

fn decide(
    t: &Target,
    c: Option<&TargetContext>,
    digest: &str,
    as_of: &str,
    now: i64,
    knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
    trace: &mut BTreeSet<String>,
) -> Result<(Decision, Vec<Candidate>, Vec<ResolvedClaim>)> {
    let usage = DeclaredUse::resolve(t, c, now)?;
    let classical = classical_concern(t, usage.purpose);
    let concern = classical || t.technical.algorithm.quantum == QuantumExposure::Vulnerable;
    let row = usage.advisory(classical, concern, knowledge, &as_of[..10], trace);
    let evidence = DecisionEvidence {
        target: t,
        purpose: usage.purpose,
        context: c,
        row,
    };
    let mut review = SupportReview::default();
    let (urgency, reason, initial) = row.outcome();
    let mut fields = initial.to_vec();
    if row != Advisory::Outside {
        evidence.record_use(&mut fields, &mut review.missing);
        if row == Advisory::Unresolved && concern && usage.applicable {
            usage.missing_policy(&mut fields, &mut review.missing);
        }
        if row == Advisory::Plan {
            usage.planning_evidence(&mut fields);
        }
    }
    let readiness = if matches!(row, Advisory::Outside | Advisory::Monitor) {
        Readiness::NotApplicable
    } else {
        fields.push("migration_target");
        review.assess(&usage, digest, knowledge, &as_of[..10], trace, concern)?
    };
    collect_claims(c, fields, &mut review.used);
    evidence.finish(&usage, review, readiness, (urgency, reason), digest, as_of)
}

impl DecisionEvidence<'_> {
    fn finish(
        &self,
        usage: &DeclaredUse<'_>,
        review: SupportReview,
        readiness: Readiness,
        (urgency, reason): (Urgency, &str),
        digest: &str,
        as_of: &str,
    ) -> Result<(Decision, Vec<Candidate>, Vec<ResolvedClaim>)> {
        let SupportReview {
            missing,
            mut used,
            blockers,
            candidates: cs,
        } = review;
        let stale = used.values().any(|c| c.freshness != ClaimFreshness::Active);
        let information = information_status(usage.conflict, self.row, &missing, stale);
        let action = self.action(usage, stale, urgency, readiness);
        let mut reasons = vec![reason.to_string()];
        self.append_limits(&mut reasons);
        if stale {
            reasons.push("stale_claim".into());
        }
        if usage.conflict {
            reasons.push("purpose_mismatch".into());
        }
        if reasons.len().max(missing.len()) > 16 || cs.len() > 4 {
            return Err(Error::ResourceLimit);
        }
        let mut source_ids = self.target.technical.algorithm.source_ids.clone();
        source_ids.push("F14".into());
        if fields_time(&used) {
            source_ids.push("F13".into());
        }
        // Planning metadata must not influence policy or freshness.
        if let Some(goal) = self
            .context
            .and_then(|ctx| ctx.claim("migration_goal_month"))
        {
            used.insert(goal.id.clone(), goal.clone());
        }
        let d = Decision {
            id: decision_id(&self.target.id, digest, as_of),
            target_id: self.target.id.clone(),
            system_id: self.context.map(|c| c.system_id.clone()),
            urgency,
            information,
            readiness,
            reason_codes: reasons,
            missing_inputs: missing.into_iter().collect(),
            applied_claim_ids: used.keys().cloned().collect(),
            action: selected_action(blockers, &cs, action),
            source_ids,
        };
        Ok((d, cs, used.into_values().collect()))
    }
}

fn stale_deadline_claim(c: Option<&TargetContext>, now: i64) -> Result<bool> {
    Ok(c.and_then(|c| c.claim("deadline"))
        .filter(|d| d.freshness == ClaimFreshness::Stale)
        .and_then(|d| d.value.as_ref())
        .filter(|d| d["kind"] == "at")
        .and_then(|d| d["at"].as_str())
        .map(timestamp)
        .transpose()?
        .is_some_and(|d| d <= now))
}

// Evidence available for one selected decision row. Gaps do not erase
// an already established concern or upgrade the assurance of an observation.
struct DecisionEvidence<'a> {
    target: &'a Target,
    purpose: Purpose,
    context: Option<&'a TargetContext>,
    row: Advisory,
}
impl DecisionEvidence<'_> {
    fn record_technical_gaps(&self, missing: &mut BTreeSet<String>) {
        let t = self.target;
        let a = &t.technical.algorithm;
        if a.identifier == "unknown" {
            missing.insert("technical.identity".into());
        }
        if self.row != Advisory::Classical && !a.parameters_known {
            missing.insert("technical.parameters".into());
        }
        if t.source_ref.role.starts_with("certificate")
            && t.technical.encoding_assurance == "unknown"
        {
            missing.insert("technical.encoding".into());
        }
        if self.row == Advisory::Unresolved {
            self.record_unresolved_use(missing);
        }
    }
    fn record_unresolved_use(&self, missing: &mut BTreeSet<String>) {
        let a = &self.target.technical.algorithm;
        if a.knowledge_uncertainty().next().is_some() {
            missing.insert("technical.knowledge_conditions".into());
        }
        if self.purpose != Purpose::Signature
            && a.classical_concerns
                .iter()
                .any(|s| s == "weak_collision_resistance")
        {
            missing.insert("technical.collision_sensitive_use".into());
        }
        if self.target.observation.assurance == "unauthenticated_advertisement" {
            missing.insert("observation.selected_use".into());
        }
    }
    fn requires_investigation(&self, conflict: bool, applicable: bool, stale: bool) -> bool {
        matches!(self.row, Advisory::Refresh | Advisory::Unresolved)
            || conflict
            || stale
            || !adequate_use(self.target, self.context)
            || !applicable
    }
    fn append_limits(&self, reasons: &mut Vec<String>) {
        for code in [
            "reference_only",
            "unauthenticated_advertisement",
            "collection_incomplete",
            "verification_not_completed",
            "unknown_primitive",
            "unknown_parameter_encoding",
            "unknown_binding",
            "combiner_implementation_unverified",
        ] {
            if self.target.limitations.iter().any(|l| l == code) {
                reasons.push(code.into());
            }
        }
        if self.context.is_none() && !reasons.iter().any(|s| s == "unknown_binding") {
            reasons.push("unknown_binding".into());
        }
    }
}
fn collect_claims(
    c: Option<&TargetContext>,
    fields: Vec<&str>,
    used: &mut BTreeMap<String, ResolvedClaim>,
) {
    for field in fields {
        if let Some(claim) = c.and_then(|c| c.claim(field)) {
            used.insert(claim.id.clone(), claim.clone());
        }
    }
}

fn information_status(
    conflict: bool,
    row: Advisory,
    missing: &BTreeSet<String>,
    stale: bool,
) -> Information {
    if row == Advisory::Outside {
        Information::Sufficient
    } else if conflict {
        Information::Conflicting
    } else if !missing.is_empty() || stale || row == Advisory::Unresolved {
        Information::Incomplete
    } else {
        Information::Sufficient
    }
}

fn required_claims(
    c: Option<&TargetContext>,
    missing: &mut BTreeSet<String>,
    used: &mut BTreeMap<String, ResolvedClaim>,
    blockers: &mut Vec<String>,
    required: &[String],
) -> bool {
    let mut complete = true;
    for name in required {
        let field = format!("support.{name}");
        // Unknown/conflicting purpose still retains the universal runtime,
        // provider and parameter prerequisites selected by requirements().
        // An unrelated purpose-specific claim is never consulted here.
        match boolean(c, &field) {
            Some(false) => blockers.push((*name).to_string()),
            Some(true) => {}
            None => {
                complete = false;
                missing.insert(field.clone());
            }
        }
        if let Some(claim) = c.and_then(|c| c.claim(&field)) {
            used.insert(claim.id.clone(), claim.clone());
        }
    }
    complete
}

fn selected_action(blockers: Vec<String>, cs: &[Candidate], action: ActionKind) -> Action {
    Action {
        kind: action,
        candidate_ids: cs.iter().map(|c| c.id.clone()).collect(),
        blocking_prerequisites: blockers,
        validation_steps: match action {
            ActionKind::None | ActionKind::Monitor => vec![],
            ActionKind::Investigate => vec![
                "confirm_actual_use_and_required_purpose".into(),
                "refresh_missing_or_stale_scoped_claims".into(),
            ],
            ActionKind::Unblock => vec![
                "resolve_declared_blocking_prerequisites".into(),
                "validate_implementation_and_interoperability_separately".into(),
            ],
            _ => vec![
                "verify_exact_parameters_and_protocol_encoding".into(),
                "test_runtime_provider_peer_and_rollout".into(),
            ],
        },
    }
}

fn fields_time(used: &BTreeMap<String, ResolvedClaim>) -> bool {
    used.values().any(|c| {
        matches!(
            c.field.as_str(),
            "deadline"
                | "migration_lead_seconds"
                | "confidentiality_until"
                | "signature_verification_until"
                | "historical_ciphertext"
        )
    })
}

fn make_candidates(
    t: &Target,
    c: Option<&TargetContext>,
    digest: &str,
    required: &mut Vec<String>,
    knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
    date: &str,
    trace: &mut BTreeSet<String>,
) -> Result<Vec<Candidate>> {
    let p = effective_purpose(t, c);
    let Some(usage) = candidate_usage(c, p) else {
        return Ok(vec![]);
    };
    let context = crate::policy::AssessmentContext::for_use(
        UseCase::declared(usage).ok_or(Error::InvalidInput)?,
    );
    let mut algorithm = t.technical.algorithm.clone();
    algorithm.purpose = p;
    let candidates = candidate_assessments(knowledge, date, trace, context, algorithm);
    let mut selected = Vec::new();
    for old in candidates {
        if let Some(kb) = knowledge {
            if !candidate_claim_scope_matches(&old.identifier, usage, c, kb, date, trace) {
                continue;
            }
            for prerequisite in old.prerequisites {
                let name = prerequisite_name(prerequisite);
                if !required.contains(&name) {
                    required.push(name);
                }
            }
        }
        selected.push(Candidate {
            id: candidate_id(&t.id, digest, &old.identifier, old.purpose),
            target_id: t.id.clone(),
            identifier: old.identifier,
            purpose: old.purpose,
            status: old.status,
            parameter_selection: old.parameter_selection,
            prerequisites: Vec::new(),
            validation_steps: old.validation_steps,
            source_ids: old.source_ids,
        });
    }
    // All options for the target use the same ordered union of requirements.
    for candidate in &mut selected {
        candidate.prerequisites = prerequisites(c, required);
    }
    Ok(selected)
}

fn candidate_usage(c: Option<&TargetContext>, p: Purpose) -> Option<&str> {
    Some(text(c, "use_case").unwrap_or(match p {
        Purpose::KeyEstablishment => "key_establishment",
        Purpose::Signature => "signature",
        Purpose::Encryption => "encryption",
        Purpose::Hash => "hashing",
        Purpose::Unknown => return None,
    }))
}

fn candidate_assessments(
    knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
    date: &str,
    trace: &mut BTreeSet<String>,
    context: crate::policy::AssessmentContext,
    algorithm: AlgorithmAssessment,
) -> Vec<crate::policy::MigrationCandidate> {
    knowledge
        .map(|kb| crate::policy::candidates_with_knowledge(&algorithm, &context, kb, date, trace))
        .unwrap_or_else(|| crate::policy::candidates(&algorithm, &context))
}

fn prerequisite_name(prerequisite: crate::policy::Prerequisite) -> String {
    match prerequisite.name.as_str() {
        "runtime_api" => "runtime",
        "provider_implementation" => "provider",
        "parameter_agreement" => "parameters",
        "peer_capability" => "peer",
        "protocol_binding" => "protocol",
        "jose_identifier_and_encoding" => "jose",
        "verifier_rollout" => "verifiers",
        "certificate_algorithm_binding" | "issuer_and_trust_store_support" => "pki",
        name => name,
    }
    .to_string()
}

// The v1 support booleans describe its configured path, not every future KB
// alternative. A missing configuration retains the v1 family vocabulary only
// when known support claims would otherwise be applied to a candidate.
fn candidate_claim_scope_matches(
    identifier: &str,
    usage: &str,
    context: Option<&TargetContext>,
    kb: &pqc_scan_knowledge::KnowledgeSnapshot,
    date: &str,
    trace: &mut BTreeSet<String>,
) -> bool {
    let Some(configuration) = value(context, "migration_target") else {
        return unconfigured_scope_matches(identifier, usage, context);
    };
    if configuration["use_case"].as_str() != Some(usage) {
        return false;
    }
    let Some(family) = configuration["algorithm"].as_str() else {
        return false;
    };
    if identifier == family {
        return true;
    }
    if configuration["parameters"].as_str() != Some(identifier) {
        return false;
    }
    let mut record = ["named", "family"].into_iter().find_map(|namespace| {
        match kb.identify_at(namespace, identifier, date) {
            pqc_scan_knowledge::Resolution::Known(record) => Some(record),
            _ => None,
        }
    });
    for _ in 0..=8 {
        let Some(current) = record else {
            return false;
        };
        trace.insert(current.id.clone());
        let pqc_scan_knowledge::Body::Algorithm {
            legacy, family_ref, ..
        } = &current.body
        else {
            return false;
        };
        if legacy.identifier == family {
            return true;
        }
        record = family_ref
            .as_deref()
            .and_then(|id| kb.verified_at(id, date));
    }
    false
}

fn unconfigured_scope_matches(
    identifier: &str,
    usage: &str,
    context: Option<&TargetContext>,
) -> bool {
    !super::context::SUPPORT_NAMES
        .iter()
        .any(|name| boolean(context, &format!("support.{name}")).is_some())
        || super::context::context_v1_configuration_allowed(usage, identifier)
}
fn prerequisites(c: Option<&TargetContext>, names: &[String]) -> Vec<Prerequisite> {
    names
        .iter()
        .map(|name| {
            let field = format!("support.{name}");
            Prerequisite {
                name: name.clone(),
                claimed_support: boolean(c, &field),
                applied_claim_ids: c
                    .and_then(|c| c.claim(&field))
                    .map(|c| vec![c.id.clone()])
                    .unwrap_or_default(),
            }
        })
        .collect()
}
fn target_sources(
    target: &Target,
    sources: &mut BTreeMap<String, SourceRecord>,
    kb: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
    date: &str,
    trace: &mut BTreeSet<String>,
) -> Result<()> {
    add_algorithm_sources_selected(&target.technical.algorithm, sources, kb, date, trace)?;
    if let Some(id) = &target.technical.protocol_ref {
        add_source_selected(id, sources, kb, date, trace)?;
    }
    Ok(())
}
fn add_algorithm_sources_selected(
    a: &AlgorithmAssessment,
    sources: &mut BTreeMap<String, SourceRecord>,
    knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
    date: &str,
    trace: &mut BTreeSet<String>,
) -> Result<()> {
    for id in &a.source_ids {
        add_source_selected(id, sources, knowledge, date, trace)?;
    }
    for c in &a.components {
        add_algorithm_sources_selected(&c.assessment, sources, knowledge, date, trace)?;
    }
    Ok(())
}
fn add_source(id: &str, sources: &mut BTreeMap<String, SourceRecord>) -> Result<()> {
    add_source_selected(id, sources, None, "", &mut BTreeSet::new())
}
fn add_source_selected(
    id: &str,
    sources: &mut BTreeMap<String, SourceRecord>,
    knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
    date: &str,
    trace: &mut BTreeSet<String>,
) -> Result<()> {
    if id.starts_with("src:") {
        let record = knowledge
            .and_then(|kb| kb.verified_at(id, date))
            .ok_or(Error::InvalidReference)?;
        let pqc_scan_knowledge::Body::Source { edition, uri, .. } = &record.body else {
            return Err(Error::InvalidReference);
        };
        trace.insert(record.id.clone());
        sources.entry(id.into()).or_insert_with(|| SourceRecord { id: id.into(), edition: edition.clone(), clause: "See cited claim locators in the exact knowledge snapshot.".into(), uri: Some(uri.clone()), local_source_id: None, scope_limit: "Knowledge claim scope applies; this does not attest collection, deployment or implementation validation.".into() });
        return Ok(());
    }
    let insert = |edition: &str, clause: &str, uri: &str, scope_limit: &str| {
        projected_source(id, edition, clause, uri, scope_limit)
    };
    let projected = if let Some(s) = super::technical::local_source(id) {
        insert(s.edition, s.clause, s.uri, s.scope_limit)
    } else if let Some(kb) = knowledge {
        verified_projection(id, date, trace, insert, kb)?
    } else {
        // Historical v1 validation/public compatibility chooses its own bundled API.
        let s = source(id).ok_or(Error::InvalidReference)?;
        insert(s.edition, s.clause, s.uri, s.scope_limit)
    };
    sources.entry(id.into()).or_insert(projected);
    Ok(())
}

fn projected_source(
    id: &str,
    edition: &str,
    clause: &str,
    uri: &str,
    scope_limit: &str,
) -> SourceRecord {
    let remote = uri.starts_with("https://");
    SourceRecord {
        id: id.into(),
        edition: edition.into(),
        clause: clause.into(),
        uri: remote.then(|| uri.into()),
        local_source_id: (!remote).then(|| uri.into()),
        scope_limit: scope_limit.into(),
    }
}

fn verified_projection(
    id: &str,
    date: &str,
    trace: &mut BTreeSet<String>,
    insert: impl Fn(&str, &str, &str, &str) -> SourceRecord,
    kb: &pqc_scan_knowledge::KnowledgeSnapshot,
) -> Result<SourceRecord> {
    let p = kb
        .source_projection(id, date)
        .ok_or(Error::InvalidReference)?;
    trace.insert(p.record.id.clone());
    trace.extend(p.record.evidence.iter().map(|e| e.source_ref.clone()));
    Ok(insert(p.edition, p.clause, p.uri, p.scope_limit))
}

fn reference_id(claim: &ResolvedClaim) -> Option<&str> {
    claim
        .value
        .as_ref()
        .filter(|_| claim.field == "deadline")
        .and_then(|v| v["reference_id"].as_str())
}
fn add_reference_sources(
    claim: &ResolvedClaim,
    context: &BoundContext,
    sources: &mut BTreeMap<String, SourceRecord>,
) -> Result<()> {
    let ids = [claim.provenance.reference_id(), reference_id(claim)];
    for id in ids.into_iter().flatten() {
        let r: &ContextReference = context
            .references()
            .iter()
            .find(|r| r.id == id)
            .ok_or(Error::InvalidReference)?;
        let key = format!("context:{id}");
        sources.entry(key.clone()).or_insert_with(|| SourceRecord {
            id: key,
            edition: r.edition.clone(),
            clause: r.clause.clone(),
            uri: r.https_uri.clone(),
            local_source_id: Some(r.id.clone()),
            scope_limit: "operator_declared_reference_not_independently_verified".into(),
        });
    }
    Ok(())
}

fn decision_id(target: &str, digest: &str, as_of: &str) -> String {
    native_id(
        "migration_decision",
        &[
            target,
            digest,
            CATALOG_ID,
            CATALOG_VERSION,
            POLICY_ID,
            POLICY_VERSION,
            MODEL_ID,
            MODEL_VERSION,
            as_of,
        ],
    )
}
fn candidate_id(target: &str, digest: &str, identifier: &str, purpose: Purpose) -> String {
    let purpose = match purpose {
        Purpose::KeyEstablishment => "key_establishment",
        Purpose::Signature => "signature",
        Purpose::Encryption => "encryption",
        Purpose::Hash => "hash",
        Purpose::Unknown => "unknown",
    };
    native_id(
        "migration_candidate",
        &[
            target,
            digest,
            CATALOG_ID,
            CATALOG_VERSION,
            POLICY_ID,
            POLICY_VERSION,
            identifier,
            purpose,
        ],
    )
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    pub(in crate::migration) fn fixture() -> (SavedEvidence, MigrationContext, MigrationAssessment)
    {
        let mut v: Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../pqc_scan_cli/tests/fixtures/native-v1.golden.json"
        )))
        .unwrap();
        v["run"]["id"] = native_id("scan", &["guard"]).into();
        v["run"]["generated_at"] = "2026-11-17T00:00:00Z".into();
        let asset = native_id("asset", &["guard-rsa"]);
        v["assets"] = json!([{"id":asset,"kind":"algorithm","identity_basis":"normalized_identifier_and_reported_parameters","attributes":{"identifier":"RSA","namespace":"named","purpose":"reference","parameters":{"key_bits":"2048"}},"relations":[],"uncertainty":[]}]);
        let mut observation = v["observations"][0].clone();
        observation["id"] = native_id("observation", &["guard"]).into();
        observation["asset_ids"] = json!([asset]);
        observation["identity_confidence"] = "weak_structural_anchor".into();
        v["observations"] = json!([observation]);
        for name in [
            "legacy_associations",
            "legacy_loss_records",
            "unassociated_observation_ids",
        ] {
            v[name] = json!([]);
        }
        let evidence =
            SavedEvidence::from_bytes(&serde_json::to_vec(&v).unwrap(), InputFormat::InventoryV1)
                .unwrap();
        let provenance = json!({"source_kind":"operator_claim","actor_id":"owner","asserted_at":"2026-11-17T00:00:00Z","valid_until":"2027-11-17T00:00:00Z"});
        let claim = |value: Value| json!({"state":"known","value":value,"provenance":provenance});
        let c = json!({"format":"pqc-scan.migration-context","version":1,"input":{"format":"inventory-v1","sha256":evidence.input().sha256},"organization_id":"org","systems":[{"id":"system"}],"bindings":[{"target_id":evidence.targets()[0].id,"system_id":"system","claims":{"applicability":claim(json!("applicable")),"use_case":claim(json!("signature")),"usage_state":claim(json!("active")),"business_critical":claim(json!(true)),"support":{"runtime":claim(json!(true)),"provider":claim(json!(true)),"parameters":claim(json!(true)),"peer":claim(json!(false)),"protocol":claim(json!(true))}}}]});
        let context = MigrationContext::from_bytes(&serde_json::to_vec(&c).unwrap()).unwrap();
        let report = evaluate(&evidence, Some(&context), "2026-11-18T00:00:00Z").unwrap();
        (evidence, context, report)
    }
    #[test]
    fn legacy_references_are_bound_without_a_knowledge_replay() {
        let (mut evidence, context, report) = fixture();
        evidence.knowledge = None;
        // A v1 document has local source IDs and derives its decision and
        // option IDs from the context digest without a knowledge selection.
        let mut valid = report;
        valid.version = 1;
        valid.knowledge = None;
        valid.catalog = catalog_version(None);
        valid.policy = policy_version(None);
        evidence.targets[0].technical.algorithm.source_ids = vec!["F14".into()];
        valid.targets = evidence.targets.clone();
        let target = &valid.targets[0];
        let bound = context.bind(&evidence, valid.as_of()).unwrap();
        let actual = bound.target(&target.id);
        let purpose = effective_purpose(target, actual);
        let required: Vec<_> = requirements(target, actual, purpose)
            .into_iter()
            .map(String::from)
            .collect();
        let mut candidate = valid.candidates.remove(0);
        candidate.id = candidate_id(&target.id, context.sha256(), &candidate.identifier, purpose);
        candidate.source_ids = vec!["F14".into()];
        candidate.prerequisites = prerequisites(actual, &required);
        let decision = &mut valid.decisions[0];
        decision.id = decision_id(&target.id, context.sha256(), &valid.as_of);
        decision.action.candidate_ids = vec![candidate.id.clone()];
        decision.source_ids = vec!["F14".into()];
        valid.candidates = vec![candidate];
        let mut sources = BTreeMap::new();
        add_source("F14", &mut sources).unwrap();
        valid.sources = sources.into_values().collect();
        assert!(valid.knowledge().is_none());
        assert_eq!(valid.version, 1);
        valid.validate_for(&evidence, Some(&context)).unwrap();
        assert!(valid.validate_for(&evidence, None).is_err());
        let reject = |bad: MigrationAssessment| {
            assert!(matches!(
                bad.validate_for(&evidence, Some(&context)),
                Err(Error::InvalidReference)
            ));
        };
        let mut wrong = valid.clone();
        wrong
            .claims
            .iter_mut()
            .find(|c| c.field == "business_critical")
            .unwrap()
            .value = Some(json!(false));
        reject(wrong);
        let mut wrong = valid.clone();
        wrong.candidates[0].prerequisites[0]
            .applied_claim_ids
            .clear();
        reject(wrong);
        let mut wrong = valid.clone();
        wrong.candidates[0].identifier.push_str("-substitution");
        reject(wrong);
        let mut wrong = valid.clone();
        wrong.sources[0].scope_limit.clear();
        reject(wrong);
        let mut wrong = valid.clone();
        wrong.decisions[0].action.candidate_ids.clear();
        assert!(wrong.validate_references().is_err());
        reject(wrong);
        let mut wrong = valid.clone();
        wrong.decisions[0].applied_claim_ids.push("missing".into());
        assert!(wrong.validate_references().is_err());
        reject(wrong);
        let mut wrong = valid.clone();
        wrong.claims.push(wrong.claims[0].clone());
        assert!(wrong.validate_references().is_err());
        reject(wrong);
        let mut wrong = valid.clone();
        wrong.decisions[0].applied_claim_ids.clear();
        reject(wrong);
        let mut wrong = valid;
        wrong.catalog.version.push_str(".other");
        reject(wrong);
    }
    #[test]
    fn output_validation_rejects_missing_duplicate_extra_and_substituted_references() {
        let (e, c, valid) = fixture();
        assert!(valid.validate_for(&e, Some(&c)).is_ok());
        let mut bad = valid.clone();
        bad.decisions.clear();
        assert!(bad.validate_for(&e, Some(&c)).is_err());
        let mut bad = valid.clone();
        bad.decisions.push(bad.decisions[0].clone());
        assert!(bad.validate_for(&e, Some(&c)).is_err());
        let mut bad = valid.clone();
        bad.targets[0].id = native_id("migration_target", &["missing"]);
        assert!(bad.validate_for(&e, Some(&c)).is_err());
        let mut bad = valid.clone();
        bad.sources.clear();
        assert!(bad.validate_for(&e, Some(&c)).is_err());
        let mut bad = valid.clone();
        bad.sources[0].scope_limit = "scanner_verified".into();
        assert!(bad.validate_for(&e, Some(&c)).is_err());
        let mut bad = valid.clone();
        bad.claims.clear();
        assert!(bad.validate_for(&e, Some(&c)).is_err());
        let mut bad = valid.clone();
        let mut extra = bad.claims[0].clone();
        extra.id = native_id("migration_claim", &["extra"]);
        bad.claims.push(extra);
        assert!(bad.validate_for(&e, Some(&c)).is_err());
        let mut bad = valid.clone();
        bad.claims
            .iter_mut()
            .find(|c| c.field == "business_critical")
            .unwrap()
            .value = Some(json!(false));
        assert!(bad.validate_for(&e, Some(&c)).is_err());
        let mut bad = valid.clone();
        bad.candidates[0].id = native_id("migration_candidate", &["missing"]);
        assert!(bad.validate_for(&e, Some(&c)).is_err());
        let mut bad = valid.clone();
        let peer = bad.candidates[0]
            .prerequisites
            .iter_mut()
            .find(|p| p.name == "peer")
            .unwrap();
        peer.claimed_support = Some(true);
        assert!(bad.validate_for(&e, Some(&c)).is_err());
        let mut bad = valid;
        bad.policy.version = "invalid-version".into();
        assert!(bad.validate_for(&e, Some(&c)).is_err());
    }
}
