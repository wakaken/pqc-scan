//! Presentation-only secret spans. Never feeds source resolution or assets.
use pqc_scan_core::ScannableFile;
use std::{collections::BTreeSet, ops::Range};
use tree_sitter::{Node, Parser};

mod ruby;

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
enum Scope {
    Legacy(usize),
    Ruby(usize),
}

type Assignment<'tree> = (Scope, String, Node<'tree>);

pub(super) fn typed_only(file: &ScannableFile, rules: &pqc_scan_rules::RuleSet) -> bool {
    file.text
        .as_deref()
        .and_then(|t| super::resolve_language(&file.path, t))
        .is_some_and(|(_, name)| {
            matches!(name, "php" | "csharp" | "c" | "cpp")
                && rules.all().iter().any(|r| {
                    super::scope_matches(&r.scope, name) && crate::source_facts::builtin(r, rules)
                })
        })
}

pub(super) fn ranges(file: &ScannableFile, max_nodes: usize) -> Vec<Range<usize>> {
    ranges_with_knowledge(file, max_nodes, None, &mut BTreeSet::new(), &[])
}

pub(super) fn ranges_with_knowledge(
    file: &ScannableFile,
    max_nodes: usize,
    knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
    consulted: &mut BTreeSet<String>,
    registered_arguments: &[Range<usize>],
) -> Vec<Range<usize>> {
    let Some(text) = file.text.as_deref() else {
        return vec![];
    };
    let Some((language, name)) = super::resolve_language(&file.path, text) else {
        return vec![];
    };
    let python_jwt = name == "python"
        && text.contains("jwt")
        && (text.contains("encode") || text.contains("decode"));
    if !matches!(name, "php" | "csharp" | "c" | "cpp" | "ruby")
        && !python_jwt
        && registered_arguments.is_empty()
    {
        return vec![];
    }
    let only_jwt = python_jwt && registered_arguments.is_empty();
    let mut parser = Parser::new();
    if parser.set_language(&language).is_err() {
        return std::iter::once(0..text.len()).collect();
    }
    let Some(tree) = parser.parse(text, None) else {
        return std::iter::once(0..text.len()).collect();
    };
    let (php_callees, name_limited) = if name == "php" {
        crate::source_facts::privacy_callees(tree.root_node(), text, max_nodes)
    } else {
        (Default::default(), false)
    };
    let mut out = Vec::new();
    let registered_arguments: BTreeSet<_> = registered_arguments
        .iter()
        .map(|r| (r.start, r.end))
        .collect();
    let mut matched_arguments = BTreeSet::new();
    let mut scoped_literals = Vec::new();
    let js = matches!(name, "javascript" | "typescript") && !tree.root_node().has_error();
    let mut free_require = js && !text.contains("\\u");
    let mut secret_names = BTreeSet::new();
    let mut assignments = Vec::new();
    let mut ruby = ruby::Index::default();
    let mut ruby_registered = Vec::new();
    let mut ruby_jwt = false;
    let mut nonlocal_initializers = Vec::new();
    let mut python_algorithms = Vec::new();
    let mut uncertain_scopes = BTreeSet::new();
    let mut cursor = tree.walk();
    let mut visited = 0;
    let mut node_limited = false;
    'walk: loop {
        let node = cursor.node();
        if visited >= max_nodes {
            out.push(node.start_byte()..text.len());
            node_limited = true;
            break;
        }
        visited += 1;
        if free_require && crate::source_facts::other_require_use(node, text) {
            free_require = false;
        }
        if matches!(name, "python" | "javascript" | "typescript" | "rust") && literal_data(node) {
            scoped_literals.push((Scope::Legacy(scope(node)), node));
        }
        if name == "ruby" {
            ruby.observe(node, text, &mut assignments);
            if matches!(node.kind(), "assignment" | "operator_assignment")
                && node.child_by_field_name("left").is_some_and(|n| {
                    matches!(
                        n.kind(),
                        "constant"
                            | "scope_resolution"
                            | "class_variable"
                            | "instance_variable"
                            | "global_variable"
                    )
                })
            {
                if let Some(rhs) = node.child_by_field_name("right") {
                    nonlocal_initializers.push(rhs.byte_range());
                }
            }
            if node.kind() == "call"
                && node
                    .child_by_field_name("receiver")
                    .is_some_and(|r| &text[r.byte_range()] == "JWT")
                && node
                    .child_by_field_name("method")
                    .is_some_and(|m| matches!(&text[m.byte_range()], "encode" | "decode"))
            {
                if let Some(args) = node.child_by_field_name("arguments") {
                    ruby_jwt = true;
                    let mut walk = args.walk();
                    for value in args
                        .named_children(&mut walk)
                        .filter(|n| n.kind() != "comment")
                        .take(2)
                    {
                        ruby_registered.push(value);
                        if value.kind() != "identifier" {
                            out.push(value.byte_range());
                        }
                    }
                }
            }
            ruby_registered.extend(ruby_algorithm_material(node, text, knowledge, consulted));
            if registered_arguments.contains(&(node.start_byte(), node.end_byte())) {
                ruby_registered.push(node);
                matched_arguments.insert((node.start_byte(), node.end_byte()));
            }
        }
        if name != "ruby"
            && matches!(
                node.kind(),
                "init_declarator"
                    | "variable_declarator"
                    | "assignment_expression"
                    | "assignment"
                    | "let_declaration"
            )
        {
            let name = node
                .child_by_field_name("name")
                .or_else(|| node.child_by_field_name("declarator"))
                .or_else(|| node.child_by_field_name("left"))
                .or_else(|| node.child_by_field_name("pattern"));
            let value = node
                .child_by_field_name("value")
                .or_else(|| node.child_by_field_name("right"))
                .or_else(|| {
                    if node.kind() != "variable_declarator" {
                        return None;
                    }
                    let mut children = node.walk();
                    let found = node
                        .named_children(&mut children)
                        .find(|child| name.is_none_or(|n| n.id() != child.id()));
                    found
                });
            if let (Some(name), Some(value)) = (name.and_then(|n| reference_name(n, text)), value) {
                if !only_jwt && pqc_scan_core::privacy::is_sensitive_name(name) {
                    protect_named_initializer(value, &mut out);
                }
                assignments.push((Scope::Legacy(scope(node)), name.to_owned(), value));
            }
        }
        // Parent lookup on each root-level comment is quadratic in a large
        // translation unit. Only a declarator can use this constructor form.
        let constructor_type = (if node.kind() == "init_declarator" {
            node.parent()
        } else {
            None
        })
        .filter(|p| p.kind() == "declaration")
        .and_then(|p| p.child_by_field_name("type"))
        .filter(|t| {
            text.get(t.byte_range())
                .filter(|s| s.len() <= 512)
                .is_some_and(|s| {
                    matches!(
                        s.split_whitespace().collect::<String>().as_str(),
                        "oqs::Signature" | "oqs::KeyEncapsulation"
                    )
                })
        });
        let arguments = node.child_by_field_name("arguments").or_else(|| {
            constructor_type
                .and_then(|_| node.child_by_field_name("value"))
                .filter(|n| matches!(n.kind(), "argument_list" | "initializer_list"))
        });
        if let Some(arguments) = arguments.filter(|_| name != "ruby") {
            let callee = node
                .child_by_field_name("function")
                .or_else(|| node.child_by_field_name("name"))
                .or_else(|| node.child_by_field_name("type"))
                .or(constructor_type);
            if let Some(callee) = callee {
                let source_callee = &text[callee.byte_range()];
                let canonical = php_callees.get(&node.id());
                let raw = canonical.map(String::as_str).unwrap_or(source_callee);
                let oversized = raw.len() > 512;
                let jwt = python_jwt
                    && !oversized
                    && matches!(
                        raw.split_whitespace().collect::<String>().as_str(),
                        "jwt.encode" | "jwt.decode"
                    );
                // Newly registered C APIs do not inherit an unreviewed secret
                // position allowlist. Conservatively protect literal arguments,
                // using the existing bounded value/assignment privacy analysis.
                let argument_key = (arguments.start_byte(), arguments.end_byte());
                let selected_arguments = registered_arguments.contains(&argument_key);
                if selected_arguments {
                    matched_arguments.insert(argument_key);
                }
                let data_registered = selected_arguments
                    || if matches!(name, "c" | "cpp") && !oversized {
                        knowledge
                        .and_then(|kb| {
                            kb.detection(
                                "lookup.v1",
                                &format!("source.c.api:{}", raw.trim_start_matches("::")),
                            )
                        })
                        .is_some_and(|r| {
                            consulted.insert(r.id.clone());
                            matches!(&r.body, pqc_scan_knowledge::Body::Detection { language, .. }
                                if language.as_deref().is_none_or(|language| language == name))
                        })
                    } else {
                        false
                    };
                let leaf = (if oversized { "" } else { raw })
                    .rsplit([':', '.', '\\', '>'])
                    .next()
                    .unwrap_or(raw)
                    .to_ascii_lowercase();
                let mut args = arguments.walk();
                for (index, argument) in arguments
                    .named_children(&mut args)
                    .filter(|n| n.kind() != "comment")
                    .enumerate()
                {
                    if only_jwt && !jwt {
                        break;
                    }
                    let named = argument_name(text, argument);
                    // Exclude only a finite, direct public option from the fallback for
                    // unresolved parameter references. Explicit secret ranges still win.
                    if jwt
                        && index == 2
                        && arguments.named_child_count() == 3
                        && !tree.root_node().has_error()
                        && matches!(named.as_deref(), Some("algorithm"))
                        && argument.kind() == "keyword_argument"
                    {
                        if let Some(v) = argument.child_by_field_name("value").filter(|v| {
                            v.kind() == "string"
                                && pqc_scan_core::crypto_graph::public_literal(
                                    &text[v.byte_range()],
                                )
                        }) {
                            python_algorithms.push(v.byte_range());
                        }
                    }
                    let qualified = if let Some(canonical) = canonical {
                        canonical.as_str()
                    } else if node.start_byte() <= callee.end_byte() {
                        &text[node.start_byte()..callee.end_byte()]
                    } else {
                        raw
                    };
                    let known_shape = registered_secret_argument_shape(
                        name,
                        raw,
                        index,
                        named.as_deref(),
                        qualified,
                        knowledge,
                        consulted,
                    );
                    let jwt_material = jwt
                        && !matches!(named.as_deref(), Some("algorithm" | "algorithms"))
                        && (index < 2 || named.is_some() || argument.kind().contains("splat"));
                    let secret = if jwt_material
                        || (data_registered && known_shape.is_none())
                        || oversized
                        || name_limited
                        || raw == "?unresolved-function-import"
                        || (name == "php" && leaf == "frombytes" && canonical.is_none())
                    {
                        true
                    } else if let Some(secret) = known_shape {
                        secret
                    } else if let Some(named) = named.as_deref() {
                        secret_named_argument(&leaf, named, qualified)
                    } else {
                        secret_argument(&leaf, index, qualified)
                    };
                    if secret {
                        // Keep variable references and key-loading calls readable.
                        // Literal data/byte-array/concatenation expressions in key
                        // positions are protected as one span before truncation.
                        let mut value = argument;
                        if matches!(
                            value.kind(),
                            "argument" | "named_argument" | "keyword_argument"
                        ) {
                            value = value
                                .child_by_field_name("value")
                                .or_else(|| {
                                    u32::try_from(value.named_child_count().saturating_sub(1))
                                        .ok()
                                        .and_then(|i| value.named_child(i))
                                })
                                .unwrap_or(value);
                        }
                        value = unwrap_value(value);
                        if jwt && value.kind() != "identifier" {
                            out.push(value.byte_range());
                        }
                        if literal_data(value) {
                            let raw = text[value.byte_range()].trim_start_matches(['\'', '"']);
                            if !(raw.starts_with("file://")
                                && file_key_input(&leaf, index, named.as_deref()))
                            {
                                out.push(value.byte_range());
                            }
                            // Object options can contain references to material
                            // defined outside the selected argument span. The
                            // flat assignment envelope cannot resolve those
                            // nested fields, so retain its conservative fallback.
                            if matches!(value.kind(), "binary_expression" | "object") {
                                uncertain_scopes.insert(Scope::Legacy(scope(node)));
                            }
                        } else if let Some(name) = reference_name(value, text) {
                            secret_names.insert((Scope::Legacy(scope(node)), name.to_owned()));
                        } else {
                            protect_nested_values(value, &mut out);
                            if !literal_only_call(value) {
                                uncertain_scopes.insert(Scope::Legacy(scope(node)));
                            }
                        }
                    }
                }
            }
        }
        if cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                break 'walk;
            }
        }
    }
    if name == "ruby" {
        // Local alias tracking does not resolve constants or instance, class
        // and global variables. Do not disclose their initializers beside JWT calls.
        if ruby_jwt || node_limited {
            out.extend(nonlocal_initializers);
        }
        ruby.prepare(&mut assignments);
        for (scope, value, uncertain) in
            ruby.inputs(text, &assignments, max_nodes, &ruby_registered)
        {
            let value = ruby.value(value, text);
            if ruby::literal(value) {
                out.push(value.byte_range());
            } else if let Some(alias) = ruby::local(value, text) {
                if let Some(binding) = ruby.binding(value, alias) {
                    secret_names.insert((binding, alias.to_owned()));
                } else {
                    uncertain_scopes.insert(scope);
                }
            } else {
                ruby::protect_values(value, &mut out);
                uncertain_scopes.insert(scope);
            }
            if uncertain {
                uncertain_scopes.insert(scope);
            }
        }
    }
    let mut processed_ruby = BTreeSet::new();
    // Follow only explicit same-function variable initializers, with a finite
    // alias depth. This does not resolve crypto facts or execute key loaders.
    let mut exhausted = true;
    for _ in 0..8 {
        let mut added = Vec::new();
        for (local_scope, name, value) in &assignments {
            if secret_names.contains(&(*local_scope, name.clone()))
                || (*local_scope == Scope::Legacy(0) && secret_names.iter().any(|(_, n)| n == name))
            {
                if matches!(local_scope, Scope::Ruby(_)) {
                    if !processed_ruby.insert(value.id()) {
                        continue;
                    }
                    let value = ruby.value(*value, text);
                    if ruby::literal(value) {
                        out.push(value.byte_range());
                    } else if let Some(alias) = ruby::local(value, text) {
                        if let Some(binding) = ruby.binding(value, alias) {
                            let key = (binding, alias.to_owned());
                            if secret_names.contains(&key) {
                                uncertain_scopes.insert(*local_scope);
                            }
                            added.push(key);
                        } else {
                            uncertain_scopes.insert(*local_scope);
                        }
                    } else {
                        ruby::protect_values(value, &mut out);
                        uncertain_scopes.insert(*local_scope);
                    }
                    continue;
                }
                let value = unwrap_value(*value);
                record_literal(
                    text,
                    &mut out,
                    &mut uncertain_scopes,
                    &mut added,
                    local_scope,
                    value,
                );
            }
        }
        let before = secret_names.len();
        secret_names.extend(added);
        if before == secret_names.len() {
            exhausted = false;
            break;
        }
    }
    let assignment_keys: BTreeSet<_> = assignments
        .iter()
        .map(|(owner, name, _)| (*owner, name.clone()))
        .collect();
    for (scope, name) in &secret_names {
        if !scoped_literals.is_empty() && !assignment_keys.contains(&(*scope, name.clone())) {
            uncertain_scopes.insert(*scope);
        }
        if matches!(scope, Scope::Ruby(_)) && !assignment_keys.contains(&(*scope, name.clone())) {
            uncertain_scopes.insert(*scope);
        }
    }
    if exhausted || node_limited || !uncertain_scopes.is_empty() {
        // The key's definition is unresolved beyond the finite alias envelope.
        // Protect literal initializers in the affected function, not unrelated
        // functions or their normal statements/variable references.
        let scopes: BTreeSet<_> =
            affected_scopes(secret_names, uncertain_scopes, node_limited, exhausted);
        let mut scopes = scopes;
        // Only the fallback may leave verified public literals visible.
        // Explicit sensitive spans and local initializer protection take precedence.
        if node_limited {
            python_algorithms.clear();
        } else {
            // An outer call's option can follow options in its nested arguments.
            python_algorithms.sort_unstable_by_key(|r| r.start);
        }
        collect_scope_ranges(
            &mut out,
            scoped_literals,
            node_limited,
            &scopes,
            &python_algorithms,
            |node| {
                if !js || node_limited {
                    return false;
                }
                let literal = if node.kind() == "string_fragment" {
                    node.parent().unwrap_or(node)
                } else {
                    node
                };
                crate::source_facts::module_source(literal, text, free_require)
            },
        );
        if name == "ruby" {
            ruby.extend_captures(&mut scopes);
        }
        collect_local_values(&mut out, assignments, node_limited, scopes);
    }
    // Recovered or budget-omitted call shapes must not publish their uninspected
    // argument content. Ordinary matched calls preserve variable references.
    out.extend(
        registered_arguments
            .difference(&matched_arguments)
            .map(|(start, end)| *start..*end),
    );
    out
}

fn affected_scopes(
    secret_names: BTreeSet<(Scope, String)>,
    uncertain_scopes: BTreeSet<Scope>,
    node_limited: bool,
    exhausted: bool,
) -> BTreeSet<Scope> {
    if exhausted || node_limited {
        secret_names
            .iter()
            .map(|(scope, _)| *scope)
            .chain(uncertain_scopes)
            .collect()
    } else {
        uncertain_scopes
    }
}

fn argument_name(text: &str, argument: Node<'_>) -> Option<String> {
    argument
        .child_by_field_name("name")
        .and_then(|n| text.get(n.byte_range()))
        .map(|s| {
            s.trim_start_matches('$')
                .replace('_', "")
                .to_ascii_lowercase()
        })
}

fn collect_local_values(
    out: &mut Vec<Range<usize>>,
    assignments: Vec<(Scope, String, Node<'_>)>,
    node_limited: bool,
    scopes: BTreeSet<Scope>,
) {
    for (local_scope, _, value) in &assignments {
        if matches!(local_scope, Scope::Ruby(_)) {
            if node_limited || scopes.contains(local_scope) {
                ruby::protect_values(*value, out);
            }
            continue;
        }
        if (node_limited || scopes.contains(local_scope) || *local_scope == Scope::Legacy(0))
            && (literal_data(unwrap_value(*value))
                || matches!(
                    unwrap_value(*value).kind(),
                    "parenthesized_expression"
                        | "cast_expression"
                        | "pointer_expression"
                        | "ref_expression"
                ))
        {
            out.push(value.byte_range());
        }
    }
}

fn collect_scope_ranges(
    out: &mut Vec<Range<usize>>,
    scoped_literals: Vec<(Scope, Node<'_>)>,
    node_limited: bool,
    scopes: &BTreeSet<Scope>,
    public_options: &[Range<usize>],
    module_source: impl Fn(Node<'_>) -> bool,
) {
    // The walk visits parents first. An enclosing Python f-string and its
    // children can cover the same public algorithm. Process each byte once.
    let mut covered = 0;
    for (scope, node) in scoped_literals {
        if node.end_byte() <= covered
            || !(node_limited || scopes.contains(&scope) || scope == Scope::Legacy(0))
            || module_source(node)
        {
            continue;
        }
        let mut span = node.byte_range();
        covered = span.end;
        let first = public_options.partition_point(|r| r.start < span.start);
        for option in &public_options[first..] {
            if option.end > span.end {
                break;
            }
            if span.start < option.start {
                out.push(span.start..option.start);
            }
            span.start = option.end;
        }
        if !span.is_empty() {
            out.push(span);
        }
    }
}

fn record_literal(
    text: &str,
    out: &mut Vec<Range<usize>>,
    uncertain_scopes: &mut BTreeSet<Scope>,
    added: &mut Vec<(Scope, String)>,
    local_scope: &Scope,
    value: Node<'_>,
) {
    if literal_data(value) {
        out.push(value.byte_range());
        if value.kind() == "binary_expression" {
            uncertain_scopes.insert(*local_scope);
        }
    } else if let Some(alias) = reference_name(value, text) {
        added.push((*local_scope, alias.to_owned()));
    } else {
        // A known key initializer whose expression cannot be
        // resolved stays protected beyond the unwrap envelope.
        protect_nested_values(value, out);
        if !literal_only_call(value) {
            uncertain_scopes.insert(*local_scope);
        }
    }
}

// Walk only a secret-valued expression, never the file. Preserve the public
// conversion/loader syntax while redacting nested literal material. Exhaustion
// masks this limited expression rather than publishing uninspected payloads.
fn literal_only_call(node: Node<'_>) -> bool {
    let Some(arguments) = node.child_by_field_name("arguments") else {
        return false;
    };
    if arguments.named_child_count() == 0 || arguments.named_child_count() > 256 {
        return false;
    }
    let mut cursor = arguments.walk();
    let all_literals = arguments.named_children(&mut cursor).all(|mut value| {
        if matches!(value.kind(), "argument" | "named_argument") {
            value = value
                .child_by_field_name("value")
                .or_else(|| {
                    u32::try_from(value.named_child_count().saturating_sub(1))
                        .ok()
                        .and_then(|i| value.named_child(i))
                })
                .unwrap_or(value);
        }
        matches!(
            unwrap_value(value).kind(),
            "string_literal"
                | "raw_string_literal"
                | "string"
                | "character_literal"
                | "integer_literal"
                | "number_literal"
        )
    });
    all_literals
}
// A known credential field may have more wrappers than normal API resolution.
// Inspect at most 256 wrapper levels; never descend a computed public call.
fn protect_named_initializer(value: Node<'_>, out: &mut Vec<Range<usize>>) {
    let mut current = value;
    for _ in 0..16 {
        current = unwrap_value(current);
        if !matches!(
            current.kind(),
            "parenthesized_expression"
                | "cast_expression"
                | "pointer_expression"
                | "ref_expression"
        ) {
            if literal_data(current) {
                protect_nested_values(current, out);
            }
            return;
        }
    }
    out.push(value.byte_range());
}

fn protect_nested_values(node: Node<'_>, out: &mut Vec<Range<usize>>) {
    let mut cursor = node.walk();
    for _ in 0..256 {
        let current = cursor.node();
        let literal = literal_data(current);
        if literal {
            out.push(current.byte_range());
        }
        if !literal && cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return;
            }
        }
    }
    out.push(node.byte_range());
}

fn scope(mut node: Node<'_>) -> usize {
    for _ in 0..128 {
        if matches!(
            node.kind(),
            "function_definition"
                | "function_declaration"
                | "method_declaration"
                | "anonymous_function"
                | "lambda_expression"
                | "function_expression"
                | "generator_function"
                | "generator_function_declaration"
                | "arrow_function"
                | "function_item"
        ) {
            return node.start_byte() + 1;
        }
        let Some(parent) = node.parent() else {
            return 0;
        };
        node = parent;
    }
    0
}
fn unwrap_value(mut node: Node<'_>) -> Node<'_> {
    for _ in 0..16 {
        if !matches!(
            node.kind(),
            "parenthesized_expression"
                | "cast_expression"
                | "pointer_expression"
                | "ref_expression"
        ) {
            break;
        }
        let next = node
            .child_by_field_name("value")
            .or_else(|| node.child_by_field_name("argument"))
            .or_else(|| node.child_by_field_name("operand"))
            .or_else(|| {
                let mut cursor = node.walk();
                node.named_children(&mut cursor).last()
            });
        let Some(next) = next else {
            break;
        };
        node = next;
    }
    node
}
fn reference_name<'a>(node: Node<'_>, text: &'a str) -> Option<&'a str> {
    let mut node = unwrap_value(node);
    // A declaration such as material[32] binds material, not the bracketed
    // declarator spelling. Descend the parser-owned, finite declarator chain.
    while matches!(
        node.kind(),
        "array_declarator" | "pointer_declarator" | "parenthesized_declarator"
    ) {
        let Some(inner) = node.child_by_field_name("declarator") else {
            break;
        };
        node = inner;
    }
    if node.end_byte() - node.start_byte() > 256 {
        return None;
    }
    let raw = text
        .get(node.byte_range())?
        .trim()
        .trim_start_matches(['$', '*', '&', ' ']);
    let public = raw
        .strip_prefix("System.Security.Cryptography.")
        .unwrap_or(raw);
    if [
        "MLKemAlgorithm.",
        "MLDsaAlgorithm.",
        "SlhDsaAlgorithm.",
        "HashAlgorithmName.",
    ]
    .iter()
    .any(|prefix| public.starts_with(prefix))
    {
        return public.split('.').next();
    }
    for suffix in [
        ".data()",
        ".begin()",
        ".get()",
        ".as_bytes()",
        "->data()",
        "->begin()",
        "->get()",
    ] {
        if let Some(base) = raw.strip_suffix(suffix) {
            if valid_reference_name(base) {
                return Some(base);
            }
        }
    }
    (valid_reference_name(raw)).then_some(raw)
}

fn valid_reference_name(raw: &str) -> bool {
    !raw.is_empty() && raw.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

fn literal_data(node: Node<'_>) -> bool {
    let kind = node.kind();
    kind.contains("string")
        || kind.contains("array")
        || matches!(
            kind,
            "concatenation_expression"
                | "binary_expression"
                | "cast_expression"
                | "initializer_list"
                | "initializer_expression"
                | "collection_expression"
                | "heredoc"
                | "nowdoc"
                | "object"
        )
}

fn file_key_input(name: &str, index: usize, named: Option<&str>) -> bool {
    let key_slot = match name {
        "openssl_sign" | "openssl_private_encrypt" | "openssl_private_decrypt" => 2,
        "openssl_pkey_get_private" | "openssl_get_privatekey" => 0,
        _ => return false,
    };
    named.map_or(index == key_slot, |n| n == "privatekey")
}
fn secret_named_argument(name: &str, parameter: &str, qualified: &str) -> bool {
    // Public verification material and messages do not become secret merely
    // because the same API also accepts a key elsewhere.
    if name == "openssl_verify" {
        return false;
    }
    if name.starts_with("sodium_crypto_") {
        return private_parameter(name, parameter);
    }
    if matches!(name, "mldsa44_sign" | "mldsa65_sign" | "mldsa87_sign") {
        return parameter == "sk";
    }
    if matches!(
        name,
        "mlkem512_decaps" | "mlkem768_decaps" | "mlkem1024_decaps" | "xwing_decaps"
    ) {
        return parameter == "dk";
    }
    if matches!(
        parameter,
        "privatekey" | "secretkey" | "password" | "passphrase" | "privateseed" | "hmackey"
    ) {
        return true;
    }
    if name.starts_with("import")
        || matches!(
            name,
            "createfrompem" | "createfromencryptedpem" | "frombytes"
        )
    {
        return secret_argument(name, 0, qualified)
            && matches!(
                parameter,
                "source" | "input" | "data" | "bytes" | "key" | "seed"
            );
    }
    false
}

fn private_parameter(name: &str, parameter: &str) -> bool {
    matches!(
        parameter,
        "secretkey" | "keypair" | "clientkeypair" | "serverkeypair" | "decapsulationkey"
    ) || (parameter == "seed" && name.ends_with("_seed_keypair"))
        || (parameter == "n"
            && matches!(
                name,
                "sodium_crypto_scalarmult" | "sodium_crypto_scalarmult_base"
            ))
}

fn secret_argument(name: &str, index: usize, qualified: &str) -> bool {
    secret_argument_shape(name, index, qualified).unwrap_or(false)
}

fn registered_secret_argument_shape(
    language: &str,
    callee: &str,
    index: usize,
    named: Option<&str>,
    qualified: &str,
    knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
    consulted: &mut BTreeSet<String>,
) -> Option<bool> {
    if callee.len() > 512 || qualified.len() > 512 {
        return None;
    }
    let callee = match language {
        "php" => callee.trim_start_matches('\\'),
        "c" | "cpp" => callee.strip_prefix("::").unwrap_or(callee),
        _ => return None,
    };
    if language == "php" {
        if let Some((class, method)) = callee.rsplit_once("::") {
            // The finite static-import adapter takes the imported key at slot0.
            // Only an exact admitted class+operation declaring a public-key
            // role can exempt that slot; other arguments remain protected.
            if method.eq_ignore_ascii_case("fromBytes") {
                let kb = knowledge?;
                let class = class.to_ascii_lowercase();
                let owner = kb.detection("lookup.v1", &format!("source.php.class:{class}"))?;
                let operation = kb.detection(
                    "lookup.v1",
                    &format!("source.php.static:{class}::frombytes"),
                )?;
                let field_is =
                    |record: &pqc_scan_knowledge::Record, field: &str, allowed: &[&str]| {
                        registered_argument(record, field, allowed)
                    };
                if field_is(owner, "role", &["encap", "verify"])
                    && field_is(operation, "operation", &["import"])
                {
                    consulted.extend([owner.id.clone(), operation.id.clone()]);
                    // Named arguments have no admitted parameter-name mapping
                    // for this adapter. Extra or unknown named slots remain
                    // protected rather than borrowing positional slot0.
                    return Some(named.is_some() || index != 0);
                }
            }
            return None;
        }
    }
    // Only the original global-function privacy shapes apply. Namespace and
    // member functions with a matching leaf cannot inherit their positions.
    if !callee
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return None;
    }
    let name = callee.to_ascii_lowercase();
    let php = ["openssl_", "sodium_crypto_", "mlkem", "mldsa", "xwing_"];
    let eligible = eligible_argument(language, callee, &name, php);
    if !eligible {
        return None;
    }
    let positional = secret_argument_shape(&name, index, qualified)?;
    Some(named.map_or(positional, |parameter| {
        secret_named_argument(&name, parameter, qualified)
    }))
}

fn registered_argument(record: &pqc_scan_knowledge::Record, field: &str, allowed: &[&str]) -> bool {
    match &record.body {
        pqc_scan_knowledge::Body::Detection {
            values, language, ..
        } if language.as_deref().is_none_or(|v| v == "php") => values
            .get(field)
            .is_some_and(|v| allowed.contains(&v.as_str())),
        _ => false,
    }
}

fn eligible_argument(language: &str, callee: &str, name: &str, php: [&str; 5]) -> bool {
    match language {
        "php" => php.iter().any(|prefix| name.starts_with(prefix)),
        "c" | "cpp" => matches!(
            callee,
            "EVP_PKEY_CTX_new_from_name"
                | "EVP_PKEY_CTX_new_id"
                | "SSL_set1_groups_list"
                | "SSL_CTX_set1_groups_list"
                | "EVP_PKEY_new_raw_private_key"
                | "EVP_PKEY_new_raw_private_key_ex"
                | "OQS_KEM_decaps"
                | "OQS_SIG_sign"
                | "secp256k1_ecdsa_sign"
                | "RSA_sign"
                | "DSA_sign"
                | "ECDSA_sign"
                | "wc_MakeRsaKey"
                | "wc_RsaSSL_Sign"
                | "wc_RsaPrivateDecrypt"
                | "RSA_private_encrypt"
                | "RSA_private_decrypt"
                | "DH_compute_key"
                | "ECDH_compute_key"
                | "EVP_DigestSignInit"
                | "EVP_DigestSignInit_ex"
        ),
        _ => false,
    }
}

// Preserve the existing selective privacy handler for its known call shapes.
// Data-added shapes without such a handler keep the conservative all-literal
// protection above. This classification never establishes cryptographic facts.
fn secret_argument_shape(name: &str, index: usize, qualified: &str) -> Option<bool> {
    if qualified.len() > 512 {
        return Some(true);
    }
    Some(match name {
        "openssl_verify"
        | "evp_pkey_ctx_new_from_name"
        | "evp_pkey_ctx_new_id"
        | "ssl_set1_groups_list"
        | "ssl_ctx_set1_groups_list" => false,
        "openssl_sign" => index == 2,
        "mldsa44_sign"
        | "mldsa65_sign"
        | "mldsa87_sign"
        | "mlkem512_decaps"
        | "mlkem768_decaps"
        | "mlkem1024_decaps"
        | "xwing_decaps"
        | "mlkem512_seed_keypair"
        | "mlkem768_seed_keypair"
        | "mlkem1024_seed_keypair"
        | "mldsa44_seed_keypair"
        | "mldsa65_seed_keypair"
        | "mldsa87_seed_keypair"
        | "xwing_seed_keypair" => index == 0,
        "openssl_private_encrypt" | "openssl_private_decrypt" => index == 2,
        "openssl_pkey_get_private" | "openssl_get_privatekey" => index <= 1,
        "openssl_encrypt" | "openssl_decrypt" => index == 2,
        "sodium_crypto_sign" | "sodium_crypto_sign_detached" => index == 1,
        "sodium_crypto_box"
        | "sodium_crypto_box_open"
        | "sodium_crypto_secretbox"
        | "sodium_crypto_secretbox_open" => index == 2,
        "sodium_crypto_box_seal_open" => index == 1,
        "sodium_crypto_sign_publickey_from_secretkey"
        | "sodium_crypto_sign_keypair_from_secretkey_and_publickey"
        | "sodium_crypto_box_publickey_from_secretkey"
        | "sodium_crypto_box_keypair_from_secretkey_and_publickey"
        | "sodium_crypto_scalarmult"
        | "sodium_crypto_scalarmult_base"
        | "sodium_crypto_sign_publickey"
        | "sodium_crypto_sign_secretkey"
        | "sodium_crypto_box_publickey"
        | "sodium_crypto_box_secretkey"
        | "sodium_crypto_kx_seed_keypair"
        | "sodium_crypto_kx_publickey"
        | "sodium_crypto_kx_secretkey"
        | "sodium_crypto_kx_client_session_keys"
        | "sodium_crypto_kx_server_session_keys" => index == 0,
        n if sodium_kem_argument(n) => index == 0,
        "sodium_crypto_sign_seed_keypair" | "sodium_crypto_box_seed_keypair" => index == 0,
        "evp_pkey_new_raw_private_key" => index == 2,
        "evp_pkey_new_raw_private_key_ex" => index == 3,
        "oqs_kem_decaps" => index == 1 || index == 3,
        "oqs_sig_sign" => index == 5,
        "secp256k1_ecdsa_sign" => index == 3,
        "rsa_sign" | "dsa_sign" | "ecdsa_sign" => index == 5,
        "wc_makersakey" => true,
        "wc_rsassl_sign" | "wc_rsaprivatedecrypt" => index == 4,
        "rsa_private_encrypt" | "rsa_private_decrypt" => index == 3,
        "dh_compute_key" => index == 2,
        "ecdh_compute_key" => index == 3,
        "evp_digestsigninit" => index == 4,
        "evp_digestsigninit_ex" => index == 5,
        "pk_signer" => index == 0,
        "sign" | "decap_secret" => index == 1,
        "signature" | "keyencapsulation"
            if qualified
                .split_whitespace()
                .collect::<String>()
                .contains("oqs::") =>
        {
            index == 1
        }
        "derivekeyfromhmac" => index >= 2,
        "createfrompem" | "createfromencryptedpem" => true,
        "createencryptor" | "createdecryptor" => index == 0,
        "frombytes" => signature_argument(qualified),
        n if n.starts_with("import") && (sensitive_name(n) || n == "importfrompem") => true,
        n if n.starts_with("sodium_crypto_kem") && n.ends_with("_dec") => index == 1,
        _ => return None,
    })
}

fn sodium_kem_argument(n: &str) -> bool {
    n.starts_with("sodium_crypto_kem_")
        && (n.ends_with("_seed_keypair") || n.ends_with("_secretkey") || n.ends_with("_publickey"))
}

fn signature_argument(qualified: &str) -> bool {
    qualified.to_ascii_lowercase().contains("signingkey")
        || qualified.to_ascii_lowercase().contains("privatekey")
        || qualified.to_ascii_lowercase().contains("secretkey")
        || qualified.to_ascii_lowercase().contains("decapsulationkey")
}

fn sensitive_name(n: &str) -> bool {
    n.contains("private")
        || n.contains("seed")
        || n.contains("decapsulation")
        || n.contains("encrypted")
}

// Privacy recognizes the registered call shape independently of matching rules,
// algorithm arguments, namespace provenance and source-fact ancestry budgets.
fn ruby_algorithm_material<'tree>(
    node: Node<'tree>,
    text: &str,
    knowledge: Option<&pqc_scan_knowledge::KnowledgeSnapshot>,
    consulted: &mut BTreeSet<String>,
) -> Vec<Node<'tree>> {
    if node.kind() != "call" {
        return Vec::new();
    }
    let (Some(receiver), Some(method), Some(args)) = (
        node.child_by_field_name("receiver"),
        node.child_by_field_name("method"),
        node.child_by_field_name("arguments"),
    ) else {
        return Vec::new();
    };
    if !matches!(receiver.kind(), "constant" | "scope_resolution") {
        return Vec::new();
    }
    let raw = &text[receiver.byte_range()];
    let method = &text[method.byte_range()];
    // Preserve the existing bounded value-protection fallback rather than
    // allocating a vector for every child of a hostile argument list.
    if args.named_child_count() > 256 {
        return vec![args];
    }
    let mut cursor = args.walk();
    let arguments: Vec<_> = args
        .named_children(&mut cursor)
        .filter(|n| n.kind() != "comment")
        .collect();
    // An oversized callee is uninspected, never a public-argument exemption.
    if raw.len() > 4096 || method.len() > 128 {
        return arguments;
    }
    let receiver = raw.split_whitespace().collect::<String>();
    let key = format!(
        "source.ruby.pqc_call:{}.{}",
        receiver.trim_start_matches("::"),
        method
    );
    if key.len() > 512 {
        return arguments;
    }
    let Some(record) = knowledge.and_then(|kb| kb.detection("lookup.v1", &key)) else {
        return Vec::new();
    };
    let pqc_scan_knowledge::Body::Detection { language, .. } = &record.body else {
        return Vec::new();
    };
    if language
        .as_deref()
        .is_some_and(|language| language != "ruby")
    {
        return Vec::new();
    }
    consulted.insert(record.id.clone());
    arguments.into_iter().skip(1).collect()
}
