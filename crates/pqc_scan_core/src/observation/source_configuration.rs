//! Finite public configuration references. These are not algorithm/usage facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceConfigurationReference {
    kind: &'static str,
    values: Vec<String>,
}
impl SourceConfigurationReference {
    pub fn provider(value: &str) -> Option<Self> {
        Self::from_knowledge(
            "provider",
            value,
            pqc_scan_knowledge::bundled(),
            "",
            &mut Default::default(),
        )
    }
    pub fn property(value: &str) -> Option<Self> {
        Self::from_knowledge(
            "property",
            value,
            pqc_scan_knowledge::bundled(),
            "",
            &mut Default::default(),
        )
    }
    /// Exact admitted colon-list subset only; unknown members invalidate it.
    pub fn tls_groups(value: &str) -> Option<Self> {
        Self::from_knowledge(
            "tls_group",
            value,
            pqc_scan_knowledge::bundled(),
            "",
            &mut Default::default(),
        )
    }
    /// Interpret only admitted, literal public settings. Unknown list members
    /// invalidate the complete reference; no negotiation or activation is inferred.
    pub fn from_knowledge(
        kind: &str,
        value: &str,
        kb: &pqc_scan_knowledge::KnowledgeSnapshot,
        language: &str,
        consulted: &mut std::collections::BTreeSet<String>,
    ) -> Option<Self> {
        let kind = match kind {
            "provider" => "provider",
            "property" => "property",
            "tls_group" => "tls_group",
            _ => return None,
        };
        if value.len() > 512 {
            return None;
        }
        let mut values = Vec::new();
        for item in value.split(if kind == "tls_group" { ':' } else { '\0' }) {
            if values.len() == 16 || item.is_empty() {
                return None;
            }
            let record =
                kb.detection("lookup.v1", &format!("source.configuration:{kind}:{item}"))?;
            consulted.insert(record.id.clone());
            let pqc_scan_knowledge::Body::Detection {
                values: fields,
                language: expected,
                ..
            } = &record.body
            else {
                return None;
            };
            if expected
                .as_deref()
                .is_some_and(|expected| expected != language)
            {
                return None;
            }
            values.push(fields.get("name")?.clone());
        }
        Some(Self { kind, values })
    }
    pub fn label(&self) -> String {
        let label = if self.kind == "tls_group" {
            "TLS group"
        } else {
            self.kind
        };
        format!(
            "C/C++ {label} configuration reference: {}",
            self.values.join(":")
        )
    }
    pub fn marker(&self) -> String {
        format!("source_{}_ref:{}", self.kind, self.values.join(":"))
    }
}
