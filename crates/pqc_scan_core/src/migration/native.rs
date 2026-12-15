use super::{
    bounded, target, Error, InputFormat, InputReference, ObservationFacts, Result, SavedEvidence,
    ScanReference, SourceReference,
};
use crate::{
    assessment::AlgorithmAssessment,
    inventory::{CryptoAsset, NativeScan},
    observation::Observation,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn project(
    value: Value,
    hash: String,
    knowledge: &super::knowledge::Evaluation<'_>,
) -> Result<SavedEvidence> {
    let native = validated_inventory(value)?;
    let input = InputReference {
        format: InputFormat::InventoryV1,
        sha256: hash,
        schema_version: 1,
        collection_time: native.run.generated_at.clone(),
        run_id: Some(native.run.id.clone()),
        attempt_id: None,
        protocol: None,
    };
    let outcome = collection_outcome(&native);
    let projection = InventoryProjection::new(&native, &input, knowledge, &outcome);
    let mut targets = Vec::new();
    for observation in &native.observations {
        projection.append(observation, &mut targets)?;
    }
    let mut scan_references: BTreeMap<_, _> = index_scan_references(&native);
    index_legacy_associations(native, &mut scan_references);
    for reference in scan_references.values_mut() {
        reference.findings.sort_unstable();
        reference.findings.dedup();
    }
    Ok(SavedEvidence {
        knowledge: None,
        reprojection: None,
        inventory_bytes: None,
        input,
        targets,
        scan_references,
        collection_outcome: outcome,
        origin: None,
    })
}

fn decode_inventory(value: Value) -> Result<NativeScan> {
    // The published writer schema is closed; the published Native reader is
    // extension tolerant. Validate known shape without rejecting future fields.
    static VALIDATOR: std::sync::OnceLock<Result<jsonschema::Validator>> =
        std::sync::OnceLock::new();
    let validator = VALIDATOR
        .get_or_init(|| {
            let mut schema: Value = serde_json::from_str(include_str!(
                "../../../../schemas/native-scan-v1.schema.json"
            ))
            .map_err(|_| Error::InvalidInput)?;
            tolerate_extensions(&mut schema);
            jsonschema::validator_for(&schema).map_err(|_| Error::InvalidInput)
        })
        .as_ref()
        .map_err(|e| *e)?;
    if !validator.is_valid(&value) {
        return Err(Error::InvalidInput);
    }
    serde_json::from_value(value).map_err(|_| Error::InvalidInput)
}

fn validated_inventory(value: Value) -> Result<NativeScan> {
    let native = decode_inventory(value)?;
    native.validate().map_err(|_| Error::InvalidReference)?;
    for asset in &native.assets {
        validate_attributes(asset)?;
    }
    validate_inventory_bounds(&native)?;
    bounded::collection_timestamp(&native.run.generated_at)?;
    Ok(native)
}

fn validate_attributes(asset: &CryptoAsset) -> Result<()> {
    if asset.kind == "certificate" {
        let start = asset.attributes["not_before_unix"]
            .as_i64()
            .ok_or(Error::InvalidInput)?;
        let end = asset.attributes["not_after_unix"]
            .as_i64()
            .ok_or(Error::InvalidInput)?;
        if start > end {
            return Err(Error::ContradictorySavedFacts);
        }
    }
    if asset.kind == "public_key"
        && !asset.attributes["key_bits"].is_null()
        && asset.attributes["key_bits"].as_u64().is_none()
    {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn validate_inventory_bounds(native: &NativeScan) -> Result<()> {
    let records = std::iter::once((&native.run.id, "scan", 0))
        .chain(
            native
                .assets
                .iter()
                .map(|a| (&a.id, "asset", a.relations.len())),
        )
        .chain(
            native
                .observations
                .iter()
                .map(|o| (&o.id, "observation", o.asset_ids.len())),
        );
    // Reference errors take precedence, including when an earlier record is over budget.
    let mut over_limit = native.assets.len() > 16384 || native.observations.len() > 32768;
    for (id, domain, fanout) in records {
        if !crate::assessment::valid_id(id, domain) {
            return Err(Error::InvalidReference);
        }
        over_limit |= fanout > 64;
    }
    if over_limit {
        return Err(Error::ResourceLimit);
    }
    Ok(())
}

// All reference lookups and uniqueness decisions belong to this exact input.
struct InventoryProjection<'a, 'k> {
    input: &'a InputReference,
    knowledge: &'a super::knowledge::Evaluation<'k>,
    outcome: &'a str,
    index: BTreeMap<&'a str, &'a CryptoAsset>,
    occurrence_counts: BTreeMap<&'a str, usize>,
    local_sources: BTreeSet<&'a str>,
}
struct Source<'a> {
    observation: &'a Observation,
    facts: ObservationFacts,
    base: SourceReference,
    bindable: bool,
}
struct AssetRole<'a> {
    name: &'static str,
    algorithm: Option<&'a CryptoAsset>,
    key: Option<&'a CryptoAsset>,
}
impl<'a, 'k> InventoryProjection<'a, 'k> {
    fn new(
        native: &'a NativeScan,
        input: &'a InputReference,
        knowledge: &'a super::knowledge::Evaluation<'k>,
        outcome: &'a str,
    ) -> Self {
        let index: BTreeMap<_, _> = native.assets.iter().map(|a| (a.id.as_str(), a)).collect();

        let mut occurrence_counts = BTreeMap::new();
        let mut owners = BTreeMap::new();
        for o in &native.observations {
            for id in &o.asset_ids {
                if index[id.as_str()].kind == "usage" {
                    *owners.entry(id.as_str()).or_insert(0usize) += 1;
                }
            }
            if let Some(key) = &o.occurrence_key {
                *occurrence_counts.entry(key.as_str()).or_insert(0usize) += 1;
            }
        }
        let local_sources = distinguishable_sources(native, &index, &occurrence_counts, owners);
        Self {
            input,
            knowledge,
            outcome,
            index,
            occurrence_counts,
            local_sources,
        }
    }

    fn can_bind(&self, observation: &Observation) -> bool {
        observation
            .occurrence_key
            .as_deref()
            .is_none_or(|key| self.occurrence_counts[key] == 1)
            && (self.local_sources.contains(observation.id.as_str())
                || matches!(
                    observation.identity_confidence.as_str(),
                    "weak_structural_anchor" | "run_local_only"
                ) && !observation
                    .asset_ids
                    .iter()
                    .any(|id| self.index[id.as_str()].attributes["ambiguous"] == true))
    }

    fn append(&self, observation: &'a Observation, targets: &mut Vec<super::Target>) -> Result<()> {
        let observation_facts = ObservationFacts {
            method: bounded::vocabulary(
                &observation.method,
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
            assurance: bounded::vocabulary(
                &observation.assurance,
                &["lexical", "syntactic", "parsed", "unknown"],
            ),
            usage: bounded::vocabulary(
                &observation.usage,
                &["referenced", "configured", "unknown"],
            ),
            collection_outcome: self.outcome.to_owned(),
        };
        let path = observation
            .target
            .path
            .as_deref()
            .and_then(|p| crate::identity::relative_path(std::path::Path::new(""), p));
        if observation.target.path.is_some() && path.is_none() {
            return Err(Error::InvalidReference);
        }
        let base = SourceReference {
            run_id: self.input.run_id.clone(),
            observation_id: Some(observation.id.clone()),
            path,
            line: observation.target.line,
            ..Default::default()
        };
        let source = Source {
            observation,
            facts: observation_facts,
            base,
            bindable: self.can_bind(observation),
        };
        let start = targets.len();
        for root_id in observation.asset_ids.iter().collect::<BTreeSet<_>>() {
            let root = self.index[root_id.as_str()];
            for role in self.roles(root) {
                targets.push(self.resolve(&source, root, role)?);
                if targets.len() > 65536 {
                    return Err(Error::ResourceLimit);
                }
            }
        }
        if targets.len() == start {
            targets.push(self.reference_only(source));
        }
        Ok(())
    }

    fn roles(&self, root: &'a CryptoAsset) -> impl Iterator<Item = AssetRole<'a>> {
        let mut roles = vec![];
        match root.kind.as_str() {
            "algorithm" => roles.push(("algorithm", Some(root), None)),
            "public_key" => roles.push((
                "public-key.algorithm",
                related(root, "algorithm", "algorithm", &self.index),
                Some(root),
            )),
            "certificate" => {
                roles.push((
                    "certificate.signature_algorithm",
                    related(root, "signature_algorithm", "algorithm", &self.index),
                    None,
                ));
                let key = related(root, "subject_key", "public_key", &self.index);
                roles.push((
                    "certificate.subject_key.algorithm",
                    key.and_then(|k| related(k, "algorithm", "algorithm", &self.index)),
                    key,
                ));
            }
            _ => {}
        }
        roles.into_iter().map(|(name, algorithm, key)| AssetRole {
            name,
            algorithm,
            key,
        })
    }

    fn resolve(
        &self,
        source: &Source<'_>,
        root: &CryptoAsset,
        asset: AssetRole<'_>,
    ) -> Result<super::Target> {
        let AssetRole {
            name: role,
            algorithm,
            key,
        } = asset;
        let (mut assessment, encoding) = if let Some(a) = algorithm {
            facts(a, key, role, self.knowledge)?
        } else {
            (AlgorithmAssessment::unknown(), "unknown")
        };
        if role == "certificate.signature_algorithm" {
            use crate::assessment::Purpose;
            if !matches!(assessment.purpose, Purpose::Signature | Purpose::Unknown) {
                assessment
                    .classical_concerns
                    .push("certificate_signature_purpose_mismatch".into());
            }
        }
        let mut reference = source.base.clone();
        reference.root_asset_id = Some(root.id.clone());
        reference.role = role.into();
        if root.kind == "certificate" {
            reference.certificate_sha256 = root.attributes["certificate_sha256"]
                .as_str()
                .map(str::to_owned);
            reference.not_before_unix = root.attributes["not_before_unix"].as_i64();
            reference.not_after_unix = root.attributes["not_after_unix"].as_i64();
        }
        if let Some(key) = key {
            reference.spki_sha256 = key.attributes["spki_sha256"].as_str().map(str::to_owned);
        }
        let mut t = target(
            self.input,
            reference,
            assessment,
            source.facts.clone(),
            encoding,
            None,
            source.bindable,
        );
        check_local_sources(&self.local_sources, source.observation, algorithm, &mut t);
        Ok(t)
    }

    fn reference_only(&self, source: Source<'_>) -> super::Target {
        let mut reference = source.base;
        reference.role = "reference-only".into();
        let roots: Vec<_> = source
            .observation
            .asset_ids
            .iter()
            .filter_map(|id| self.index.get(id.as_str()).copied())
            .filter(|a| a.kind == "dependency")
            .collect();
        if roots.len() == 1 {
            reference.root_asset_id = Some(roots[0].id.clone());
            reference.dependency_provenance = Some(bounded::vocabulary(
                roots[0].attributes["version_provenance"]
                    .as_str()
                    .unwrap_or("unknown"),
                &[
                    "manifest_declared",
                    "manifest_dev_declared",
                    "manifest_peer_declared",
                    "manifest_optional_declared",
                    "workspace_declaration",
                    "workspace_inherited",
                    "path_dependency_unresolved",
                    "git_dependency_unresolved",
                    "archive_dependency_unresolved",
                    "lock_resolved",
                    "lock_record_unverified",
                    "sbom_reported_unverified",
                    "heuristic_declared",
                    "heuristic_lock_unverified",
                    "source_unresolved",
                    "legacy_unclassified",
                    "unavailable_or_unsafe_version_omitted",
                    // Finite v0.5 source contexts; informational provenance
                    // only, never installed/runtime support or assurance.
                    "platform_required",
                    "platform_dev_required",
                    "platform_emulated",
                    "platform_emulation_disabled",
                    "sdk_declared",
                    "target_framework_declared",
                    "lock_framework_reported",
                    "registry_baseline_declared",
                    "feature_declared",
                    "override_declared",
                    "conditional_declaration_unresolved",
                    "build_lock_record_unverified",
                    "build_source_unresolved",
                    "build_requirement_unresolved",
                    "lexical_build_reference",
                    "legacy_package_declared",
                    "central_literal_inherited_not_effective",
                    "dev_path_dependency_unresolved",
                    "dev_git_dependency_unresolved",
                    "dev_archive_dependency_unresolved",
                    "dev_lock_record_unverified",
                    "dev_source_unresolved",
                ],
            ));
        }
        target(
            self.input,
            reference,
            AlgorithmAssessment::unknown(),
            source.facts,
            "unknown",
            None,
            source.bindable,
        )
    }
}

fn check_local_sources(
    local_sources: &BTreeSet<&str>,
    observation: &Observation,
    algorithm: Option<&CryptoAsset>,
    t: &mut super::Target,
) {
    if algorithm.is_none()
        || local_sources.contains(observation.id.as_str())
            && t.technical.algorithm.identifier == "unknown"
    {
        t.limitations.push("unresolved_role".into());
        t.bindable = false;
    }
}

fn collection_outcome(native: &NativeScan) -> String {
    match native.coverage["status"].as_str() {
        Some("complete_within_scope") => "complete",
        Some("partial") => "partial",
        _ => "unknown",
    }
    .to_string()
}

fn index_legacy_associations(
    native: NativeScan,
    scan_references: &mut BTreeMap<String, ScanReference>,
) {
    for association in &native.legacy_associations {
        if crate::assessment::valid_id(&association.legacy_id, "finding") {
            for observation in &association.observation_ids {
                scan_references
                    .entry(observation.clone())
                    .or_default()
                    .findings
                    .push(association.legacy_id.clone());
            }
        }
    }
}

fn index_scan_references(native: &NativeScan) -> BTreeMap<String, ScanReference> {
    native
        .observations
        .iter()
        .filter_map(|observation| {
            let rule = observation.rule_id.as_ref().filter(|rule| {
                rule.len() <= 128
                    && !rule.starts_with("__")
                    && rule
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
            })?;
            Some((
                observation.id.clone(),
                ScanReference {
                    rule: Some(rule.clone()),
                    findings: Vec::new(),
                },
            ))
        })
        .collect()
}

fn tolerate_extensions(schema: &mut Value) {
    match schema {
        Value::Object(map) => {
            if map.get("additionalProperties") == Some(&Value::Bool(false)) {
                map.remove("additionalProperties");
            }
            for value in map.values_mut() {
                tolerate_extensions(value);
            }
        }
        Value::Array(values) => {
            for value in values {
                tolerate_extensions(value);
            }
        }
        _ => {}
    }
}

#[derive(Default)]
struct SourceGroup<'a> {
    count: usize,
    members: Vec<&'a str>,
    spans: BTreeSet<(usize, usize)>,
    locations: BTreeSet<(usize, usize)>,
}

// Native weak anchors deliberately remain ambiguous across scans. This exception
// establishes only selection of exact records inside this immutable input, never
// cross-scan correspondence, active use or an algorithm inferred from a position.
fn distinguishable_sources<'a>(
    native: &'a NativeScan,
    index: &BTreeMap<&str, &'a CryptoAsset>,
    occurrence_counts: &BTreeMap<&str, usize>,
    owners: BTreeMap<&'a str, usize>,
) -> BTreeSet<&'a str> {
    let mut excluded = AmbiguousSources::default();
    let mut groups = BTreeMap::new();
    let evidence = SourceEvidence {
        index,
        occurrence_counts,
        owners,
    };
    for observation in &native.observations {
        let usages: Vec<_> = observation
            .asset_ids
            .iter()
            .map(|id| index[id.as_str()])
            .filter(|a| a.kind == "usage")
            .collect();
        if observation.identity_confidence == "ambiguous_duplicate_anchor" {
            excluded.observe(observation, &usages);
        }
        for usage in &usages {
            let (Some(path), Some(anchor)) = (
                usage.attributes["path"].as_str(),
                usage.attributes["anchor"].as_str(),
            ) else {
                continue;
            };
            let group: &mut SourceGroup<'a> = groups.entry((path, anchor)).or_default();
            // A malformed neighbor counts even if it cannot provide a valid span.
            group.count += 1;
            if evidence.unique(observation, usage, anchor, usages.len()) {
                group.record_span(observation);
            }
        }
    }
    groups
        .into_iter()
        .filter(|((path, anchor), group)| excluded.permits(path, anchor) && group.distinct())
        .flat_map(|(_, group)| group.members)
        .collect()
}

struct SourceEvidence<'s, 'a> {
    index: &'s BTreeMap<&'s str, &'a CryptoAsset>,
    occurrence_counts: &'s BTreeMap<&'s str, usize>,
    owners: BTreeMap<&'a str, usize>,
}
impl SourceEvidence<'_, '_> {
    fn unique(
        &self,
        observation: &Observation,
        usage: &CryptoAsset,
        anchor: &str,
        usage_count: usize,
    ) -> bool {
        usage_count == 1
            && self.owners[usage.id.as_str()] == 1
            && observation
                .occurrence_key
                .as_deref()
                .is_none_or(|key| self.occurrence_counts[key] == 1)
            && crate::assessment::valid_id(anchor, "anchor")
            && source_usage_consistent(observation, usage, self.index)
    }
}

// Missing identity data can invalidate one file, every file sharing an anchor,
// or all groups when neither part of the key is available.
#[derive(Default)]
struct AmbiguousSources<'a> {
    paths: BTreeSet<&'a str>,
    anchors: BTreeSet<&'a str>,
    unknown: bool,
}
impl<'a> AmbiguousSources<'a> {
    fn observe(&mut self, observation: &'a Observation, usages: &[&'a CryptoAsset]) {
        let path = observation.target.path.as_deref();
        let mut paths = usages
            .iter()
            .filter_map(|u| u.attributes["path"].as_str())
            .peekable();
        if path.is_none() && paths.peek().is_none() {
            let mut anchors = usages
                .iter()
                .filter_map(|u| u.attributes["anchor"].as_str())
                .peekable();
            self.unknown |= anchors.peek().is_none();
            self.anchors.extend(anchors);
        }
        let grouped = match usages {
            [usage] => {
                usage.attributes["path"].as_str() == path
                    && usage.attributes["anchor"]
                        .as_str()
                        .is_some_and(|a| crate::assessment::valid_id(a, "anchor"))
            }
            _ => false,
        };
        if !grouped {
            self.paths.extend(path);
            self.paths.extend(paths);
        }
    }
    fn permits(&self, path: &str, anchor: &str) -> bool {
        !self.unknown && !self.paths.contains(path) && !self.anchors.contains(anchor)
    }
}

impl<'a> SourceGroup<'a> {
    fn record_span(&mut self, observation: &'a Observation) {
        let t = &observation.target;
        let (Some(start), Some(end), Some(line), Some(column)) =
            (t.byte_start, t.byte_end, t.line, t.column)
        else {
            return;
        };
        if start < end
            && line != 0
            && column != 0
            && matches!(
                t.column_kind.as_str(),
                "legacy_mixed" | "unicode_code_points"
            )
            && self.spans.insert((start, end))
            && self.locations.insert((line, column))
        {
            self.members.push(observation.id.as_str());
        }
    }

    fn distinct(&self) -> bool {
        self.count > 1
            && self.members.len() == self.count
            && self
                .spans
                .iter()
                .zip(self.spans.iter().skip(1))
                .all(|(a, b)| a.1 <= b.0)
    }
}

fn source_usage_consistent(
    observation: &Observation,
    usage: &CryptoAsset,
    index: &BTreeMap<&str, &CryptoAsset>,
) -> bool {
    let expected_assurance = match observation.method.as_str() {
        "ast_pattern" => "syntactic",
        "lexical_match" | "configuration_match" => "lexical",
        _ => return false,
    };
    let refs: BTreeSet<_> = observation
        .asset_ids
        .iter()
        .filter(|id| id.as_str() != usage.id)
        .map(String::as_str)
        .collect();
    matches_source_usage(observation, usage, index, expected_assurance, &refs)
        && usage
            .relations
            .iter()
            .map(|r| r.target.as_str())
            .collect::<BTreeSet<_>>()
            == refs
}

fn matches_source_usage(
    observation: &Observation,
    usage: &CryptoAsset,
    index: &BTreeMap<&str, &CryptoAsset>,
    expected_assurance: &str,
    refs: &BTreeSet<&str>,
) -> bool {
    consistent_usage(observation, usage, expected_assurance)
        && usage.identity_basis
            == if observation.occurrence_key.is_some() {
                "scoped_weak_source_anchor"
            } else {
                "run_local_only"
            }
        && refs
            .iter()
            .all(|id| index[id].attributes["ambiguous"] != true)
        && usage.relations.len() == refs.len()
        && usage
            .relations
            .iter()
            .all(|r| r.relationship == "references")
}

fn consistent_usage(
    observation: &Observation,
    usage: &CryptoAsset,
    expected_assurance: &str,
) -> bool {
    observation.identity_confidence == "ambiguous_duplicate_anchor"
        && observation.assurance == expected_assurance
        && matches!(observation.usage.as_str(), "referenced" | "configured")
        && observation
            .target
            .path
            .as_deref()
            .is_some_and(|p| !p.is_empty() && usage.attributes["path"] == p)
        && observation.target.object_index.is_none()
        && usage.attributes["method"] == observation.method
        && usage.attributes["ambiguous"] == true
}

fn related<'a>(
    asset: &CryptoAsset,
    role: &str,
    kind: &str,
    index: &BTreeMap<&str, &'a CryptoAsset>,
) -> Option<&'a CryptoAsset> {
    let mut matches = asset.relations.iter().filter(|r| r.relationship == role);
    let first = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    index
        .get(first.target.as_str())
        .copied()
        .filter(|a| a.kind == kind)
}

fn facts(
    algorithm: &CryptoAsset,
    key: Option<&CryptoAsset>,
    role: &str,
    knowledge: &super::knowledge::Evaluation<'_>,
) -> Result<(AlgorithmAssessment, &'static str)> {
    let id = algorithm.attributes["identifier"].as_str().unwrap_or("");
    let namespace = algorithm.attributes["namespace"].as_str().unwrap_or("");
    let mut parameters: BTreeMap<String, String> = parameter_facts(algorithm);
    if let Some(key) = key {
        merge_key(&mut parameters, key)?;
    }
    let encoding = parameter_encoding(namespace, &parameters);
    if role == "certificate.signature_algorithm" {
        parameters.insert("observed_role".into(), "certificate_signature".into());
    }
    let assessment = knowledge.assess(namespace, id, &parameters);
    if assessment
        .classical_concerns
        .iter()
        .any(|c| c == "contradictory_parameters")
    {
        return Err(Error::ContradictorySavedFacts);
    }
    Ok((assessment, encoding))
}

fn merge_key(parameters: &mut BTreeMap<String, String>, key: &CryptoAsset) -> Result<()> {
    if let Some(bits) = key.attributes["key_bits"].as_u64() {
        match parameters.get("key_bits").map(|s| s.parse::<u64>()) {
            Some(Ok(original)) if original != bits => return Err(Error::ContradictorySavedFacts),
            Some(Err(_)) => {
                parameters.insert("parameter_interpretation".into(), "not_available".into());
            }
            _ => {}
        }
        parameters.insert("key_bits".into(), bits.to_string());
    }
    if let Some(curve) = key.attributes["named_curve_oid"].as_str() {
        if parameters
            .get("named_curve_oid")
            .is_some_and(|old| old != curve)
        {
            return Err(Error::ContradictorySavedFacts);
        }
        parameters.insert("named_curve_oid".into(), curve.into());
    }
    Ok(())
}

fn parameter_encoding(namespace: &str, parameters: &BTreeMap<String, String>) -> &'static str {
    if namespace == "oid"
        && parameters
            .get("parameters_kind")
            .is_some_and(|s| s == "absent" || s == "null" || s == "oid")
        && parameters
            .get("parameter_interpretation")
            .is_none_or(|s| s != "not_available")
    {
        "known"
    } else {
        "unknown"
    }
}

fn parameter_facts(algorithm: &CryptoAsset) -> BTreeMap<String, String> {
    algorithm.attributes["parameters"]
        .as_object()
        .into_iter()
        .flat_map(|m| m.iter())
        .filter(|(k, _)| {
            [
                "key_bits",
                "named_curve_oid",
                "parameters_kind",
                "parameter_interpretation",
            ]
            .contains(&k.as_str())
        })
        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.into())))
        .collect()
}
