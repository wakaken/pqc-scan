mod go_imports;
mod ruby_tls;
use anyhow::Result;

use crate::comment_filter::should_skip_comment_only_match;
use pqc_scan_core::model::{line_col_for_offset, mask_preview, snippet_around};
use pqc_scan_core::{
    Detection, Detector, DetectorOutcome, DetectorStatus, Evidence, Location, ScannableFile,
};
use pqc_scan_rules::{RuleKind, RuleSet};

#[derive(Debug, Default)]
pub struct RegexDetector;

impl Detector for RegexDetector {
    fn name(&self) -> &'static str {
        "regex_detector"
    }

    fn detect(&self, file: &ScannableFile, rules: &RuleSet) -> Result<Vec<Detection>> {
        Ok(self.detect_detailed(file, rules)?.into_detections())
    }

    fn detect_detailed(&self, file: &ScannableFile, rules: &RuleSet) -> Result<DetectorOutcome> {
        self.detect_internal(file, rules, false, crate::DetectorBudget::default())
    }
    fn detect_observed(&self, file: &ScannableFile, rules: &RuleSet) -> Result<DetectorOutcome> {
        self.detect_internal(file, rules, true, crate::DetectorBudget::default())
    }
}
impl RegexDetector {
    fn detect_internal(
        &self,
        file: &ScannableFile,
        rules: &RuleSet,
        observe: bool,
        budget: crate::DetectorBudget,
    ) -> Result<DetectorOutcome> {
        let text = match file.text.as_ref() {
            Some(v) => v,
            None => {
                return Ok(DetectorOutcome::new(
                    Vec::new(),
                    DetectorStatus::NotApplicable,
                ))
            }
        };

        let mut limit_detail = None;
        let mut observations = Vec::new();
        let mut source_occurrences = Vec::new();
        let mut out = Vec::new();
        let is_go = go_source(file, text);
        let imports = collect_go_imports(rules, budget, text, is_go);
        let mut status = imports
            .as_ref()
            .map_or(DetectorStatus::NotApplicable, |i| i.status);
        let context_language = crate::tree_sitter_detector::resolve_language(&file.path, text)
            .map(|(_, name)| name)
            .unwrap_or("");
        let configuration = crate::source_facts::configuration::ConfigurationFacts::parse(file);
        let source_facts = crate::source_facts::for_regex(file, rules, budget);
        let ruby_tls = ruby_tls::Prepared::parse(file, rules, budget.max_ast_nodes);

        for rule in rules.by_kind(RuleKind::Regex) {
            // Go import indicators require a Go source file and an actual quoted
            // import path, never an OpenSSL build path in arbitrary text.
            if rules.uses_go_import_selector(rule) && !is_go {
                continue;
            }
            if status == DetectorStatus::NotApplicable {
                status = DetectorStatus::Complete;
            }
            if rules.source_binding(rule).is_some_and(|(handler, _)| {
                handler == pqc_scan_knowledge::SourceHandler::NodeRsaSign
            }) {
                if let Some(facts) = &source_facts {
                    merge_status(&mut status, facts);
                    let mut remaining_bytes = budget.max_ast_match_bytes;
                    for (accepted, found) in facts.for_rule(rule, rules).hits.iter().enumerate() {
                        if accepted >= budget.max_hits_per_rule
                            || accepted >= budget.max_match_candidates
                        {
                            status = DetectorStatus::Truncated;
                            break;
                        }
                        let (line, column) = line_col_for_offset(text, found.start);
                        let raw = &text[found.start..found.end];
                        if found.budget_bytes() > remaining_bytes {
                            status = DetectorStatus::Truncated;
                            break;
                        }
                        remaining_bytes -= found.budget_bytes();
                        let detection = Detection {
                            rule_id: rule.id.clone(),
                            location: Location {
                                file: file.path.to_string_lossy().into_owned(),
                                line,
                                column,
                            },
                            evidence: rule_evidence(self.name(), text, rule, found, raw),
                        };
                        collect_occurrence(file, rules, &mut source_occurrences, found, &detection);
                        collect_draft(rules, observe, &mut observations, found, raw, &detection);
                        out.push(detection);
                    }
                    continue;
                }
            }
            let regex = match rule.compiled_pattern() {
                Some(v) => v,
                None => {
                    if status != DetectorStatus::Truncated {
                        status = DetectorStatus::Partial;
                    }
                    continue;
                }
            };

            let go_rule = rules.uses_go_import_selector(rule);
            let targets: Vec<_> = if go_rule {
                imports
                    .as_ref()
                    .map(|i| i.spans.iter().map(|(a, b)| (*a, &text[*a..*b])).collect())
                    .unwrap_or_default()
            } else {
                vec![(0, text.as_str())]
            };
            let mut accepted = 0;
            let mut examined = 0;
            'targets: for (base, target) in targets {
                for found in reference_matches(regex, target, rule) {
                    if examined >= budget.max_match_candidates {
                        limit_detail = Some((
                            "lexical_match_candidates",
                            budget.max_match_candidates,
                            examined,
                        ));
                        status = DetectorStatus::Truncated;
                        break 'targets;
                    }
                    examined += 1;
                    if go_rule && (found.start() != 0 || found.end() != target.len()) {
                        continue;
                    }
                    let original_start = base + found.start();
                    let end = base + found.end();
                    if should_skip_comment_only_match(&file.path, text, original_start) {
                        continue;
                    }
                    if accepted == budget.max_hits_per_rule {
                        limit_detail =
                            Some(("lexical_rule_hits", budget.max_hits_per_rule, accepted));
                        status = DetectorStatus::Truncated;
                        break 'targets;
                    }
                    // Layout is not the configuration reference. Keep the
                    // selected original-source range and evidence consistent.
                    // Deliberately whitespace-only custom matches stay intact.
                    let raw = found.as_str();
                    let trimmed = raw.trim_start();
                    let raw = if rule.scope == "config" && !trimmed.is_empty() {
                        trimmed
                    } else {
                        raw
                    };
                    let start = end - raw.len();
                    let (line, column) = line_col_for_offset(text, start);
                    out.push(Detection {
                        rule_id: rule.id.clone(),
                        location: Location {
                            file: file.path.to_string_lossy().into_owned(),
                            line,
                            column,
                        },
                        evidence: Evidence {
                            r#type: "regex_match".into(),
                            r#match: mask_preview(raw),
                            snippet_preview: snippet_around(text, start, end, 64),
                            metadata: std::collections::BTreeMap::from([
                                ("detector".into(), self.name().into()),
                                ("scope".into(), rule.scope.clone()),
                            ]),
                        },
                    });
                    let detection = out.last().expect("accepted detection");
                    source_occurrences.push(configuration_context(
                        rules,
                        context_language,
                        &configuration,
                        &ruby_tls,
                        end,
                        start,
                        detection,
                    ));
                    if observe {
                        observations.push(pqc_scan_core::ObservationDraft::source_in_knowledge(
                            out.last().expect("accepted detection"),
                            if rule.scope == "config" {
                                pqc_scan_core::ObservationMethod::Configuration
                            } else {
                                pqc_scan_core::ObservationMethod::LexicalMatch
                            },
                            raw,
                            Some((start, end)),
                            rules,
                        ));
                    }
                    accepted += 1;
                }
            }
        }

        let mut outcome =
            regex_outcome(observations, source_occurrences, out, status, &source_facts);
        if let Some(facts) = source_facts
            .as_ref()
            .filter(|f| f.status() == DetectorStatus::Complete)
        {
            outcome = facts.signing_references.for_snippets(outcome);
        }
        Ok(
            if let Some((reason, limit, processed)) = source_facts
                .as_ref()
                .and_then(|f| f.limit_reason)
                .or(limit_detail)
            {
                outcome.with_limit(reason, limit, processed)
            } else if status == DetectorStatus::Truncated {
                outcome.with_explanation("Lexical inspection limit: match, candidate or source-binding work was bounded. Retained findings remain available; omitted findings are unknown. Inspect the remaining source separately.")
            } else if status == DetectorStatus::Partial {
                outcome.with_explanation("Source syntax or a matching rule could not be fully interpreted. Retained findings remain available. Check source syntax and the rule separately.")
            } else {
                outcome
            },
        )
    }
}
fn rule_evidence(
    detector: &str,
    text: &str,
    rule: &pqc_scan_rules::Rule,
    found: &crate::source_facts::SourceMatch,
    raw: &str,
) -> Evidence {
    Evidence {
        r#type: "regex_match".into(),
        r#match: found
            .safe_preview
            .clone()
            .unwrap_or_else(|| mask_preview(raw)),
        snippet_preview: found
            .safe_preview
            .clone()
            .unwrap_or_else(|| snippet_around(text, found.start, found.end, 64)),
        metadata: std::collections::BTreeMap::from([
            ("detector".into(), detector.into()),
            ("scope".into(), rule.scope.clone()),
            ("source_resolution".into(), found.reason.into()),
        ]),
    }
}

fn collect_go_imports(
    rules: &RuleSet,
    budget: crate::DetectorBudget,
    text: &str,
    is_go: bool,
) -> Option<go_imports::Imports> {
    if is_go
        && rules
            .by_kind(RuleKind::Regex)
            .any(|r| rules.uses_go_import_selector(r))
    {
        Some(go_imports::collect(text, budget.max_ast_nodes))
    } else {
        None
    }
}

fn collect_draft(
    rules: &RuleSet,
    observe: bool,
    observations: &mut Vec<pqc_scan_core::ObservationDraft>,
    found: &crate::source_facts::SourceMatch,
    raw: &str,
    detection: &Detection,
) {
    if observe {
        let draft = pqc_scan_core::ObservationDraft::source_in_knowledge(
            detection,
            pqc_scan_core::ObservationMethod::AstPattern,
            raw,
            Some((found.start, found.end)),
            rules,
        );
        observations.push(
            if rules.shared_knowledge().is_some() && found.source_api_typed {
                draft.with_source_api_references(&found.algorithm_references)
            } else {
                draft
            },
        );
    }
}

fn collect_occurrence(
    file: &ScannableFile,
    rules: &RuleSet,
    source_occurrences: &mut Vec<pqc_scan_core::recommendation::context::SourceOccurrence>,
    found: &crate::source_facts::SourceMatch,
    detection: &Detection,
) {
    if let Some(occurrence) = found.occurrence(
        (found.start, found.end),
        detection,
        rules,
        if file.ext() == Some("ts") {
            "typescript"
        } else {
            "javascript"
        },
    ) {
        source_occurrences.push(occurrence);
    }
}

fn configuration_context(
    rules: &RuleSet,
    context_language: &str,
    configuration: &Option<crate::source_facts::configuration::ConfigurationFacts>,
    ruby_tls: &ruby_tls::Prepared,
    end: usize,
    start: usize,
    detection: &Detection,
) -> pqc_scan_core::recommendation::context::SourceOccurrence {
    configuration
        .as_ref()
        .and_then(|c| c.occurrence(detection, (start, end), rules))
        .or_else(|| ruby_tls.occurrence(detection, (start, end), rules))
        .unwrap_or_else(|| {
            pqc_scan_core::recommendation::context::SourceOccurrence::syntax(
                detection,
                (start, end),
                context_language,
                pqc_scan_core::recommendation::context::SourceKind::Unknown,
            )
        })
}

fn go_source(file: &ScannableFile, text: &str) -> bool {
    file.ext().is_some_and(|e| e.eq_ignore_ascii_case("go"))
        && !crate::source_kind::is_dockerfile(&file.path, text)
}

fn merge_status(status: &mut DetectorStatus, facts: &crate::source_facts::Facts) {
    if facts.status() != DetectorStatus::Complete
        && (*status != DetectorStatus::Truncated || facts.truncated)
    {
        *status = facts.status();
    }
}

fn regex_outcome(
    observations: Vec<pqc_scan_core::ObservationDraft>,
    source_occurrences: Vec<pqc_scan_core::recommendation::context::SourceOccurrence>,
    out: Vec<Detection>,
    status: DetectorStatus,
    source_facts: &Option<crate::source_facts::Facts>,
) -> DetectorOutcome {
    DetectorOutcome::new(out, status)
        .with_source_occurrences(source_occurrences)
        .with_observations(observations)
        .with_sensitive_ranges(
            source_facts
                .as_ref()
                .map(|f| f.sensitive_ranges.clone())
                .unwrap_or_default(),
        )
        .with_public_algorithm_ranges(
            source_facts
                .as_ref()
                .map(|f| f.public_algorithm_ranges.clone())
                .unwrap_or_default(),
        )
        .with_knowledge_records(
            source_facts
                .as_ref()
                .map(|f| f.knowledge_record_ids.clone())
                .unwrap_or_default(),
        )
}

pub struct BoundedRegexDetector(crate::DetectorBudget);
impl RegexDetector {
    pub fn with_budget(budget: crate::DetectorBudget) -> BoundedRegexDetector {
        BoundedRegexDetector(budget)
    }
}
impl Detector for BoundedRegexDetector {
    fn name(&self) -> &'static str {
        "regex_detector"
    }
    fn detect(&self, f: &ScannableFile, r: &RuleSet) -> Result<Vec<Detection>> {
        Ok(self.detect_detailed(f, r)?.into_detections())
    }
    fn detect_detailed(&self, f: &ScannableFile, r: &RuleSet) -> Result<DetectorOutcome> {
        RegexDetector.detect_internal(f, r, false, self.0)
    }
    fn detect_observed(&self, f: &ScannableFile, r: &RuleSet) -> Result<DetectorOutcome> {
        RegexDetector.detect_internal(f, r, true, self.0)
    }
}

// Only this exact shipped rule uses non-consuming boundary reuse. Custom rules
// (including copied IDs with another pattern/scope) keep regex::find_iter.
fn reference_matches<'a>(
    regex: &'a regex::Regex,
    text: &'a str,
    rule: &pqc_scan_rules::Rule,
) -> impl Iterator<Item = regex::Match<'a>> {
    let builtin = rule.id == "TLS_VERSION_1_0"
        && rule.scope == "code"
        && rule.pattern == r"(?:^|[^A-Za-z0-9_])(?P<reference>TLSv1(?:[._]0)?)(?:$|[^A-Za-z0-9_.])";
    let mut generic = regex.find_iter(text);
    let mut cursor = 0;
    std::iter::from_fn(move || {
        if !builtin {
            return generic.next();
        }
        let reference = regex.captures_at(text, cursor)?.name("reference")?;
        // This fixed capture is nonempty; advance past it, leaving its trailing
        // delimiter available as the next reference's leading boundary.
        cursor = reference.end();
        Some(reference)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pqc_scan_rules::RuleSet;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(prefix: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock drift")
            .as_nanos();
        dir.push(format!("pqc-scan-{prefix}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn regex_rules(pattern: &str) -> RuleSet {
        let dir = temp_dir("regex-rules");
        fs::write(
            dir.join("rules.yml"),
            format!(
                r#"
- id: TEST_REGEX
  kind: regex
  category: TLS
  severity: high
  risk: quantum-vulnerable
  confidence: 0.9
  migration_hint: Replace legacy crypto.
  pattern: "{pattern}"
  scope: code
"#
            ),
        )
        .expect("write rules");
        RuleSet::load_from_dir(&dir).expect("load rules")
    }

    #[test]
    fn detects_regex_match_with_location_and_metadata() {
        let detector = RegexDetector;
        let rules = regex_rules("RS256");
        let file = ScannableFile::from_bytes(
            PathBuf::from("src/app.js"),
            b"const alg = \"RS256\";\n".to_vec(),
        );

        let detections = detector.detect(&file, &rules).expect("detect");

        assert_eq!(detections.len(), 1);
        let detection = &detections[0];
        assert_eq!(detection.rule_id, "TEST_REGEX");
        assert_eq!(detection.location.file, "src/app.js");
        assert_eq!(detection.location.line, 1);
        assert_eq!(detection.location.column, 14);
        assert_eq!(detection.evidence.r#type, "regex_match");
        assert_eq!(detection.evidence.r#match, "RS256");
        assert_eq!(
            detection
                .evidence
                .metadata
                .get("detector")
                .map(String::as_str),
            Some("regex_detector")
        );
        assert_eq!(
            detection.evidence.metadata.get("scope").map(String::as_str),
            Some("code")
        );
    }

    #[test]
    fn skips_comment_only_matches_for_javascript() {
        let detector = RegexDetector;
        let rules = regex_rules("RS256");
        let file = ScannableFile::from_bytes(
            PathBuf::from("src/app.js"),
            b"// RS256 should not count\nconst alg = \"RS256\";\n/* RS256 block */\n".to_vec(),
        );

        let detections = detector.detect(&file, &rules).expect("detect");

        assert_eq!(detections.len(), 1);
        assert_eq!(detections[0].location.line, 2);
        assert_eq!(detections[0].location.column, 14);
        assert_eq!(detections[0].evidence.r#match, "RS256");
    }

    #[test]
    fn masks_private_key_like_matches_in_evidence_and_snippet() {
        let detector = RegexDetector;
        let rules = regex_rules("PRIVATE KEY");
        let file = ScannableFile::from_bytes(
            PathBuf::from("keys/sample.txt"),
            b"prefix -----BEGIN PRIVATE KEY----- suffix\n".to_vec(),
        );

        let detections = detector.detect(&file, &rules).expect("detect");

        assert_eq!(detections.len(), 1);
        assert_eq!(detections[0].evidence.r#match, "[masked-private-key]");
        assert_eq!(
            detections[0].evidence.snippet_preview,
            "[masked-private-key]"
        );
    }

    #[test]
    fn explicit_small_budget_limits_matches_per_rule() {
        let detector = RegexDetector::with_budget(crate::DetectorBudget {
            max_hits_per_rule: 32,
            ..Default::default()
        });
        let rules = regex_rules("RS256");
        let text = std::iter::repeat_n("RS256\n", 40).collect::<String>();
        let file = ScannableFile::from_bytes(PathBuf::from("fixtures/plain.txt"), text.into());

        let detections = detector.detect(&file, &rules).expect("detect");

        assert_eq!(detections.len(), 32);
        assert_eq!(detections.first().map(|d| d.location.line), Some(1));
        assert_eq!(detections.last().map(|d| d.location.line), Some(32));
    }
}
