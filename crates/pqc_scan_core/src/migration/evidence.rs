//! Input identity and saved facts shared by readers and decisions.
use super::{
    error::{Error, Result},
    knowledge,
};
use crate::assessment::AlgorithmAssessment;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, str::FromStr};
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
    pub(super) knowledge: Option<knowledge::KnowledgeUse>,
    pub(super) reprojection: Option<ReprojectionInput>,
    pub(super) inventory_bytes: Option<ReprojectionInput>,
    pub(super) input: InputReference,
    pub(super) targets: Vec<Target>,
    pub(super) scan_references: BTreeMap<String, ScanReference>,
    pub(super) collection_outcome: String,
    // Keep the opened identity for input/output alias protection in the CLI.
    pub(super) origin: Option<super::bounded::InputFile>,
}

/// Bounded original bytes for default-wrapper reevaluation at an explicit date.
/// Never include input contents in Debug output.
pub(super) struct ReprojectionInput(pub(super) std::sync::Arc<[u8]>);
impl std::fmt::Debug for ReprojectionInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReprojectionInput")
            .field("bytes", &self.0.len())
            .finish()
    }
}
