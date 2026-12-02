use super::{
    context::{children, pattern_names, Context, MAX_DEPTH},
    Facts,
};
use tree_sitter::Node;
const LEGACY_CRATES: [&str; 3] = ["ml_kem", "ml_dsa", "slh_dsa"];
static INCOMPLETE_USE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    let crates = LEGACY_CRATES.map(regex::escape).join("|");
    regex::Regex::new(&format!(r"^\s*use\s+({crates})::\s*$")).expect("known Rust crate names")
});
fn registered_crate(ctx: &Context<'_, '_>, name: &str) -> bool {
    if ctx.knowledge.is_some() {
        ctx.knowledge_values(&format!("source.rust.crate:{name}"))
            .is_some()
    } else {
        LEGACY_CRATES.contains(&name)
    }
}
fn incomplete_crate<'s>(ctx: &Context<'_, '_>, raw: &'s str) -> Option<(&'s str, usize)> {
    if ctx.knowledge.is_none() {
        let matched = INCOMPLETE_USE.captures(raw)?.get(1)?;
        return Some((matched.as_str(), matched.start()));
    }
    let padding = raw.len() - raw.trim_start().len();
    let raw = raw.trim_start();
    let rest = raw.strip_prefix("use")?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let name = rest.trim().strip_suffix("::")?.trim();
    if name.is_empty()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || !registered_crate(ctx, name)
    {
        return None;
    }
    Some((name, padding + raw.find(name)?))
}
fn root_name(ctx: &Context<'_, '_>, mut node: Node<'_>) -> String {
    for _ in 0..MAX_DEPTH {
        if let Some(path) = node.child_by_field_name("path") {
            node = path;
            continue;
        }
        if matches!(node.kind(), "use_wildcard" | "use_as_clause") {
            if let Some(child) = node.named_child(0) {
                node = child;
                continue;
            }
        }
        return ctx.source(node).trim_start_matches("::").to_string();
    }
    ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
    String::new()
}
fn external(ctx: &Context<'_, '_>, node: Node<'_>) -> bool {
    let name = root_name(ctx, node);
    registered_crate(ctx, &name)
        && (ctx.source(node).starts_with("::") || ctx.lookup(node, &name).is_none())
}
fn known_type(ctx: &Context<'_, '_>, name: &str, krate: &str) -> bool {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_target(&format!("source.rust.type:{krate}::{name}"))
            .is_some();
    }
    match krate {
        "ml_kem" => matches!(name, "MlKem512" | "MlKem768" | "MlKem1024"),
        "ml_dsa" => matches!(name, "MlDsa44" | "MlDsa65" | "MlDsa87"),
        _ => false,
    }
}
fn type_path(ctx: &Context<'_, '_>, node: Node<'_>, wildcards: &[String]) -> Option<String> {
    let raw = ctx.source(node);
    let absolute = raw.starts_with("::");
    let raw = raw.trim_start_matches("::");
    let (root, suffix) = raw.split_once("::").unwrap_or((raw, ""));
    if !absolute {
        if let Some(binding) = ctx.lookup(node, root) {
            let imported = ctx
                .unchanged(binding)
                .then_some(binding)?
                .imported
                .as_deref()?
                .strip_prefix("rust:")?;
            let krate = imported.split("::").next()?;
            if !registered_crate(ctx, krate) {
                return None;
            }
            return Some(if suffix.is_empty() {
                imported.to_owned()
            } else {
                format!("{imported}::{suffix}")
            });
        }
    }
    if registered_crate(ctx, root) {
        return Some(raw.to_owned());
    }
    if suffix.is_empty() && !absolute {
        let krate = wildcards.iter().find(|krate| {
            known_type(ctx, root, krate) && ctx.lookup(node, &format!("*{krate}")).is_some()
        })?;
        return Some(format!("{krate}::{root}"));
    }
    None
}
fn type_family(ctx: &Context<'_, '_>, node: Node<'_>, wildcards: &[String]) -> Option<String> {
    if ctx.knowledge.is_some() {
        return type_path(ctx, node, wildcards)
            .map(|path| path.split("::").next().unwrap().to_owned());
    }
    if matches!(node.kind(), "scoped_identifier" | "scoped_type_identifier") {
        return external(ctx, node).then(|| root_name(ctx, node));
    }
    if !matches!(node.kind(), "identifier" | "type_identifier") {
        return None;
    }
    let name = ctx.source(node);
    if let Some(b) = ctx.lookup(node, name) {
        let imported = ctx
            .unchanged(b)
            .then_some(b)?
            .imported
            .as_deref()?
            .strip_prefix("rust:")?;
        let krate = imported.split("::").next()?;
        return registered_crate(ctx, krate).then(|| krate.to_owned());
    }
    LEGACY_CRATES
        .into_iter()
        .find(|krate| {
            known_type(ctx, name, krate) && ctx.lookup(node, &format!("*{krate}")).is_some()
        })
        .map(str::to_owned)
}
fn reference(
    ctx: &Context<'_, '_>,
    facts: &mut Facts,
    node: Node<'_>,
    path: &str,
    reason: &'static str,
) {
    let target = ctx
        .knowledge_target(&format!("source.rust.type:{path}"))
        .or_else(|| {
            ctx.knowledge_target(&format!(
                "source.rust.crate:{}",
                path.split("::").next().unwrap_or("")
            ))
        });
    if let Some(target) = target {
        let next = facts.hits.get("PQC_RUST_API").map_or(0, Vec::len);
        facts.source_api(
            "PQC_RUST_API",
            node,
            reason,
            &[target],
            "Rust cryptographic API reference",
        );
        // An exact admitted type spelling in a plain import is public syntax.
        // Other imports and calls keep the bounded generic presentation.
        if reason == "explicit_rust_pqc_import"
            && ctx.source(node) == path
            && ctx
                .knowledge_values(&format!("source.rust.type:{path}"))
                .is_some()
        {
            if let Some(hit) = facts
                .hits
                .get_mut("PQC_RUST_API")
                .and_then(|hits| hits.get_mut(next))
            {
                hit.safe_preview = None;
            }
        }
    }
}
fn generation(ctx: &Context<'_, '_>, node: Node<'_>, wildcards: &[String]) -> Option<String> {
    if node.kind() != "call_expression" {
        return None;
    }
    let function = node.child_by_field_name("function")?;
    if function.kind() != "scoped_identifier" {
        return None;
    }
    let method = ctx.source(function.child_by_field_name("name")?);
    let krate = type_family(ctx, function.child_by_field_name("path")?, wildcards)?;
    let selected = if ctx.knowledge.is_some() {
        ctx.knowledge_values(&format!("source.rust.generation:{krate}::{method}"))
            .is_some()
    } else {
        method == "generate"
    };
    selected.then_some(krate)
}
fn role(
    ctx: &Context<'_, '_>,
    node: Node<'_>,
    wildcards: &[String],
    depth: usize,
) -> Option<(String, usize, String)> {
    if depth > MAX_DEPTH {
        ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
        return None;
    }
    if node.kind() != "identifier" {
        return None;
    }
    let b = ctx.lookup(node, ctx.source(node))?;
    if !ctx.unchanged(b) {
        return None;
    }
    let value = b.value?;
    if value.start_byte() >= node.start_byte() {
        return None;
    }
    if let Some(krate) = generation(ctx, value, wildcards) {
        let tuple = if ctx.knowledge.is_some() {
            ctx.knowledge_values(&format!("source.rust.crate:{krate}"))
                .and_then(|v| v.get("tuple_keypair"))
                .is_some_and(|v| v == "true")
        } else {
            krate == "ml_kem"
        };
        if tuple {
            let path = if ctx.knowledge.is_some() {
                let typ = value
                    .child_by_field_name("function")?
                    .child_by_field_name("path")?;
                type_path(ctx, typ, wildcards)?
            } else {
                krate.clone()
            };
            return Some((krate, b.projection.as_deref()?.parse().ok()?, path));
        }
    }
    if b.projection.is_none() {
        return role(ctx, value, wildcards, depth + 1);
    }
    None
}
pub(super) fn inspect<'a>(ctx: &mut Context<'a, '_>, facts: &mut Facts, enabled: bool) {
    let nodes = ctx.nodes.clone();
    let mut wildcards = Vec::new();
    for node in &nodes {
        let scope = ctx.scope(*node);
        match node.kind() {
            "mod_item" | "struct_item" | "enum_item" | "function_item" => {
                if let Some(name) = node.child_by_field_name("name") {
                    let scope = if node.kind() == "function_item" {
                        ctx.parent_scope(*node)
                    } else {
                        scope
                    };
                    ctx.add_hoisted(scope, ctx.source(name), None, name.id());
                }
            }
            "let_declaration" => {
                if let Some(pattern) = node.child_by_field_name("pattern") {
                    for (name, projection) in pattern_names(pattern, ctx.text, 0) {
                        ctx.add(
                            scope,
                            &name,
                            node.child_by_field_name("value"),
                            projection,
                            None,
                            pattern.id(),
                        );
                    }
                }
            }
            "parameter" => {
                if let Some(pattern) = node.child_by_field_name("pattern") {
                    for (name, _) in pattern_names(pattern, ctx.text, 0) {
                        ctx.add(scope, &name, None, None, None, pattern.id());
                    }
                }
            }
            "closure_parameters" => {
                for (name, _) in pattern_names(*node, ctx.text, 0) {
                    ctx.add(scope, &name, None, None, None, node.id());
                }
            }
            "type_parameter" => {
                let mut ancestor = node.parent();
                let mut applicable = false;
                for _ in 0..64 {
                    let Some(parent) = ancestor else {
                        break;
                    };
                    if matches!(parent.kind(), "struct_item" | "enum_item") {
                        break;
                    }
                    if matches!(parent.kind(), "function_item" | "impl_item" | "trait_item") {
                        applicable = true;
                        break;
                    }
                    ancestor = parent.parent();
                }
                if applicable {
                    if let Some(name) = node.child_by_field_name("name") {
                        ctx.add(scope, ctx.source(name), None, None, None, name.id());
                    }
                }
            }
            _ => {}
        }
    }
    if !enabled {
        return;
    }
    for node in &nodes {
        if node.kind() != "use_declaration" {
            continue;
        }
        let Some(argument) = node.child_by_field_name("argument") else {
            continue;
        };
        if !external(ctx, argument) {
            continue;
        }
        let krate = root_name(ctx, argument);
        if ctx.knowledge.is_some() {
            let path = if argument.kind() == "use_as_clause" || argument.kind() == "scoped_use_list"
            {
                argument.child_by_field_name("path").unwrap_or(argument)
            } else {
                argument
            };
            reference(
                ctx,
                facts,
                argument,
                ctx.source(path).trim_start_matches("::"),
                "explicit_rust_pqc_import",
            );
        } else {
            facts.node("PQC_RUST_API", argument, "explicit_rust_pqc_import");
        }
        if argument.kind() == "use_wildcard" {
            if !wildcards.contains(&krate) {
                if wildcards.len() == 64 {
                    ctx.limit("rust_wildcard_imports", 64, 64);
                    continue;
                }
                wildcards.push(krate.clone());
            }
            ctx.add_hoisted(
                ctx.scope(*node),
                &format!("*{krate}"),
                Some(format!("rust:{krate}::*")),
                argument.id(),
            );
            continue;
        }
        if argument.kind() == "use_as_clause" {
            if let Some(alias) = argument.child_by_field_name("alias") {
                ctx.add_hoisted(
                    ctx.scope(*node),
                    ctx.source(alias),
                    Some(if ctx.knowledge.is_some() {
                        format!(
                            "rust:{}",
                            ctx.source(argument.child_by_field_name("path").unwrap_or(argument))
                                .trim_start_matches("::")
                        )
                    } else {
                        format!("rust:{krate}")
                    }),
                    alias.id(),
                );
            }
        } else if let Some(name) = argument.child_by_field_name("name") {
            ctx.add_hoisted(
                ctx.scope(*node),
                ctx.source(name),
                Some(if ctx.knowledge.is_some() {
                    format!("rust:{}", ctx.source(argument).trim_start_matches("::"))
                } else {
                    format!("rust:{krate}")
                }),
                name.id(),
            );
        } else if let Some(list) = argument.child_by_field_name("list") {
            for name in children(list) {
                if matches!(name.kind(), "identifier" | "type_identifier") {
                    ctx.add_hoisted(
                        ctx.scope(*node),
                        ctx.source(name),
                        Some(if ctx.knowledge.is_some() {
                            format!("rust:{krate}::{}", ctx.source(name))
                        } else {
                            format!("rust:{krate}")
                        }),
                        name.id(),
                    );
                }
            }
        }
    }
    for node in &nodes {
        if node.kind() == "assignment_expression" {
            if let Some(left) = node.child_by_field_name("left") {
                for (name, _) in pattern_names(left, ctx.text, 0) {
                    ctx.mark_write(left, &name);
                }
            }
        }
    }
    let mut examined = 0;
    for node in nodes {
        if examined >= ctx.budget.max_match_candidates {
            facts.truncated = true;
            break;
        }
        match node.kind() {
            "call_expression" => {
                examined += 1;
                if generation(ctx, node, &wildcards).is_some() {
                    if ctx.knowledge.is_some() {
                        if let Some(path) = node
                            .child_by_field_name("function")
                            .and_then(|f| f.child_by_field_name("path"))
                            .and_then(|p| type_path(ctx, p, &wildcards))
                        {
                            reference(ctx, facts, node, &path, "locally_imported_rust_type");
                        }
                    } else {
                        facts.callee("PQC_RUST_API", node, "locally_imported_rust_type");
                    }
                    continue;
                }
                let Some(function) = node.child_by_field_name("function") else {
                    continue;
                };
                if function.kind() == "field_expression" {
                    let (Some(value), Some(field)) = (
                        function.child_by_field_name("value"),
                        function.child_by_field_name("field"),
                    ) else {
                        continue;
                    };
                    let method = ctx.source(field);
                    let role = role(ctx, value, &wildcards, 0);
                    let selected = if ctx.knowledge.is_some() {
                        role.as_ref().is_some_and(|(krate, index, _)| {
                            ctx.knowledge_values(&format!("source.rust.receiver:{krate}::{method}"))
                                .and_then(|v| v.get("tuple_index"))
                                .and_then(|v| v.parse::<usize>().ok())
                                == Some(*index)
                        })
                    } else {
                        (method == "encapsulate" && role.as_ref().is_some_and(|(_, i, _)| *i == 1))
                            || (method == "decapsulate"
                                && role.as_ref().is_some_and(|(_, i, _)| *i == 0))
                    };
                    if selected {
                        if ctx.knowledge.is_some() {
                            if let Some((_, _, path)) = &role {
                                reference(
                                    ctx,
                                    facts,
                                    node,
                                    path,
                                    "local_ml_kem_receiver_provenance",
                                );
                            }
                        } else {
                            facts.callee("PQC_RUST_API", node, "local_ml_kem_receiver_provenance");
                        }
                    }
                }
            }
            "scoped_identifier" | "scoped_type_identifier" => {
                examined += 1;
                let mut parent = node.parent();
                let mut in_import = false;
                let mut nested = false;
                for _ in 0..MAX_DEPTH {
                    let Some(p) = parent else {
                        break;
                    };
                    if p.kind() == "use_declaration" {
                        in_import = true;
                        break;
                    }
                    if p.kind() == "scoped_identifier" || p.kind() == "scoped_type_identifier" {
                        nested = true;
                    }
                    parent = p.parent();
                }
                if !in_import && !nested && external(ctx, node) {
                    if ctx.knowledge.is_some() {
                        reference(
                            ctx,
                            facts,
                            node,
                            ctx.source(node).trim_start_matches("::"),
                            "explicit_rust_crate_symbol",
                        );
                    } else {
                        facts.node("PQC_RUST_API", node, "explicit_rust_crate_symbol");
                    }
                }
            }
            "ERROR" => {
                examined += 1;
                let raw = ctx.source(node);
                if raw.len() > ctx.budget.max_ast_match_bytes {
                    facts.truncated = true;
                    continue;
                }
                if let Some((name, offset)) = incomplete_crate(ctx, raw) {
                    if ctx.code_at(node.start_byte() + offset) && ctx.lookup(node, name).is_none() {
                        if ctx.knowledge.is_some() {
                            if let Some(target) =
                                ctx.knowledge_target(&format!("source.rust.crate:{name}"))
                            {
                                facts.source_api_range(
                                    "PQC_RUST_API",
                                    node.start_byte() + offset..node.end_byte(),
                                    "bounded_incomplete_rust_import",
                                    &[target],
                                    "Rust cryptographic crate reference",
                                );
                            }
                        } else {
                            facts.push(
                                "PQC_RUST_API",
                                node.start_byte() + offset,
                                node.end_byte(),
                                "bounded_incomplete_rust_import",
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
