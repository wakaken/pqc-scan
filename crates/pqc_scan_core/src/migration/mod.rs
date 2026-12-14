//! Opt-in saved-evidence facts. No collectors, network providers or legacy dispatch.
// The original SC04 model remains an independent test fixture.
#[cfg(test)]
mod attribution;
mod bounded;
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
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, fs::File, path::Path, str::FromStr};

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

pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("input_unavailable")]
    InputUnavailable,
    #[error("invalid_input")]
    InvalidInput,
    #[error("resource_limit")]
    ResourceLimit,
    #[error("unsupported_format")]
    UnsupportedFormat,
    #[error("unsupported_version")]
    UnsupportedVersion,
    #[error("invalid_reference")]
    InvalidReference,
    #[error("contradictory_saved_facts")]
    ContradictorySavedFacts,
    #[error("invalid_context_binding")]
    InvalidContextBinding,
    #[error("ambiguous_binding")]
    AmbiguousContextBinding,
    #[error("input_binding_mismatch")]
    InputBindingMismatch,
    #[error("invalid_time")]
    InvalidTime,
    #[error("unsafe_output")]
    UnsafeOutput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputFormat {
    #[serde(rename = "inventory-v1")]
    InventoryV1,
    #[serde(rename = "tls-v1")]
    TlsV1,
    #[serde(rename = "ssh-offers-v1")]
    SshOffersV1,
    #[serde(rename = "ssh-kex-v1")]
    SshKexV1,
}
impl InputFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InventoryV1 => "inventory-v1",
            Self::TlsV1 => "tls-v1",
            Self::SshOffersV1 => "ssh-offers-v1",
            Self::SshKexV1 => "ssh-kex-v1",
        }
    }
    pub fn byte_limit(self) -> usize {
        if self == Self::InventoryV1 {
            32 * 1024 * 1024
        } else {
            1024 * 1024
        }
    }
}
impl FromStr for InputFormat {
    type Err = Error;
    fn from_str(value: &str) -> Result<Self> {
        match value {
            "inventory-v1" => Ok(Self::InventoryV1),
            "tls-v1" => Ok(Self::TlsV1),
            "ssh-offers-v1" => Ok(Self::SshOffersV1),
            "ssh-kex-v1" => Ok(Self::SshKexV1),
            _ => Err(Error::UnsupportedFormat),
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct InputReference {
    pub format: InputFormat,
    pub sha256: String,
    pub schema_version: u32,
    pub collection_time: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempt_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct SourceReference {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_asset_id: Option<String>,
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempt_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spki_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependency_provenance: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol_version: Option<RegistryFact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cipher_suite: Option<RegistryFact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_exchange_group: Option<RegistryFact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_before_unix: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_after_unix: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RegistryFact {
    pub id: u16,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TechnicalFacts {
    #[serde(flatten)]
    pub algorithm: AlgorithmAssessment,
    pub encoding_assurance: String,
    pub protocol_ref: Option<String>,
    pub role: String,
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ObservationFacts {
    pub method: String,
    pub assurance: String,
    pub usage: String,
    pub collection_outcome: String,
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Target {
    pub id: String,
    pub source_ref: SourceReference,
    pub technical: TechnicalFacts,
    pub observation: ObservationFacts,
    pub limitations: Vec<String>,
    /// True only for explicit within-input selection; never cross-input identity.
    #[serde(skip)]
    pub(crate) bindable: bool,
}
impl Target {
    pub fn is_bindable(&self) -> bool {
        self.bindable
    }
}

/// Lookup information from the exact saved scan, used only for HTML evidence.
#[derive(Debug, Default, Serialize)]
pub struct ScanReference {
    pub rule: Option<String>,
    pub findings: Vec<String>,
}

/// Validated projection; callers cannot substitute input identity or targets.
/// Hashes bind saved bytes, not collector authenticity or business identity.
#[derive(Debug)]
pub struct SavedEvidence {
    knowledge: Option<knowledge::KnowledgeUse>,
    reprojection: Option<ReprojectionInput>,
    inventory_bytes: Option<ReprojectionInput>,
    input: InputReference,
    targets: Vec<Target>,
    scan_references: BTreeMap<String, ScanReference>,
    collection_outcome: String,
    // Keep the opened identity for input/output alias protection in the CLI.
    pub(crate) file: Option<File>,
    path: Option<std::path::PathBuf>,
}

/// Bounded original bytes for default-wrapper reevaluation at an explicit date.
/// Never include input contents in Debug output.
struct ReprojectionInput(std::sync::Arc<[u8]>);
impl std::fmt::Debug for ReprojectionInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReprojectionInput")
            .field("bytes", &self.0.len())
            .finish()
    }
}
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
        result.file = Some(file);
        result.path = Some(absolute_path(path)?);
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
        result.file = Some(file);
        result.path = Some(absolute_path(path)?);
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
        result.file = Some(file);
        result.path = Some(absolute_path(path)?);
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
            if aliases(destination, self.path.as_deref(), self.file.as_ref())?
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

fn absolute_path(path: &Path) -> Result<std::path::PathBuf> {
    // Existing input paths resolve now; retain their actual path for later alias
    // checks as well as the held inode. No path enters serialized output.
    std::fs::canonicalize(path).map_err(|_| Error::InputUnavailable)
}
fn aliases(
    destination: &Path,
    input_path: Option<&Path>,
    input_file: Option<&File>,
) -> Result<bool> {
    if let Some(input_path) = input_path {
        if std::fs::canonicalize(destination).ok().as_deref() == Some(input_path) {
            return Ok(true);
        }
        if destination
            .parent()
            .and_then(|p| std::fs::canonicalize(p).ok())
            .zip(destination.file_name())
            .is_some_and(|(p, n)| p.join(n) == input_path)
        {
            return Ok(true);
        }
    }
    #[cfg(unix)]
    if let (Some(file), Ok(destination)) = (input_file, std::fs::metadata(destination)) {
        use std::os::unix::fs::MetadataExt;
        let input = file.metadata().map_err(|_| Error::InputUnavailable)?;
        if (input.dev(), input.ino()) == (destination.dev(), destination.ino()) {
            return Ok(true);
        }
    }
    Ok(false)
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
