//! Knowledge selection for existing public DER shapes; never key validation.
use std::{cell::RefCell, collections::BTreeSet};

use pqc_scan_knowledge::{Applicability, Body, FactValue, KnowledgeSnapshot, Premises, Record};

pub(super) struct DerKnowledge<'a> {
    pub snapshot: &'a KnowledgeSnapshot,
    consulted: RefCell<BTreeSet<String>>,
}

impl<'a> DerKnowledge<'a> {
    pub fn new(snapshot: &'a KnowledgeSnapshot) -> Self {
        Self {
            snapshot,
            consulted: RefCell::new(BTreeSet::new()),
        }
    }

    pub fn into_consulted(self) -> BTreeSet<String> {
        self.consulted.into_inner()
    }

    pub fn binding(&self, role: &str, oid: &str) -> Option<&Record> {
        let record = self
            .snapshot
            .detection("public-der.v1", &format!("der.{role}:{oid}"))?;
        self.consulted.borrow_mut().insert(record.id.clone());
        Some(record)
    }

    pub fn target(&self, binding: &Record) -> Option<&Record> {
        let Body::Detection {
            target_ref: Some(id),
            ..
        } = &binding.body
        else {
            return None;
        };
        let target = self
            .snapshot
            .verified_at(id, &self.snapshot.manifest().reference_date)?;
        self.consulted.borrow_mut().insert(target.id.clone());
        Some(target)
    }

    pub fn name(&self, role: &str, oid: &str) -> Option<String> {
        let binding = self.binding(role, oid)?;
        let target = self.target(binding)?;
        if let Body::Detection { values, .. } = &binding.body {
            if let Some(name) = values.get("display_name") {
                return Some(name.clone());
            }
        }
        let Body::Algorithm { name, .. } = &target.body else {
            return None;
        };
        Some(name.clone())
    }

    pub fn legacy_signature_scope(&self, oid: &str, display_name: &str) -> String {
        self.binding("signature", oid)
            .filter(|binding| self.target(binding).is_some())
            .and_then(|binding| match &binding.body {
                Body::Detection { values, .. } => values.get("legacy_scope"),
                _ => None,
            })
            .filter(|value| *value == "oid")
            .map_or_else(|| display_name.to_owned(), |_| oid.to_owned())
    }

    pub fn integer_parameters_missing(&self, oid: &str, parameters_kind: &str) -> bool {
        matches!(parameters_kind, "absent" | "null")
            && self
                .binding("public_key", oid)
                .filter(|b| self.target(b).is_some())
                .is_some_and(|b| {
                    matches!(&b.body, Body::Detection { values, .. }
                if values.get("parameters").is_some_and(|v| v == "dsa_sequence"))
                })
    }

    pub fn integer(&self, target: &Record, property: &str) -> Option<usize> {
        let premises = Premises::new();
        let date = &self.snapshot.manifest().reference_date;
        let mut answer = None;
        let mut unknown = false;
        for (record, status) in self.snapshot.claims_for(&target.id, &premises, date) {
            let Body::Assessment {
                property: p, value, ..
            } = &record.body
            else {
                continue;
            };
            if p != property {
                continue;
            }
            self.consulted.borrow_mut().insert(record.id.clone());
            match status {
                Applicability::Applicable => {
                    if let FactValue::Integer(value) = value {
                        answer = usize::try_from(*value).ok().filter(|n| *n > 0);
                    }
                }
                Applicability::Unknown => unknown = true,
                Applicability::NotApplicable => {}
            }
        }
        if unknown {
            None
        } else {
            answer
        }
    }
}
