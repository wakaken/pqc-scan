//! Combine all detectors for one inspected snapshot before publishing any evidence.
use super::{mark_display_references, FileDisposition, FileOutcome};
use crate::{
    privacy::SourcePrivacy, recommendation, Detector, DetectorOutcome, DetectorStatus,
    DiagnosticCode, ObservationDraft, ScanDiagnostic, ScannableFile,
};
use pqc_scan_rules::RuleSet;
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    sync::Arc,
};

#[derive(Default)]
struct Status {
    complete: bool,
    partial: bool,
    failed: bool,
    unsupported: bool,
    unknown: bool,
}
impl Status {
    fn record(&mut self, status: DetectorStatus) -> Option<DiagnosticCode> {
        match status {
            DetectorStatus::Complete => {
                self.complete = true;
                None
            }
            DetectorStatus::NotApplicable => None,
            DetectorStatus::Unsupported => {
                self.unsupported = true;
                Some(DiagnosticCode::DetectorUnsupported)
            }
            DetectorStatus::Partial => {
                self.partial = true;
                Some(DiagnosticCode::DetectorPartial)
            }
            DetectorStatus::Truncated => {
                self.partial = true;
                Some(DiagnosticCode::DetectorTruncated)
            }
            DetectorStatus::NotReported => {
                self.unknown = true;
                Some(DiagnosticCode::DetectorNotReported)
            }
        }
    }
    fn disposition(self, has_hits: bool) -> FileDisposition {
        let usable = self.complete || has_hits;
        if self.partial || ((self.failed || self.unsupported) && usable) {
            FileDisposition::Partial
        } else if self.failed {
            FileDisposition::Failed
        } else if self.unsupported {
            FileDisposition::Unsupported
        } else if self.unknown {
            FileDisposition::Unknown
        } else if self.complete {
            FileDisposition::Analyzed
        } else {
            FileDisposition::NotApplicable
        }
    }
}

type PublicRanges = BTreeMap<(usize, usize), BTreeSet<String>>;
#[derive(Default)]
struct Snapshot {
    source_privacy: SourcePrivacy,
    public_algorithm_ranges: PublicRanges,
    typed_source_references_only: bool,
    test_ranges: Vec<Range<usize>>,
    display_ranges: Vec<Range<usize>>,
    source_occurrences: Vec<recommendation::context::SourceOccurrence>,
    project_manifests: Vec<recommendation::project::ProjectManifest>,
    observations: Vec<ObservationDraft>,
    detections: Vec<crate::Detection>,
    knowledge_record_ids: BTreeSet<String>,
}

impl Snapshot {
    fn collect(&mut self, file: &ScannableFile, rules: &RuleSet, outcome: DetectorOutcome) {
        self.add_public_ranges(file, &outcome);
        self.typed_source_references_only |= outcome.typed_source_references_only();
        if outcome.sensitive_source_context() {
            self.source_privacy.protect_source_context();
        }
        self.test_ranges.extend_from_slice(outcome.test_ranges());
        self.display_ranges
            .extend_from_slice(outcome.display_ranges());
        if let Some(text) = &file.text {
            self.source_privacy
                .add_sensitive_ranges(text, outcome.sensitive_ranges());
        }
        if let Some(kb) = rules.shared_knowledge() {
            self.knowledge_record_ids.extend(
                outcome
                    .knowledge_record_ids()
                    .iter()
                    .filter(|id| kb.verified(id).is_some())
                    .cloned(),
            );
        }
        self.source_occurrences
            .extend(outcome.source_occurrences().iter().cloned());
        self.project_manifests.extend(
            outcome
                .project_manifests()
                .iter()
                .filter(|m| m.belongs_to(file))
                .cloned(),
        );
        self.observations
            .extend(outcome.observations().iter().cloned());
        self.detections.extend(outcome.into_detections());
    }
    fn add_public_ranges(&mut self, file: &ScannableFile, outcome: &DetectorOutcome) {
        for (range, name) in outcome.public_algorithm_ranges() {
            if range.start < range.end && file.text.as_ref().is_some_and(|t| range.end <= t.len()) {
                let names = self
                    .public_algorithm_ranges
                    .entry((range.start, range.end))
                    .or_default();
                if names.len() < 16 {
                    names.insert(name.clone());
                }
            }
        }
    }
    fn finish(
        mut self,
        file: &ScannableFile,
        relative: &str,
        rules: &RuleSet,
        mut status: Status,
        mut diagnostics: Vec<ScanDiagnostic>,
        source_offsets: Option<&[(usize, usize)]>,
    ) -> FileOutcome {
        // Mask using all producers' spans in decoded text before converting to byte coordinates.
        for draft in &mut self.observations {
            present(
                draft,
                file,
                &self.source_privacy,
                &self.public_algorithm_ranges,
            );
            remap_offsets(draft, source_offsets);
        }
        self.observations = self
            .observations
            .into_iter()
            .map(|draft| draft.bind_to_inspected_file(&file.path, relative))
            .collect();
        // Every admitted text family uses the protected inspected snapshot. The
        // fallback loader still withholds dependency containers without a snapshot.
        if !self.detections.is_empty() {
            if let Some(text) = &file.text {
                self.source_privacy.capture_source(text);
            }
        }
        if undecodable_wide_text(file) {
            status.unsupported = true;
            diagnostics.push(ScanDiagnostic::new(
                DiagnosticCode::DetectorUnsupported,
                Some(relative.into()),
                Some("text_decoder".into()),
            ));
        }
        if self.typed_source_references_only || self.source_privacy.restricts_source_matches() {
            clear_untyped_algorithms(&mut self.observations);
        }
        recommendation::context::validate_file(file, &mut self.source_occurrences);
        for occurrence in &mut self.source_occurrences {
            occurrence.mark_display(&self.display_ranges);
        }
        let privacy =
            (!self.source_privacy.is_empty()).then(|| (relative.to_owned(), self.source_privacy));
        mark_display_references(
            &mut self.detections,
            file,
            &self.display_ranges,
            rules.knowledge(),
            &mut self.knowledge_record_ids,
        );

        let disposition = status.disposition(!self.detections.is_empty());
        FileOutcome {
            knowledge_record_ids: self.knowledge_record_ids,
            observations: self.observations,
            source_occurrences: self.source_occurrences,
            project_manifests: self.project_manifests,
            detections: self.detections,
            diagnostics,
            disposition,
            privacy,
            test_ranges: self.test_ranges,
        }
    }
}
fn undecodable_wide_text(file: &ScannableFile) -> bool {
    file.text.is_none()
        && crate::text_encoding::has_wide_bom(&file.bytes)
        && !crate::file_selection::is_secret_key_path(&file.path)
}
fn clear_untyped_algorithms(observations: &mut [ObservationDraft]) {
    // Opaque lexical tokens in a key-bearing source file may themselves be
    // key payload. Preserve occurrences/links, but never promote payload
    // vocabulary to an algorithm. Explicit finite source API facts survive.
    for draft in observations {
        if !draft.source_api_typed
            && matches!(
                draft.method.as_str(),
                "lexical_match" | "ast_pattern" | "configuration_match"
            )
        {
            draft.algorithms.clear();
        }
    }
}
fn present(
    draft: &mut ObservationDraft,
    file: &ScannableFile,
    source_privacy: &SourcePrivacy,
    public_algorithm_ranges: &PublicRanges,
) {
    if !draft.source_api_typed {
        if let Some(names) = public_names(draft, public_algorithm_ranges) {
            draft.use_public_algorithm_literal(names);
        }
    }
    if draft.source_api_display.is_some() {
        draft.source_api_display = file.text.as_deref().and_then(|text| {
            let (start, end) = draft.source_span()?;
            source_privacy.source_excerpt(text, start, end)
        });
    }
    if !draft.source_api_typed
        && source_privacy.sensitive(
            draft.target.line.unwrap_or(0),
            draft.target.column.unwrap_or(0),
            true,
        )
    {
        draft.algorithms.clear();
    }
}
fn public_names<'a>(
    draft: &ObservationDraft,
    ranges: &'a PublicRanges,
) -> Option<&'a BTreeSet<String>> {
    let (start, end) = draft
        .target
        .byte_start
        .zip(draft.target.byte_end)
        .filter(|(a, b)| a < b)?;
    let ((_, public_end), names) = ranges.range(..=(start, usize::MAX)).next_back()?;
    (end <= *public_end).then_some(names)
}
fn remap_offsets(draft: &mut ObservationDraft, source_offsets: Option<&[(usize, usize)]>) {
    if matches!(
        draft.method.as_str(),
        "lexical_match" | "ast_pattern" | "configuration_match"
    ) {
        if let Some(map) = &source_offsets {
            let raw = |offset: usize| {
                map.binary_search_by_key(&offset, |p| p.0)
                    .ok()
                    .map(|i| map[i].1)
            };
            draft.target.byte_start = draft.target.byte_start.and_then(raw);
            draft.target.byte_end = draft.target.byte_end.and_then(raw);
        }
    }
}
pub(super) fn inspect_file(
    file: &ScannableFile,
    relative: &str,
    rules: &RuleSet,
    detectors: &[Arc<dyn Detector>],
    native: bool,
    context: Option<&crate::RepositoryContext>,
) -> FileOutcome {
    let mut snapshot = Snapshot {
        source_privacy: file
            .text
            .as_deref()
            .map(SourcePrivacy::from_text)
            .unwrap_or_default(),
        ..Snapshot::default()
    };
    let source_offsets = native
        .then(|| {
            file.text
                .as_deref()
                .and_then(|text| crate::text_encoding::source_offsets(&file.bytes, text))
        })
        .flatten();

    let mut diagnostics = Vec::new();
    let mut status = Status::default();
    if detectors.is_empty() {
        status.unknown = true;
        diagnostics.push(ScanDiagnostic::new(DiagnosticCode::NoDetectors, None, None));
    }
    for detector in detectors {
        let (code, explanation) = match detector.detect_in_repository(file, rules, context, native)
        {
            Err(_) => {
                status.failed = true;
                (Some(DiagnosticCode::DetectorFailed), None)
            }
            Ok(outcome) => {
                let code = status.record(outcome.status());
                let explanation = outcome.diagnostic_message().map(str::to_owned);
                snapshot.collect(file, rules, outcome);
                (code, explanation)
            }
        };
        if let Some(code) = code {
            // Legacy coverage notices are detector-wide, avoiding one duplicate per file.
            let target =
                (code != DiagnosticCode::DetectorNotReported).then(|| relative.to_string());
            diagnostics.push(
                ScanDiagnostic::new(code, target, Some(detector.name().into()))
                    .with_explanation(explanation.as_deref()),
            );
        }
    }

    snapshot.finish(
        file,
        relative,
        rules,
        status,
        diagnostics,
        source_offsets.as_deref(),
    )
}
