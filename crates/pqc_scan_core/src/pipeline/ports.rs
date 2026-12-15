//! Capabilities owned by the scan use case. Keep implementations private to core.
use crate::{
    recommendation::RuntimeProfile, DependencySbomEntry, ScanConfig, ScanDiagnostic, ScanSelection,
};
use std::path::{Path, PathBuf};

pub(super) trait Repository: Sync {
    fn enumerate(&self, selection: ScanSelection) -> anyhow::Result<WalkOutcome>;
    /// Use the same root-relative names as native observation and occurrence
    /// bindings, including the basename of a single-file root. Never alias paths.
    fn relative(&self, path: &Path) -> String;
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>>;
    fn runtime(
        &self,
        files: &[PathBuf],
        dependencies: &[DependencySbomEntry],
        knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
    ) -> RuntimeProfile;
    fn context(&self, files: &[PathBuf]) -> Option<crate::RepositoryContext>;
    fn scope(
        &self,
        files: &[PathBuf],
        project_manifests: Vec<crate::recommendation::project::ProjectManifest>,
        findings: &[crate::Finding],
        occurrence_facts: &std::collections::BTreeMap<String, pqc_scan_knowledge::Premises>,
    ) -> std::collections::BTreeMap<String, pqc_scan_knowledge::Premises>;
    fn snippet(&self, name: &str) -> CachedSnippetSource;
}

pub(super) struct Scan<'a> {
    pub config: &'a ScanConfig,
    pub rules: &'a pqc_scan_rules::RuleSet,
    pub detectors: &'a [std::sync::Arc<dyn crate::Detector>],
    pub native: Option<&'a crate::NativeOptions>,
    pub selection: ScanSelection,
    pub observer: Option<&'a (dyn Fn(ScanProgress) + Sync)>,
}
impl Scan<'_> {
    pub(super) fn notify(&self, event: ScanProgress) {
        if let Some(observer) = self.observer {
            observer(event);
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct WalkStats {
    pub scanned: usize,
    pub skipped: usize,
}

pub(crate) struct WalkOutcome {
    pub files: Vec<PathBuf>,
    pub stats: WalkStats,
    pub diagnostics: Vec<ScanDiagnostic>,
    pub excluded: u64,
    pub failed_entries: u64,
    pub scope: crate::InspectionScope,
}

impl WalkOutcome {
    /// Ignore-file errors are additional diagnostics on an otherwise usable
    /// entry. Only a skipped file counts against the file total.
    pub(crate) fn record(&mut self, issue: ScanDiagnostic) {
        use crate::DiagnosticCode;
        match issue.code() {
            DiagnosticCode::EnumerationFailed => self.failed_entries += 1,
            DiagnosticCode::FileTooLarge | DiagnosticCode::ExcludedPath => {
                self.excluded += 1;
                self.stats.skipped += 1;
            }
            _ => {
                self.failed_entries += 1;
                self.stats.skipped += 1;
            }
        }
        self.diagnostics.push(issue);
    }
}

/// Work completed, not evidence of successful or complete inspection.
/// Callbacks may run concurrently; consumers must tolerate out-of-order counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanProgress {
    Enumerating,
    Inspecting { processed: u64, total: u64 },
    Aggregating,
    WritingReports,
}

pub(super) enum CachedSnippetSource {
    MaskedSensitiveFile,
    TextLines(Vec<String>),
    Unavailable,
}
