mod candidates;
mod display_references;
mod header;
mod javascript_validation;
mod module_syntax;
mod positions;
mod python_signature;
mod reference_context;
mod source_api;
mod source_privacy;
mod syntax_compat;
mod test_scope;
mod tls_context;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use anyhow::Result;
use tree_sitter::{Language, Parser};

use crate::comment_filter::should_skip_comment_only_match_for_language;
use pqc_scan_core::model::mask_preview;
use pqc_scan_core::{
    Detection, Detector, DetectorOutcome, DetectorStatus, Evidence, Location, ScannableFile,
};
use pqc_scan_rules::{RuleKind, RuleSet};

#[derive(Debug, Default)]
pub struct TreeSitterDetector;

#[derive(Debug, Clone)]
struct CandidateNode<'a> {
    kind: &'static str,
    text: &'a str,
    line: usize,
    column: usize,
    byte_start: usize,
    canonical: Option<String>,
}

impl Detector for TreeSitterDetector {
    fn name(&self) -> &'static str {
        "tree_sitter_detector"
    }

    fn detect(&self, file: &ScannableFile, rules: &RuleSet) -> Result<Vec<Detection>> {
        Ok(self.detect_detailed(file, rules)?.into_detections())
    }

    fn detect_detailed(&self, file: &ScannableFile, rules: &RuleSet) -> Result<DetectorOutcome> {
        self.detect_in_repository(file, rules, None, false)
    }
    fn detect_in_repository(
        &self,
        file: &ScannableFile,
        rules: &RuleSet,
        repository: Option<&pqc_scan_core::RepositoryContext>,
        observe: bool,
    ) -> Result<DetectorOutcome> {
        self.inspect(
            file,
            rules,
            observe,
            crate::DetectorBudget::default(),
            repository,
        )
    }
    fn detect_observed(&self, file: &ScannableFile, rules: &RuleSet) -> Result<DetectorOutcome> {
        self.detect_in_repository(file, rules, None, true)
    }
}
impl TreeSitterDetector {
    fn inspect(
        &self,
        file: &ScannableFile,
        rules: &RuleSet,
        observe: bool,
        budget: crate::DetectorBudget,
        repository: Option<&pqc_scan_core::RepositoryContext>,
    ) -> Result<DetectorOutcome> {
        let mut references = crate::source_facts::SigningReferences::default();
        let outcome = if file.text.is_none() && requires_source_text(&file.path) {
            DetectorOutcome::new(Vec::new(), DetectorStatus::Partial)
                .with_explanation("Source text could not be decoded; syntax and cryptographic references remain uninspected.")
        } else if file.path.extension().is_some_and(|e| e == "h") {
            let typed = observe
                || file
                    .text
                    .as_deref()
                    .and_then(|text| resolve_language(&file.path, text))
                    .is_some_and(|(_, lang)| is_new_language(lang));
            header::inspect(file, rules, typed, budget, repository)?
        } else {
            candidates::detect_candidate(
                file,
                rules,
                observe,
                budget,
                repository,
                None,
                &mut references,
            )?
        };
        Ok(decorate_source_outcome(
            outcome, file, rules, budget, references,
        ))
    }
}

fn candidate_evidence(
    detector: &str,
    text: &str,
    language_name: &str,
    rule: &pqc_scan_rules::Rule,
    found: &crate::source_facts::SourceMatch,
    raw: &str,
) -> Evidence {
    Evidence {
        r#type: "tree_sitter_match".into(),
        r#match: found
            .safe_preview
            .clone()
            .unwrap_or_else(|| mask_preview(raw)),
        snippet_preview: found.safe_preview.clone().unwrap_or_else(|| {
            pqc_scan_core::model::snippet_around(text, found.start, found.end, 64)
        }),
        metadata: BTreeMap::from([
            ("detector".into(), detector.into()),
            ("language".into(), language_name.into()),
            ("node_kind".into(), "bounded_source_fact".into()),
            ("scope".into(), rule.scope.clone()),
            ("source_resolution".into(), found.reason.into()),
        ]),
    }
}

fn record_candidate(
    rules: &RuleSet,
    text: &str,
    language_name: &str,
    original_tree: &tree_sitter::Tree,
    observations: &mut Vec<pqc_scan_core::ObservationDraft>,
    found: &crate::source_facts::SourceMatch,
    draft: pqc_scan_core::ObservationDraft,
) {
    let draft = observation_draft(rules, language_name, found, draft);
    observations.push(if is_new_language(language_name) {
        let mut draft = draft.with_source_api_references(&found.algorithm_references);
        if let Some(name) = public_call_name(original_tree, text, found.start, found.end) {
            draft = draft.with_source_api_display_name(name);
        }
        let draft = constructor_draft(rules, found, draft);
        let draft = resolved_draft(found, draft);
        draft.with_code_point_columns()
    } else {
        draft
    });
}

fn constructor_draft(
    rules: &RuleSet,
    found: &crate::source_facts::SourceMatch,
    draft: pqc_scan_core::ObservationDraft,
) -> pqc_scan_core::ObservationDraft {
    if rules.shared_knowledge().is_some() {
        match found.safe_preview.as_deref() {
            Some(label) => draft.with_source_library_name(label),
            None => draft,
        }
    } else if let Some(reference) = found.source_library {
        draft.with_source_library_reference(reference)
    } else {
        draft
    }
}

fn new_language_candidate(
    language_name: &str,
    found: &crate::source_facts::SourceMatch,
    start: usize,
    end: usize,
) -> bool {
    if is_new_language(language_name) {
        (found.start, found.end) == (start, end)
    } else {
        found.start <= start && end <= found.end
    }
}

fn observation_draft(
    rules: &RuleSet,
    language_name: &str,
    found: &crate::source_facts::SourceMatch,
    draft: pqc_scan_core::ObservationDraft,
) -> pqc_scan_core::ObservationDraft {
    if rules.shared_knowledge().is_some()
        && matches!(
            language_name,
            "python" | "javascript" | "typescript" | "rust"
        )
        && found.source_api_typed
    {
        draft.with_source_api_references(&found.algorithm_references)
    } else {
        draft
    }
}

fn record_template_limit(
    template_pending: bool,
    template_limited: bool,
    status: &mut DetectorStatus,
) {
    if template_limited {
        *status = DetectorStatus::Truncated;
    } else if template_pending && *status != DetectorStatus::Truncated {
        *status = DetectorStatus::Partial;
    }
}

fn resolved_draft(
    found: &crate::source_facts::SourceMatch,
    draft: pqc_scan_core::ObservationDraft,
) -> pqc_scan_core::ObservationDraft {
    if let Some(reference) = &found.source_configuration {
        draft.with_source_configuration_reference(reference.clone())
    } else {
        draft
    }
}

fn source_draft(
    rules: &RuleSet,
    language_name: &str,
    source_fact: Option<&crate::source_facts::SourceMatch>,
    draft: pqc_scan_core::ObservationDraft,
) -> pqc_scan_core::ObservationDraft {
    if rules.shared_knowledge().is_some()
        && matches!(
            language_name,
            "python" | "javascript" | "typescript" | "rust"
        )
    {
        match source_fact.filter(|f| f.source_api_typed) {
            Some(f) => draft.with_source_api_references(&f.algorithm_references),
            None => draft,
        }
    } else {
        draft
    }
}

fn test_ranges(
    budget: crate::DetectorBudget,
    text: &str,
    language_name: &str,
    original_tree: &tree_sitter::Tree,
) -> Vec<std::ops::Range<usize>> {
    if language_name == "rust" {
        test_scope::rust_test_ranges(original_tree.root_node(), text, budget.max_ast_nodes)
    } else {
        Vec::new()
    }
}

fn decorate_source_outcome(
    outcome: DetectorOutcome,
    file: &ScannableFile,
    rules: &RuleSet,
    budget: crate::DetectorBudget,
    references: crate::source_facts::SigningReferences,
) -> DetectorOutcome {
    let mut consulted = outcome.knowledge_record_ids().clone();
    let ranges = match rules.shared_knowledge() {
        Some(kb) => source_privacy::ranges_with_knowledge(
            file,
            budget.max_ast_nodes,
            Some(kb),
            &mut consulted,
            if file
                .text
                .as_deref()
                .and_then(|text| resolve_language(&file.path, text))
                .is_some_and(|(_, language)| {
                    matches!(
                        language,
                        "python"
                            | "javascript"
                            | "typescript"
                            | "rust"
                            | "csharp"
                            | "php"
                            | "c"
                            | "cpp"
                            | "ruby"
                    )
                })
            {
                outcome.sensitive_ranges()
            } else {
                &[]
            },
        ),
        None => source_privacy::ranges(file, budget.max_ast_nodes),
    };
    let display_ranges = display_references::ranges_with_knowledge(
        file,
        budget.max_ast_nodes,
        rules.knowledge(),
        &mut consulted,
    );
    let outcome = outcome
        .with_knowledge_records(consulted)
        .with_display_ranges(display_ranges)
        .with_sensitive_ranges(ranges)
        .with_typed_source_references_only(source_privacy::typed_only(file, rules));
    references.for_snippets(outcome)
}

fn clip_text(input: &str, max_chars: usize) -> (String, bool) {
    if let Some((boundary, _)) = input.char_indices().nth(max_chars) {
        let mut out = input[..boundary].to_string();
        out.push_str("...");
        (out, true)
    } else {
        (input.to_string(), false)
    }
}

fn is_semantic_node_kind(kind: &str) -> bool {
    kind.ends_with("identifier")
        || kind.contains("string")
        || [
            "scope_resolution",
            "import_path",
            "selector_expression",
            "call_expression",
            "method_invocation",
            "call",
            "attribute",
        ]
        .contains(&kind)
}

fn is_new_language(language: &str) -> bool {
    matches!(language, "php" | "csharp" | "c" | "cpp")
}
fn new_semantic_node(language: &str, kind: &str) -> bool {
    match language {
        "php" => matches!(
            kind,
            "name"
                | "qualified_name"
                | "variable_name"
                | "function_call_expression"
                | "member_call_expression"
                | "scoped_call_expression"
                | "object_creation_expression"
        ),
        "csharp" => matches!(
            kind,
            "invocation_expression"
                | "member_access_expression"
                | "qualified_name"
                | "generic_name"
                | "object_creation_expression"
        ),
        "c" | "cpp" => matches!(kind, "field_expression" | "new_expression"),
        _ => false,
    }
}

fn scope_matches(scope: &str, language: &str) -> bool {
    let scope_lower = scope.to_ascii_lowercase();
    if scope_lower == "*" || scope_lower == "any" {
        return true;
    }

    for token in scope_lower
        .split(|c| [',', '|', ';', ' '].contains(&c))
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
    {
        if token == language {
            return true;
        }
        if language == "typescript" && token == "javascript" {
            return true;
        }
    }

    false
}

pub(crate) fn resolve_language(path: &Path, text: &str) -> Option<(Language, &'static str)> {
    if crate::source_kind::is_dockerfile(path, text) {
        return None;
    }
    if path.extension().is_some_and(|e| e == "C") {
        return Some((tree_sitter_cpp::LANGUAGE.into(), "cpp"));
    }
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let extension = if ext == "inc" {
        include_language(path, text)?
    } else {
        &ext
    };
    // Grammar variants for a single language share the rule scope.
    let grammars = [
        (&["php", "phtml"][..], tree_sitter_php::LANGUAGE_PHP, "php"),
        (&["cs"], tree_sitter_c_sharp::LANGUAGE, "csharp"),
        (&["c", "h"], tree_sitter_c::LANGUAGE, "c"),
        (
            &["cc", "cpp", "cxx", "hpp", "hh", "hxx"],
            tree_sitter_cpp::LANGUAGE,
            "cpp",
        ),
        (&["java"], tree_sitter_java::LANGUAGE, "java"),
        (&["go"], tree_sitter_go::LANGUAGE, "go"),
        (
            &["js", "mjs", "cjs", "jsx"],
            tree_sitter_javascript::LANGUAGE,
            "javascript",
        ),
        (
            &["ts"],
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
            "typescript",
        ),
        (&["tsx"], tree_sitter_typescript::LANGUAGE_TSX, "typescript"),
        (&["py"], tree_sitter_python::LANGUAGE, "python"),
        (&["rs"], tree_sitter_rust::LANGUAGE, "rust"),
        (&["rb"], tree_sitter_ruby::LANGUAGE, "ruby"),
    ];
    grammars
        .into_iter()
        .find(|(extensions, _, _)| extensions.contains(&extension))
        .map(|(_, grammar, name)| (grammar.into(), name))
}

// Only unambiguous extensions can establish missing-source coverage without bytes.
fn requires_source_text(path: &Path) -> bool {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("inc"))
    {
        return false;
    }
    resolve_language(path, "").is_some_and(|(_, name)| is_new_language(name))
}

fn include_language<'a>(path: &'a Path, text: &str) -> Option<&'a str> {
    if has_php_tag(text) {
        return Some("php");
    }
    let (_, extension) = path.file_stem()?.to_str()?.rsplit_once('.')?;
    ["cc", "cpp", "cxx", "c"]
        .contains(&extension)
        .then_some(extension)
}

fn has_php_tag(text: &str) -> bool {
    text.match_indices("<?").any(|(i, _)| {
        let rest = &text[i + 2..];
        rest.starts_with('=')
            || (rest.get(..3).is_some_and(|s| s.eq_ignore_ascii_case("php"))
                && rest
                    .get(3..)
                    .is_some_and(|s| s.is_empty() || s.starts_with(char::is_whitespace)))
    })
}

fn is_match_boundary(c: char) -> bool {
    c.is_whitespace() || matches!(c, '"' | '\'' | '`')
}

fn is_embedded_identifier_submatch(text: &str, start: usize, end: usize) -> bool {
    if start >= end || end > text.len() {
        return false;
    }

    let m = &text[start..end];
    if m.is_empty()
        || !m
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_'))
    {
        return false;
    }

    let prev = text[..start].chars().next_back();
    let next = text[end..].chars().next();

    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    prev.is_some_and(is_ident) || next.is_some_and(is_ident)
}

pub struct BoundedTreeSitterDetector(crate::DetectorBudget);
impl TreeSitterDetector {
    pub fn with_budget(budget: crate::DetectorBudget) -> BoundedTreeSitterDetector {
        BoundedTreeSitterDetector(budget)
    }
}
impl Detector for BoundedTreeSitterDetector {
    fn name(&self) -> &'static str {
        "tree_sitter_detector"
    }
    fn detect(&self, f: &ScannableFile, r: &RuleSet) -> Result<Vec<Detection>> {
        Ok(self.detect_detailed(f, r)?.into_detections())
    }
    fn detect_detailed(&self, f: &ScannableFile, r: &RuleSet) -> Result<DetectorOutcome> {
        TreeSitterDetector.inspect(f, r, false, self.0, None)
    }
    fn detect_observed(&self, f: &ScannableFile, r: &RuleSet) -> Result<DetectorOutcome> {
        TreeSitterDetector.inspect(f, r, true, self.0, None)
    }
}

pub(crate) struct ParsedSource {
    pub tree: tree_sitter::Tree,
    pub original_tree: tree_sitter::Tree,
    pub compatibility_limited: bool,
    pub template_pending: bool,
    pub template_limited: bool,
}

// Both AST rules and source-aware regex rules must use the same grammar view.
pub(crate) fn source_tree(
    text: &str,
    path: &Path,
    language: Language,
    language_name: &str,
    budget: crate::DetectorBudget,
) -> Result<ParsedSource> {
    let mut parser = Parser::new();
    parser
        .set_language(&language)
        .map_err(|_| anyhow::anyhow!("failed to initialize source parser"))?;

    let tree = parser
        .parse(text, None)
        .ok_or_else(|| anyhow::anyhow!("source parser produced no tree"))?;

    let original_tree = tree.clone();
    let template =
        (language_name == "javascript").then(|| crate::template_source::view(text, &original_tree));
    let parse_text = template.as_ref().and_then(template_text).unwrap_or(text);
    let tree = parse_source_tree(text, &mut parser, tree, parse_text)?;
    let (tree, compatibility_limited) = module_syntax::compatible_tree(
        &mut parser,
        parse_text,
        tree,
        language_name,
        budget.max_ast_match_bytes,
        is_javascript_module(path),
    )?;
    Ok(ParsedSource {
        tree,
        original_tree,
        compatibility_limited,
        template_pending: pending_template(path, language_name, &template),
        template_limited: template.as_ref().is_some_and(|v| v.limited),
    })
}

fn parse_source_tree(
    text: &str,
    parser: &mut Parser,
    tree: tree_sitter::Tree,
    parse_text: &str,
) -> std::result::Result<tree_sitter::Tree, anyhow::Error> {
    Ok(if parse_text != text {
        parser
            .parse(parse_text, None)
            .ok_or_else(|| anyhow::anyhow!("template parser produced no tree"))?
    } else {
        tree
    })
}

fn pending_template(
    path: &Path,
    language_name: &str,
    template: &Option<crate::template_source::View>,
) -> bool {
    template.as_ref().is_some_and(|v| v.found)
        || (language_name == "php"
            && path
                .file_name()
                .and_then(|p| p.to_str())
                .is_some_and(|p| p.ends_with(".blade.php")))
}

fn is_javascript_module(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("mjs"))
}

fn template_text(view: &crate::template_source::View) -> Option<&str> {
    if view.found {
        std::str::from_utf8(&view.bytes).ok()
    } else {
        None
    }
}

// Read only the exact accepted call's callee/type, never its arguments. Core
// independently restricts display to exact finite public API tokens.
fn public_call_name<'a>(
    tree: &tree_sitter::Tree,
    text: &'a str,
    start: usize,
    end: usize,
) -> Option<&'a str> {
    let node = tree.root_node().descendant_for_byte_range(start, end)?;
    if node.start_byte() != start
        || node.end_byte() != end
        || !matches!(
            node.kind(),
            "call_expression"
                | "invocation_expression"
                | "object_creation_expression"
                | "new_expression"
                | "function_call_expression"
                | "member_call_expression"
                | "nullsafe_member_call_expression"
                | "scoped_call_expression"
        )
    {
        return None;
    }
    let callee = node
        .child_by_field_name("function")
        .or_else(|| node.child_by_field_name("name"))
        .or_else(|| node.child_by_field_name("type"))?;
    if callee.end_byte() - callee.start_byte() > 256 {
        return None;
    }
    let raw = text.get(callee.byte_range())?;
    raw.rsplit(['.', ':', '\\', '>']).next()
}

#[cfg(test)]
mod tests {
    use super::is_embedded_identifier_submatch;

    #[test]
    fn rejects_substring_inside_identifier() {
        let text = "registerSAMLScriptMapper";
        let start = text
            .to_ascii_lowercase()
            .find("rsa")
            .expect("rsa should exist in text");
        let end = start + 3;
        assert!(is_embedded_identifier_submatch(text, start, end));
    }

    #[test]
    fn rejects_signature_inside_snake_case_identifier() {
        let text = "signature_required";
        let start = text.find("signature").expect("signature token");
        let end = start + "signature".len();
        assert!(is_embedded_identifier_submatch(text, start, end));
    }

    #[test]
    fn keeps_standalone_token_matches() {
        let text = "Signature.getInstance(\"SHA256withRSA\")";
        let start = text.find("Signature").expect("signature token");
        let end = start + "Signature".len();
        assert!(!is_embedded_identifier_submatch(text, start, end));
    }
}
