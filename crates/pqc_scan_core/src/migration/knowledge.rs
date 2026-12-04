//! Explicit KB interpretation of validated saved public observations.
use super::{Error, Result};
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

    pub fn marker(&self, name: &str) -> bool {
        self.binding(&format!("ssh.marker:{name}")).is_some()
    }

    pub fn allows_unknown_class(&self, id: u16) -> bool {
        self.binding(&format!("tls.group:{id}")).is_some_and(|r| matches!(&r.body, Body::Detection { values, .. } if values.get("allow_legacy_unknown").is_some_and(|v| v == "true")))
    }

    pub fn protocol(&self, key: &str) -> (Option<String>, String, AlgorithmAssessment) {
        let Some(record) = self.binding(key) else {
            return (None, "unknown".into(), AlgorithmAssessment::unknown());
        };
        let Body::Detection {
            target_ref, values, ..
        } = &record.body
        else {
            unreachable!();
        };
        let name = values.get("registry_name").cloned();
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
        (name, class, assessment)
    }

    pub fn registry_name(
        &self,
        namespace: &str,
        id: u64,
        supplied_name: &str,
    ) -> Result<Option<String>> {
        let key = format!("{namespace}:{id}");
        let expected = self.binding(&key).and_then(|r| match &r.body {
            Body::Detection { values, .. } => values.get("registry_name").cloned(),
            _ => None,
        });
        if expected
            .as_deref()
            .is_some_and(|name| name != supplied_name)
        {
            return Err(Error::ContradictorySavedFacts);
        }
        // Unknown numeric IDs must not borrow another admitted entry's name.
        for record in self.snapshot.records() {
            let Body::Detection {
                adapter,
                key: other,
                values,
                ..
            } = &record.body
            else {
                continue;
            };
            if adapter == "saved-protocol.v1"
                && other.starts_with(&format!("{namespace}:"))
                && other != &key
                && values
                    .get("registry_name")
                    .is_some_and(|name| name == supplied_name)
                && self.snapshot.verified_at(&record.id, self.date).is_some()
            {
                self.consulted.borrow_mut().insert(record.id.clone());
                return Err(Error::ContradictorySavedFacts);
            }
        }
        Ok(expected)
    }
}
