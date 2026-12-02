use super::{
    context::{children, pattern_names, Context, MAX_DEPTH},
    Facts,
};
use tree_sitter::Node;
fn canonical(ctx: &Context<'_, '_>, node: Node<'_>, depth: usize) -> Option<String> {
    if depth > MAX_DEPTH {
        ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
        return None;
    }
    if node.kind() == "attribute" {
        let object = canonical(ctx, node.child_by_field_name("object")?, depth + 1)?;
        return Some(format!(
            "{object}.{}",
            ctx.source(node.child_by_field_name("attribute")?)
        ));
    }
    if node.kind() != "identifier" {
        return None;
    }
    let name = ctx.source(node);
    if let Some(b) = ctx.lookup(node, name) {
        if !ctx.unchanged(b) {
            return None;
        }
        return b
            .imported
            .as_deref()?
            .strip_prefix("python:")
            .map(str::to_string);
    }
    Some(name.into())
}
fn generation(name: &str, pattern: &regex::Regex) -> bool {
    super::exact_match(pattern, &format!("{name}("))
}
pub(super) fn inspect<'a>(
    ctx: &mut Context<'a, '_>,
    facts: &mut Facts,
    rules: &pqc_scan_rules::RuleSet,
) {
    let Some(pattern) = rules
        .get("PQC_PYTHON_API")
        .and_then(|r| r.compiled_pattern())
    else {
        return;
    };
    let nodes = ctx.nodes.clone();
    for node in &nodes {
        let scope = ctx.scope(*node);
        match node.kind() {
            "import_from_statement" => {
                let Some(module) = node.child_by_field_name("module_name") else {
                    continue;
                };
                let reference_start = module.start_byte();
                let module = ctx.bounded_source(module);
                let module_prefix = ctx
                    .knowledge_values(&format!("source.python.module:{module}"))
                    .and_then(|b| b.get("canonical_prefix"))
                    .cloned();
                let trusted = if ctx.knowledge.is_some() {
                    module_prefix.is_some()
                } else {
                    module == "cryptography.hazmat.primitives.asymmetric"
                        || module == "cryptography.hazmat.primitives.asymmetric.mlkem"
                        || module == "cryptography.hazmat.primitives.asymmetric.mldsa"
                };
                let mut recognized = false;
                for name in children(*node).into_iter().filter(|n| {
                    n.start_byte() > node.child_by_field_name("module_name").unwrap().end_byte()
                }) {
                    let (original, alias) = if name.kind() == "aliased_import" {
                        let Some(original) = name.child_by_field_name("name") else {
                            continue;
                        };
                        (
                            original,
                            name.child_by_field_name("alias").unwrap_or(original),
                        )
                    } else {
                        (name, name)
                    };
                    let original_name = ctx.source(original);
                    let canonical = if ctx.knowledge.is_some() {
                        match module_prefix.as_deref() {
                            Some("") | None => original_name.into(),
                            Some(prefix) => format!("{prefix}.{original_name}"),
                        }
                    } else if module.ends_with(".mlkem") {
                        format!("mlkem.{original_name}")
                    } else if module.ends_with(".mldsa") {
                        format!("mldsa.{original_name}")
                    } else {
                        original_name.into()
                    };
                    let namespace = if ctx.knowledge.is_some() {
                        ctx.knowledge_values(&format!("source.python.namespace:{canonical}"))
                            .is_some()
                    } else {
                        matches!(canonical.as_str(), "mlkem" | "mldsa")
                    };
                    let known = trusted
                        && (namespace || generation(&format!("{canonical}.generate"), pattern));
                    recognized |= known;
                    ctx.add(
                        scope,
                        ctx.source(alias),
                        None,
                        None,
                        known.then(|| format!("python:{canonical}")),
                        alias.id(),
                    );
                }
                if recognized {
                    facts.reference(
                        "PQC_PYTHON_API",
                        *node,
                        reference_start,
                        "explicit_python_pqc_import",
                    );
                }
            }
            "assignment" | "augmented_assignment" | "for_statement" => {
                if let Some(left) = node.child_by_field_name("left") {
                    for (name, _) in pattern_names(left, ctx.text, 0) {
                        ctx.add(
                            scope,
                            &name,
                            node.child_by_field_name("right"),
                            None,
                            None,
                            left.id(),
                        );
                    }
                }
            }
            "import_statement" => {
                for import in children(*node) {
                    let name = import
                        .child_by_field_name("alias")
                        .or_else(|| import.named_child(0))
                        .unwrap_or(import);
                    ctx.add(scope, ctx.source(name), None, None, None, name.id());
                }
            }
            "as_pattern" | "except_clause" => {
                if let Some(alias) = node.child_by_field_name("alias") {
                    for (name, _) in pattern_names(alias, ctx.text, 0) {
                        ctx.add(scope, &name, None, None, None, alias.id());
                    }
                }
            }
            "parameters" | "lambda_parameters" => {
                for (name, _) in pattern_names(*node, ctx.text, 0) {
                    ctx.add(scope, &name, None, None, None, node.id());
                }
            }
            "function_definition" => {
                if let Some(name) = node.child_by_field_name("name") {
                    ctx.add(
                        ctx.parent_scope(*node),
                        ctx.source(name),
                        None,
                        None,
                        None,
                        name.id(),
                    );
                }
            }
            "class_definition" => {
                if let Some(name) = node.child_by_field_name("name") {
                    ctx.add(
                        ctx.parent_scope(*node),
                        ctx.source(name),
                        None,
                        None,
                        None,
                        name.id(),
                    );
                }
            }
            _ => {}
        }
    }
    let mut examined = 0;
    for node in nodes {
        if !matches!(node.kind(), "call" | "ERROR") {
            continue;
        }
        if examined >= ctx.budget.max_match_candidates {
            facts.truncated = true;
            break;
        }
        examined += 1;
        if node.kind() == "call" {
            if !ctx.unambiguous_string_context(node.start_byte()) {
                continue;
            }
            if let Some(name) = node
                .child_by_field_name("function")
                .and_then(|n| canonical(ctx, n, 0))
                .filter(|name| generation(name, pattern))
            {
                if ctx.knowledge.is_some() {
                    let algorithm =
                        ctx.knowledge_target(&format!("source.python.generation:{name}"));
                    let next = facts.hits.get("PQC_PYTHON_API").map_or(0, Vec::len);
                    facts.source_api(
                        "PQC_PYTHON_API",
                        node,
                        "explicit_python_generation_reference",
                        &algorithm.into_iter().collect::<Vec<_>>(),
                        "Python cryptographic source reference",
                    );
                    // An empty, plain generation call contains no argument
                    // payload. Retain its existing public finding identity.
                    if node
                        .child_by_field_name("arguments")
                        .is_some_and(|args| args.named_child_count() == 0)
                        && ctx
                            .source(node)
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"_().".contains(&b))
                    {
                        if let Some(hit) = facts
                            .hits
                            .get_mut("PQC_PYTHON_API")
                            .and_then(|hits| hits.get_mut(next))
                        {
                            hit.safe_preview = None;
                        }
                    }
                } else {
                    facts.node(
                        "PQC_PYTHON_API",
                        node,
                        "explicit_python_generation_reference",
                    );
                }
            }
        } else {
            let raw = ctx.bounded_source(node);
            for (candidate, hit) in pattern.find_iter(raw).enumerate() {
                if candidate >= ctx.budget.max_match_candidates {
                    facts.truncated = true;
                    break;
                }
                let start = node.start_byte() + hit.start();
                let root = hit.as_str().split('.').next().unwrap_or("");
                let shadowed = ctx.lookup(node, root).is_some_and(|b| b.imported.is_none());
                if ctx.code_at(start) && !shadowed {
                    if ctx.knowledge.is_some() {
                        facts.sensitive_ranges.push(start..node.end_byte());
                    }
                    facts.push(
                        "PQC_PYTHON_API",
                        start,
                        node.start_byte() + hit.end(),
                        "bounded_syntax_recovery",
                    );
                }
            }
        }
    }
}
