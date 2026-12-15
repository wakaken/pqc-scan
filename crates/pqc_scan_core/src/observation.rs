//! Typed, allowlisted native observations. Raw legacy bindings are never serialized.
use crate::compat::LegacyBinding;
use crate::identity::safe_token;
use crate::{Detection, DetectorStatus};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
mod dependency_context;
mod source_api;
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum DependencyContext {
    PlatformRequirement,
    PlatformDevelopment,
    PlatformEmulated,
    PlatformDisabled,
    SdkDeclared,
    FrameworkDeclared,
    FrameworkLockReported,
    BaselineDeclared,
    FeatureDeclared,
    OverrideDeclared,
    Conditional,
    Development,
    BuildRequirement,
    LexicalReference,
    LegacyDeclaration,
    CentralInherited,
}

mod source_configuration;
/// Finite project references, never an installation or runtime-capability claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceLibraryReference {
    PhpOqsNative,
    PhpOqsFfi,
    CSharpOqsOfficial,
    CSharpOqsCommunity,
    CSharpBcTls,
    COpenSslInclude,
    CLibOqsInclude,
    CppLibOqsInclude,
}

pub use source_configuration::SourceConfigurationReference;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlgorithmSpec {
    pub(crate) namespace: String,
    pub(crate) identifier: String,
    pub(crate) purpose: String,
    pub(crate) parameters: BTreeMap<String, String>,
}

impl AlgorithmSpec {
    /// Explicit-snapshot normalization; it never retains an unregistered input name.
    pub fn recognized_with_knowledge(
        raw: &str,
        knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
    ) -> Option<Self> {
        Self::recognized_with_knowledge_for_language(raw, knowledge, None)
    }

    pub fn recognized_with_knowledge_for_language(
        raw: &str,
        knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
        language: Option<&str>,
    ) -> Option<Self> {
        Self::from_knowledge_binding("recognized", raw, knowledge, language)
    }

    pub(crate) fn from_knowledge_binding(
        channel: &str,
        raw: &str,
        knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
        language: Option<&str>,
    ) -> Option<Self> {
        if raw.len() > 64 {
            return None;
        }
        let r = knowledge.detection("lookup.v1", &format!("source.{channel}:{raw}"))?;
        let pqc_scan_knowledge::Body::Detection {
            values,
            target_ref: Some(target),
            language: record_language,
            ..
        } = &r.body
        else {
            return None;
        };
        if record_language
            .as_deref()
            .is_some_and(|expected| language != Some(expected))
        {
            return None;
        }
        let target = knowledge.verified_at(target, &knowledge.manifest().reference_date)?;
        let pqc_scan_knowledge::Body::Algorithm { legacy, .. } = &target.body else {
            return None;
        };
        let mut parameters = legacy.parameters.clone();
        parameters.extend(
            values
                .iter()
                .filter_map(|(k, v)| Some((k.strip_prefix("param.")?.into(), v.clone()))),
        );
        Some(Self {
            namespace: legacy.namespace.clone(),
            identifier: legacy.identifier.clone(),
            purpose: "reference".into(),
            parameters,
        })
    }

    /// Exact recognized vocabulary only. No arbitrary scanned identifier is retained.
    pub fn recognized(raw: &str) -> Option<Self> {
        Self::recognized_with_knowledge(raw, pqc_scan_knowledge::bundled())
    }
    pub(crate) fn oid(value: &str, purpose: &str, parameters: BTreeMap<String, String>) -> Self {
        Self {
            namespace: "oid".into(),
            identifier: value.into(),
            purpose: purpose.into(),
            parameters,
        }
    }
    pub(crate) fn key(&self) -> String {
        serde_json::to_string(self).expect("typed algorithm serialization")
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ObservationMethod {
    LexicalMatch,
    AstPattern,
    Configuration,
    Dependency,
    CertificateParse,
    LegacyAdapter,
}
impl ObservationMethod {
    pub(crate) fn values(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::LexicalMatch => ("lexical_match", "lexical", "referenced"),
            Self::AstPattern => ("ast_pattern", "syntactic", "referenced"),
            Self::Configuration => ("configuration_match", "lexical", "configured"),
            Self::Dependency => ("dependency_report", "unknown", "referenced"),
            Self::CertificateParse => ("certificate_parse", "parsed", "unknown"),
            Self::LegacyAdapter => ("legacy_adapter", "unknown", "unknown"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeTarget {
    pub(crate) path: Option<String>,
    pub(crate) line: Option<usize>,
    pub(crate) column: Option<usize>,
    pub(crate) column_kind: String,
    pub(crate) byte_start: Option<usize>,
    pub(crate) byte_end: Option<usize>,
    pub(crate) object_index: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafeEvidence {
    pub(crate) marker_kind: Option<String>,
    pub(crate) capture_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub(crate) id: String,
    pub(crate) occurrence_key: Option<String>,
    pub(crate) identity_confidence: String,
    pub(crate) asset_ids: Vec<String>,
    pub(crate) target: NativeTarget,
    pub(crate) method: String,
    pub(crate) producer: String,
    pub(crate) assurance: String,
    pub(crate) usage: String,
    pub(crate) rule_id: Option<String>,
    pub(crate) evidence: SafeEvidence,
    pub(crate) uncertainty: Vec<String>,
}
impl Observation {
    pub fn assurance(&self) -> &str {
        &self.assurance
    }
    pub fn usage(&self) -> &str {
        &self.usage
    }
    pub fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicCertificateFacts {
    pub(crate) certificate_sha256: String,
    pub(crate) spki_sha256: String,
    pub(crate) signature_oid: String,
    pub(crate) public_key_oid: String,
    pub(crate) key_bits: Option<u64>,
    pub(crate) named_curve_oid: Option<String>,
    pub(crate) parameters_kind: String,
    pub(crate) parameters_content_sha256: Option<String>,
    pub(crate) not_before_unix: i64,
    pub(crate) not_after_unix: i64,
}
fn sha(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
fn oid(value: &str) -> bool {
    value.len() <= 128
        && value.contains('.')
        && value
            .split('.')
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}
impl PublicCertificateFacts {
    /// For explicit parser adapters only; legacy metadata is not a trust source.
    pub fn from_parser_metadata(m: &BTreeMap<String, String>) -> Option<Self> {
        let get = |key: &str| m.get(key).map(String::as_str);
        let cert = get("certificate_sha256")?;
        let key = get("spki_sha256")?;
        let signature = get("signature_oid")?;
        let public = get("public_key_oid")?;
        if !sha(cert) || !sha(key) || !oid(signature) || !oid(public) {
            return None;
        }
        let parameters_kind = match get("parameters_kind") {
            Some("absent") => "absent",
            Some("null") => "null",
            Some("oid") => "oid",
            Some("sequence") => "sequence",
            _ => "unknown",
        };
        Some(Self {
            certificate_sha256: cert.into(),
            spki_sha256: key.into(),
            signature_oid: signature.into(),
            public_key_oid: public.into(),
            key_bits: get("key_bits")
                .and_then(|v| v.parse().ok())
                .filter(|v| *v > 0),
            named_curve_oid: get("named_curve_oid")
                .filter(|v| oid(v))
                .map(str::to_string),
            parameters_kind: parameters_kind.into(),
            parameters_content_sha256: get("parameters_content_sha256")
                .filter(|v| sha(v))
                .map(str::to_string),
            not_before_unix: get("not_before_unix")?.parse().ok()?,
            not_after_unix: get("not_after_unix")?.parse().ok()?,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyFacts {
    pub(crate) name: String,
    pub(crate) ecosystem: String,
    pub(crate) reported_version: Option<String>,
    pub(crate) declared_constraint: Option<String>,
    pub(crate) resolved_version: Option<String>,
    pub(crate) version_provenance: String,
}
#[derive(Debug, Clone, Copy, Default)]
pub enum DependencyOrigin {
    Manifest,
    ManifestDev,
    ManifestPeer,
    ManifestOptional,
    WorkspaceDeclaration,
    WorkspaceInherited,
    Path,
    Git,
    Archive,
    LockResolved,
    LockUnverified,
    SbomReported,
    HeuristicManifest,
    HeuristicLock,
    #[default]
    Unknown,
}
impl DependencyOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manifest => "manifest_declared",
            Self::ManifestDev => "manifest_dev_declared",
            Self::ManifestPeer => "manifest_peer_declared",
            Self::ManifestOptional => "manifest_optional_declared",
            Self::WorkspaceDeclaration => "workspace_declaration",
            Self::WorkspaceInherited => "workspace_inherited",
            Self::Path => "path_dependency_unresolved",
            Self::Git => "git_dependency_unresolved",
            Self::Archive => "archive_dependency_unresolved",
            Self::LockResolved => "lock_resolved",
            Self::LockUnverified => "lock_record_unverified",
            Self::SbomReported => "sbom_reported_unverified",
            Self::HeuristicManifest => "heuristic_declared",
            Self::HeuristicLock => "heuristic_lock_unverified",
            Self::Unknown => "source_unresolved",
        }
    }
}
pub struct DependencyVersionFacts<'a> {
    pub declared: Option<&'a str>,
    pub resolved: Option<&'a str>,
    pub reported: Option<&'a str>,
    pub origin: DependencyOrigin,
    pub ordinal: usize,
    pub parsed: bool,
}
pub fn safe_dependency_version(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && !value.contains([':', '/', '@', '\\'])
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"v.*^~<>=!_,+- |".contains(&b))
}
/// Additional literal syntax is confined to these ecosystems; old validators are unchanged.
pub fn safe_dependency_constraint(ecosystem: &str, value: &str) -> bool {
    version_or_range(ecosystem, value)
        || (conan_constraint(ecosystem, value))
        || (ecosystem == "vcpkg"
            && !value.is_empty()
            && value.len() <= 256
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._+-#<>=".contains(&b)))
}

fn version_or_range(ecosystem: &str, value: &str) -> bool {
    safe_dependency_version(value)
        || (ecosystem == "nuget"
            && !value.is_empty()
            && value.len() <= 256
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".*+-_ ,[]()".contains(&b)))
}

fn conan_constraint(ecosystem: &str, value: &str) -> bool {
    ecosystem == "conan"
        && !value.is_empty()
        && value.len() <= 256
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._+-#%".contains(&b))
}
pub fn exact_dependency_version(value: &str) -> bool {
    value.len() <= 128
        && value.starts_with(|c: char| c.is_ascii_digit())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b))
        && !value.ends_with(['+', '-', '.'])
        && !value.contains("..")
        && !value
            .split(['-', '+'])
            .next()
            .unwrap_or("")
            .split('.')
            .any(|s| s.eq_ignore_ascii_case("x"))
}
pub fn resolved_dependency_version(ecosystem: &str, value: &str) -> bool {
    if !exact_dependency_version(value) {
        return false;
    }
    if ecosystem == "nuget" {
        let mut metadata = value.split('+');
        let main = metadata.next().unwrap_or("");
        let build = metadata.next();
        if metadata.next().is_some() {
            return false;
        }
        let (numbers, pre) = main
            .split_once('-')
            .map(|(a, b)| (a, Some(b)))
            .unwrap_or((main, None));
        let numbers: Vec<_> = numbers.split('.').collect();
        let identifiers = |s: &str| version_suffix(s);
        (1..=4).contains(&numbers.len())
            && numbers.iter().all(|s| {
                !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<i32>().is_ok()
            })
            && pre.is_none_or(identifiers)
            && build.is_none_or(identifiers)
    } else if ecosystem == "npm" || ecosystem == "cargo" {
        let mut build = value.split('+');
        let main = build.next().unwrap_or("");
        let metadata = build.next();
        if build.next().is_some() {
            return false;
        }
        let mut pre = main.splitn(2, '-');
        let numbers: Vec<_> = pre.next().unwrap_or("").split('.').collect();
        if numbers.len() != 3
            || numbers.iter().any(|s| {
                s.is_empty()
                    || !s.bytes().all(|b| b.is_ascii_digit())
                    || (s.len() > 1 && s.starts_with('0'))
            })
        {
            return false;
        }
        let identifiers = |s: &str, numeric_zero: bool| {
            !s.is_empty() && s.split('.').all(|p| version_segment(numeric_zero, p))
        };
        pre.next().is_none_or(|s| identifiers(s, true))
            && metadata.is_none_or(|s| identifiers(s, false))
    } else if ecosystem == "maven" || ecosystem == "gem" {
        !value.contains('+') && (ecosystem != "gem" || !value.contains(['-', '_']))
    } else {
        true
    }
}

fn version_segment(numeric_zero: bool, p: &str) -> bool {
    !p.is_empty()
        && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && (!numeric_zero
            || !p.bytes().all(|b| b.is_ascii_digit())
            || p.len() == 1
            || !p.starts_with('0'))
}

fn version_suffix(s: &str) -> bool {
    !s.is_empty()
        && s.split('.')
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
}

pub fn valid_dependency_name(name: &str, ecosystem: &str) -> bool {
    if invalid_dependency_name(name) {
        return false;
    }
    let segment = |s: &str| safe_token(s) && s != "." && s != "..";
    match ecosystem {
        "npm" => npm_package_name(name, segment),
        "maven" => name.split(':').count() == 2 && name.split(':').all(segment),
        "golang" => !name.starts_with('/') && name.split('/').all(segment),
        "composer" => package_pair(name),
        "vcpkg-feature" => name.split('/').count() == 2 && name.split('/').all(segment),
        _ => segment(name),
    }
}

fn package_pair(name: &str) -> bool {
    name.split('/').count() == 2
        && name.split('/').all(|s| {
            !s.is_empty()
                && s.starts_with(|c: char| c.is_ascii_alphanumeric())
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
        })
}

fn npm_package_name(name: &str, segment: impl Fn(&str) -> bool) -> bool {
    segment(name)
        || (name.starts_with('@')
            && name[1..].split('/').count() == 2
            && name[1..].split('/').all(segment))
}

fn invalid_dependency_name(name: &str) -> bool {
    name.is_empty() || name.len() > 160 || name.contains("..") || name.contains("://")
}
impl DependencyFacts {
    pub(crate) fn from_detection(d: &Detection) -> Option<Self> {
        let m = &d.evidence.metadata;
        let name = m.get("dep_name")?;
        if name.is_empty()
            || name.len() > 160
            || name.contains("://")
            || name.contains("..")
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.-@/:".contains(&b))
        {
            return None;
        }
        if name.contains('@')
            && !(name.starts_with('@')
                && name[1..].split('/').count() == 2
                && name[1..].split('/').all(safe_token))
        {
            return None;
        }
        if name.contains(':') && !(name.split(':').count() == 2 && name.split(':').all(safe_token))
        {
            return None;
        }
        let ecosystem = m
            .get("dep_ecosystem")
            .filter(|v| {
                [
                    "cargo",
                    "npm",
                    "pypi",
                    "gem",
                    "maven",
                    "golang",
                    "unknown",
                    "composer",
                    "nuget",
                    "php-platform",
                    "dotnet-sdk",
                    "dotnet-framework",
                    "vcpkg",
                    "vcpkg-feature",
                    "vcpkg-baseline",
                    "conan",
                    "cmake",
                ]
                .contains(&v.as_str())
            })
            .cloned()
            .unwrap_or("unknown".into());
        let package_valid = match ecosystem.as_str() {
            "npm" => valid_npm_name(name),
            "maven" => valid_maven_name(name),
            "golang" => valid_path_name(name),
            "composer" | "vcpkg-feature" => valid_dependency_name(name, &ecosystem),
            _ => safe_token(name) && name != "." && name != "..",
        };
        if !package_valid {
            return None;
        }
        let version = m
            .get("dep_version")
            .filter(|v| {
                !v.is_empty()
                    && v.len() <= 64
                    && v.split(['|', ','])
                        .filter(|s| !s.trim().is_empty())
                        .all(version_token)
            })
            .cloned();
        Some(Self {
            name: name.clone(),
            ecosystem,
            reported_version: version.clone(),
            declared_constraint: None,
            resolved_version: None,
            version_provenance: version_provenance(version),
        })
    }
}

fn version_token(s: &str) -> bool {
    let t = s
        .trim()
        .trim_start_matches(['v', '^', '~', '<', '>', '=', ' ']);
    t.starts_with(|c: char| c.is_ascii_digit() || c == '*')
        && t.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".*+-_".contains(&b))
}

fn valid_npm_name(name: &str) -> bool {
    (safe_token(name) && name != ".")
        || (name.starts_with('@')
            && name[1..].split('/').count() == 2
            && name[1..]
                .split('/')
                .all(|s| safe_token(s) && s != "." && s != ".."))
}

fn valid_maven_name(name: &str) -> bool {
    name.split(':').count() == 2
        && name
            .split(':')
            .all(|s| safe_token(s) && s != "." && s != "..")
}

fn valid_path_name(name: &str) -> bool {
    !name.starts_with('/')
        && name
            .split('/')
            .all(|s| safe_token(s) && s != "." && s != "..")
}

fn version_provenance(version: Option<String>) -> String {
    if version.is_some() {
        "legacy_unclassified"
    } else {
        "unavailable_or_unsafe_version_omitted"
    }
    .into()
}

/// Opaque draft: raw legacy equality material is transient and never serialized.
#[derive(Clone)]
pub struct ObservationDraft {
    pub(crate) knowledge: Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
    pub(crate) knowledge_language: Option<String>,
    pub(crate) knowledge_record_ids: std::collections::BTreeSet<String>,
    pub(crate) raw_path: String,
    pub(crate) target: NativeTarget,
    pub(crate) method: String,
    pub(crate) producer: String,
    pub(crate) assurance: String,
    pub(crate) usage: String,
    pub(crate) rule_id: Option<String>,
    pub(crate) algorithms: Vec<AlgorithmSpec>,
    pub(crate) certificate: Option<PublicCertificateFacts>,
    pub(crate) dependency: Option<DependencyFacts>,
    pub(crate) typed_dependency: bool,
    pub(crate) source_api_typed: bool,
    pub(crate) source_api_display: Option<String>,
    pub(crate) source_library: Option<SourceLibraryReference>,
    pub(crate) source_library_name: Option<String>,
    pub(crate) source_configuration: Option<SourceConfigurationReference>,
    pub(crate) evidence: SafeEvidence,
    pub(crate) bindings: Vec<LegacyBinding>,
}
impl ObservationDraft {
    pub(crate) fn record_knowledge_binding(&mut self, channel: &str, name: &str) {
        if let Some(kb) = &self.knowledge {
            if let Some(record) = kb.detection("lookup.v1", &format!("source.{channel}:{name}")) {
                self.knowledge_record_ids.insert(record.id.clone());
                if let pqc_scan_knowledge::Body::Detection {
                    target_ref: Some(id),
                    ..
                } = &record.body
                {
                    self.knowledge_record_ids.insert(id.clone());
                }
            } else if channel == "source_api" {
                if let Some(record) = AlgorithmSpec::source_api_canonical_record(name, kb) {
                    self.knowledge_record_ids.insert(record.id.clone());
                }
            }
        }
    }

    pub fn source_in_knowledge(
        d: &Detection,
        method: ObservationMethod,
        raw: &str,
        span: Option<(usize, usize)>,
        rules: &pqc_scan_rules::RuleSet,
    ) -> Self {
        let mut draft = Self::source(d, method, raw, span);
        if let Some(knowledge) = rules.shared_knowledge() {
            draft.knowledge = Some(std::sync::Arc::clone(knowledge));
            draft.knowledge_language = d.evidence.metadata.get("language").cloned();
            if matches!(method, ObservationMethod::AstPattern) {
                if let Some(rule) = rules.get(&d.rule_id) {
                    if let Some((_, record)) = rules.source_binding(rule) {
                        draft.knowledge_record_ids.insert(record.id.clone());
                    }
                }
            }
            draft.algorithms.clear();
            if !matches!(method, ObservationMethod::LegacyAdapter) {
                collect_source_parameters(raw, &mut draft, knowledge);
                enrich_from_record(d, rules, &mut draft, knowledge);
                draft.algorithms.sort_by_key(AlgorithmSpec::key);
                draft.algorithms.dedup();
            }
        }
        draft
    }
    /// Add bounded, allowlisted algorithm references resolved from source. These
    /// remain syntactic references; callers cannot promote them to active usage.
    pub fn with_algorithm_references(mut self, names: &[String]) -> Self {
        if self.method != "ast_pattern"
            || self.assurance != "syntactic"
            || self.usage != "referenced"
        {
            return self;
        }
        for name in names.iter().take(16) {
            let algorithm = match &self.knowledge {
                Some(kb) => AlgorithmSpec::recognized_with_knowledge_for_language(
                    name,
                    kb,
                    self.knowledge_language.as_deref(),
                ),
                None => AlgorithmSpec::recognized(name),
            };
            if let Some(algorithm) = algorithm {
                self.record_knowledge_binding("recognized", name);
                self.algorithms.push(algorithm);
            }
        }
        self.algorithms.sort_by_key(AlgorithmSpec::key);
        self.algorithms.dedup();
        self
    }
    pub fn source(
        d: &Detection,
        method: ObservationMethod,
        raw: &str,
        span: Option<(usize, usize)>,
    ) -> Self {
        let (method_name, assurance, usage) = method.values();
        let algorithms = source_algorithms(method, raw);
        Self {
            knowledge: Some(pqc_scan_knowledge::bundled_shared()),
            knowledge_language: d.evidence.metadata.get("language").cloned(),
            knowledge_record_ids: Default::default(),
            raw_path: d.location.file.clone(),
            target: source_target(d, method, span),
            producer: match method {
                ObservationMethod::LexicalMatch | ObservationMethod::Configuration => {
                    "regex_detector"
                }
                ObservationMethod::AstPattern => "tree_sitter_detector",
                ObservationMethod::Dependency => "dependency_detector",
                ObservationMethod::CertificateParse => "certificate_detector",
                ObservationMethod::LegacyAdapter => "legacy_adapter",
            }
            .into(),
            method: method_name.into(),
            assurance: assurance.into(),
            usage: usage.into(),
            rule_id: safe_token(&d.rule_id).then(|| d.rule_id.clone()),
            algorithms,
            certificate: None,
            dependency: None,
            typed_dependency: false,
            source_api_typed: false,
            source_api_display: None,
            source_library: None,
            source_library_name: None,
            source_configuration: None,
            evidence: SafeEvidence {
                marker_kind: None,
                capture_status: "legacy_reported".into(),
            },
            bindings: vec![LegacyBinding::from_detection(d)],
        }
    }
    pub(crate) fn bind_to_inspected_file(
        mut self,
        actual: &std::path::Path,
        relative: &str,
    ) -> Self {
        if self.raw_path == actual.to_string_lossy() || self.raw_path == relative {
            self.raw_path = actual.to_string_lossy().into_owned();
        } else {
            self.raw_path.clear();
            self.assurance = "unknown".into();
            self.usage = "unknown".into();
            self.algorithms.clear();
            self.certificate = None;
            self.dependency = None;
            self.evidence.capture_status = "target_mismatch".into();
            if self.source_library.take().is_some()
                | self.source_library_name.take().is_some()
                | self.source_configuration.take().is_some()
            {
                self.evidence.marker_kind = None;
            }
        }
        self
    }
    pub fn with_producer(mut self, producer: &str) -> Self {
        self.producer = if safe_token(producer) {
            producer.into()
        } else {
            "unavailable".into()
        };
        self
    }
    pub(crate) fn fact_order(&self) -> String {
        serde_json::json!({"algorithms":self.algorithms,"certificate":self.certificate,"dependency":self.dependency,"evidence":self.evidence}).to_string()
    }
    pub fn legacy(d: &Detection) -> Self {
        Self::source(d, ObservationMethod::LegacyAdapter, "", None)
    }
    pub fn dependency_assertion(d: &Detection, f: DependencyVersionFacts<'_>) -> Self {
        let mut draft = Self::dependency(d);
        draft.typed_dependency = true;
        draft.target.object_index = Some(f.ordinal + 1);
        if let Some(dep) = &mut draft.dependency {
            dep.declared_constraint = f
                .declared
                .filter(|s| safe_dependency_constraint(&dep.ecosystem, s))
                .map(str::to_string);
            dep.resolved_version = f
                .resolved
                .filter(|s| resolved_dependency_version(&dep.ecosystem, s))
                .map(str::to_string);
            dep.reported_version = f
                .reported
                .filter(|s| safe_dependency_constraint(&dep.ecosystem, s))
                .map(str::to_string);
            dep.version_provenance = f.origin.as_str().into();
            draft.evidence.capture_status = dependency_context(d);
            draft.assurance = if f.parsed { "parsed" } else { "unknown" }.into();
        }
        draft
    }
    pub fn dependency(d: &Detection) -> Self {
        let mut draft = Self::source(d, ObservationMethod::Dependency, "", None);
        draft.dependency = DependencyFacts::from_detection(d);
        if draft.dependency.is_none() {
            draft.evidence.capture_status =
                "unsafe_or_unavailable_dependency_identity_omitted".into();
        }
        draft
    }
    pub fn certificate(
        path: &str,
        line: usize,
        column: usize,
        index: usize,
        facts: PublicCertificateFacts,
        status: DetectorStatus,
        bindings: &[Detection],
    ) -> Self {
        let dummy = Detection {
            rule_id: String::new(),
            location: crate::Location {
                file: path.into(),
                line,
                column,
            },
            evidence: crate::Evidence {
                r#type: String::new(),
                r#match: String::new(),
                snippet_preview: String::new(),
                metadata: BTreeMap::new(),
            },
        };
        let mut draft = Self::source(&dummy, ObservationMethod::CertificateParse, "", None);
        draft.target.object_index = Some(index);
        draft.certificate = Some(facts);
        draft.evidence.capture_status = format!("{status:?}").to_ascii_lowercase();
        draft.bindings = bindings.iter().map(LegacyBinding::from_detection).collect();
        draft
    }
    pub fn container(path: &str, status: DetectorStatus, bindings: &[Detection]) -> Self {
        let dummy = Detection {
            rule_id: String::new(),
            location: crate::Location {
                file: path.into(),
                line: 0,
                column: 0,
            },
            evidence: crate::Evidence {
                r#type: String::new(),
                r#match: String::new(),
                snippet_preview: String::new(),
                metadata: BTreeMap::new(),
            },
        };
        let mut draft = Self::legacy(&dummy).with_producer("certificate_detector");
        draft.method = "certificate_container".into();
        draft.evidence.capture_status = format!("{status:?}").to_ascii_lowercase();
        draft.bindings = bindings.iter().map(LegacyBinding::from_detection).collect();
        draft
    }
    pub(crate) fn anchor(&self) -> String {
        let facts = serde_json::json!({"rule":self.rule_id,"method":self.method,"producer":self.producer,"algorithms":self.algorithms,"certificate":self.certificate.as_ref().map(|c|&c.certificate_sha256),"dependency":self.dependency,"marker":self.evidence.marker_kind});
        crate::identity::native_id("anchor", &[&facts.to_string()])
    }
}

fn dependency_context(d: &Detection) -> String {
    match d.evidence.metadata.get("dep_context").map(String::as_str) {
        Some("conditional_declaration_not_effective") => "conditional_declaration_not_effective",
        Some("conditional_profile_declaration_not_effective") => {
            "conditional_profile_declaration_not_effective"
        }
        Some("deferred_declaration_not_evaluated") => "deferred_declaration_not_evaluated",
        Some("dynamic_version_not_evaluated") => "dynamic_version_not_evaluated",
        Some("unresolved_property_not_effective") => "unresolved_property_not_effective",
        _ => "dependency_provenance_recorded",
    }
    .into()
}

fn collect_source_parameters(
    raw: &str,
    draft: &mut ObservationDraft,
    knowledge: &std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
) {
    for value in raw.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_') {
        if let Some(algorithm) = AlgorithmSpec::recognized_with_knowledge_for_language(
            value,
            knowledge,
            draft.knowledge_language.as_deref(),
        ) {
            draft.record_knowledge_binding("recognized", value);
            draft.algorithms.push(algorithm);
        }
    }
}

fn enrich_from_record(
    d: &Detection,
    rules: &pqc_scan_rules::RuleSet,
    draft: &mut ObservationDraft,
    knowledge: &std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>,
) {
    if let Some(record) = rules
        .get(&d.rule_id)
        .and_then(|rule| rules.detection_binding(rule))
    {
        if let pqc_scan_knowledge::Body::Detection {
            target_ref: Some(target),
            language,
            ..
        } = &record.body
        {
            if language
                .as_deref()
                .is_none_or(|expected| draft.knowledge_language.as_deref() == Some(expected))
            {
                if let Some(target_record) =
                    knowledge.verified_at(target, &knowledge.manifest().reference_date)
                {
                    if let pqc_scan_knowledge::Body::Algorithm { legacy, .. } = &target_record.body
                    {
                        draft.knowledge_record_ids.insert(record.id.clone());
                        draft.knowledge_record_ids.insert(target_record.id.clone());
                        draft.algorithms.push(AlgorithmSpec {
                            namespace: legacy.namespace.clone(),
                            identifier: legacy.identifier.clone(),
                            purpose: "reference".into(),
                            parameters: legacy.parameters.clone(),
                        });
                    }
                }
            }
        }
    }
}

fn source_algorithms(method: ObservationMethod, raw: &str) -> Vec<AlgorithmSpec> {
    if matches!(method, ObservationMethod::LegacyAdapter) {
        Vec::new()
    } else {
        let mut found: Vec<_> = raw
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
            .filter_map(AlgorithmSpec::recognized)
            .collect();
        found.sort_by_key(AlgorithmSpec::key);
        found.dedup();
        found
    }
}

fn source_target(
    d: &Detection,
    method: ObservationMethod,
    span: Option<(usize, usize)>,
) -> NativeTarget {
    NativeTarget {
        path: None,
        line: (d.location.line > 0).then_some(d.location.line),
        column: (d.location.line > 0 && d.location.column > 0).then_some(d.location.column),
        column_kind: match method {
            ObservationMethod::AstPattern => "legacy_mixed",
            ObservationMethod::LegacyAdapter => "unknown",
            _ => "unicode_code_points",
        }
        .into(),
        byte_start: span.filter(|s| s.0 <= s.1).map(|s| s.0),
        byte_end: span.filter(|s| s.0 <= s.1).map(|s| s.1),
        object_index: None,
    }
}

impl std::fmt::Debug for ObservationDraft {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ObservationDraft")
            .field("method", &self.method)
            .field("assurance", &self.assurance)
            .finish_non_exhaustive()
    }
}
impl PublicCertificateFacts {
    pub(crate) fn valid(&self) -> bool {
        sha(&self.certificate_sha256)
            && sha(&self.spki_sha256)
            && oid(&self.signature_oid)
            && oid(&self.public_key_oid)
            && self.named_curve_oid.as_deref().is_none_or(oid)
            && self.parameters_content_sha256.as_deref().is_none_or(sha)
            && ["absent", "null", "oid", "sequence", "unknown"]
                .contains(&self.parameters_kind.as_str())
            && self.key_bits.is_none_or(|v| v > 0)
    }
}

#[cfg(test)]
mod version_tests {
    use super::*;
    #[test]
    fn package_grammar_rejects_paths_and_credential_shapes_before_identity() {
        for (ecosystem, name, valid) in [
            ("npm", "/SECRET_CANARY/absolute", false),
            ("npm", "foo//bar", false),
            ("npm", ".", false),
            ("npm", "../foo", false),
            ("npm", "@scope/name", true),
            ("npm", "scope/name", false),
            ("golang", "example.invalid/team/module", true),
            ("golang", "/example.invalid/module", false),
            ("maven", "org.example:module", true),
            ("cargo", "test-package", true),
            ("unknown", "foo/bar", false),
        ] {
            let d = Detection {
                rule_id: "TEST".into(),
                location: crate::Location {
                    file: "package.json".into(),
                    line: 1,
                    column: 1,
                },
                evidence: crate::Evidence {
                    r#type: "test".into(),
                    r#match: String::new(),
                    snippet_preview: String::new(),
                    metadata: BTreeMap::from([
                        ("dep_name".into(), name.into()),
                        ("dep_ecosystem".into(), ecosystem.into()),
                    ]),
                },
            };
            if !valid {
                assert_eq!(
                    ObservationDraft::dependency(&d).evidence.capture_status,
                    "unsafe_or_unavailable_dependency_identity_omitted"
                );
            }
            assert_eq!(
                DependencyFacts::from_detection(&d).is_some(),
                valid,
                "{ecosystem}:{name}"
            );
        }
    }
    #[test]
    fn bounded_prereleases_are_reported_but_urls_and_credentials_are_not() {
        for (version, safe) in [
            ("1.2.3-beta.1", true),
            ("3.0.0rc1", true),
            ("^1.2.3", true),
            ("https://token@host/1", false),
            ("1.2:password", false),
        ] {
            let d = Detection {
                rule_id: "TEST".into(),
                location: crate::Location {
                    file: "package.json".into(),
                    line: 1,
                    column: 1,
                },
                evidence: crate::Evidence {
                    r#type: "test".into(),
                    r#match: String::new(),
                    snippet_preview: String::new(),
                    metadata: BTreeMap::from([
                        ("dep_name".into(), "test-package".into()),
                        ("dep_version".into(), version.into()),
                        ("dep_ecosystem".into(), "npm".into()),
                    ]),
                },
            };
            let fact = DependencyFacts::from_detection(&d).unwrap();
            assert_eq!(fact.reported_version.is_some(), safe, "{version}");
            if !safe {
                assert_eq!(
                    fact.version_provenance,
                    "unavailable_or_unsafe_version_omitted"
                );
            }
        }
    }
}
