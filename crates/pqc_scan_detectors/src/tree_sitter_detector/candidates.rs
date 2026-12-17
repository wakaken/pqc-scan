//! One inspection per parser view, with one byte budget shared by every rule.
use super::*;
use crate::{
    source_facts::{Facts, PartialCause, PartialCauses, RuleMatches, SourceMatch},
    DetectorBudget,
};
use pqc_scan_core::{
    recommendation::context::{SourceKind, SourceOccurrence},
    ObservationDraft, ObservationMethod, RepositoryContext,
};
use pqc_scan_rules::Rule;
use std::collections::BTreeSet;

const RSA: &str = "TS_RSA_KEY_SIZE_LITERAL";
type Span = (usize, usize);

pub(super) fn detect_candidate(
    file: &ScannableFile,
    rules: &RuleSet,
    observe: bool,
    budget: DetectorBudget,
    repository: Option<&RepositoryContext>,
    selected: Option<(Language, &'static str)>,
    references: &mut crate::source_facts::SigningReferences,
) -> Result<DetectorOutcome> {
    let Some(text) = file.text.as_deref() else {
        return Ok(DetectorOutcome::new(
            Vec::new(),
            DetectorStatus::NotApplicable,
        ));
    };
    let Some((parser, language)) = selected.or_else(|| resolve_language(&file.path, text)) else {
        return Ok(DetectorOutcome::new(
            Vec::new(),
            DetectorStatus::NotApplicable,
        ));
    };
    if !rules
        .by_kind(RuleKind::TreeSitter)
        .any(|r| scope_matches(&r.scope, language))
    {
        return Ok(DetectorOutcome::new(
            Vec::new(),
            DetectorStatus::NotApplicable,
        ));
    }
    let parsed = source_tree(text, &file.path, parser, language, budget)?;
    let view = View {
        text,
        language,
        rules,
        budget,
        parsed: &parsed,
        positions: is_new_language(language)
            .then(|| positions::Positions::new(text, budget.max_ast_nodes)),
    };
    let mut queue = view.candidates(file);
    queue.resolve_aliases(&view);
    queue.check_script(&view, file);
    let mut facts = crate::source_facts::inspect_in_repository(
        parsed.tree.root_node(),
        text,
        language,
        rules,
        budget,
        Some(&file.path),
        repository,
    );
    if facts.status() == DetectorStatus::Complete {
        *references = std::mem::take(&mut facts.signing_references);
    }
    queue.include_facts(&facts, language);
    let scan = Inspection {
        file: file.path.to_string_lossy().into_owned(),
        tls: tls_context::prepare(&parsed.tree, text, language, rules),
        python: python_signature::prepare(&parsed.tree, text, language),
        java: reference_context::java_ready(&parsed.tree, text, language),
        view,
        facts,
        // Legacy output also needs transient typed references for safe excerpts.
        observe: observe || is_new_language(language),
    };
    Ok(scan.run(queue))
}

struct View<'a> {
    text: &'a str,
    language: &'static str,
    rules: &'a RuleSet,
    parsed: &'a ParsedSource,
    positions: Option<positions::Positions>,
    budget: DetectorBudget,
}
struct Queue<'a> {
    nodes: Vec<CandidateNode<'a>>,
    constructors: Vec<CandidateNode<'a>>,
    status: DetectorStatus,
    consulted: BTreeSet<String>,
    causes: PartialCauses,
}

impl<'a> View<'a> {
    fn is_parameter_constructor(
        &self,
        node: tree_sitter::Node<'_>,
        types: &BTreeSet<&str>,
    ) -> bool {
        !types.is_empty()
            && node.kind() == "object_creation_expression"
            && node
                .child_by_field_name("type")
                .and_then(|n| n.utf8_text(self.text.as_bytes()).ok())
                .and_then(|name| name.rsplit('.').next())
                .is_some_and(|name| types.contains(name))
    }

    fn candidates(&self, file: &ScannableFile) -> Queue<'a> {
        let mut consulted = BTreeSet::new();
        let types = constructor_types(self.language, self.rules, &mut consulted);
        let header = self.language == "cpp" && file.path.extension().is_some_and(|e| e == "h");
        let collect =
            |tree: &tree_sitter::Tree| collect_candidate_nodes(self, tree, &types, header);
        let Discovery {
            nodes,
            status,
            constructors,
        } = collect(&self.parsed.tree);
        let mut queue = Queue {
            nodes,
            constructors,
            status,
            consulted,
            causes: PartialCauses::default(),
        };
        if self.parsed.tree.root_node().id() != self.parsed.original_tree.root_node().id() {
            let Discovery {
                nodes,
                status,
                constructors,
            } = collect(&self.parsed.original_tree);
            queue.merge_original(nodes, constructors, status, self.budget.max_ast_candidates);
        }
        if self.parsed.compatibility_limited || self.positions.as_ref().is_some_and(|p| !p.complete)
        {
            queue.status = DetectorStatus::Truncated;
        }
        queue
    }

    fn source_position(&self, offset: usize) -> Option<(usize, usize)> {
        match &self.positions {
            Some(positions) => positions.at(offset),
            None => Some(pqc_scan_core::model::line_col_for_offset(self.text, offset)),
        }
    }

    fn location(
        &self,
        node: &CandidateNode<'_>,
        start: usize,
        offset: usize,
    ) -> Option<(usize, usize)> {
        if let Some(positions) = &self.positions {
            return positions.at(start);
        }
        let offset = if node.canonical.is_some() { 0 } else { offset };
        let (line, col) = pqc_scan_core::model::line_col_for_offset(node.text, offset);
        let column = if line == 1 {
            node.column + col.saturating_sub(1)
        } else {
            col
        };
        Some((node.line + line.saturating_sub(1), column))
    }
}

fn constructor_types<'a>(
    language_name: &str,
    rules: &'a RuleSet,
    alias_knowledge: &mut BTreeSet<String>,
) -> BTreeSet<&'a str> {
    let rsa_constructors = language_name == "java"
        && rules
            .get(RSA)
            .is_some_and(|r| r.kind == RuleKind::TreeSitter && scope_matches(&r.scope, "java"));

    if rsa_constructors {
        rules
            .knowledge()
            .detections_with_prefix(
                "lookup.v1",
                "source.java.parameter_constructor:",
                &rules.knowledge().manifest().reference_date,
            )
            .filter_map(|record| {
                let pqc_scan_knowledge::Body::Detection { key, language, .. } = &record.body else {
                    return None;
                };
                alias_knowledge.insert(record.id.clone());
                if language
                    .as_deref()
                    .is_some_and(|language| language != "java")
                {
                    return None;
                }
                key.strip_prefix("source.java.parameter_constructor:")
            })
            .collect()
    } else {
        Default::default()
    }
}

fn supported(module: &str, rules: &RuleSet, alias_knowledge: &mut BTreeSet<String>) -> bool {
    let Some(kb) = rules.shared_knowledge() else {
        return source_api::legacy_supported_module(module);
    };
    let mut prefix = module;
    loop {
        if let Some(record) =
            kb.detection("lookup.v1", &format!("source.python.alias_module:{prefix}"))
        {
            alias_knowledge.insert(record.id.clone());
            if let pqc_scan_knowledge::Body::Detection {
                language, values, ..
            } = &record.body
            {
                if language.as_deref() == Some("python")
                    && (prefix == module || values.get("descendants").is_some_and(|v| v == "true"))
                {
                    return true;
                }
            }
        }
        let Some((parent, _)) = prefix.rsplit_once('.') else {
            return false;
        };
        prefix = parent;
    }
}

impl<'a> Queue<'a> {
    fn merge_original(
        &mut self,
        nodes: Vec<CandidateNode<'a>>,
        constructors: Vec<CandidateNode<'a>>,
        status: DetectorStatus,
        cap: usize,
    ) {
        if status == DetectorStatus::Truncated {
            self.status = status;
        }
        // Both passes keep the first node for a source span and kind.
        // Constructor nodes always have kind object_creation_expression.
        for (accepted, extra) in [
            (&mut self.constructors, constructors),
            (&mut self.nodes, nodes),
        ] {
            let key = |n: &CandidateNode<'_>| (n.byte_start, n.text.len(), n.kind);
            let mut seen: HashSet<_> = accepted.iter().map(key).collect();
            for n in extra.into_iter().filter(|n| seen.insert(key(n))) {
                if accepted.len() >= cap {
                    self.status = DetectorStatus::Truncated;
                    break;
                }
                accepted.push(n);
            }
        }
    }

    fn resolve_aliases(&mut self, view: &View<'a>) {
        let cap = view.budget.max_ast_candidates;
        let (calls, limited) = source_api::aliases(
            view.text,
            &view.parsed.tree,
            view.language,
            view.budget.max_ast_nodes,
            cap,
            |module| supported(module, view.rules, &mut self.consulted),
        );
        if limited {
            self.status = DetectorStatus::Truncated;
        }
        for call in calls {
            if self.nodes.len() >= cap {
                self.status = DetectorStatus::Truncated;
                break;
            }
            let Some((line, column)) = view.source_position(call.start) else {
                self.status = DetectorStatus::Truncated;
                continue;
            };
            self.nodes.push(CandidateNode {
                kind: "resolved_call",
                text: &view.text[call.start..call.end],
                line,
                column,
                byte_start: call.start,
                canonical: Some(call.canonical),
            });
        }
        // Constructors consume only the slots left by both syntax views and aliases.
        let residual = cap.saturating_sub(self.nodes.len());
        if self.constructors.len() > residual {
            self.status = DetectorStatus::Truncated;
            self.constructors.truncate(residual);
        }
    }

    fn check_script(&mut self, view: &View<'_>, file: &ScannableFile) {
        if view.language != "javascript" {
            return;
        }
        let module = is_javascript_module(&file.path);
        let (invalid, limited) = javascript_validation::strict_yield_binding(
            view.text,
            &view.parsed.original_tree,
            module,
            view.budget.max_ast_nodes,
        );
        if limited {
            self.status = DetectorStatus::Truncated
        } else if invalid && self.status != DetectorStatus::Truncated {
            self.causes.insert(PartialCause::OtherSourceUncertainty);
            self.status = DetectorStatus::Partial;
        }
    }

    fn include_facts(&mut self, facts: &Facts, language: &str) {
        self.causes.extend(facts.partial_causes());
        if facts.truncated {
            self.status = DetectorStatus::Truncated
        } else if (is_new_language(language) || self.causes.contains(PartialCause::ParserRecovery))
            && facts.is_partial()
            && self.status == DetectorStatus::Complete
        {
            self.status = DetectorStatus::Partial;
        }
        self.consulted
            .extend(facts.knowledge_record_ids.iter().cloned());
    }
}

struct Inspection<'a> {
    view: View<'a>,
    file: String,
    facts: Facts,
    observe: bool,
    tls: tls_context::Prepared<'a>,
    python: python_signature::Prepared,
    java: reference_context::JavaContext,
}

enum Origin<'a> {
    Syntax {
        node: &'a CandidateNode<'a>,
        raw: &'a str,
        fact: Option<&'a SourceMatch>,
    },
    Bound(&'a SourceMatch),
}

struct Matches {
    detections: Vec<Detection>,
    occurrences: Vec<SourceOccurrence>,
    observations: Vec<ObservationDraft>,
    status: DetectorStatus,
    remaining: usize,
    consulted: BTreeSet<String>,
}

impl Matches {
    fn charge(&mut self, bytes: usize) -> bool {
        if bytes > self.remaining {
            self.status = DetectorStatus::Truncated;
            return false;
        }
        self.remaining -= bytes;
        true
    }
}

#[derive(Default)]
struct RuleProgress {
    seen: HashSet<Span>,
    examined: usize,
    hits: usize,
}

struct Pattern<'a> {
    rule: &'a Rule,
    regex: &'a regex::Regex,
    bound: RuleMatches<'a>,
    ruby_arguments: Option<BTreeSet<Span>>,
    resolved_only: bool,
    skip_constructors: bool,
    group: Option<tls_context::GroupScope<'a>>,
}

fn is_token(language: &str, text: &str, hit: regex::Match<'_>) -> bool {
    !should_skip_comment_only_match_for_language(language, text, hit.start())
        && !is_embedded_identifier_submatch(text, hit.start(), hit.end())
}
impl Pattern<'_> {
    fn accepts(&self, node: &CandidateNode<'_>) -> bool {
        if self.skip_constructors && node.kind == "object_creation_expression" {
            return false;
        }
        if self.resolved_only && node.kind != "resolved_call" {
            return false;
        }
        self.group
            .as_ref()
            .is_none_or(|group| group.contains(node.byte_start, node.byte_start + node.text.len()))
    }
}

impl Inspection<'_> {
    fn run(self, queue: Queue<'_>) -> DetectorOutcome {
        let Queue {
            status,
            consulted,
            nodes,
            constructors,
            causes,
        } = queue;
        let mut output = Matches {
            detections: vec![],
            observations: vec![],
            occurrences: vec![],
            status,
            remaining: self.view.budget.max_ast_match_bytes,
            consulted,
        };
        if self.tls.limit.is_some() {
            output.status = DetectorStatus::Truncated;
        }
        let mut rsa = None;
        for rule in self
            .view
            .rules
            .by_kind(RuleKind::TreeSitter)
            .filter(|r| scope_matches(&r.scope, self.view.language))
        {
            let Some(pattern) = self.pattern(rule) else {
                if output.status != DetectorStatus::Truncated {
                    output.status = DetectorStatus::Partial;
                }
                continue;
            };
            let mut progress = RuleProgress::default();
            self.search(&pattern, &nodes, &mut progress, &mut output);
            if !pattern.bound.ruby_pqc {
                self.source_matches(&pattern, &mut progress, &mut output);
            }
            if rule.id == RSA {
                rsa = Some((pattern, progress));
            }
        }
        // Resume without cloning the dedup set, recounting hits or re-binding the rule.
        if let Some((pattern, mut progress)) = rsa {
            self.search(&pattern, &constructors, &mut progress, &mut output);
        }
        self.finish(output, causes)
    }

    fn pattern<'a>(&'a self, rule: &'a Rule) -> Option<Pattern<'a>> {
        let language = self.view.language;
        let rules = self.view.rules;
        let bound = self.facts.for_rule(rule, rules);
        let regex = rule.compiled_pattern()?;
        let ruby_arguments = bound.ruby_pqc.then(|| {
            bound
                .hits
                .iter()
                .map(|hit| (hit.start + 1, hit.end - 1))
                .collect()
        });
        let group = self.tls.group_scope(language, &rule.id).filter(|scope| {
            rules
                .detection_binding(rule)
                .is_some_and(|r| r.id == scope.record)
        });
        let resolved_only = language == "python"
            && [
                "TS_PY_RSA_USAGE",
                "TS_CLASSICAL_EC_API",
                "TS_CLASSICAL_EDDSA_API",
            ]
            .contains(&rule.id.as_str());
        Some(Pattern {
            rule,
            regex,
            bound,
            ruby_arguments,
            group,
            resolved_only,
            skip_constructors: language == "java" && rule.id != RSA,
        })
    }

    fn search(
        &self,
        pattern: &Pattern<'_>,
        nodes: &[CandidateNode<'_>],
        progress: &mut RuleProgress,
        out: &mut Matches,
    ) {
        if pattern.bound.replaces_generic {
            return;
        }
        let budget = self.view.budget;
        for node in nodes.iter().filter(|n| pattern.accepts(n)) {
            let text = node.canonical.as_deref().unwrap_or(node.text);
            if !out.charge(text.len()) {
                break;
            }
            for hit in pattern.regex.find_iter(text) {
                if progress.examined >= budget.max_match_candidates {
                    out.status = DetectorStatus::Truncated;
                    return;
                }
                progress.examined += 1;
                if !is_token(self.view.language, text, hit) {
                    continue;
                }
                if !self.accept_hit(pattern, node, hit, progress, out) {
                    return;
                }
            }
        }
    }

    fn accept_hit(
        &self,
        pattern: &Pattern<'_>,
        node: &CandidateNode<'_>,
        hit: regex::Match<'_>,
        progress: &mut RuleProgress,
        out: &mut Matches,
    ) -> bool {
        let span = node.span(hit);
        let Some(position) = self.view.location(node, span.0, hit.start()) else {
            out.status = DetectorStatus::Truncated;
            return true;
        };
        if pattern
            .ruby_arguments
            .as_ref()
            .is_some_and(|args| !args.contains(&span))
            || progress.seen.contains(&span)
        {
            return true;
        }
        if progress.hits == self.view.budget.max_hits_per_rule {
            out.status = DetectorStatus::Truncated;
            return false;
        }
        let fact = pattern.bound.hits.iter().find(|f| (f.start, f.end) == span);
        self.record(
            pattern,
            progress,
            out,
            span,
            position,
            Origin::Syntax {
                node,
                raw: hit.as_str(),
                fact,
            },
        );
        true
    }

    // Append each accepted span once. Keep evidence, occurrence and optional
    // observation in the same order regardless of the match origin.
    fn record(
        &self,
        pattern: &Pattern<'_>,
        progress: &mut RuleProgress,
        out: &mut Matches,
        span: Span,
        (line, column): (usize, usize),
        origin: Origin<'_>,
    ) {
        let view = &self.view;
        let rule = pattern.rule;
        let (raw, evidence) = match origin {
            Origin::Syntax { node, raw, fact } => {
                (raw, node.evidence(rule, view.language, raw, fact))
            }
            Origin::Bound(found) => {
                let raw = &view.text[span.0..span.1];
                (
                    raw,
                    candidate_evidence(
                        TreeSitterDetector.name(),
                        view.text,
                        view.language,
                        rule,
                        found,
                        raw,
                    ),
                )
            }
        };
        let detection = Detection {
            rule_id: rule.id.clone(),
            location: Location {
                file: self.file.clone(),
                line,
                column,
            },
            evidence,
        };
        let occurrence = match origin {
            Origin::Syntax { node, fact, .. } => self.occurrence(
                node,
                &detection,
                span,
                &pattern.bound,
                fact,
                &mut out.consulted,
            ),
            Origin::Bound(found) => found
                .occurrence(span, &detection, view.rules, view.language)
                .unwrap_or_else(|| {
                    SourceOccurrence::syntax(&detection, span, view.language, SourceKind::Unknown)
                }),
        };
        if self.observe {
            let draft = ObservationDraft::source_in_knowledge(
                &detection,
                ObservationMethod::AstPattern,
                raw,
                Some(span),
                view.rules,
            );
            match origin {
                Origin::Syntax { fact, .. } => {
                    let draft = draft
                        .with_algorithm_references(pattern.bound.references_at(span.0, span.1));
                    let draft = source_draft(view.rules, view.language, fact, draft);
                    out.observations.push(if is_new_language(view.language) {
                        draft.with_code_point_columns()
                    } else {
                        draft
                    });
                }
                Origin::Bound(found) => record_candidate(
                    view.rules,
                    view.text,
                    view.language,
                    &view.parsed.original_tree,
                    &mut out.observations,
                    found,
                    draft.with_algorithm_references(&found.algorithm_references),
                ),
            }
        }
        progress.seen.insert(span);
        progress.hits += 1;
        out.occurrences.push(occurrence);
        out.detections.push(detection);
    }

    fn occurrence(
        &self,
        candidate: &CandidateNode<'_>,
        detection: &Detection,
        (source_start, source_end): Span,
        bound: &RuleMatches<'_>,
        source_fact: Option<&SourceMatch>,
        alias_knowledge: &mut BTreeSet<String>,
    ) -> SourceOccurrence {
        let span = (source_start, source_end);
        let View {
            parsed,
            text,
            language,
            rules,
            ..
        } = &self.view;
        if let Some(context) = python_signature::occurrence(&self.python, detection, span, rules) {
            return context;
        }
        if let Some(context) = tls_context::occurrence(
            &parsed.tree,
            text,
            detection,
            span,
            rules,
            language,
            &self.tls,
        ) {
            return context;
        }
        if let Some((context, consulted)) = reference_context::java_call(
            &parsed.tree,
            text,
            detection,
            span,
            rules,
            language,
            &self.java,
        ) {
            alias_knowledge.extend(consulted);
            return context;
        }
        if let Some(context) = self
            .facts
            .reference_occurrence(span, detection, rules, language)
        {
            return context;
        }
        let fact = source_fact.or_else(|| {
            bound
                .hits
                .iter()
                .find(|f| f.callee_start == Some(source_start) && source_end <= f.end)
        });
        if let Some(context) = fact.and_then(|f| f.occurrence(span, detection, rules, language)) {
            return context;
        }
        SourceOccurrence::syntax(detection, span, language, candidate.source_kind())
    }

    fn source_matches(
        &self,
        pattern: &Pattern<'_>,
        progress: &mut RuleProgress,
        out: &mut Matches,
    ) {
        let view = &self.view;
        for found in pattern.bound.hits {
            if progress
                .seen
                .iter()
                .any(|&(start, end)| new_language_candidate(view.language, found, start, end))
            {
                continue;
            }
            if progress.hits >= view.budget.max_hits_per_rule
                || progress.examined >= view.budget.max_match_candidates
            {
                out.status = DetectorStatus::Truncated;
                break;
            }
            let Some(position) = view.source_position(found.start) else {
                out.status = DetectorStatus::Truncated;
                continue;
            };
            if !out.charge(found.budget_bytes()) {
                break;
            }
            progress.examined += 1;
            let span = (found.start, found.end);
            self.record(pattern, progress, out, span, position, Origin::Bound(found));
        }
    }

    fn finish(self, output: Matches, partial_causes: PartialCauses) -> DetectorOutcome {
        let Matches {
            detections,
            occurrences,
            observations,
            consulted,
            mut status,
            ..
        } = output;
        let View {
            positions,
            parsed,
            budget,
            text,
            language,
            ..
        } = self.view;
        let template_pending = parsed.template_pending;
        record_template_limit(template_pending, parsed.template_limited, &mut status);
        let outcome = DetectorOutcome::new(detections, status)
            .with_source_occurrences(occurrences)
            .with_knowledge_records(consulted)
            .with_observations(observations)
            .with_test_ranges(test_ranges(budget, text, language, &parsed.original_tree))
            .with_public_algorithm_ranges(self.facts.public_algorithm_ranges)
            .with_sensitive_ranges(self.facts.sensitive_ranges);
        if positions.as_ref().is_some_and(|p| !p.complete) {
            outcome.with_limit(
                "source_position_entries",
                budget.max_ast_nodes,
                positions.as_ref().map_or(0, |p| p.entries()),
            )
        } else if let Some((reason, limit, processed)) = self.tls.limit {
            outcome.with_limit(reason, limit, processed)
        } else if let Some((reason, limit, processed)) = self.facts.limit_reason {
            outcome.with_limit(reason, limit, processed)
        } else if status == DetectorStatus::Truncated {
            outcome.with_explanation("AST inspection limit: node, candidate, alias or retained-match work was bounded. Retained findings remain available; omitted findings are unknown. Inspect the remaining source separately.")
        } else if template_pending {
            outcome.with_explanation("Unrendered template: static source inspected; generated values and branches remain unknown.")
        } else if status == DetectorStatus::Partial {
            outcome.with_explanation(partial_causes.explanation())
        } else {
            outcome
        }
    }
}

impl CandidateNode<'_> {
    fn source_kind(&self) -> SourceKind {
        if self.kind.contains("comment") {
            SourceKind::Comment
        } else if self.kind.contains("string") {
            SourceKind::NameLiteral
        } else {
            SourceKind::Unknown
        }
    }

    fn span(&self, hit: regex::Match<'_>) -> Span {
        // A canonical alias is anchored to the original source, not the expanded name.
        if self.canonical.is_some() {
            return (self.byte_start, self.byte_start + self.text.len());
        }
        let raw = hit.as_str();
        let leading = raw.len() - raw.trim_start_matches(is_match_boundary).len();
        let start = self.byte_start + hit.start() + leading;
        (start, start + raw.trim_matches(is_match_boundary).len())
    }

    fn evidence(
        &self,
        rule: &Rule,
        language: &str,
        raw: &str,
        source_fact: Option<&SourceMatch>,
    ) -> Evidence {
        let mut metadata = BTreeMap::new();
        metadata.insert(
            "detector".to_string(),
            TreeSitterDetector.name().to_string(),
        );
        metadata.insert("language".to_string(), language.to_string());
        metadata.insert("node_kind".to_string(), self.kind.to_string());
        if rule.id == "PQC_STANDARD_REFERENCE" {
            let kind = if self.kind.contains("string") {
                "name_literal"
            } else if self.kind.contains("call") {
                "call_reference"
            } else {
                "symbol_reference"
            };
            metadata.insert("reference_kind".into(), kind.into());
        }
        if let Some(fact) = source_fact {
            metadata.insert("source_resolution".into(), fact.reason.into());
        }
        metadata.insert("scope".to_string(), rule.scope.clone());
        if self.canonical.is_some() {
            metadata.insert("resolution_method".into(), "static_import_binding".into());
        }

        Evidence {
            r#type: "tree_sitter_match".into(),
            r#match: mask_preview(if self.canonical.is_some() {
                self.text
            } else {
                raw
            }),
            snippet_preview: mask_preview(&clip_text(self.text.trim(), 240).0),
            metadata,
        }
    }
}

fn valid_import(node: tree_sitter::Node<'_>, text: &str) -> bool {
    let mut keys = HashSet::new();
    let mut cursor = node.walk();
    for object in node.named_children(&mut cursor) {
        let mut inner = object.walk();
        for pair in object.named_children(&mut inner) {
            let (Some(key), Some(value)) = (
                pair.child_by_field_name("key"),
                pair.child_by_field_name("value"),
            ) else {
                return false;
            };
            if value.kind() != "string"
                || !["property_identifier", "identifier", "string"].contains(&key.kind())
                || !keys.insert(text[key.byte_range()].trim_matches(['\'', '"']))
            {
                return false;
            }
        }
    }
    true
}

fn syntax_consistent(node: tree_sitter::Node<'_>, text: &str) -> bool {
    match node.kind() {
        "import_attribute" => valid_import(node, text),
        "jsx_element" => {
            let (Some(open), Some(close)) = (
                node.child_by_field_name("open_tag"),
                node.child_by_field_name("close_tag"),
            ) else {
                return true;
            };
            let name = |n: tree_sitter::Node<'_>| {
                n.child_by_field_name("name").map(|k| &text[k.byte_range()])
            };
            name(open) == name(close)
        }
        _ => true,
    }
}

struct Discovery<'a> {
    nodes: Vec<CandidateNode<'a>>,
    constructors: Vec<CandidateNode<'a>>,
    status: DetectorStatus,
}

impl<'a> Discovery<'a> {
    fn retain(
        &mut self,
        node: tree_sitter::Node<'_>,
        text: &'a str,
        constructor: bool,
        cap: usize,
        positions: Option<&positions::Positions>,
    ) -> bool {
        let Ok(raw) = node.utf8_text(text.as_bytes()) else {
            if self.status != DetectorStatus::Truncated {
                self.status = DetectorStatus::Partial;
            }
            return true;
        };
        if raw.trim().is_empty() {
            return true;
        }
        let target = if constructor {
            &mut self.constructors
        } else {
            &mut self.nodes
        };
        if target.len() >= cap {
            self.status = DetectorStatus::Truncated;
            // Constructor saturation must not displace ordinary matches.
            return constructor;
        }
        let byte_start = node.start_byte();
        let (line, column) = if let Some(p) = positions {
            let Some(pos) = p.at(byte_start) else {
                self.status = DetectorStatus::Truncated;
                return true;
            };
            pos
        } else {
            let point = node.start_position();
            (point.row + 1, point.column + 1)
        };
        target.push(CandidateNode {
            kind: node.kind(),
            text: raw,
            line,
            column,
            byte_start,
            canonical: None,
        });
        true
    }

    fn visit(
        &mut self,
        node: tree_sitter::Node<'_>,
        view: &View<'a>,
        types: &BTreeSet<&str>,
        ambiguous_cpp: bool,
    ) -> bool {
        let kind = node.kind();
        if ambiguous_cpp && !header::c_kind_known(kind) && self.status == DetectorStatus::Complete {
            // An error-free permissive parse does not resolve a header's language.
            self.status = DetectorStatus::Partial;
        }
        let constructor = view.is_parameter_constructor(node, types);
        if !constructor && !is_semantic_node_kind(kind) && !new_semantic_node(view.language, kind) {
            return true;
        }
        self.retain(
            node,
            view.text,
            constructor,
            view.budget.max_ast_candidates,
            view.positions.as_ref(),
        )
    }
}

// Charge children when scheduled. The last sibling is inspected first.
fn collect_candidate_nodes<'a>(
    view: &View<'a>,
    tree: &tree_sitter::Tree,
    types: &BTreeSet<&str>,
    ambiguous_cpp: bool,
) -> Discovery<'a> {
    let mut result = Discovery {
        nodes: vec![],
        constructors: vec![],
        status: DetectorStatus::Complete,
    };
    let mut stack = vec![tree.root_node()];
    let mut scheduled = 1;
    while let Some(node) = stack.pop() {
        if !syntax_consistent(node, view.text) {
            result.status = DetectorStatus::Partial;
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if scheduled >= view.budget.max_ast_nodes {
                result.status = DetectorStatus::Truncated;
                return result;
            }
            stack.push(child);
            scheduled += 1
        }
        if node.is_named() && !result.visit(node, view, types, ambiguous_cpp) {
            break;
        }
    }
    result
}
