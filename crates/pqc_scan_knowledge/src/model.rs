use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema_version: u32,
    pub data_version: String,
    pub assessment_catalog_version: String,
    pub reference_date: String,
    pub required_capabilities: Vec<String>,
    pub files: Vec<PackageFile>,
    pub upstream: Upstream,
    pub generated_rules: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackageFile {
    pub path: String,
    pub sha256: String,
    pub role: FileRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileRole {
    UpstreamData,
    UpstreamSchema,
    License,
    Curated,
    Schema,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Upstream {
    pub publisher: String,
    pub repository: String,
    pub commit: String,
    pub data_path: String,
    pub schema_path: String,
    pub original_urls: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verification {
    Draft,
    Verified,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub source_ref: String,
    pub locator: String,
    pub scope: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: String,
    pub verification: Verification,
    pub reviewed_by: Option<String>,
    pub reviewed_at: Option<String>,
    pub evidence: Vec<Evidence>,
    pub valid_from: Option<String>,
    pub valid_until: Option<String>,
    pub supersedes: Vec<String>,
    pub body: Body,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Body {
    Algorithm {
        name: String,
        family_ref: Option<String>,
        upstream: Option<RegistryReference>,
        unmapped_reason: Option<String>,
        legacy: LegacyIdentity,
        components: Vec<Component>,
    },
    Detection {
        channel: String,
        adapter: String,
        language: Option<String>,
        key: String,
        target_ref: Option<String>,
        values: BTreeMap<String, String>,
        rule: Option<RuleBinding>,
        #[serde(default)]
        message_ref: Option<String>,
    },
    Assessment {
        subject_ref: String,
        property: String,
        value: FactValue,
        when: Vec<Condition>,
    },
    Capability {
        subject: String,
        operation: String,
        algorithm_ref: String,
        when: Vec<Condition>,
        support: Support,
        requirements: Vec<String>,
    },
    Migration {
        from_ref: String,
        use_case: String,
        candidate_refs: Vec<String>,
        requirements: Vec<String>,
        constraints: Vec<String>,
        action_ref: String,
        when: Vec<Condition>,
    },
    Recommendation {
        match_field: String,
        match_value: String,
        when: Vec<Condition>,
        order: u16,
        terminal: bool,
        action_ref: Option<String>,
    },
    Source {
        authority: SourceAuthority,
        publisher: String,
        document: String,
        edition: String,
        publication_status: String,
        uri: String,
        retrieved_at: String,
        sha256: String,
        license: String,
    },
    Message {
        action_id: String,
        language: String,
        fields: BTreeMap<String, String>,
        steps: Vec<String>,
        references: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryReference {
    pub snapshot_sha256: String,
    pub family: String,
    pub pattern: Option<String>,
    pub curve: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegacyIdentity {
    pub namespace: String,
    pub identifier: String,
    pub purpose: String,
    pub parameters: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Component {
    pub role: String,
    pub algorithm_ref: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parameters: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleBinding {
    pub id: String,
    pub kind: String,
    pub scope: String,
    pub pattern: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum FactValue {
    Text(String),
    Integer(u64),
    Boolean(bool),
    Texts(Vec<String>),
    Fields(BTreeMap<String, String>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "operator", rename_all = "snake_case", deny_unknown_fields)]
pub enum Condition {
    Equal {
        field: String,
        value: String,
    },
    NotEqual {
        field: String,
        value: String,
    },
    IntegerRange {
        field: String,
        min: u64,
        max: u64,
    },
    VersionRange {
        field: String,
        min: String,
        max_exclusive: String,
    },
    VersionBaseline {
        field: String,
        capability_ref: String,
        comparison: VersionComparison,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionComparison {
    Before,
    AtLeast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Support {
    Supported,
    Unsupported,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceAuthority {
    Primary,
    LocalPolicy,
    ImplementationEvidence,
    SyntheticFixture,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applicability {
    Applicable,
    NotApplicable,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution<T> {
    Known(T),
    Unknown(&'static str),
    NotApplicable,
}

pub(crate) enum Query {
    Capability,
    Migration,
}

impl<T> Resolution<Vec<T>> {
    pub(crate) fn candidates(
        claims: impl Iterator<Item = (T, Applicability)>,
        query: Query,
    ) -> Self {
        let (missing, unavailable) = match query {
            Query::Capability => ("missing_capability_premise", "capability_unavailable"),
            Query::Migration => ("missing_migration_premise", "migration_unavailable"),
        };
        let mut results = vec![];
        let mut empty = Self::Unknown(unavailable);
        for (candidate, status) in claims {
            match status {
                Applicability::Applicable => results.push(candidate),
                Applicability::Unknown => return Self::Unknown(missing),
                Applicability::NotApplicable => empty = Self::NotApplicable,
            }
        }
        if results.is_empty() {
            empty
        } else {
            Self::Known(results)
        }
    }
}

impl<T: PartialEq> Resolution<T> {
    // Unlike a list of alternatives, a scalar claim needs agreement even
    // when another assertion lacks a premise. Contradiction takes priority.
    pub(crate) fn agreement(claims: impl Iterator<Item = (T, Applicability)>) -> Self {
        let mut answer = Self::Unknown("knowledge_unavailable");
        let mut missing = false;
        for (value, status) in claims {
            match (&answer, status) {
                (Self::Known(prior), Applicability::Applicable) if prior != &value => {
                    return Self::Unknown("contradictory_claims")
                }
                (_, Applicability::Applicable) => answer = Self::Known(value),
                (_, Applicability::Unknown) => missing = true,
                (Self::Unknown(_), Applicability::NotApplicable) => answer = Self::NotApplicable,
                _ => {}
            }
        }
        if missing {
            Self::Unknown("missing_condition_premise")
        } else {
            answer
        }
    }
}

pub type Premises = BTreeMap<String, String>;

/// Finite implemented source-analysis capabilities; algorithms remain data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceHandler {
    JavaPqc,
    NodePqc,
    PythonPqc,
    RustPqc,
    NodeRsa,
    NodeRsaSign,
    RubyCipher,
    RubyPqc,
    RustTls,
    NodeJose,
    PhpClassical,
    PhpPqc,
    PhpReference,
    CSharpClassical,
    CSharpPqc,
    CSharpReference,
    CFamilyClassical,
    CFamilyPqc,
    CFamilyTls,
    ImplementationReference,
    ConstructionReference,
}
impl SourceHandler {
    pub const ALL: [Self; 21] = [
        Self::JavaPqc,
        Self::NodePqc,
        Self::PythonPqc,
        Self::RustPqc,
        Self::NodeRsa,
        Self::NodeRsaSign,
        Self::RubyCipher,
        Self::RubyPqc,
        Self::RustTls,
        Self::NodeJose,
        Self::PhpClassical,
        Self::PhpPqc,
        Self::PhpReference,
        Self::CSharpClassical,
        Self::CSharpPqc,
        Self::CSharpReference,
        Self::CFamilyClassical,
        Self::CFamilyPqc,
        Self::CFamilyTls,
        Self::ImplementationReference,
        Self::ConstructionReference,
    ];
}
