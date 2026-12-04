use crate::{
    conditions, validation, Body, Error, FileRole, Manifest, Premises, Record, Resolution, Result,
    Verification,
};
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
use cap_std::fs::{Dir, OpenOptions};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Read, path::Path};

pub(crate) const FILE_LIMIT: usize = 4 * 1024 * 1024;
pub(crate) const PACKAGE_LIMIT: usize = 32 * 1024 * 1024;
pub(crate) const RECORD_LIMIT: usize = 100_000;

#[derive(Debug, Clone)]
pub struct KnowledgeSnapshot {
    manifest: Manifest,
    digest: String,
    records: BTreeMap<String, Record>,
    lookups: BTreeMap<(String, String), Vec<String>>,
    canonical: BTreeMap<(String, String), Vec<String>>,
    subjects: BTreeMap<String, Vec<String>>,
    migration_subjects: BTreeMap<(String, String), Vec<String>>,
    messages: BTreeMap<(String, String), Vec<String>>,
    recommendations: BTreeMap<(String, String), Vec<String>>,
    upstream: serde_json::Value,
}

impl KnowledgeSnapshot {
    pub fn load(root: &Path) -> Result<Self> {
        Self::from_files(capture_files(root)?)
    }

    /// Capture and hash original files on every call; cache failures use full validation.
    pub fn load_cached(root: &Path, cache_dir: &Path) -> Result<Self> {
        Self::from_files_cached(capture_files(root)?, cache_dir)
    }

    pub(crate) fn from_files_cached(
        files: BTreeMap<String, Vec<u8>>,
        cache_dir: &Path,
    ) -> Result<Self> {
        let (manifest, digest) = package_identity(&files)?;
        let cache = crate::cache::Cache::open(cache_dir);
        if let Some(bytes) = cache.as_ref().and_then(|c| c.read(&digest)) {
            let cached = strict_cache_value(&bytes).and_then(|v| {
                serde_json::from_value::<CachedRecords>(v).map_err(|_| Error::InvalidData)
            });
            if let Ok(cached) = cached {
                if validation::records(&manifest, &cached.records, &cached.upstream).is_ok() {
                    if let Ok(snapshot) = Self::index_records(
                        manifest.clone(),
                        digest.clone(),
                        cached.records,
                        cached.upstream,
                    ) {
                        return Ok(snapshot);
                    }
                }
            }
        }
        let snapshot = Self::parse_package(files, manifest, digest)?;
        if let Some(cache) = cache {
            #[derive(serde::Serialize)]
            struct Payload<'a> {
                records: &'a BTreeMap<String, Record>,
                upstream: &'a serde_json::Value,
            }
            if let Some(bytes) = crate::cache::encode(&Payload {
                records: &snapshot.records,
                upstream: &snapshot.upstream,
            }) {
                // Cache only lossless codec round trips, including unusual floating
                // representations in upstream data. Decode limits also bound writes.
                let round_trip = strict_cache_value(&bytes)
                    .and_then(|v| {
                        serde_json::from_value::<CachedRecords>(v).map_err(|_| Error::InvalidData)
                    })
                    .ok()
                    .and_then(|v| crate::cache::encode(&v));
                if round_trip.as_deref() == Some(bytes.as_slice()) {
                    cache.write(snapshot.digest(), &bytes);
                }
            }
        }
        Ok(snapshot)
    }

    /// Validates a complete package from already captured bytes; no filesystem/network reads.
    pub fn from_files(files: BTreeMap<String, Vec<u8>>) -> Result<Self> {
        let (manifest, digest) = package_identity(&files)?;
        Self::parse_package(files, manifest, digest)
    }

    fn parse_package(
        files: BTreeMap<String, Vec<u8>>,
        manifest: Manifest,
        digest: String,
    ) -> Result<Self> {
        let get = |path: &str| files.get(path).ok_or(Error::InvalidReference);
        let upstream = strict_value(get(&manifest.upstream.data_path)?, false)?;
        let upstream_schema = strict_value(get(&manifest.upstream.schema_path)?, false)?;
        validation::local_schema(&upstream_schema)?;
        let supported_upstream = strict_value(crate::SUPPORTED_UPSTREAM_SCHEMA, false)?;
        if !validation::compatible_schema(&upstream_schema, &supported_upstream) {
            return Err(Error::UnsupportedCapability);
        }
        // Package schemas describe the supported format, never executable
        // validator programs. Compile only the model shipped with this binary.
        let validator =
            jsonschema::validator_for(&supported_upstream).map_err(|_| Error::InvalidData)?;
        if !validator.is_valid(&upstream) {
            return Err(Error::InvalidData);
        }
        let schema_entry = manifest
            .files
            .iter()
            .find(|f| f.role == FileRole::Schema)
            .ok_or(Error::InvalidData)?;
        let schema = strict_value(get(&schema_entry.path)?, false)?;
        validation::local_schema(&schema)?;
        let supported_records = strict_value(crate::SUPPORTED_RECORD_SCHEMA, false)?;
        if !validation::compatible_schema(&schema, &supported_records) {
            return Err(Error::UnsupportedCapability);
        }
        let validator =
            jsonschema::validator_for(&supported_records).map_err(|_| Error::InvalidData)?;
        let mut records = BTreeMap::new();
        for entry in manifest
            .files
            .iter()
            .filter(|f| f.role == FileRole::Curated)
        {
            let value = strict_value(get(&entry.path)?, true)?;
            if !validator.is_valid(&value) {
                return Err(Error::InvalidData);
            }
            let parsed: Vec<Record> =
                serde_json::from_value(value).map_err(|_| Error::InvalidData)?;
            for record in parsed {
                if records.len() >= RECORD_LIMIT {
                    return Err(Error::ResourceLimit);
                }
                if records.insert(record.id.clone(), record).is_some() {
                    return Err(Error::Conflict);
                }
            }
        }
        validation::records(&manifest, &records, &upstream)?;
        Self::index_records(manifest, digest, records, upstream)
    }

    fn index_records(
        manifest: Manifest,
        digest: String,
        records: BTreeMap<String, Record>,
        upstream: serde_json::Value,
    ) -> Result<Self> {
        let mut lookups: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        let mut canonical: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        let mut subjects: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut migration_subjects: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        let mut messages: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        let mut recommendations: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        for record in records
            .values()
            .filter(|r| r.verification == Verification::Verified)
        {
            if let Body::Algorithm { legacy, .. } = &record.body {
                canonical
                    .entry((legacy.namespace.clone(), legacy.identifier.clone()))
                    .or_default()
                    .push(record.id.clone());
            }
            if let Body::Detection { adapter, key, .. } = &record.body {
                lookups
                    .entry((adapter.clone(), key.clone()))
                    .or_default()
                    .push(record.id.clone());
            }
            if let Body::Message {
                action_id,
                language,
                ..
            } = &record.body
            {
                messages
                    .entry((action_id.clone(), language.clone()))
                    .or_default()
                    .push(record.id.clone());
            }
            if let Body::Recommendation {
                match_field,
                match_value,
                ..
            } = &record.body
            {
                recommendations
                    .entry((match_field.clone(), match_value.clone()))
                    .or_default()
                    .push(record.id.clone());
            }
            if let Body::Assessment { subject_ref, .. } = &record.body {
                subjects
                    .entry(subject_ref.clone())
                    .or_default()
                    .push(record.id.clone());
            }
            if let Body::Migration {
                from_ref, use_case, ..
            } = &record.body
            {
                migration_subjects
                    .entry((from_ref.clone(), use_case.clone()))
                    .or_default()
                    .push(record.id.clone());
            }
        }
        if recommendations.values().map(Vec::len).sum::<usize>() > 512
            || subjects.values().any(|ids| ids.len() > 256)
        {
            return Err(Error::ResourceLimit);
        }
        let flags: Vec<_> = records
            .values()
            .filter_map(|r| match &r.body {
                Body::Detection {
                    adapter,
                    key,
                    values,
                    ..
                } if adapter == "lookup.v1"
                    && key.starts_with("advice.flag:")
                    && r.verification == Verification::Verified =>
                {
                    Some(&values["fact"])
                }
                _ => None,
            })
            .collect();
        if flags.len() > 128
            || flags
                .into_iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                > 16
        {
            return Err(Error::ResourceLimit);
        }
        if records.values().filter(|r| r.verification == Verification::Verified
            && matches!(&r.body, Body::Detection { adapter, key, .. } if adapter == "lookup.v1" && (key.starts_with("source.node.factory_prefix:") || key.starts_with("source.node.factory_literal:")))).count() > 64 {
            return Err(Error::ResourceLimit);
        }
        if canonical.values().any(|ids| ids.len() > 256) {
            return Err(Error::ResourceLimit);
        }
        // Registry families/curves are classifications, not concrete native
        // algorithm spellings. Their source projections may remain conservative.
        let mut native_names: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for record in records
            .values()
            .filter(|r| r.verification == Verification::Verified)
        {
            if let Body::Algorithm { legacy, .. } = &record.body {
                if !["family", "curve"].contains(&legacy.namespace.as_str()) {
                    let names = native_names.entry(&legacy.identifier).or_default();
                    if names.len() == 256 {
                        return Err(Error::ResourceLimit);
                    }
                    names.push(&record.id);
                }
            }
        }
        for record in records
            .values()
            .filter(|r| r.verification == Verification::Verified)
        {
            let Body::Detection {
                adapter,
                key,
                target_ref: Some(target),
                ..
            } = &record.body
            else {
                continue;
            };
            if adapter == "lookup.v1" {
                if let Some(identifier) = key
                    .strip_prefix("source.recognized:")
                    .or_else(|| key.strip_prefix("source.source_api:"))
                {
                    for id in native_names.get(identifier).into_iter().flatten() {
                        if *id != target && !validation::disjoint(record, &records[*id], &[], &[]) {
                            return Err(Error::Conflict);
                        }
                    }
                }
                continue;
            }
            if adapter != "identity.v1" {
                continue;
            }
            let Some((namespace, identifier)) = key.split_once(':') else {
                return Err(Error::InvalidData);
            };
            for id in canonical
                .get(&(namespace.to_owned(), identifier.to_owned()))
                .into_iter()
                .flatten()
            {
                if id != target && !validation::disjoint(record, &records[id], &[], &[]) {
                    return Err(Error::Conflict);
                }
            }
        }
        for ids in migration_subjects.values() {
            let mut candidates = 0;
            let mut requirements = std::collections::BTreeSet::new();
            for id in ids {
                let Body::Migration {
                    candidate_refs,
                    requirements: required,
                    ..
                } = &records[id].body
                else {
                    unreachable!();
                };
                candidates += candidate_refs.len();
                requirements.extend(required);
            }
            if ids.len() > 32 || candidates > 32 || requirements.len() > 32 {
                return Err(Error::ResourceLimit);
            }
        }
        for ids in lookups.values_mut().chain(messages.values_mut()) {
            ids.sort_by(|a, b| records[a].valid_from.cmp(&records[b].valid_from));
            if ids
                .windows(2)
                .any(|w| !validation::disjoint(&records[&w[0]], &records[&w[1]], &[], &[]))
            {
                return Err(Error::Conflict);
            }
        }
        Ok(Self {
            manifest,
            digest,
            records,
            lookups,
            canonical,
            subjects,
            migration_subjects,
            messages,
            recommendations,
            upstream,
        })
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }
    pub fn digest(&self) -> &str {
        &self.digest
    }
    pub fn upstream(&self) -> &serde_json::Value {
        &self.upstream
    }
    /// Authoring inspection; draft records returned here are not admitted facts.
    pub fn records(&self) -> impl Iterator<Item = &Record> {
        self.records.values()
    }
    pub fn record(&self, id: &str) -> Option<&Record> {
        self.records.get(id)
    }
    pub fn verified(&self, id: &str) -> Option<&Record> {
        self.record(id)
            .filter(|r| r.verification == Verification::Verified)
    }
    /// Resolve one admitted locale from the same action identity and fixed date.
    /// Overlapping definitions are rejected while building this index.
    pub fn message_at(&self, action_id: &str, language: &str, as_of: &str) -> Option<&Record> {
        if action_id.len() > 256 || !["en", "ja"].contains(&language) {
            return None;
        }
        let ids = self.messages.get(&(action_id.into(), language.into()))?;
        let end = ids.partition_point(|id| {
            self.records[id]
                .valid_from
                .as_deref()
                .is_none_or(|d| d <= as_of)
        });
        self.verified_at(ids.get(end.checked_sub(1)?)?, as_of)
    }
    pub fn detection(&self, adapter: &str, key: &str) -> Option<&Record> {
        self.detection_at(adapter, key, &self.manifest.reference_date)
    }
    /// Bounded public-reference classifiers for local advice, not installed support.
    pub fn advice_flags(&self, as_of: &str) -> Vec<&Record> {
        self.lookups
            .range(("lookup.v1".into(), "advice.flag:".into())..)
            .take_while(|((adapter, key), _)| {
                adapter == "lookup.v1" && key.starts_with("advice.flag:")
            })
            .filter_map(|((adapter, key), _)| self.detection_at(adapter, key, as_of))
            .collect()
    }
    /// Check verified status and record-level dates. Conditional claims require
    /// the assessment/capability/migration queries, which also inspect premises.
    pub fn verified_at(&self, id: &str, as_of: &str) -> Option<&Record> {
        self.verified(id).filter(|r| {
            conditions::applies(r, &[], &Premises::new(), as_of) == crate::Applicability::Applicable
        })
    }
    pub fn detection_at(&self, adapter: &str, key: &str, as_of: &str) -> Option<&Record> {
        let ids = self.lookups.get(&(adapter.to_owned(), key.to_owned()))?;
        let end = ids.partition_point(|id| {
            self.records[id]
                .valid_from
                .as_deref()
                .is_none_or(|start| start <= as_of)
        });
        let id = ids.get(end.checked_sub(1)?)?;
        self.verified_at(id, as_of)
    }
    /// Ordered descriptor namespace lookup; callers retain their adapter work limits.
    pub fn detections_with_prefix<'a, 'q>(
        &'a self,
        adapter: &str,
        prefix: &str,
        as_of: &'q str,
    ) -> impl Iterator<Item = &'a Record> + 'q
    where
        'a: 'q,
    {
        let valid = adapter.len() <= 64 && prefix.len() <= 512 && conditions::date(as_of).is_some();
        let adapter = if valid { adapter } else { "" }.to_owned();
        let prefix = if valid { prefix } else { "" }.to_owned();
        self.lookups
            .range((adapter.clone(), prefix.clone())..)
            .take_while(move |((a, key), _)| valid && a == &adapter && key.starts_with(&prefix))
            .filter_map(move |((adapter, key), _)| self.detection_at(adapter, key, as_of))
    }
    /// Bounded public-token membership for the existing display-text parser.
    pub fn display_reference(&self, token: &str) -> Option<&Record> {
        if token.len() > 128 {
            return None;
        }
        let normalized = token.to_ascii_uppercase();
        self.detection("lookup.v1", &format!("display.token:{normalized}"))
            .or_else(|| {
                (normalized.starts_with("TLS_")
                    && normalized.contains("_WITH_")
                    && normalized
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'))
                .then(|| self.detection("lookup.v1", "display.shape:tls_suite"))
                .flatten()
            })
    }

    /// A lexical optimization only; syntax/scope must independently establish a display range.
    pub fn display_reference_prefilters<'a>(&'a self, text: &str) -> Vec<&'a Record> {
        self.detections_with_prefix("lookup.v1", "display.", &self.manifest.reference_date)
            .filter(|r| match &r.body {
                Body::Detection { key, values, .. } => {
                    values.get("spelling").is_some_and(|s| text.contains(s))
                        || (key == "display.shape:tls_suite" && text.contains("TLS"))
                }
                _ => false,
            })
            .collect()
    }

    pub fn identify(&self, namespace: &str, identifier: &str) -> Resolution<&Record> {
        self.identify_at(namespace, identifier, &self.manifest.reference_date)
    }
    pub fn identify_at(
        &self,
        namespace: &str,
        identifier: &str,
        as_of: &str,
    ) -> Resolution<&Record> {
        let key = format!("{namespace}:{identifier}");
        let Some(record) = self.detection_at("identity.v1", &key, as_of) else {
            let mut matches = self
                .canonical
                .get(&(namespace.to_owned(), identifier.to_owned()))
                .into_iter()
                .flatten()
                .filter_map(|id| self.verified_at(id, as_of));
            return match (matches.next(), matches.next()) {
                (Some(record), None) => Resolution::Known(record),
                (Some(_), Some(_)) => Resolution::Unknown("ambiguous_identifier"),
                _ => Resolution::Unknown("unrecognized_identifier"),
            };
        };
        let Body::Detection {
            target_ref: Some(id),
            ..
        } = &record.body
        else {
            return Resolution::Unknown("identity_unavailable");
        };
        self.verified_at(id, as_of)
            .map(Resolution::Known)
            .unwrap_or(Resolution::Unknown("unverified_or_inapplicable_identity"))
    }
    pub fn capabilities(
        &self,
        subject: &str,
        operation: &str,
        algorithm: &str,
        premises: &Premises,
        as_of: &str,
    ) -> Resolution<Vec<&Record>> {
        let mut answer = vec![];
        let mut missing = false;
        let mut relevant = false;
        for (record, status) in self.applicable(premises, as_of) {
            if let Body::Capability {
                subject: s,
                operation: o,
                algorithm_ref: a,
                ..
            } = &record.body
            {
                if s != subject || o != operation || a != algorithm {
                    continue;
                }
                relevant = true;
                match status {
                    crate::Applicability::Applicable => answer.push(record),
                    crate::Applicability::Unknown => missing = true,
                    _ => {}
                }
            }
        }
        if missing {
            Resolution::Unknown("missing_capability_premise")
        } else if !answer.is_empty() {
            Resolution::Known(answer)
        } else if relevant {
            Resolution::NotApplicable
        } else {
            Resolution::Unknown("capability_unavailable")
        }
    }
    /// The admitted curve descriptor used by the existing public-point adapter.
    /// Registry inclusion alone does not authorize parameter interpretation.
    pub fn curve_for_oid(&self, oid: &str, as_of: &str) -> Resolution<&Record> {
        if oid.len() > 64 {
            return Resolution::Unknown("curve_unavailable");
        }
        let Some(binding) = self.detection_at("public-der.v1", &format!("der.curve:{oid}"), as_of)
        else {
            return Resolution::Unknown("curve_unavailable");
        };
        let Body::Detection {
            target_ref: Some(id),
            ..
        } = &binding.body
        else {
            return Resolution::Unknown("curve_unavailable");
        };
        self.verified_at(id, as_of)
            .filter(|r| r.id.starts_with("curve:"))
            .map(Resolution::Known)
            .unwrap_or(Resolution::Unknown("curve_unavailable"))
    }
    pub fn migrations(
        &self,
        from: &str,
        use_case: &str,
        premises: &Premises,
        as_of: &str,
    ) -> Resolution<Vec<&Record>> {
        let mut answer = vec![];
        let mut missing = false;
        let mut relevant = false;
        for (record, status) in self.migration_claims(from, use_case, premises, as_of) {
            if let Body::Migration {
                from_ref,
                use_case: u,
                ..
            } = &record.body
            {
                if from_ref != from || u != use_case {
                    continue;
                }
                relevant = true;
                match status {
                    crate::Applicability::Applicable => answer.push(record),
                    crate::Applicability::Unknown => missing = true,
                    _ => {}
                }
            }
        }
        if missing {
            Resolution::Unknown("missing_migration_premise")
        } else if !answer.is_empty() {
            Resolution::Known(answer)
        } else if relevant {
            Resolution::NotApplicable
        } else {
            Resolution::Unknown("migration_unavailable")
        }
    }
    /// Indexed migration assertions, including unknown applicability for audit.
    pub fn migration_claims<'a, 'q>(
        &'a self,
        from: &str,
        use_case: &str,
        premises: &'q Premises,
        as_of: &'q str,
    ) -> impl Iterator<Item = (&'a Record, crate::Applicability)> + 'q
    where
        'a: 'q,
    {
        self.migration_subjects
            .get(&(from.to_owned(), use_case.to_owned()))
            .into_iter()
            .flatten()
            .filter_map(|id| self.verified(id))
            .map(move |r| {
                let Body::Migration { when, .. } = &r.body else {
                    unreachable!();
                };
                (r, conditions::applies(r, when, premises, as_of))
            })
    }
    pub fn assessment(
        &self,
        subject: &str,
        property: &str,
        premises: &Premises,
        as_of: &str,
    ) -> Resolution<&crate::FactValue> {
        let mut answer = None;
        let mut unknown = false;
        let mut relevant = false;
        for record in self
            .subjects
            .get(subject)
            .into_iter()
            .flatten()
            .filter_map(|id| self.verified(id))
        {
            if let Body::Assessment {
                subject_ref,
                property: p,
                value,
                when,
            } = &record.body
            {
                if subject_ref != subject || p != property {
                    continue;
                }
                relevant = true;
                match conditions::applies(record, when, premises, as_of) {
                    crate::Applicability::Applicable => {
                        if answer.is_some_and(|old| old != value) {
                            return Resolution::Unknown("contradictory_claims");
                        }
                        answer = Some(value);
                    }
                    crate::Applicability::Unknown => unknown = true,
                    crate::Applicability::NotApplicable => {}
                }
            }
        }
        if unknown {
            Resolution::Unknown("missing_condition_premise")
        } else if let Some(answer) = answer {
            Resolution::Known(answer)
        } else if relevant {
            Resolution::NotApplicable
        } else {
            Resolution::Unknown("knowledge_unavailable")
        }
    }
    pub fn claims_for<'a, 'q>(
        &'a self,
        subject: &str,
        premises: &'q Premises,
        as_of: &'q str,
    ) -> impl Iterator<Item = (&'a Record, crate::Applicability)> + 'q
    where
        'a: 'q,
    {
        self.subjects
            .get(subject)
            .into_iter()
            .flatten()
            .filter_map(|id| self.verified(id))
            .map(move |r| {
                let Body::Assessment { when, .. } = &r.body else {
                    unreachable!()
                };
                (r, conditions::applies(r, when, premises, as_of))
            })
    }
    pub fn applicable<'a, 'q>(
        &'a self,
        premises: &'q Premises,
        as_of: &'q str,
    ) -> impl Iterator<Item = (&'a Record, crate::Applicability)> + 'q
    where
        'a: 'q,
    {
        self.records
            .values()
            .filter(|r| r.verification == Verification::Verified)
            .map(move |r| {
                let when = match &r.body {
                    Body::Assessment { when, .. }
                    | Body::Capability { when, .. }
                    | Body::Migration { when, .. } => when.as_slice(),
                    Body::Recommendation { when, .. } => when.as_slice(),
                    _ => &[],
                };
                (
                    r,
                    conditions::applies_with_knowledge(r, when, premises, as_of, Some(self)),
                )
            })
    }

    /// Ordered, indexed local advice. Unknown premises remain unknown; callers
    /// must not apply them or stop subsequent processing on their behalf.
    pub fn recommendations<'a>(
        &'a self,
        facts: &Premises,
        as_of: &str,
    ) -> Vec<(&'a Record, crate::Applicability)> {
        if facts.len() > 64 || facts.iter().any(|(k, v)| k.len() > 256 || v.len() > 512) {
            return vec![];
        }
        let mut records: Vec<_> = facts
            .iter()
            .filter_map(|(key, value)| self.recommendations.get(&(key.clone(), value.clone())))
            .flatten()
            .filter_map(|id| self.verified_at(id, as_of))
            .map(|r| {
                let Body::Recommendation { when, order, .. } = &r.body else {
                    unreachable!()
                };
                (
                    *order,
                    r,
                    conditions::applies_with_knowledge(r, when, facts, as_of, Some(self)),
                )
            })
            .collect();
        records.sort_by(|a, b| (a.0, &a.1.id).cmp(&(b.0, &b.1.id)));
        records
            .into_iter()
            .map(|(_, r, status)| (r, status))
            .collect()
    }
}

fn frame(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_be_bytes());
    hash.update(bytes);
}

pub(crate) fn parse<T: serde::de::DeserializeOwned>(bytes: &[u8], yaml: bool) -> Result<T> {
    serde_json::from_value(strict_value(bytes, yaml)?).map_err(|_| Error::InvalidData)
}

fn strict_value(bytes: &[u8], yaml: bool) -> Result<serde_json::Value> {
    if bytes.len() > FILE_LIMIT {
        return Err(Error::ResourceLimit);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| Error::InvalidData)?;
    let mut budget = 1_000_000;
    let seed = ValueSeed {
        depth: 0,
        budget: &mut budget,
    };
    use serde::de::DeserializeSeed;
    if yaml {
        crate::validate_yaml(text)?;
        if matches!(text.trim_start().as_bytes().first(), Some(b'[' | b'{')) {
            if let Ok(value) = strict_value(bytes, false) {
                if json_has_yaml_semantics(text) {
                    return Ok(value);
                }
            }
        }
        let mut documents = serde_yaml::Deserializer::from_str(text);
        let value = seed
            .deserialize(documents.next().ok_or(Error::InvalidData)?)
            .map_err(|_| Error::InvalidData)?;
        if documents.next().is_some() {
            return Err(Error::InvalidData);
        }
        Ok(value)
    } else {
        let mut de = serde_json::Deserializer::from_str(text);
        let value = seed.deserialize(&mut de).map_err(|_| Error::InvalidData)?;
        de.end().map_err(|_| Error::InvalidData)?;
        Ok(value)
    }
}

struct ValueSeed<'a> {
    depth: usize,
    budget: &'a mut usize,
}
impl<'de> serde::de::DeserializeSeed<'de> for ValueSeed<'_> {
    type Value = serde_json::Value;
    fn deserialize<D: serde::Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> std::result::Result<Self::Value, D::Error> {
        use serde::de::Error;
        if self.depth > 256 || *self.budget == 0 {
            return Err(D::Error::custom("knowledge_limit"));
        }
        *self.budget -= 1;
        deserializer.deserialize_any(self)
    }
}
impl<'de> serde::de::Visitor<'de> for ValueSeed<'_> {
    type Value = serde_json::Value;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("bounded untagged data")
    }
    fn visit_unit<E: serde::de::Error>(self) -> std::result::Result<Self::Value, E> {
        Ok(serde_json::Value::Null)
    }
    fn visit_bool<E: serde::de::Error>(self, v: bool) -> std::result::Result<Self::Value, E> {
        Ok(v.into())
    }
    fn visit_i64<E: serde::de::Error>(self, v: i64) -> std::result::Result<Self::Value, E> {
        Ok(v.into())
    }
    fn visit_u64<E: serde::de::Error>(self, v: u64) -> std::result::Result<Self::Value, E> {
        Ok(v.into())
    }
    fn visit_f64<E: serde::de::Error>(self, v: f64) -> std::result::Result<Self::Value, E> {
        serde_json::Number::from_f64(v)
            .map(serde_json::Value::Number)
            .ok_or_else(|| E::custom("nonfinite_number"))
    }
    fn visit_str<E: serde::de::Error>(self, v: &str) -> std::result::Result<Self::Value, E> {
        if v.len() > 65536 {
            return Err(E::custom("scalar_limit"));
        }
        Ok(v.into())
    }
    fn visit_string<E: serde::de::Error>(self, v: String) -> std::result::Result<Self::Value, E> {
        self.visit_str(&v)
    }
    fn visit_seq<A: serde::de::SeqAccess<'de>>(
        self,
        mut seq: A,
    ) -> std::result::Result<Self::Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = seq.next_element_seed(ValueSeed {
            depth: self.depth + 1,
            budget: self.budget,
        })? {
            values.push(value);
        }
        Ok(values.into())
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(
        self,
        mut map: A,
    ) -> std::result::Result<Self::Value, A::Error> {
        use serde::de::Error;
        let mut values = serde_json::Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if key.len() > 65536 || values.contains_key(&key) {
                return Err(A::Error::custom("duplicate_or_oversized_key"));
            }
            let value = map.next_value_seed(ValueSeed {
                depth: self.depth + 1,
                budget: self.budget,
            })?;
            values.insert(key, value);
        }
        Ok(values.into())
    }
}

fn read_at(root: &Dir, path: &str) -> Result<Vec<u8>> {
    validation::path(path)?;
    let mut components = path.split('/').peekable();
    let mut parent = root.try_clone().map_err(|_| Error::InputUnavailable)?;
    let mut file_name = None;
    while let Some(component) = components.next() {
        if components.peek().is_none() {
            file_name = Some(component);
            break;
        }
        parent = parent
            .open_dir_nofollow(component)
            .map_err(|_| Error::InputUnavailable)?;
    }
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let file = parent
        .open_with(file_name.ok_or(Error::InvalidData)?, &options)
        .map_err(|_| Error::InputUnavailable)?;
    if !file
        .metadata()
        .map_err(|_| Error::InputUnavailable)?
        .is_file()
    {
        return Err(Error::InvalidData);
    }
    let mut bytes = Vec::new();
    file.take((FILE_LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::InputUnavailable)?;
    if bytes.len() > FILE_LIMIT {
        return Err(Error::ResourceLimit);
    }
    Ok(bytes)
}

fn capture_files(root: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let root = Dir::open_ambient_dir(root, cap_std::ambient_authority())
        .map_err(|_| Error::InputUnavailable)?;
    if !root
        .dir_metadata()
        .map_err(|_| Error::InputUnavailable)?
        .is_dir()
    {
        return Err(Error::InvalidData);
    }
    let manifest_bytes = read_at(&root, "manifest.json")?;
    let manifest: Manifest = parse(&manifest_bytes, false)?;
    validation::manifest(&manifest)?;
    let mut files = BTreeMap::from([("manifest.json".to_owned(), manifest_bytes)]);
    let mut total = files["manifest.json"].len();
    for entry in &manifest.files {
        let bytes = read_at(&root, &entry.path)?;
        total = total.checked_add(bytes.len()).ok_or(Error::ResourceLimit)?;
        if total > PACKAGE_LIMIT {
            return Err(Error::ResourceLimit);
        }
        files.insert(entry.path.clone(), bytes);
    }
    Ok(files)
}

fn package_identity(files: &BTreeMap<String, Vec<u8>>) -> Result<(Manifest, String)> {
    if files.values().any(|v| v.len() > FILE_LIMIT)
        || files.values().map(Vec::len).sum::<usize>() > PACKAGE_LIMIT
    {
        return Err(Error::ResourceLimit);
    }
    let bytes = files.get("manifest.json").ok_or(Error::InvalidData)?;
    let manifest: Manifest = parse(bytes, false)?;
    validation::manifest(&manifest)?;
    if files.len() != manifest.files.len() + 1 {
        return Err(Error::InvalidData);
    }
    let mut hasher = Sha256::new();
    frame(&mut hasher, b"pqc-scan-knowledge-v1");
    frame(&mut hasher, bytes);
    for entry in &manifest.files {
        let bytes = files.get(&entry.path).ok_or(Error::InvalidReference)?;
        if crate::sha256(bytes) != entry.sha256 {
            return Err(Error::DigestMismatch);
        }
        frame(&mut hasher, entry.path.as_bytes());
        frame(&mut hasher, entry.sha256.as_bytes());
    }
    Ok((manifest, hex::encode(hasher.finalize())))
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct CachedRecords {
    records: BTreeMap<String, Record>,
    upstream: serde_json::Value,
}

fn strict_cache_value(bytes: &[u8]) -> Result<serde_json::Value> {
    use serde::de::DeserializeSeed;
    let mut budget = 1_000_000;
    let mut de = serde_json::Deserializer::from_slice(bytes);
    let value = ValueSeed {
        depth: 0,
        budget: &mut budget,
    }
    .deserialize(&mut de)
    .map_err(|_| Error::InvalidData)?;
    de.end().map_err(|_| Error::InvalidData)?;
    Ok(value)
}

// JSON is a YAML subset, but the deserializers differ on numeric representations
// (notably -0 and large integers), Unicode escapes and YAML line-break characters.
// Compare only the potentially different scalar spellings, without reparsing
// the entire mapping/sequence. Unusual or excessive scalars use the legacy path.
fn json_has_yaml_semantics(text: &str) -> bool {
    if text.chars().any(|c| {
        matches!(
            c,
            '\u{7f}'..='\u{9f}' | '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}'
        )
    }) {
        return false;
    }
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut compared = std::collections::BTreeSet::new();
    while i < bytes.len() {
        let start = i;
        let compare = if bytes[i] == b'"' {
            i += 1;
            let mut unicode = false;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    unicode |= bytes.get(i + 1) == Some(&b'u');
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            unicode
        } else if bytes[i] == b'-' || bytes[i].is_ascii_digit() {
            while i < bytes.len() && !b",]} \t\r\n".contains(&bytes[i]) {
                i += 1;
            }
            true
        } else {
            i += 1;
            false
        };
        if compare {
            let token = &text[start..i];
            if token.len() > 65536 || compared.len() >= 1024 {
                return false;
            }
            if compared.insert(token) {
                let Ok(json) = strict_value(token.as_bytes(), false) else {
                    return false;
                };
                if serde_yaml::from_str::<serde_json::Value>(token)
                    .ok()
                    .as_ref()
                    != Some(&json)
                {
                    return false;
                }
            }
        }
    }
    true
}

// Dependency features may be unified by a caller without changing this crate's
// own CARGO_FEATURE variables. Bind the actual linked JSON codec behavior too.
pub(crate) fn cache_codec_signature() -> Vec<u8> {
    let probes = [
        r#"{"z":-0,"a":1}"#,
        "18446744073709551616",
        "51.248178375505404",
        "2.0030397744267762e-253",
    ];
    let values: Vec<_> = probes
        .iter()
        .map(|p| strict_value(p.as_bytes(), false).ok())
        .collect();
    serde_json::to_vec(&values).expect("bounded codec probes")
}

#[cfg(test)]
mod fast_path_tests {
    use super::*;
    fn legacy(text: &str) -> Result<serde_json::Value> {
        crate::validate_yaml(text)?;
        use serde::de::DeserializeSeed;
        let mut budget = 1_000_000;
        let mut docs = serde_yaml::Deserializer::from_str(text);
        let value = ValueSeed {
            depth: 0,
            budget: &mut budget,
        }
        .deserialize(docs.next().ok_or(Error::InvalidData)?)
        .map_err(|_| Error::InvalidData)?;
        if docs.next().is_some() {
            return Err(Error::InvalidData);
        }
        Ok(value)
    }
    #[test]
    fn json_optimization_preserves_legacy_values_types_and_rejections() {
        let mut cases = vec![
            r#"{"order":-0}"#.to_owned(),
            r#"{"a":0,"b":0.5,"c":"ML-DSA-65"}"#.to_owned(),
            r#"{"a":18446744073709551616}"#.to_owned(),
            r#"{"a":-9223372036854775809}"#.to_owned(),
            r#"{"a":1.2345678901234567890123456789,"b":1e-300}"#.to_owned(),
            r#"{"a":"\uD83D\uDE00"}"#.to_owned(),
            r#"{"a":"\u0085"}"#.to_owned(),
            r#"{"a":"\\uD83D","b":"\n\t\b\f\r\/\""}"#.to_owned(),
            "{a: yes, b: 012, c: 0x20}".to_owned(),
            "[a, true, null]".to_owned(),
            r#"{"a":1,"a":2}"#.to_owned(),
            r#"{"a":1,"\u0061":2}"#.to_owned(),
            "---\na: &anchor yes\nb: *anchor".to_owned(),
            "a: !custom value".to_owned(),
            "a: 1\n---\na: 2".to_owned(),
            "[1e999]".to_owned(),
        ];
        for c in [
            '\u{85}', '\u{7f}', '\u{2028}', '\u{2029}', '\u{feff}', '\u{ffff}',
        ] {
            cases.push(format!("{{\"s\":\"a{c}b\"}}"));
        }
        for n in [63, 64, 65, 129] {
            cases.push(format!("{}0{}", "[".repeat(n), "]".repeat(n)));
        }
        cases.push(format!("{{\n{}\"a\":1\n}}", " ".repeat(257)));
        cases.push(format!("[\"{}\"]", "a".repeat(65537)));
        for text in cases {
            assert_eq!(
                strict_value(text.as_bytes(), true),
                legacy(&text),
                "case prefix {:?}",
                text.chars().take(60).collect::<String>()
            );
        }
        assert!(json_has_yaml_semantics(
            r#"{"confidence":0.5,"version":"1.0.0"}"#
        ));
        assert!(!json_has_yaml_semantics(r#"{"order":-0}"#));
    }
}
