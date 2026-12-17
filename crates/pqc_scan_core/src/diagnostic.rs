//! Additive inspection outcomes. Legacy scan/report structures remain unchanged.

pub use crate::model::DetectorStatus;
use serde::Serialize;

use crate::{Detection, ScanResult};

#[derive(Debug, Clone, Default)]
struct SourcePresentation {
    display_ranges: Vec<std::ops::Range<usize>>,
    sensitive_ranges: Vec<std::ops::Range<usize>>,
    snippet_ranges: Option<Vec<std::ops::Range<usize>>>,
    public_algorithm_ranges: Vec<(std::ops::Range<usize>, String)>,
    sensitive_source_context: bool,
    typed_source_references_only: bool,
}

#[derive(Debug, Clone)]
struct InspectionResult {
    status: DetectorStatus,
    explanation: Option<&'static str>,
    limit_detail: Option<String>,
}

#[derive(Debug, Clone)]
struct DetectionEvidence {
    detections: Vec<Detection>,
    source_occurrences: Vec<crate::recommendation::context::SourceOccurrence>,
    observations: Vec<crate::observation::ObservationDraft>,
    knowledge_record_ids: std::collections::BTreeSet<String>,
}

/// A detector's explicit statement about its own inspection, not finding severity.
#[derive(Debug, Clone)]
pub struct DetectorOutcome {
    evidence: DetectionEvidence,
    project_manifests: Vec<crate::recommendation::project::ProjectManifest>,
    inspection: InspectionResult,
    test_ranges: Vec<std::ops::Range<usize>>,
    presentation: SourcePresentation,
}

impl InspectionResult {
    fn new(status: DetectorStatus, has_hits: bool) -> Self {
        // Contradictory applicability must never turn returned hits into a clean scan.
        let status = if status == DetectorStatus::NotApplicable && has_hits {
            DetectorStatus::Partial
        } else {
            status
        };
        Self {
            status,
            explanation: None,
            limit_detail: None,
        }
    }
    fn record_limit(&mut self, reason: &'static str, limit: usize, processed: usize) {
        self.limit_detail = Some(format!("Inspection limit: {reason}; limit={limit}; processed={processed}. Retained findings remain available; omitted findings are unknown. Inspect the remaining source separately."));
    }
    fn message(&self) -> Option<&str> {
        self.limit_detail.as_deref().or(self.explanation)
    }
}
impl DetectorOutcome {
    pub fn new(detections: Vec<Detection>, status: DetectorStatus) -> Self {
        Self {
            inspection: InspectionResult::new(status, !detections.is_empty()),
            evidence: DetectionEvidence {
                detections,
                source_occurrences: Vec::new(),
                observations: Vec::new(),
                knowledge_record_ids: Default::default(),
            },
            project_manifests: Vec::new(),

            test_ranges: Vec::new(),
            presentation: SourcePresentation::default(),
        }
    }

    /// Ephemeral parser facts; never part of a legacy finding or identity.
    pub fn with_source_occurrences(
        mut self,
        facts: Vec<crate::recommendation::context::SourceOccurrence>,
    ) -> Self {
        self.evidence.source_occurrences = facts;
        self
    }
    pub fn source_occurrences(&self) -> &[crate::recommendation::context::SourceOccurrence] {
        &self.evidence.source_occurrences
    }
    pub fn with_project_manifests(
        mut self,
        facts: Vec<crate::recommendation::project::ProjectManifest>,
    ) -> Self {
        self.project_manifests = facts;
        self
    }
    pub fn project_manifests(&self) -> &[crate::recommendation::project::ProjectManifest] {
        &self.project_manifests
    }

    /// IDs consulted during bounded analysis, independently of retained hits.
    pub fn with_knowledge_records(mut self, ids: std::collections::BTreeSet<String>) -> Self {
        self.evidence.knowledge_record_ids = ids;
        self
    }
    pub fn knowledge_record_ids(&self) -> &std::collections::BTreeSet<String> {
        &self.evidence.knowledge_record_ids
    }

    pub fn with_explanation(mut self, explanation: &'static str) -> Self {
        self.inspection.explanation = Some(explanation);
        self
    }
    /// Optional syntax-proven test-only regions in decoded UTF-8 source.
    /// This ephemeral scope annotation is never part of stored detector output.
    pub fn with_test_ranges(mut self, ranges: Vec<std::ops::Range<usize>>) -> Self {
        self.test_ranges = ranges;
        self
    }
    pub fn test_ranges(&self) -> &[std::ops::Range<usize>] {
        &self.test_ranges
    }
    /// Ephemeral syntax-proven diagnostic/display text, never stored as source.
    pub fn with_display_ranges(mut self, ranges: Vec<std::ops::Range<usize>>) -> Self {
        self.presentation.display_ranges = ranges;
        self
    }
    pub fn display_ranges(&self) -> &[std::ops::Range<usize>] {
        &self.presentation.display_ranges
    }
    /// Ephemeral decoded UTF-8 argument ranges that may contain key material.
    /// The pipeline protects overlapping evidence and source context, including
    /// context requested by other detectors. No payload or range is serialized.
    pub fn with_sensitive_ranges(mut self, ranges: Vec<std::ops::Range<usize>>) -> Self {
        self.presentation.sensitive_ranges = ranges;
        self
    }
    pub fn sensitive_ranges(&self) -> &[std::ops::Range<usize>] {
        &self.presentation.sensitive_ranges
    }
    /// Optional finer masks for source excerpts only, after the detector
    /// traced key aliases. Other detectors' ranges and evidence are unaffected.
    pub fn with_snippet_ranges(mut self, ranges: Vec<std::ops::Range<usize>>) -> Self {
        self.presentation.snippet_ranges = Some(ranges);
        self
    }
    pub(crate) fn snippet_ranges(&self) -> Option<&[std::ops::Range<usize>]> {
        self.presentation.snippet_ranges.as_deref()
    }
    /// Exact parser-selected public algorithm literals. These do not expose
    /// nearby arguments or upgrade a lexical observation's assurance.
    pub fn with_public_algorithm_ranges(
        mut self,
        ranges: Vec<(std::ops::Range<usize>, String)>,
    ) -> Self {
        self.presentation.public_algorithm_ranges = ranges;
        self
    }
    pub fn public_algorithm_ranges(&self) -> &[(std::ops::Range<usize>, String)] {
        &self.presentation.public_algorithm_ranges
    }
    /// Suppress source context independently of successful parsing/binding.
    /// Ephemeral only; useful when partial analysis cannot enumerate key arguments.
    pub fn with_sensitive_source_context(mut self, sensitive: bool) -> Self {
        self.presentation.sensitive_source_context = sensitive;
        self
    }
    pub fn sensitive_source_context(&self) -> bool {
        self.presentation.sensitive_source_context
    }
    /// Restrict algorithm inventory to the bounded source handler's typed facts,
    /// independently of source presentation privacy. Ephemeral, not serialized.
    pub fn with_typed_source_references_only(mut self, typed_only: bool) -> Self {
        self.presentation.typed_source_references_only = typed_only;
        self
    }
    pub fn typed_source_references_only(&self) -> bool {
        self.presentation.typed_source_references_only
    }
    /// Fixed reason code and bounded numeric work counters only; never source text.
    pub fn with_limit(mut self, reason: &'static str, limit: usize, processed: usize) -> Self {
        self.inspection.record_limit(reason, limit, processed);
        self
    }
    pub fn explanation(&self) -> Option<&'static str> {
        self.inspection.explanation
    }
    pub fn diagnostic_message(&self) -> Option<&str> {
        self.inspection.message()
    }
    pub fn complete(detections: Vec<Detection>) -> Self {
        Self::new(detections, DetectorStatus::Complete)
    }

    pub fn with_observations(
        mut self,
        observations: Vec<crate::observation::ObservationDraft>,
    ) -> Self {
        self.evidence.observations = observations;
        self
    }

    pub fn observations(&self) -> &[crate::observation::ObservationDraft] {
        &self.evidence.observations
    }

    pub fn status(&self) -> DetectorStatus {
        self.inspection.status
    }

    pub fn detections(&self) -> &[Detection] {
        &self.evidence.detections
    }

    /// Consume an outcome for a legacy detector entrypoint without cloning hits.
    pub fn into_detections(self) -> Vec<Detection> {
        self.evidence.detections
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticCode {
    ReadFailed,
    DetectorFailed,
    DetectorNotReported,
    DetectorUnsupported,
    DetectorPartial,
    DetectorTruncated,
    NoDetectors,
    ExcludedPath,
    FileTooLarge,
    MetadataFailed,
    EnumerationFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticStage {
    Enumeration,
    Read,
    Detection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticDisposition {
    ExcludedByPolicy,
    Failed,
    NotReported,
    Unsupported,
    Partial,
    Truncated,
}

/// Fixed messages intentionally omit arbitrary I/O and detector error contents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanDiagnostic {
    code: DiagnosticCode,
    stage: DiagnosticStage,
    disposition: DiagnosticDisposition,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    detector: Option<String>,
    message: String,
}

impl ScanDiagnostic {
    /// Records with the same reason may have different files or detectors.
    /// Keep the exact safe explanation, including any limit and its units.
    pub fn reason(&self) -> (DiagnosticCode, &str) {
        (self.code, &self.message)
    }

    fn compare_position(&self, other: &Self) -> std::cmp::Ordering {
        (&self.file, &self.detector, self.code).cmp(&(&other.file, &other.detector, other.code))
    }

    pub(crate) fn with_explanation(mut self, explanation: Option<&str>) -> Self {
        if let Some(message) = explanation {
            self.message = message.into();
        }
        self
    }
    pub(crate) fn new(
        code: DiagnosticCode,
        file: Option<String>,
        detector: Option<String>,
    ) -> Self {
        use DiagnosticCode as C;
        use DiagnosticDisposition as D;
        use DiagnosticStage as S;
        let (stage, disposition, message) = match code {
            C::ReadFailed => (S::Read, D::Failed, "File contents could not be read."),
            C::DetectorFailed => (S::Detection, D::Failed, "Detector execution failed."),
            C::DetectorNotReported => (
                S::Detection,
                D::NotReported,
                "Detector does not report internal inspection completeness.",
            ),
            C::DetectorUnsupported => (
                S::Detection,
                D::Unsupported,
                "A required inspection is unsupported by the detector.",
            ),
            C::DetectorPartial => (
                S::Detection,
                D::Partial,
                "Detector completed only part of the inspection.",
            ),
            C::DetectorTruncated => (
                S::Detection,
                D::Truncated,
                "Detector reached an inspection limit; omitted results are not counted.",
            ),
            C::NoDetectors => (
                S::Detection,
                D::NotReported,
                "No detectors were supplied for selected files.",
            ),
            C::ExcludedPath => (
                S::Enumeration,
                D::ExcludedByPolicy,
                "Path is excluded by the default scan policy.",
            ),
            C::FileTooLarge => (
                S::Enumeration,
                D::ExcludedByPolicy,
                "File exceeds the configured size limit.",
            ),
            C::MetadataFailed => (
                S::Enumeration,
                D::Failed,
                "File metadata could not be read; the entry was not selected.",
            ),
            C::EnumerationFailed => (
                S::Enumeration,
                D::Failed,
                "A repository entry could not be enumerated.",
            ),
        };
        Self {
            code,
            stage,
            disposition,
            file,
            detector,
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
    pub(crate) fn with_size_limit(mut self, limit: usize, bytes: u64) -> Self {
        self.message = format!("File size limit: limit={limit}; file_bytes={bytes}. File was not inspected. Increase the size limit deliberately or inspect the file separately.");
        self
    }
    pub fn code(&self) -> DiagnosticCode {
        self.code
    }

    pub fn file(&self) -> Option<&str> {
        self.file.as_deref()
    }

    pub fn detector(&self) -> Option<&str> {
        self.detector.as_deref()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InspectionStatus {
    CompleteWithinScope,
    Partial,
    Failed,
    Unknown,
}

impl InspectionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CompleteWithinScope => "complete_within_scope",
            Self::Partial => "partial",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CoverageSummary {
    pub(crate) selected_files: u64,
    pub(crate) read_ok_files: u64,
    pub(crate) read_failed_files: u64,
    pub(crate) analyzed_files: u64,
    pub(crate) partial_files: u64,
    pub(crate) analysis_failed_files: u64,
    pub(crate) unsupported_files: u64,
    pub(crate) not_applicable_files: u64,
    pub(crate) unknown_files: u64,
    pub(crate) excluded_enumerated_files: u64,
    pub(crate) enumeration_failed_entries: u64,
    not_enumerated_population: bool,
    status: InspectionStatus,
}

macro_rules! count_accessors {
    ($($name:ident),+ $(,)?) => {
        $(pub fn $name(&self) -> u64 { self.$name })+
    };
}

impl CoverageSummary {
    pub(crate) fn new() -> Self {
        Self {
            selected_files: 0,
            read_ok_files: 0,
            read_failed_files: 0,
            analyzed_files: 0,
            partial_files: 0,
            analysis_failed_files: 0,
            unsupported_files: 0,
            not_applicable_files: 0,
            unknown_files: 0,
            excluded_enumerated_files: 0,
            enumeration_failed_entries: 0,
            not_enumerated_population: true,
            status: InspectionStatus::Unknown,
        }
    }

    count_accessors!(
        selected_files,
        read_ok_files,
        read_failed_files,
        analyzed_files,
        partial_files,
        analysis_failed_files,
        unsupported_files,
        not_applicable_files,
        unknown_files,
        excluded_enumerated_files,
        enumeration_failed_entries
    );

    pub fn not_enumerated_population(&self) -> bool {
        self.not_enumerated_population
    }

    pub fn status(&self) -> InspectionStatus {
        self.status
    }

    pub fn is_complete(&self) -> bool {
        self.status == InspectionStatus::CompleteWithinScope
    }

    pub(crate) fn finish(&mut self) {
        let failed =
            self.read_failed_files + self.analysis_failed_files + self.enumeration_failed_entries;
        let incomplete = self.partial_files + self.unsupported_files;
        self.status = if failed > 0 || incomplete > 0 {
            if failed > 0 && self.read_ok_files == self.analysis_failed_files {
                InspectionStatus::Failed
            } else {
                InspectionStatus::Partial
            }
        } else if self.unknown_files > 0 {
            InspectionStatus::Unknown
        } else {
            InspectionStatus::CompleteWithinScope
        };
    }
}

pub use crate::file_selection::InspectionScope;

/// No Serialize implementation: this is not a replacement native scan schema.
#[derive(Debug, Clone)]
pub struct ScanDocument {
    pub(crate) remediation_guidance: crate::recommendation::guidance::GuidanceMap,
    legacy: ScanResult,
    diagnostics: Vec<ScanDiagnostic>,
    coverage: CoverageSummary,
    scope: InspectionScope,
    native: Option<crate::inventory::NativeScan>,
    pub(crate) knowledge_record_ids: std::collections::BTreeSet<String>,
    pub(crate) knowledge_presentation: Option<crate::knowledge::KnowledgePresentation>,
}

impl ScanDocument {
    /// Admitted locale copy for this exact occurrence and selected action.
    /// Missing provenance never rematches caller copy against a different recipe.
    pub fn remediation_message(
        &self,
        finding_id: &str,
        action: &crate::RecommendedAction,
        language: &str,
    ) -> Option<pqc_scan_knowledge::Record> {
        let bound = bound_action(&self.remediation_guidance, finding_id, action)?;
        let mut message = self
            .knowledge_presentation
            .as_ref()?
            .message(&bound.message_identity, language)?;
        if let Some(plan) = &bound.migration {
            plan.project(&mut message);
        }
        message_fields(action, &mut message);
        for evidence in &mut message.evidence {
            evidence.locator = crate::privacy::redact_text(&evidence.locator);
            evidence.scope = crate::privacy::redact_text(&evidence.scope);
        }
        Some(message)
    }

    pub fn migration_role(
        &self,
        finding_id: &str,
        action: &crate::RecommendedAction,
    ) -> Option<pqc_scan_knowledge::MigrationRole> {
        bound_action(&self.remediation_guidance, finding_id, action).and_then(|bound| bound.role)
    }
    /// Prospective migration metadata exists only for the bound action payload.
    pub fn migration_guidance(
        &self,
        finding_id: &str,
        action: &crate::RecommendedAction,
    ) -> Option<&pqc_scan_knowledge::MigrationPlan> {
        bound_action(&self.remediation_guidance, finding_id, action)
            .and_then(|bound| bound.migration.as_ref())
    }
    /// Applicability exists only for the exact scanner-selected action payload.
    pub fn remediation_guidance(
        &self,
        finding_id: &str,
        action: &crate::RecommendedAction,
    ) -> Option<&crate::recommendation::guidance::RemediationGuidance> {
        bound_action(&self.remediation_guidance, finding_id, action).map(|bound| &bound.guidance)
    }

    /// Display knowledge bound to the selected snapshot and exact matched rules.
    pub fn knowledge_presentation(&self) -> Option<&crate::knowledge::KnowledgePresentation> {
        self.knowledge_presentation.as_ref()
    }
    /// Knowledge records consulted while producing retained observations.
    pub fn knowledge_record_ids(&self) -> &std::collections::BTreeSet<String> {
        &self.knowledge_record_ids
    }

    pub(crate) fn new(
        legacy: ScanResult,
        mut diagnostics: Vec<ScanDiagnostic>,
        mut coverage: CoverageSummary,
        scope: InspectionScope,
    ) -> Self {
        // Keep the producer order of distinct explanations at the same position.
        diagnostics.sort_by(ScanDiagnostic::compare_position);
        diagnostics.dedup();
        coverage.finish();
        Self {
            legacy,
            diagnostics,
            coverage,
            native: None,
            knowledge_record_ids: Default::default(),
            knowledge_presentation: None,
            remediation_guidance: Default::default(),
            scope,
        }
    }

    pub fn native(&self) -> Option<&crate::inventory::NativeScan> {
        self.native.as_ref()
    }

    pub(crate) fn with_native(mut self, native: crate::inventory::NativeScan) -> Self {
        self.native = Some(native);
        self
    }

    pub fn legacy(&self) -> &ScanResult {
        &self.legacy
    }

    pub(crate) fn legacy_mut(&mut self) -> &mut ScanResult {
        &mut self.legacy
    }

    pub fn into_legacy(self) -> ScanResult {
        self.legacy
    }

    pub fn diagnostics(&self) -> &[ScanDiagnostic] {
        &self.diagnostics
    }

    pub fn coverage(&self) -> &CoverageSummary {
        &self.coverage
    }

    pub fn scope(&self) -> &InspectionScope {
        &self.scope
    }

    pub fn diagnostics_report(&self) -> DiagnosticsReport<'_> {
        DiagnosticsReport {
            schema_version: "1",
            generated_at: &self.legacy.generated_at,
            scope: &self.scope,
            coverage: &self.coverage,
            diagnostics: &self.diagnostics,
        }
    }
}

fn bound_action<'a>(
    guidance: &'a crate::recommendation::guidance::GuidanceMap,
    finding_id: &str,
    action: &crate::RecommendedAction,
) -> Option<&'a crate::recommendation::guidance::BoundGuidance> {
    guidance
        .get(&(finding_id.into(), action.action_id.clone()))
        .filter(|bound| bound.matches(action))
}

fn message_fields(action: &crate::RecommendedAction, message: &mut pqc_scan_knowledge::Record) {
    if let pqc_scan_knowledge::Body::Message {
        fields,
        steps,
        references,
        ..
    } = &mut message.body
    {
        if action.code_examples.is_empty() {
            fields.retain(|key, _| !key.starts_with("example."));
        }
        for (key, value) in fields {
            *value = if matches!(key.as_str(), "example.before" | "example.after") {
                crate::privacy::redact_reference_text(value)
            } else {
                crate::privacy::redact_text(value)
            };
        }
        for value in steps.iter_mut().chain(references) {
            *value = crate::privacy::redact_text(value);
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DiagnosticsReport<'a> {
    schema_version: &'static str,
    generated_at: &'a chrono::DateTime<chrono::Utc>,
    scope: &'a InspectionScope,
    coverage: &'a CoverageSummary,
    diagnostics: &'a [ScanDiagnostic],
}

#[test]
fn hits_and_limit_preserve_partial_inspection() {
    let hit = Detection {
        rule_id: "test".into(),
        location: crate::model::Location {
            file: "fixture".into(),
            line: 1,
            column: 1,
        },
        evidence: crate::model::Evidence {
            r#type: "test".into(),
            r#match: String::new(),
            snippet_preview: String::new(),
            metadata: Default::default(),
        },
    };
    let result = DetectorOutcome::new(vec![hit], DetectorStatus::NotApplicable)
        .with_knowledge_records(["reference".to_owned()].into())
        .with_limit("test_limit", 2, 1)
        .with_explanation("partial");
    assert_eq!(result.status(), DetectorStatus::Partial);
    assert_eq!(result.explanation(), Some("partial"));
    assert!(result
        .diagnostic_message()
        .unwrap()
        .contains("test_limit; limit=2; processed=1"));
    assert_eq!(result.detections()[0].rule_id, "test");
    assert!(result.knowledge_record_ids().contains("reference"));
}
