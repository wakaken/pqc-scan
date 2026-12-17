//! Contract for legacy and observation-aware producers.
use crate::{
    Detection, DetectorOutcome, DetectorStatus, ObservationDraft, RepositoryContext, ScannableFile,
};
use anyhow::Result;
use pqc_scan_rules::RuleSet;

pub trait Detector: Send + Sync {
    fn name(&self) -> &'static str;
    fn detect(&self, file: &ScannableFile, rules: &RuleSet) -> Result<Vec<Detection>>;

    /// Optional presentation capture after all producers have supplied sensitive ranges.
    /// This cannot contribute findings, change masking for other outputs or reopen files.
    fn observe_protected_source(
        &self,
        _relative: &str,
        _source: &crate::pipeline::ProtectedSource<'_>,
    ) {
    }

    /// Optional read-only context; legacy detector implementations retain their behavior.
    fn detect_in_repository(
        &self,
        file: &ScannableFile,
        rules: &RuleSet,
        _context: Option<&RepositoryContext>,
        observed: bool,
    ) -> Result<DetectorOutcome> {
        if observed {
            self.detect_observed(file, rules)
        } else {
            self.detect_detailed(file, rules)
        }
    }

    /// Compatibility adapter: successful legacy output does not attest to completeness.
    fn detect_detailed(&self, file: &ScannableFile, rules: &RuleSet) -> Result<DetectorOutcome> {
        Ok(DetectorOutcome::new(
            self.detect(file, rules)?,
            DetectorStatus::NotReported,
        ))
    }
    /// Opt-in observation capture. Old implementations remain Unknown-assurance adapters.
    fn detect_observed(&self, file: &ScannableFile, rules: &RuleSet) -> Result<DetectorOutcome> {
        let outcome = self.detect_detailed(file, rules)?;
        let drafts = outcome
            .detections()
            .iter()
            .map(|d| ObservationDraft::legacy(d).with_producer(self.name()))
            .collect();
        Ok(outcome.with_observations(drafts))
    }
}
