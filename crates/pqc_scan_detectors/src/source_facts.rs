//! Local source facts for the explicitly supported built-in reference rules.
//! Unrelated/custom patterns retain the generic matching path.
mod bindings;
mod c_family;
pub(crate) mod configuration;
mod context;
mod cross_file;
mod csharp;
pub(crate) mod graph;
mod javascript;
mod jwt;
pub(crate) use jwt::SigningReferences;
mod partial_causes;
mod php;
pub(crate) use javascript::{module_source, other_require_use};
pub(crate) use partial_causes::{PartialCause, PartialCauses};
pub(crate) use php::privacy_callees;
mod python;
mod ruby;
mod rust;
mod rust_tls;
#[cfg(test)]
mod selectors_tests;
use bindings::{handler, Handler, HandlerExt};
use context::Context;
use pqc_scan_core::{DetectorStatus, ScannableFile};
use pqc_scan_rules::{Rule, RuleSet};
use std::collections::HashMap;
use tree_sitter::Node;

/// Internal dispatch keys name finite parser capabilities. Actual rule IDs
/// remain data-owned and must pass RuleSet::source_binding before aliasing.
pub(super) struct SourceRules<'r> {
    full: &'r RuleSet,
    extra: Option<(&'r Rule, Handler)>,
}
impl<'r> SourceRules<'r> {
    fn get(&self, key: &str) -> Option<&'r Rule> {
        if let Some((rule, handler)) = self.extra {
            return (handler.id() == key).then_some(rule);
        }
        self.full.get(key).filter(|rule| {
            self.full
                .source_binding(rule)
                .is_some_and(|(handler, _)| handler.id() == key)
        })
    }
}
impl std::ops::Deref for SourceRules<'_> {
    type Target = RuleSet;
    fn deref(&self) -> &Self::Target {
        self.full
    }
}

#[derive(Clone, Debug)]
pub(crate) struct SourceMatch {
    pub start: usize,
    pub end: usize,
    pub reason: &'static str,
    pub algorithm_references: Vec<String>,
    pub(crate) source_api_typed: bool,
    pub(crate) safe_preview: Option<String>,
    pub(crate) source_library: Option<pqc_scan_core::observation::SourceLibraryReference>,
    pub(crate) source_configuration:
        Option<pqc_scan_core::observation::SourceConfigurationReference>,
    retained_prefix_bytes: usize,
    pub(crate) callee_start: Option<usize>,
    context_algorithms: Vec<String>,
    context_binding: Option<(String, pqc_scan_core::recommendation::context::SourceKind)>,
}
impl SourceMatch {
    pub(crate) fn occurrence(
        &self,
        span: (usize, usize),
        detection: &pqc_scan_core::Detection,
        rules: &RuleSet,
        language: &str,
    ) -> Option<pqc_scan_core::recommendation::context::SourceOccurrence> {
        use pqc_scan_core::recommendation::context::{SourceKind, SourceOccurrence};
        if let Some((key, kind)) = &self.context_binding {
            if !self.context_algorithms.is_empty() {
                if let Some(context) = SourceOccurrence::from_source_binding(
                    detection,
                    span,
                    language,
                    *kind,
                    &format!("{key}:api_call_reference"),
                    &self.context_algorithms,
                    rules,
                ) {
                    return Some(context);
                }
            }
            if let Some(context) = SourceOccurrence::from_source_binding(
                detection,
                span,
                language,
                *kind,
                key,
                if self.context_algorithms.is_empty() {
                    &self.algorithm_references
                } else {
                    &self.context_algorithms
                },
                rules,
            ) {
                return Some(context);
            }
        }
        let kind = if matches!(
            self.reason,
            "explicit_rust_pqc_import"
                | "explicit_rust_crate_symbol"
                | "include_reference_not_linked_or_enabled"
                | "implementation_definition_not_api_call"
        ) {
            SourceKind::Symbol
        } else {
            SourceKind::Unknown
        };
        SourceOccurrence::from_parser_algorithms(
            detection,
            span,
            language,
            kind,
            &self.algorithm_references,
            rules,
        )
    }
    pub fn budget_bytes(&self) -> usize {
        self.end - self.start + self.retained_prefix_bytes
    }
}
#[derive(Default)]
pub(crate) struct Facts {
    hits: HashMap<String, Vec<SourceMatch>>,
    knowledge: Option<std::sync::Arc<pqc_scan_knowledge::KnowledgeSnapshot>>,
    language: Option<String>,
    pub knowledge_record_ids: std::collections::BTreeSet<String>,
    pub truncated: bool,
    pub limit_reason: Option<(&'static str, usize, usize)>,
    partial_causes: PartialCauses,
    pub sensitive_ranges: Vec<std::ops::Range<usize>>,
    pub public_algorithm_ranges: Vec<(std::ops::Range<usize>, String)>,
    jwt_literal_arguments: Vec<std::ops::Range<usize>>,
    pub signing_references: SigningReferences,
    reference_contexts: Vec<(usize, usize, String, Vec<String>)>,
    remaining: MatchBudget,
}
#[derive(Default)]
struct MatchBudget {
    candidates: Option<usize>,
    bytes: Option<usize>,
}
impl MatchBudget {
    // Charge bytes first, including the final attempt when the candidate cap is exhausted.
    fn charge(&mut self, bytes: usize) -> bool {
        if let Some(left) = &mut self.bytes {
            if bytes > *left {
                return false;
            }
            *left -= bytes;
        }
        if let Some(left) = &mut self.candidates {
            if *left == 0 {
                return false;
            }
            *left -= 1;
        }
        true
    }
    fn available(&self, mut budget: crate::DetectorBudget) -> Option<crate::DetectorBudget> {
        if self.candidates == Some(0) || self.bytes == Some(0) {
            return None;
        }
        budget.max_ast_candidates = self.candidates.unwrap_or(budget.max_ast_candidates);
        budget.max_ast_match_bytes = self.bytes.unwrap_or(budget.max_ast_match_bytes);
        Some(budget)
    }
}
impl Facts {
    /// Enrich only an existing accepted detection; never creates a hit or
    /// observation. Call identity is proved by the bounded language parser.
    pub(crate) fn reference_occurrence(
        &self,
        span: (usize, usize),
        detection: &pqc_scan_core::Detection,
        rules: &RuleSet,
        language: &str,
    ) -> Option<pqc_scan_core::recommendation::context::SourceOccurrence> {
        let matches: Vec<_> = self
            .reference_contexts
            .iter()
            .filter(|(start, end, _, _)| *start <= span.0 && span.1 <= *end)
            .collect();
        if matches.len() != 1 {
            return None;
        }
        let (_, _, api, algorithms) = matches[0];
        pqc_scan_core::recommendation::context::SourceOccurrence::from_source_binding(
            detection,
            span,
            language,
            pqc_scan_core::recommendation::context::SourceKind::ApiCall,
            &format!("rule:{}:{api}", detection.rule_id),
            algorithms,
            rules,
        )
    }
    fn bind_context(
        &mut self,
        id: &str,
        start: usize,
        key: String,
        kind: pqc_scan_core::recommendation::context::SourceKind,
    ) {
        if let Some(hit) = self
            .hits
            .get_mut(id)
            .and_then(|v| v.last_mut())
            .filter(|hit| hit.start == start)
        {
            hit.context_binding = Some((key, kind));
        }
    }
    pub fn mark_partial(&mut self, cause: PartialCause) {
        self.partial_causes.insert(cause);
    }
    pub fn is_partial(&self) -> bool {
        !self.partial_causes.is_empty()
    }
    pub fn partial_causes(&self) -> PartialCauses {
        self.partial_causes
    }
    fn extend_partial_causes(&mut self, causes: PartialCauses) {
        self.partial_causes.extend(causes);
    }
    fn push(&mut self, id: &'static str, start: usize, end: usize, reason: &'static str) {
        if !self.remaining.charge(end.saturating_sub(start)) {
            self.truncated = true;
            return;
        }
        let hits = self.hits.entry(id.to_owned()).or_default();
        if start < end {
            hits.push(SourceMatch {
                start,
                end,
                reason,
                algorithm_references: vec![],
                source_api_typed: false,
                safe_preview: None,
                source_library: None,
                source_configuration: None,
                retained_prefix_bytes: 0,
                context_binding: None,
                context_algorithms: Vec::new(),
                callee_start: None,
            });
        }
    }
    fn source_api(
        &mut self,
        id: &'static str,
        node: Node<'_>,
        reason: &'static str,
        names: &[&str],
        label: &str,
    ) {
        if let Some(arguments) = node.child_by_field_name("arguments") {
            self.sensitive_ranges.push(arguments.byte_range());
        }
        self.source_api_range(id, node.start_byte()..node.end_byte(), reason, names, label);
    }
    fn source_api_range(
        &mut self,
        id: &'static str,
        span: std::ops::Range<usize>,
        reason: &'static str,
        names: &[&str],
        label: &str,
    ) {
        if names.len() > 16 {
            self.truncated = true;
            self.limit_reason = Some(("source_algorithm_references", 16, 16));
        }
        let before = self.hits.get(id).map_or(0, Vec::len);
        self.push(id, span.start, span.end, reason);
        if let Some(hit) = self.hits.get_mut(id).and_then(|hits| hits.get_mut(before)) {
            hit.source_api_typed = true;
            hit.algorithm_references = names
                .iter()
                .take(16)
                .filter(|n| match &self.knowledge {
                    Some(kb) => {
                        pqc_scan_core::observation::AlgorithmSpec::source_api_with_knowledge_for_language(
                            n,
                            &Default::default(),
                            kb,
                            self.language.as_deref(),
                        )
                        .is_some()
                    }
                    None => pqc_scan_core::observation::AlgorithmSpec::source_api(
                        n,
                        &Default::default(),
                    )
                    .is_some(),
                })
                .map(|s| (*s).to_owned())
                .collect();
            hit.source_library = if self.knowledge.is_none() {
                pqc_scan_core::observation::SourceLibraryReference::from_label(label)
            } else {
                None
            };
            hit.safe_preview = Some(if hit.algorithm_references.is_empty() {
                label.into()
            } else {
                format!("{label}: {}", hit.algorithm_references.join(", "))
            });
        }
    }
    fn node(&mut self, id: &'static str, node: Node<'_>, reason: &'static str) {
        self.push(id, node.start_byte(), node.end_byte(), reason);
    }
    fn reference(&mut self, id: &'static str, node: Node<'_>, start: usize, reason: &'static str) {
        let next = self.hits.get(id).map_or(0, Vec::len);
        self.node(id, node, reason);
        if let Some(hit) = self.hits.get_mut(id).and_then(|hits| hits.get_mut(next)) {
            // Preserve the original statement's budget cost. A location repair
            // must not let more candidates through a caller's existing cap.
            hit.retained_prefix_bytes = start - hit.start;
            hit.start = start;
        }
    }
    fn callee(&mut self, id: &'static str, node: Node<'_>, reason: &'static str) {
        if let Some(function) = node.child_by_field_name("function") {
            self.push(id, node.start_byte(), function.end_byte(), reason);
        }
    }
    fn call_with_algorithm(
        &mut self,
        id: &'static str,
        node: Node<'_>,
        reason: &'static str,
        algorithm: Option<&str>,
        argument_index: usize,
    ) {
        let before = self.hits.get(id).map_or(0, Vec::len);
        let Some(function) = node.child_by_field_name("function") else {
            return;
        };
        let end = node
            .child_by_field_name("arguments")
            .and_then(|args| context::children(args).get(argument_index).copied())
            .map_or(function.end_byte(), |arg| arg.end_byte());
        self.push(id, node.start_byte(), end, reason);
        if let Some(hit) = self.hits.get_mut(id).and_then(|h| h.get_mut(before)) {
            hit.source_api_typed = true;
            hit.callee_start = Some(
                function
                    .child_by_field_name("property")
                    .unwrap_or(function)
                    .start_byte(),
            );
            if let Some(algorithm) = algorithm {
                hit.algorithm_references.push(algorithm.into());
            }
            if argument_index != 0 {
                hit.safe_preview = Some(if let Some(algorithm) = algorithm {
                    format!("Node.js crypto API reference: {algorithm}")
                } else {
                    "Node.js crypto API reference".into()
                });
            }
        }
        if let Some(arguments) = node.child_by_field_name("arguments") {
            self.sensitive_ranges.push(arguments.byte_range());
        }
    }
    pub(crate) fn for_rule(&self, rule: &Rule, rules: &RuleSet) -> RuleMatches<'_> {
        let handler = handler(rule, rules);
        let hits = handler
            .and_then(|_| self.hits.get(rule.id.as_str()))
            .map_or(&[][..], Vec::as_slice);
        RuleMatches {
            hits,
            replaces_generic: handler.is_some_and(Handler::replaces_generic),
            ruby_pqc: handler == Some(Handler::RubyPqc),
        }
    }

    pub fn status(&self) -> DetectorStatus {
        if self.truncated {
            DetectorStatus::Truncated
        } else if self.is_partial() {
            DetectorStatus::Partial
        } else {
            DetectorStatus::Complete
        }
    }
}

// One immutable binding per rule and pass. A matching ID alone must
// never make facts from another rule definition visible to a detector.
pub(crate) struct RuleMatches<'a> {
    pub hits: &'a [SourceMatch],
    pub replaces_generic: bool,
    pub ruby_pqc: bool,
}
impl RuleMatches<'_> {
    pub fn references_at(&self, start: usize, end: usize) -> &[String] {
        let hits = self.hits;
        hits.binary_search_by_key(&start, |h| h.start)
            .ok()
            .and_then(|i| hits.get(i))
            .filter(|h| h.end == end)
            .map_or(&[], |h| h.algorithm_references.as_slice())
    }
}
pub(crate) fn builtin(rule: &Rule, rules: &RuleSet) -> bool {
    handler(rule, rules).is_some()
}

// Require the complete canonical request prefix: an embedded quote or an
// algorithm-name prefix must not turn an unrelated value into a selected API.
fn exact_match(pattern: &regex::Regex, target: &str) -> bool {
    pattern
        .find(target)
        .is_some_and(|m| m.start() == 0 && m.end() == target.len())
}
pub(crate) fn inspect(
    root: Node<'_>,
    text: &str,
    language: &str,
    rules: &RuleSet,
    budget: crate::DetectorBudget,
) -> Facts {
    inspect_in_repository(root, text, language, rules, budget, None, None)
}
pub(crate) fn inspect_in_repository(
    root: Node<'_>,
    text: &str,
    language: &str,
    rules: &RuleSet,
    budget: crate::DetectorBudget,
    file: Option<&std::path::Path>,
    repository: Option<&pqc_scan_core::RepositoryContext>,
) -> Facts {
    let mut facts = inspect_source_view(
        root,
        text,
        language,
        &SourceRules {
            full: rules,
            extra: None,
        },
        budget,
        file,
        repository,
    );
    // Preserve the single-pass path for the existing registrations. Additional
    // admitted IDs reuse the same parsed tree and the existing finite adapter.
    for rule in rules.all() {
        let Some((handler, binding)) = rules.source_binding(rule) else {
            continue;
        };
        if rule.id == handler.id() || !handler.handles(language) {
            continue;
        }
        facts.knowledge_record_ids.insert(binding.id.clone());
        let Some(remaining) = facts.remaining.available(budget) else {
            facts.truncated = true;
            break;
        };
        let mut added = inspect_source_view(
            root,
            text,
            language,
            &SourceRules {
                full: rules,
                extra: Some((rule, handler)),
            },
            remaining,
            file,
            repository,
        );
        if let Some(hits) = added.hits.remove(handler.id()) {
            facts.hits.entry(rule.id.clone()).or_default().extend(hits);
        }
        facts
            .knowledge_record_ids
            .extend(added.knowledge_record_ids);
        facts.partial_causes.extend(added.partial_causes);
        facts.sensitive_ranges.extend(added.sensitive_ranges);
        facts
            .jwt_literal_arguments
            .extend(added.jwt_literal_arguments);
        facts
            .public_algorithm_ranges
            .extend(added.public_algorithm_ranges);
        facts.truncated |= added.truncated;
        facts.limit_reason = facts.limit_reason.or(added.limit_reason);
        facts.remaining = added.remaining;
    }
    if facts.truncated || facts.is_partial() {
        facts
            .sensitive_ranges
            .extend(facts.jwt_literal_arguments.iter().cloned());
    }
    facts
}

fn inspect_source_view(
    root: Node<'_>,
    text: &str,
    language: &str,
    rules: &SourceRules<'_>,
    budget: crate::DetectorBudget,
    file: Option<&std::path::Path>,
    repository: Option<&pqc_scan_core::RepositoryContext>,
) -> Facts {
    let mut facts = Facts {
        knowledge: rules.shared_knowledge().cloned(),
        language: Some(language.into()),
        remaining: MatchBudget {
            candidates: Some(budget.max_ast_candidates),
            bytes: Some(budget.max_ast_match_bytes),
        },
        ..Facts::default()
    };
    if root.has_error() {
        facts.mark_partial(PartialCause::ParserRecovery);
    }
    if !Handler::ALL
        .into_iter()
        .filter(|h| h.handles(language))
        .any(|h| rules.get(h.id()).is_some_and(|r| builtin(r, rules)))
    {
        return facts;
    }
    let mut context = Context::new(root, text, language, budget);
    context.knowledge = rules.shared_knowledge().cloned();
    record_handler_bindings(language, rules, &mut facts);
    if context.truncated.get() {
        facts.truncated = true;
        facts.limit_reason = context.limit_reason.get();
        return facts;
    }
    match language {
        "javascript" | "typescript" => {
            javascript::inspect(&mut context, &mut facts, rules);
            if rules
                .get("TS_NODE_JOSE_USAGE")
                .is_some_and(|r| builtin(r, rules))
            {
                jwt::inspect(&context, &mut facts);
                if let (Some(file), Some(repository)) = (file, repository) {
                    cross_file::inspect(&context, &mut facts, file, repository);
                }
            }
        }
        "python" => python::inspect(&mut context, &mut facts, rules),
        "php" => php::inspect(&context, &mut facts, rules),
        "csharp" => csharp::inspect(&context, &mut facts, rules),
        "c" | "cpp" => c_family::inspect(&context, &mut facts, rules, file),
        "rust" => {
            rust::inspect(
                &mut context,
                &mut facts,
                rules.get("PQC_RUST_API").is_some_and(|r| builtin(r, rules)),
            );
            if rules
                .get("API_RUST_OPENSSL_TLS")
                .is_some_and(|r| builtin(r, rules))
            {
                rust_tls::inspect(&mut context, &mut facts);
            }
        }
        "ruby" => {
            ruby::inspect(&context, &mut facts);
            ruby::inspect_pqc(&context, &mut facts, rules);
        }
        "java" => {
            if let Some(rule) = rules.get("PQC_JAVA_API").filter(|r| builtin(r, rules)) {
                for node in &context.nodes {
                    if !matches!(node.kind(), "method_invocation" | "ERROR") {
                        continue;
                    }
                    let raw = context.bounded_source(*node);
                    for (examined, hit) in
                        rule.compiled_pattern().unwrap().find_iter(raw).enumerate()
                    {
                        if examined >= budget.max_match_candidates {
                            facts.truncated = true;
                            break;
                        }
                        let start = node.start_byte() + hit.start();
                        let embedded = preceded_by_identifier_char(text, start);
                        if context.code_at(start) && !embedded {
                            facts.push(
                                "PQC_JAVA_API",
                                start,
                                node.start_byte() + hit.end(),
                                match_reason(node),
                            );
                        }
                    }
                }
            }
        }
        _ => {}
    }
    facts
        .knowledge_record_ids
        .extend(context.knowledge_record_ids.borrow().iter().cloned());
    facts.truncated |= context.truncated.get();
    facts.limit_reason = facts.limit_reason.or(context.limit_reason.get());
    for (id, matches) in &mut facts.hits {
        inspect_builtin_pattern(text, language, rules, id, matches);
    }
    facts
}

fn inspect_builtin_pattern(
    text: &str,
    language: &str,
    rules: &SourceRules<'_>,
    id: &str,
    matches: &mut Vec<SourceMatch>,
) {
    if let Some(pattern) = rules
        .get(id)
        .filter(|r| builtin(r, rules))
        .and_then(|r| r.compiled_pattern())
        .filter(|_| !matches!(language, "php" | "csharp" | "c" | "cpp"))
    {
        for hit in matches.iter_mut() {
            if let Some(original) = pattern
                .find(&text[hit.start..hit.end])
                .filter(|m| m.start() == 0)
            {
                hit.end = hit.start + original.end();
            }
        }
    }
    matches.sort_by_key(|m| (m.start, m.end));
    deduplicate_matches(language, matches);
}

fn match_reason(node: &Node<'_>) -> &'static str {
    if node.kind() == "ERROR" {
        "bounded_syntax_recovery"
    } else {
        "explicit_api_request"
    }
}

fn record_handler_bindings(language: &str, rules: &SourceRules<'_>, facts: &mut Facts) {
    for h in Handler::ALL.into_iter().filter(|h| h.handles(language)) {
        if let Some((_, record)) = rules.get(h.id()).and_then(|r| rules.source_binding(r)) {
            facts.knowledge_record_ids.insert(record.id.clone());
        }
    }
}

fn preceded_by_identifier_char(text: &str, start: usize) -> bool {
    text[..start]
        .chars()
        .next_back()
        .is_some_and(|c| c.is_alphanumeric() || c == '_')
}

fn deduplicate_matches(language: &str, matches: &mut Vec<SourceMatch>) {
    if matches!(language, "php" | "csharp" | "c" | "cpp") {
        matches.dedup_by_key(|m| (m.start, m.end));
    } else {
        matches.dedup_by_key(|m| m.start);
    }
}
pub(crate) fn for_regex(
    file: &ScannableFile,
    rules: &RuleSet,
    budget: crate::DetectorBudget,
) -> Option<Facts> {
    if !rules.all().iter().any(|rule| {
        rules
            .source_binding(rule)
            .is_some_and(|(handler, _)| handler == Handler::NodeRsaSign)
    }) {
        return None;
    }
    let (language, name) =
        crate::tree_sitter_detector::resolve_language(&file.path, file.text.as_deref()?)?;
    if !matches!(name, "javascript" | "typescript") {
        return None;
    }
    let text = file.text.as_deref()?;
    let Ok(parsed) =
        crate::tree_sitter_detector::source_tree(text, &file.path, language, name, budget)
    else {
        return Some(Facts {
            partial_causes: PartialCauses::from(PartialCause::OtherSourceUncertainty),
            ..Facts::default()
        });
    };
    let mut facts = inspect(parsed.tree.root_node(), text, name, rules, budget);
    facts.truncated |= parsed.compatibility_limited || parsed.template_limited;
    if parsed.template_pending {
        facts.mark_partial(PartialCause::OtherSourceUncertainty);
    }
    Some(facts)
}

#[test]
fn match_budget_never_refunds_bytes_when_candidates_run_out() {
    let mut budget = MatchBudget {
        candidates: Some(1),
        bytes: Some(4),
    };
    assert!(!budget.charge(5));
    assert_eq!(budget.candidates, Some(1));
    assert!(budget.charge(3));
    assert!(!budget.charge(1));
    assert_eq!(budget.bytes, Some(0));
    assert_eq!(budget.candidates, Some(0));
}

#[test]
fn bound_hits_require_matching_rule_semantics() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules/default");
    let rules = RuleSet::load_from_dir(&root).unwrap();
    for (kind, replace, ruby) in [
        (Handler::RubyPqc, false, true),
        (Handler::RubyCipher, true, false),
    ] {
        let rule = rules.get(kind.id()).unwrap();
        let mut facts = Facts::default();
        facts.push(kind.id(), 3, 8, "fixture");
        facts.hits.get_mut(kind.id()).unwrap()[0]
            .algorithm_references
            .push("example".into());
        let bound = facts.for_rule(rule, &rules);
        assert_eq!(bound.references_at(3, 8), ["example"]);
        assert!(bound.references_at(3, 7).is_empty());
        assert_eq!((bound.replaces_generic, bound.ruby_pqc), (replace, ruby));
        let mut altered = rule.clone();
        altered.pattern.push('x');
        let other = facts.for_rule(&altered, &rules);
        assert!(other.hits.is_empty() && other.references_at(3, 8).is_empty());
        assert!(!other.replaces_generic && !other.ruby_pqc);
    }
}
