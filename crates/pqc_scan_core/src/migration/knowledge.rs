//! Explicit KB interpretation of validated saved public observations.
use super::error::{Error, Result};
use crate::{assessment::AlgorithmAssessment, policy::KnowledgeReference};
use pqc_scan_knowledge::{Body, KnowledgeSnapshot, Premises, Record};
use std::{cell::RefCell, collections::BTreeSet, sync::Arc};

#[derive(Debug)]
pub(super) struct KnowledgeUse {
    pub snapshot: Arc<KnowledgeSnapshot>,
    pub as_of: String,
    pub consulted: BTreeSet<String>,
}

impl KnowledgeUse {
    pub fn reference(&self) -> KnowledgeReference {
        KnowledgeReference {
            data_version: self.snapshot.manifest().data_version.clone(),
            sha256: self.snapshot.digest().into(),
            reference_date: self.as_of[..10].into(),
            catalog_id: crate::knowledge::CATALOG_ID.into(),
            catalog_version: self.snapshot.manifest().assessment_catalog_version.clone(),
        }
    }
}

pub(super) struct Evaluation<'a> {
    pub snapshot: &'a KnowledgeSnapshot,
    pub date: &'a str,
    pub consulted: RefCell<BTreeSet<String>>,
}

impl<'a> Evaluation<'a> {
    pub fn new(snapshot: &'a KnowledgeSnapshot, date: &'a str) -> Self {
        Self {
            snapshot,
            date,
            consulted: RefCell::new(BTreeSet::new()),
        }
    }

    pub fn assess(
        &self,
        namespace: &str,
        identifier: &str,
        parameters: &Premises,
    ) -> AlgorithmAssessment {
        crate::knowledge::assess_algorithm_traced(
            self.snapshot,
            namespace,
            identifier,
            parameters,
            self.date,
            &mut self.consulted.borrow_mut(),
        )
    }

    pub fn source(&self, id: &str) -> Option<&str> {
        let projection = self.snapshot.source_projection(id, self.date)?;
        let mut consulted = self.consulted.borrow_mut();
        consulted.insert(projection.record.id.clone());
        consulted.extend(
            projection
                .record
                .evidence
                .iter()
                .map(|e| e.source_ref.clone()),
        );
        Some(projection.id)
    }

    pub fn binding(&self, key: &str) -> Option<&Record> {
        if key.len() > 512 {
            return None;
        }
        let record = self
            .snapshot
            .detection_at("saved-protocol.v1", key, self.date)?;
        self.consulted.borrow_mut().insert(record.id.clone());
        Some(record)
    }

    pub fn protocol(&self, key: &str) -> ProtocolFacts {
        let Some(record) = self.binding(key) else {
            return ProtocolFacts {
                class: "unknown".into(),
                algorithm: AlgorithmAssessment::unknown(),
                allow_legacy_unknown: false,
            };
        };
        let Body::Detection {
            target_ref, values, ..
        } = &record.body
        else {
            unreachable!();
        };
        let allow_legacy_unknown = values
            .get("allow_legacy_unknown")
            .is_some_and(|v| v == "true");
        let class = values
            .get("classification")
            .cloned()
            .unwrap_or_else(|| "unknown".into());
        let assessment =
            target_ref
                .as_deref()
                .and_then(|id| self.snapshot.verified_at(id, self.date))
                .map(|target| {
                    let Body::Algorithm { legacy, .. } = &target.body else {
                        unreachable!();
                    };
                    let mut parameters = legacy.parameters.clone();
                    parameters.extend(values.iter().filter_map(|(k, v)| {
                        k.strip_prefix("param.").map(|k| (k.into(), v.clone()))
                    }));
                    crate::knowledge::assess_record(
                        self.snapshot,
                        target,
                        &parameters,
                        self.date,
                        0,
                        &mut self.consulted.borrow_mut(),
                    )
                })
                .unwrap_or_else(AlgorithmAssessment::unknown);
        ProtocolFacts {
            class,
            algorithm: assessment,
            allow_legacy_unknown,
        }
    }

    pub fn registry_name(
        &self,
        namespace: &str,
        id: u64,
        supplied_name: &str,
    ) -> Result<Option<String>> {
        let key = format!("{namespace}:{id}");
        let expected = self
            .binding(&key)
            .and_then(registry_entry)
            .map(|(_, name)| name);
        if expected.is_some_and(|name| name != supplied_name) {
            return Err(Error::ContradictorySavedFacts);
        }
        // Unknown numeric IDs must not borrow another admitted entry's name.
        let prefix = format!("{namespace}:");
        let conflict = self.snapshot.records().find(|record| {
            let Some((other, name)) = registry_entry(record) else {
                return false;
            };
            other != key
                && name == supplied_name
                && other.starts_with(&prefix)
                && self.snapshot.verified_at(&record.id, self.date).is_some()
        });
        if let Some(record) = conflict {
            self.consulted.borrow_mut().insert(record.id.clone());
            return Err(Error::ContradictorySavedFacts);
        }
        Ok(expected.map(str::to_owned))
    }
}

fn registry_entry(record: &Record) -> Option<(&str, &str)> {
    let Body::Detection {
        adapter,
        key,
        values,
        ..
    } = &record.body
    else {
        return None;
    };
    if adapter != "saved-protocol.v1" {
        return None;
    }
    Some((key, values.get("registry_name")?))
}

/// The class and legacy allowance come from the same admitted binding.
pub(super) struct ProtocolFacts {
    pub class: String,
    pub algorithm: AlgorithmAssessment,
    pub allow_legacy_unknown: bool,
}
