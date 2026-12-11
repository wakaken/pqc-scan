//! Bounded descriptive projections, never handshake or trust authorization.
use crate::{Body, FactValue, KnowledgeSnapshot, Premises, Record, Resolution};

#[derive(Debug)]
pub struct ProtocolIdentity<'a> {
    pub record: &'a Record,
    pub classification: &'a str,
    pub provenance: &'a str,
    pub reference: Option<&'a str>,
    pub consulted: Vec<&'a Record>,
}

#[derive(Debug)]
pub struct SourceProjection<'a> {
    pub record: &'a Record,
    pub id: &'a str,
    pub edition: &'a str,
    pub clause: &'a str,
    pub uri: &'a str,
    pub scope_limit: &'a str,
}

impl KnowledgeSnapshot {
    fn descriptive_record(&self, key: &str, date: &str) -> Option<&Record> {
        if key.len() > 512 {
            return None;
        }
        let record = self.detection_at("lookup.v1", key, date)?;
        // Expired/unavailable source authority cannot supply a live description.
        record
            .evidence
            .iter()
            .all(|e| self.verified_at(&e.source_ref, date).is_some())
            .then_some(record)
    }

    pub fn protocol_identity(
        &self,
        namespace: &str,
        identifier: &str,
        registry_name: Option<&str>,
        date: &str,
    ) -> Option<ProtocolIdentity<'_>> {
        if !matches!(namespace, "tls.group" | "ssh.kex" | "ssh.host_signature")
            || identifier.len() > 128
        {
            return None;
        }
        let key = format!("{namespace}:{identifier}");
        let record = self.detection_at("saved-protocol.v1", &key, date)?;
        let Body::Detection {
            values, target_ref, ..
        } = &record.body
        else {
            return None;
        };
        let target = self.verified_at(target_ref.as_deref()?, date)?;
        if namespace == "tls.group"
            && registry_name != values.get("registry_name").map(String::as_str)
        {
            return None;
        }
        let mut consulted = vec![record, target];
        let classification = if namespace == "tls.group" {
            values.get("classification")?.as_str()
        } else {
            let premises = Premises::new();
            consulted.extend(self.claims_for(&target.id, &premises, date).filter_map(|(r,_)| matches!(&r.body, Body::Assessment { property, .. } if property == "construction").then_some(r)));
            match self.assessment(&target.id, "construction", &premises, date) {
                Resolution::Known(FactValue::Text(value))
                    if matches!(
                        value.as_str(),
                        "classical" | "classical_public_key" | "hybrid"
                    ) =>
                {
                    if value == "classical_public_key" {
                        "classical"
                    } else {
                        value
                    }
                }
                _ => "unknown",
            }
        };
        let metadata = self.descriptive_record(&format!("probe.identity:{key}"), date);
        let fields = metadata.and_then(|r| {
            consulted.push(r);
            if let Body::Detection { values, .. } = &r.body {
                Some(values)
            } else {
                None
            }
        });
        Some(ProtocolIdentity {
            record,
            classification,
            provenance: fields
                .and_then(|v| v.get("provenance"))
                .map(String::as_str)
                .unwrap_or("unknown"),
            reference: fields.and_then(|v| v.get("reference")).map(String::as_str),
            consulted,
        })
    }

    pub fn source_projection(&self, id: &str, date: &str) -> Option<SourceProjection<'_>> {
        self.source_projection_in("provenance.source:", id, date)
    }

    /// Frozen public compatibility text; never selected for current evaluations.
    pub fn legacy_source_projection(&self, id: &str, date: &str) -> Option<SourceProjection<'_>> {
        self.source_projection_in("provenance.legacy_source:", id, date)
    }

    fn source_projection_in(
        &self,
        prefix: &str,
        id: &str,
        date: &str,
    ) -> Option<SourceProjection<'_>> {
        if id.len() > 64 {
            return None;
        }
        let record = self.descriptive_record(&format!("{prefix}{id}"), date)?;
        let Body::Detection { key, values, .. } = &record.body else {
            return None;
        };
        Some(SourceProjection {
            record,
            id: key.strip_prefix(prefix)?,
            edition: values.get("edition")?,
            clause: values.get("clause")?,
            uri: values.get("uri")?,
            scope_limit: values.get("scope_limit")?,
        })
    }
}
