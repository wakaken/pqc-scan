//! Bounded native TLS configuration context; no runtime inference.
use pqc_scan_core::{
    recommendation::context::{SourceKind, SourceOccurrence},
    Detection,
};
use pqc_scan_rules::RuleSet;
use std::collections::BTreeMap;
use tree_sitter::{Node, Tree};

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}
fn nodes(root: Node<'_>) -> Option<Vec<Node<'_>>> {
    let mut pending = vec![root];
    let mut found = Vec::new();
    while let Some(node) = pending.pop() {
        if found.len() >= 100_000 {
            return None;
        }
        found.push(node);
        pending.extend(node.named_children(&mut node.walk()));
    }
    Some(found)
}
fn raw<'a>(node: Node<'_>, text: &'a str) -> Option<&'a str> {
    text.get(node.byte_range())
}
fn syntax_equal(node: Node<'_>, text: &str, expected: &str) -> bool {
    let mut pending = vec![node];
    let mut expected = expected.as_bytes();
    while let Some(node) = pending.pop() {
        if node.kind().contains("comment") {
            continue;
        }
        if node.child_count() == 0 {
            let Some(value) = raw(node, text) else {
                return false;
            };
            let word = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
            let length = if expected.first().is_some_and(word) {
                expected.iter().take_while(|c| word(c)).count()
            } else if expected.starts_with(b"::") || expected.starts_with(b"..") {
                2
            } else {
                usize::from(!expected.is_empty())
            };
            if value.as_bytes() != &expected[..length] {
                return false;
            }
            expected = &expected[length..];
        } else {
            pending.extend(
                (0..node.child_count())
                    .rev()
                    .filter_map(|i| node.child(u32::try_from(i).ok()?)),
            );
        }
    }
    expected.is_empty()
}
fn ancestor<'a>(mut node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    while node.kind() != kind {
        node = node.parent()?;
    }
    Some(node)
}
fn unshadowed(all: &[Node<'_>], text: &str, name: &str, language: &str) -> bool {
    all.iter()
        .filter(|n| raw(**n, text) == Some(name))
        .all(|n| {
            let Some(p) = n.parent() else { return false };
            if language == "go" {
                n.kind() == "package_identifier"
                    || p.kind() == "selector_expression"
                        && p.child_by_field_name("operand")
                            .is_some_and(|v| v.id() == n.id())
            } else {
                p.kind() == "token_tree"
                    || matches!(p.kind(), "scoped_identifier" | "scoped_use_list")
                        && p.child_by_field_name("path")
                            .is_some_and(|v| v.id() == n.id())
            }
        })
}

struct Function<'a> {
    identifiers: BTreeMap<String, Vec<Node<'a>>>,
    statements: BTreeMap<String, Vec<Node<'a>>>,
}
pub(super) struct Prepared<'a> {
    ready: bool,
    pub(super) limit: Option<(&'static str, usize, usize)>,
    rustls_groups: Vec<(usize, usize)>,
    go_groups: Vec<(usize, usize)>,
    functions: BTreeMap<usize, Function<'a>>,
}
pub(super) struct GroupScope<'a> {
    ranges: &'a [(usize, usize)],
    pub(super) record: &'static str,
    binding: &'static str,
}
impl GroupScope<'_> {
    pub(super) fn contains(&self, start: usize, end: usize) -> bool {
        let index = self.ranges.partition_point(|&(a, _)| a <= start);
        index
            .checked_sub(1)
            .is_some_and(|i| end <= self.ranges[i].1)
    }
}
impl Prepared<'_> {
    pub(super) fn group_scope(&self, language: &str, id: &str) -> Option<GroupScope<'_>> {
        match (language, id) {
            ("go", "TS_GO_CLASSICAL_GROUP_REFERENCE") => Some(GroupScope {
                ranges: &self.go_groups,
                record: "det:rule-go-classical-group-reference",
                binding: "rule:TS_GO_CLASSICAL_GROUP_REFERENCE:tls.CurveID",
            }),
            ("rust", "TS_RUSTLS_CLASSICAL_GROUP_REFERENCE") => Some(GroupScope {
                ranges: &self.rustls_groups,
                record: "det:rule-rustls-classical-group-reference",
                binding: "rule:TS_RUSTLS_CLASSICAL_GROUP_REFERENCE:rustls.aws_lc_rs.kx_groups",
            }),
            _ => None,
        }
    }
}

pub(super) fn prepare<'a>(
    tree: &'a Tree,
    text: &str,
    language: &str,
    rules: &RuleSet,
) -> Prepared<'a> {
    let mut prepared = Prepared {
        ready: false,
        limit: None,
        rustls_groups: Vec::new(),
        go_groups: Vec::new(),
        functions: BTreeMap::new(),
    };
    let native_go_groups = native_go_groups(language, rules);
    let native_groups = native_groups(language, rules, native_go_groups);
    inspect_groups(text, &mut prepared, native_groups);
    if !["go", "rust"].contains(&language)
        || text.len() > 512 * 1024
        || tree.root_node().has_error()
    {
        return prepared;
    }
    let api = api_name(language);
    if rules
        .knowledge()
        .detection(
            "lookup.v1",
            &format!("source.remediation.rule:TS_TLS_RSA_CIPHER_LITERAL:{api}"),
        )
        .is_none()
        && !native_groups
    {
        return prepared;
    }
    let Some(all) = nodes(tree.root_node()) else {
        if native_groups {
            prepared.limit = Some(("tls_group_context_nodes", 100_000, 100_000));
        }
        return prepared;
    };
    if language == "rust" {
        prepared.rustls_groups = rustls_struct_groups(&all, text).unwrap_or_default();
    }
    let ready = if language == "go" {
        collect_imports(text, &all)
    } else {
        unshadowed_rustls(text, &all)
    };
    prepare_language(text, language, &mut prepared, all, ready);
    if !ready {
        return prepared;
    }
    // Only direct top-level function bodies qualify. These disjoint bodies are
    // indexed once; repeated findings never rebuild or rescan the full AST.
    for function in tree
        .root_node()
        .named_children(&mut tree.root_node().walk())
    {
        if !matches!(function.kind(), "function_declaration" | "function_item") {
            continue;
        }
        let Some(body) = function.child_by_field_name("body") else {
            continue;
        };
        let Some(local) = nodes(body) else {
            return prepared;
        };
        let mut identifiers: BTreeMap<String, Vec<Node<'a>>> = BTreeMap::new();
        for node in local {
            if node.kind() == "identifier" {
                if let Some(name) = raw(node, text) {
                    identifiers.entry(name.into()).or_default().push(node);
                }
            }
        }
        let mut statements: BTreeMap<String, Vec<Node<'a>>> = BTreeMap::new();
        for node in body.named_children(&mut body.walk()) {
            if let Some(value) = raw(node, text) {
                statements.entry(compact(value)).or_default().push(node);
            }
        }
        prepared.functions.insert(
            body.id(),
            Function {
                identifiers,
                statements,
            },
        );
    }
    prepared.ready = true;
    prepared
}

fn collect_imports(text: &str, all: &Vec<Node<'_>>) -> bool {
    let imports: Vec<_> = all
        .iter()
        .filter(|n| n.kind() == "import_spec")
        .filter_map(|n| raw(*n, text))
        .map(compact)
        .collect();
    unshadowed(all, text, "tls", "go")
        && imports
            .iter()
            .filter(|s| s.as_str() == "\"crypto/tls\"")
            .count()
            == 1
        && !imports.iter().any(|s| {
            s.starts_with('.')
                || s.starts_with("tls\"")
                || s.ends_with("/tls\"") && s != "\"crypto/tls\""
        })
}

fn unshadowed_rustls(text: &str, all: &Vec<Node<'_>>) -> bool {
    unshadowed(all, text, "rustls", "rust")
        && unshadowed(all, text, "std", "rust")
        && !all.iter().any(|n| {
            matches!(n.kind(), "attribute_item" | "inner_attribute_item")
                || n.kind() == "use_declaration" && raw(*n, text).is_some_and(|v| v.contains('*'))
                || n.kind() == "macro_invocation"
                    && n.child_by_field_name("macro").and_then(|m| raw(m, text)) != Some("std::vec")
        })
}

fn api_name(language: &str) -> &'static str {
    if language == "go" {
        "tls.Config.CurvePreferences"
    } else {
        "rustls.aws_lc_rs.kx_groups"
    }
}

fn inspect_groups(text: &str, prepared: &mut Prepared<'_>, native_groups: bool) {
    if native_groups && text.len() > 512 * 1024 {
        prepared.limit = Some(("tls_group_context_bytes", 512 * 1024, text.len()));
    }
}

fn native_go_groups(language: &str, rules: &RuleSet) -> bool {
    language == "go"
        && rules
            .get("TS_GO_CLASSICAL_GROUP_REFERENCE")
            .and_then(|r| rules.detection_binding(r))
            .is_some_and(|r| r.id == "det:rule-go-classical-group-reference")
}

fn native_groups(language: &str, rules: &RuleSet, native_go_groups: bool) -> bool {
    native_go_groups
        || language == "rust"
            && rules
                .get("TS_RUSTLS_CLASSICAL_GROUP_REFERENCE")
                .and_then(|r| rules.detection_binding(r))
                .is_some_and(|r| r.id == "det:rule-rustls-classical-group-reference")
}

fn prepare_language(
    text: &str,
    language: &str,
    prepared: &mut Prepared<'_>,
    all: Vec<Node<'_>>,
    ready: bool,
) {
    if ready && language == "go" {
        for &node in all.iter().filter(|n| n.kind() == "composite_literal") {
            if syntax_equal(node, text, "[]tls.CurveID{tls.X25519}")
                || syntax_equal(node, text, "[]tls.CurveID{tls.X25519,}")
            {
                prepared
                    .go_groups
                    .push((node.start_byte(), node.end_byte()));
            }
        }
        prepared.go_groups.sort_unstable();
    }
}

pub(super) fn occurrence(
    tree: &Tree,
    text: &str,
    d: &Detection,
    span: (usize, usize),
    rules: &RuleSet,
    language: &str,
    prepared: &Prepared<'_>,
) -> Option<SourceOccurrence> {
    if let Some(scope) = prepared.group_scope(language, &d.rule_id) {
        return scope
            .contains(span.0, span.1)
            .then(|| {
                SourceOccurrence::from_source_binding(
                    d,
                    span,
                    language,
                    SourceKind::ApiCall,
                    scope.binding,
                    &["X25519".into()],
                    rules,
                )
            })
            .flatten();
    }
    if !prepared.ready || d.rule_id != "TS_TLS_RSA_CIPHER_LITERAL" {
        return None;
    }
    let hit = tree.root_node().descendant_for_byte_range(span.0, span.1)?;
    let api = if language == "go" {
        let mut literal = hit;
        loop {
            if literal.kind() == "composite_literal"
                && literal
                    .child_by_field_name("type")
                    .and_then(|n| raw(n, text))
                    .is_some_and(|s| compact(s) == "tls.Config")
            {
                break;
            }
            literal = literal.parent()?;
        }
        let body = literal.child_by_field_name("body")?;
        let elements: Vec<_> = body.named_children(&mut body.walk()).collect();
        let field_count = |name: &str| {
            elements
                .iter()
                .filter(|node| {
                    node.child_by_field_name("key")
                        .and_then(|key| raw(key, text))
                        .is_some_and(|value| compact(value) == name)
                })
                .count()
        };
        if field_count("CurvePreferences") != 1 || field_count("CipherSuites") != 1 {
            return None;
        }
        let classical = classical_group(text, &elements);
        let suite = elements
            .iter()
            .find(|n| n.start_byte() <= span.0 && span.1 <= n.end_byte())?;
        // A suite name in a comment or computed/string expression is not an
        // owned API selector. Only the executed direct-selector shape qualifies.
        if classical != 1
            || compact(raw(*suite, text)?).trim_end_matches(',')
                != "CipherSuites:[]uint16{tls.TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256}"
        {
            return None;
        }
        let declaration = ancestor(literal, "short_var_declaration")?;
        let left = declaration.child_by_field_name("left")?;
        if left.named_child_count() != 1 {
            return None;
        }
        let name = raw(left.named_child(0)?, text)?;
        if compact(raw(declaration.child_by_field_name("right")?, text)?)
            != format!("&{}", compact(raw(literal, text)?))
        {
            return None;
        }
        let block = ancestor(declaration, "block")?;
        let local = prepared.functions.get(&block.id())?;
        let uses = local.identifiers.get(name)?;
        if uses.len() != 2 {
            return None;
        }
        let dial = uses.iter().find(|n| n.start_byte() > literal.end_byte())?;
        let args = ancestor(*dial, "argument_list")?;
        if args
            .named_child(u32::try_from(args.named_child_count().checked_sub(1)?).ok()?)?
            .id()
            != dial.id()
        {
            return None;
        }
        let call = args.parent()?;
        if raw(call.child_by_field_name("function")?, text)? != "tls.DialWithDialer" {
            return None;
        }
        "tls.Config.CurvePreferences"
    } else {
        let statement = ancestor(hit, "expression_statement")?;
        let block = statement.parent()?;
        if block.kind() != "block" {
            return None;
        }
        let assignment = statement.named_child(0)?;
        if assignment.kind() != "assignment_expression" {
            return None;
        }
        let expected_suites = "std::vec![rustls::crypto::aws_lc_rs::cipher_suite::TLS13_AES_128_GCM_SHA256,rustls::crypto::aws_lc_rs::cipher_suite::TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256,]";
        if compact(raw(assignment.child_by_field_name("right")?, text)?) != expected_suites {
            return None;
        }
        let lhs = compact(raw(assignment.child_by_field_name("left")?, text)?);
        let provider = lhs.strip_suffix(".cipher_suites")?;
        if provider.is_empty()
            || !provider
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return None;
        }
        let local = prepared.functions.get(&block.id())?;
        let declaration =
            format!("letmut{provider}=rustls::crypto::aws_lc_rs::default_provider();");
        let groups =
            format!("{provider}.kx_groups=std::vec![rustls::crypto::aws_lc_rs::kx_group::X25519];");
        let initial = local.statements.get(&declaration)?;
        let group_statements = local.statements.get(&groups)?;
        if initial.len() != 1 || group_statements.len() != 1 {
            return None;
        }
        let init = initial[0];
        let group = group_statements[0];
        if init.end_byte() > group.start_byte() || group.end_byte() > statement.start_byte() {
            return None;
        }
        let uses = local.identifiers.get(provider)?;
        if uses.len() != 4 {
            return None;
        }
        let last = uses.iter().max_by_key(|n| n.start_byte())?;
        let arc = ancestor(*last, "call_expression")?;
        if compact(raw(arc, text)?) != format!("std::sync::Arc::new({provider})") {
            return None;
        }
        let builder = ancestor(arc.parent()?, "call_expression")?;
        if compact(raw(builder, text)?)
            != format!(
                "rustls::ClientConfig::builder_with_provider(std::sync::Arc::new({provider}))"
            )
            || builder.start_byte() < statement.end_byte()
        {
            return None;
        }
        "rustls.aws_lc_rs.kx_groups"
    };
    SourceOccurrence::from_source_binding(
        d,
        span,
        language,
        SourceKind::ApiCall,
        &format!("rule:{}:{api}", d.rule_id),
        &["X25519".into()],
        rules,
    )
}

fn classical_group(text: &str, elements: &Vec<Node<'_>>) -> usize {
    elements
        .iter()
        .filter(|n| {
            raw(**n, text).is_some_and(|s| {
                compact(s).trim_end_matches(',') == "CurvePreferences:[]tls.CurveID{tls.X25519}"
            })
        })
        .count()
}

fn rustls_struct_groups(all: &[Node<'_>], text: &str) -> Option<Vec<(usize, usize)>> {
    // These standard expression macros cannot introduce namespace bindings.
    // Unknown/item-including macros and imported overrides remain unresolved.
    const STANDARD_EXPRESSION_MACROS: &[&str] = &[
        "println",
        "eprintln",
        "print",
        "eprint",
        "format",
        "format_args",
        "write",
        "writeln",
        "assert",
        "assert_eq",
        "assert_ne",
        "debug_assert",
        "debug_assert_eq",
        "debug_assert_ne",
        "matches",
        "vec",
        "panic",
        "todo",
        "unreachable",
        "unimplemented",
        "dbg",
        "env",
        "option_env",
        "include_str",
        "include_bytes",
        "concat",
        "stringify",
        "file",
        "line",
        "column",
        "module_path",
        "cfg",
    ];
    let imported_macros: std::collections::BTreeSet<_> = all
        .iter()
        .filter(|n| n.kind() == "use_declaration")
        .filter_map(|n| raw(*n, text))
        .flat_map(|s| s.split(|c: char| !c.is_alphanumeric() && c != '_'))
        .filter(|name| STANDARD_EXPRESSION_MACROS.contains(name))
        .collect();
    if !unshadowed(all, text, "rustls", "rust")
        || !unshadowed(all, text, "std", "rust")
        || all.iter().any(|node| {
            matches!(
                node.kind(),
                "macro_definition" | "attribute_item" | "inner_attribute_item"
            ) || node.kind() == "use_declaration"
                && raw(*node, text).is_some_and(|s| s.contains('*'))
                || node.kind() == "macro_invocation"
                    && node
                        .child_by_field_name("macro")
                        .and_then(|n| raw(n, text))
                        .map(compact)
                        .is_none_or(|name| {
                            !name
                                .strip_prefix("std::")
                                .is_some_and(|name| STANDARD_EXPRESSION_MACROS.contains(&name))
                                && (!STANDARD_EXPRESSION_MACROS.contains(&name.as_str())
                                    || imported_macros.contains(name.as_str()))
                        })
        })
    {
        return None;
    }
    let mut spans = Vec::new();
    for &expression in all.iter().filter(|n| n.kind() == "struct_expression") {
        if expression
            .child_by_field_name("name")
            .is_none_or(|n| !syntax_equal(n, text, "rustls::crypto::CryptoProvider"))
        {
            continue;
        }
        let fields = expression.child_by_field_name("body")?;
        let mut group_count = 0;
        let mut default_count = 0;
        let mut group = None;
        for field in fields.named_children(&mut fields.walk()) {
            if field.kind() == "field_initializer"
                && field
                    .child_by_field_name("field")
                    .and_then(|n| raw(n, text))
                    == Some("kx_groups")
            {
                group_count += 1;
                if syntax_equal(
                    field,
                    text,
                    "kx_groups:std::vec![rustls::crypto::aws_lc_rs::kx_group::X25519]",
                ) || syntax_equal(
                    field,
                    text,
                    "kx_groups:std::vec![rustls::crypto::aws_lc_rs::kx_group::X25519,]",
                ) {
                    group = Some(field);
                }
            }
            if field.kind() == "base_field_initializer"
                && syntax_equal(
                    field,
                    text,
                    "..rustls::crypto::aws_lc_rs::default_provider()",
                )
            {
                default_count += 1;
            }
        }
        group_declaration(&mut spans, group_count, default_count, group);
    }
    spans.sort_unstable();
    Some(spans)
}

fn group_declaration(
    spans: &mut Vec<(usize, usize)>,
    group_count: i32,
    default_count: i32,
    group: Option<Node<'_>>,
) {
    if group_count == 1 && default_count == 1 {
        if let Some(field) = group {
            spans.push((field.start_byte(), field.end_byte()));
        }
    }
}
