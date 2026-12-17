//! Shared application entry point for saved evidence and optional registered uses.
use crate::migration::{evaluate_with_knowledge, MigrationContext};
use crate::migration::{
    uses::{self, UseInputs},
    MigrationAssessment, Result, SavedEvidence,
};

/// Keep the evidence and its base assessment together for the entire review.
/// Adapters may read optional inputs after base validation has succeeded.
pub struct Review<'a> {
    evidence: &'a SavedEvidence,
    assessment: MigrationAssessment,
}

impl<'a> Review<'a> {
    pub fn start(
        evidence: &'a SavedEvidence,
        context: Option<&MigrationContext>,
        as_of: &str,
    ) -> Result<Self> {
        Ok(Self {
            evidence,
            assessment: evaluate_with_knowledge(evidence, context, as_of)?,
        })
    }

    pub fn assessment(&self) -> &MigrationAssessment {
        &self.assessment
    }

    pub fn assess_uses_with_graph(
        &self,
        inputs: UseInputs<'_>,
        path: &std::path::Path,
    ) -> anyhow::Result<(serde_json::Value, crate::crypto_graph::Document)> {
        let result = self.assess_uses(inputs)?;
        let mut graph = crate::crypto_graph::Document::read(path, self.evidence)?;
        graph.attach(&result)?;
        Ok((result, graph))
    }

    pub fn assess_uses(&self, inputs: UseInputs<'_>) -> Result<serde_json::Value> {
        uses::assess(self.evidence, &self.assessment, inputs)
    }
}
