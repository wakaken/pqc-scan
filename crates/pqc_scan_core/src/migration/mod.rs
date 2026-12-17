//! Opt-in saved-evidence facts. No collectors, network providers or legacy dispatch.
// The original SC04 model remains an independent test fixture.
#[cfg(test)]
mod attribution;
pub(crate) mod bounded;
mod context;
mod decision;
mod knowledge;
mod native;
mod runtime;
#[cfg(test)]
mod scenarios;
mod technical;
pub mod uses;

use crate::{assessment::AlgorithmAssessment, identity::native_id};
mod error;
mod evidence;
pub use error::{Error, Result};
use evidence::ReprojectionInput;
pub use evidence::{
    InputFormat, InputReference, ObservationFacts, RegistryFact, SavedEvidence, ScanReference,
    SourceReference, Target, TechnicalFacts,
};
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

pub use context::generation::{
    generate_context, generate_context_with_references, ClaimAnswer, ClaimValue, ContextClaims,
    ContextSelection,
};
pub use context::{
    context_v1_configuration_allowed, parse_as_of, BoundContext, ClaimFreshness, ContextReference,
    MigrationContext, Provenance, ResolvedClaim, TargetContext,
};
pub use decision::{
    evaluate, evaluate_with_knowledge, evaluate_with_versions, input_support_fields, Action,
    ActionKind, Candidate, ContextDescriptor, Coverage, Decision, Information, MigrationAssessment,
    Prerequisite, Readiness, SourceRecord, Urgency, Version, VersionSelection, POLICY_ID,
    POLICY_VERSION,
};
pub use technical::{assess_primitive, source, TechnicalSource, CATALOG_ID, CATALOG_VERSION};

impl SavedEvidence {
    /// Project at the first whole second not before saved collection metadata.
    /// Selection is supplied by the caller; this never consults a second KB.
    pub fn from_bytes_with_knowledge_at_collection(
        bytes: &[u8],
        format: InputFormat,
        snapshot: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
    ) -> Result<Self> {
        let as_of = Self::collection_clock(bytes, format)?;
        Self::from_bytes_with_knowledge(bytes, format, snapshot, &as_of)
    }

    fn collection_clock(bytes: &[u8], format: InputFormat) -> Result<String> {
        let value = bounded::parse(bytes, format.byte_limit())?;
        let timestamp = if format == InputFormat::InventoryV1 {
            value["run"]["generated_at"].as_str()
        } else {
            value["generated_at"].as_str()
        }
        .ok_or(Error::InvalidTime)?;
        whole_collection_as_of(timestamp)
    }

    pub fn read_with_knowledge_at_collection(
        path: &Path,
        format: InputFormat,
        snapshot: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
    ) -> Result<Self> {
        let (bytes, file) = bounded::read(path, format.byte_limit())?;
        let as_of = Self::collection_clock(&bytes, format)?;
        let mut result = Self::project_with_knowledge(&bytes, format, snapshot, &as_of)?;
        result.origin = Some(bounded::InputFile::capture(path, file)?);
        Ok(result)
    }
    /// Read historical v1 observations using an explicitly selected KB and date.
    /// Collection identity/assurance is retained; this never re-attests a collector.
    pub fn read_with_knowledge(
        path: &Path,
        format: InputFormat,
        snapshot: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
        as_of: &str,
    ) -> Result<Self> {
        let (bytes, file) = bounded::read(path, format.byte_limit())?;
        let mut result = Self::project_with_knowledge(&bytes, format, snapshot, as_of)?;
        result.origin = Some(bounded::InputFile::capture(path, file)?);
        Ok(result)
    }

    pub fn from_bytes_with_knowledge(
        bytes: &[u8],
        format: InputFormat,
        snapshot: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
        as_of: &str,
    ) -> Result<Self> {
        let mut result = Self::project_with_knowledge(bytes, format, snapshot, as_of)?;
        if format == InputFormat::InventoryV1 {
            result.inventory_bytes = Some(ReprojectionInput(std::sync::Arc::from(bytes)));
        }
        Ok(result)
    }

    fn project_with_knowledge(
        bytes: &[u8],
        format: InputFormat,
        snapshot: std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
        as_of: &str,
    ) -> Result<Self> {
        let as_of = parse_as_of(as_of).map_err(|_| Error::InvalidTime)?;
        let evaluation = knowledge::Evaluation::new(&snapshot, &as_of[..10]);
        let mut result = Self::project_bytes(bytes, format, &evaluation)?;
        if bounded::collection_timestamp(&as_of)?
            < bounded::collection_timestamp(&result.input.collection_time)?
        {
            return Err(Error::InvalidTime);
        }
        let consulted = evaluation.consulted.into_inner();
        result.knowledge = Some(knowledge::KnowledgeUse {
            snapshot,
            as_of,
            consulted,
        });
        Ok(result)
    }

    pub fn knowledge(&self) -> Option<crate::policy::KnowledgeReference> {
        self.knowledge
            .as_ref()
            .map(knowledge::KnowledgeUse::reference)
    }
    pub fn read(path: &Path, format: InputFormat) -> Result<Self> {
        let (bytes, file) = bounded::read(path, format.byte_limit())?;
        let mut result = Self::from_bytes(&bytes, format)?;
        result.inventory_bytes = None;
        result.origin = Some(bounded::InputFile::capture(path, file)?);
        Ok(result)
    }
    pub fn from_bytes(bytes: &[u8], format: InputFormat) -> Result<Self> {
        let snapshot = pqc_scan_knowledge::bundled_shared();
        let date = snapshot.manifest().reference_date.clone();
        let evaluation = knowledge::Evaluation::new(&snapshot, &date);
        let mut result = Self::project_bytes(bytes, format, &evaluation)?;
        let reference_time = format!("{date}T00:00:00Z");
        let collected = result.collection_as_of()?;
        let as_of = if collected > reference_time {
            collected
        } else {
            reference_time
        };
        let consulted = evaluation.consulted.into_inner();
        if as_of[..10] != date {
            result = Self::from_bytes_with_knowledge(bytes, format, snapshot, &as_of)?;
        } else {
            result.knowledge = Some(knowledge::KnowledgeUse {
                snapshot,
                as_of,
                consulted,
            });
        }
        result.reprojection = result
            .inventory_bytes
            .take()
            .or_else(|| Some(ReprojectionInput(std::sync::Arc::from(bytes))));
        Ok(result)
    }
    pub fn from_bytes_with_catalog(
        bytes: &[u8],
        format: InputFormat,
        catalog: &str,
        version: &str,
    ) -> Result<Self> {
        let snapshot = pqc_scan_knowledge::bundled();
        if catalog != crate::knowledge::CATALOG_ID
            || version != snapshot.manifest().assessment_catalog_version
        {
            return Err(Error::UnsupportedVersion);
        }
        Self::from_bytes(bytes, format)
    }

    pub(super) fn reproject_for_evaluation(&self, as_of: &str) -> Result<Option<Self>> {
        self.reprojection
            .as_ref()
            .map(|input| {
                let knowledge = self.knowledge.as_ref().ok_or(Error::UnsupportedVersion)?;
                Self::from_bytes_with_knowledge(
                    &input.0,
                    self.input.format,
                    knowledge.snapshot.clone(),
                    as_of,
                )
            })
            .transpose()
    }

    fn project_bytes(
        bytes: &[u8],
        format: InputFormat,
        knowledge: &knowledge::Evaluation<'_>,
    ) -> Result<Self> {
        if bytes.len() > format.byte_limit() {
            return Err(Error::ResourceLimit);
        }
        let hash = bounded::digest(bytes);
        let value = bounded::parse(bytes, format.byte_limit())?;
        if value["schema_version"] != 1 {
            return Err(Error::UnsupportedVersion);
        }
        let mut result = if format == InputFormat::InventoryV1 {
            native::project(value, hash, knowledge)?
        } else {
            runtime::project(value, format, hash, knowledge)?
        };
        if result.targets.len() > 65536 {
            return Err(Error::ResourceLimit);
        }
        // Native references define order; runtime adapters preserve list/index order.
        if format == InputFormat::InventoryV1 {
            result.targets.sort_by_key(|t| {
                (
                    t.source_ref.observation_id.clone(),
                    t.source_ref.root_asset_id.clone(),
                    t.source_ref.detail_path.clone(),
                    t.source_ref.role.clone(),
                )
            });
        }
        Ok(result)
    }
    /// Earliest whole-second evaluation instant not before the recorded
    /// collection, including collectors that preserve fractional seconds.
    /// This uses saved metadata, never the current wall clock.
    pub fn collection_as_of(&self) -> Result<String> {
        whole_collection_as_of(&self.input.collection_time)
    }

    pub fn input(&self) -> &InputReference {
        &self.input
    }
    pub fn targets(&self) -> &[Target] {
        &self.targets
    }
    fn has_finding(&self, observation: &str, finding: &str) -> bool {
        self.scan_references.get(observation).is_some_and(|r| {
            r.findings
                .binary_search_by(|id| id.as_str().cmp(finding))
                .is_ok()
        })
    }

    pub fn scan_references(&self) -> &BTreeMap<String, ScanReference> {
        &self.scan_references
    }
    pub fn collection_outcome(&self) -> &str {
        &self.collection_outcome
    }

    /// Reject destinations matching an opened input/context name or inode.
    pub fn validate_output_paths(
        &self,
        context: Option<&MigrationContext>,
        paths: &[std::path::PathBuf],
    ) -> Result<()> {
        for destination in paths {
            if bounded::InputFile::conflicts(self.origin.as_ref(), destination)?
                || context.is_some_and(|c| c.aliases_output(destination))
            {
                return Err(Error::UnsafeOutput);
            }
        }
        Ok(())
    }
}

fn whole_collection_as_of(value: &str) -> Result<String> {
    let timestamp = bounded::collection_timestamp(value)?;
    let instant = chrono::DateTime::from_timestamp(timestamp, 0).ok_or(Error::InvalidTime)?;
    parse_as_of(&instant.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .map_err(|_| Error::InvalidTime)
}

fn target(
    input: &InputReference,
    source_ref: SourceReference,
    algorithm: AlgorithmAssessment,
    observation: ObservationFacts,
    encoding: &str,
    protocol_ref: Option<&str>,
    bindable: bool,
) -> Target {
    let anchor = source_ref.observation_id.as_deref().unwrap_or("attempt1");
    let root = source_ref.root_asset_id.as_deref().unwrap_or("");
    let role_path = source_ref
        .detail_path
        .as_deref()
        .unwrap_or(&source_ref.role);
    let id = native_id(
        "migration_target",
        &[
            input.format.as_str(),
            &input.sha256,
            anchor,
            root,
            role_path,
        ],
    );
    let mut limitations = vec![];
    if algorithm.identifier == "unknown" {
        limitations.push("unknown_primitive".into());
    }
    if encoding == "unknown" {
        limitations.push("unknown_parameter_encoding".into());
    }
    if observation.collection_outcome != "complete" && observation.collection_outcome != "completed"
    {
        limitations.push("collection_incomplete".into());
    }
    if observation.assurance == "unauthenticated_advertisement" {
        limitations.push("unauthenticated_advertisement".into());
    }
    if observation.assurance == "unverified_or_incomplete" {
        limitations.push("verification_not_completed".into());
    }
    if algorithm.combiner_assessment.is_some() {
        limitations.push("combiner_implementation_unverified".into());
    }
    if !bindable {
        limitations.push("unknown_binding".into());
    }
    if source_ref.role == "reference-only" {
        limitations.push("reference_only".into());
    }
    let role = source_ref.role.clone();
    Target {
        id,
        source_ref,
        technical: TechnicalFacts {
            algorithm,
            encoding_assurance: encoding.into(),
            protocol_ref: protocol_ref.map(str::to_owned),
            role,
        },
        observation,
        limitations,
        bindable,
    }
}

fn schema(
    value: &Value,
    body: &str,
    cache: &std::sync::OnceLock<Result<jsonschema::Validator>>,
) -> Result<()> {
    // All schemas are repository constants with local references only. Features
    // enabling HTTP/file retrieval are disabled; no input selects a schema URI.
    let validator = cache
        .get_or_init(|| {
            let schema: Value = serde_json::from_str(body).map_err(|_| Error::InvalidInput)?;
            jsonschema::validator_for(&schema).map_err(|_| Error::InvalidInput)
        })
        .as_ref()
        .map_err(|e| *e)?;
    if !validator.is_valid(value) {
        return Err(Error::InvalidInput);
    }
    Ok(())
}
