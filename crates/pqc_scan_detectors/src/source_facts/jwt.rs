//! Explicit jsonwebtoken signing options, never inferred from nearby literals.
use super::{
    context::{children, literal, unwrap_expression, Context, MAX_DEPTH},
    Facts,
};
use std::collections::BTreeSet;
use tree_sitter::Node;
const ID: &str = "TS_NODE_JOSE_USAGE";

pub(super) fn module(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.jose.module:{name}"))
            .is_some()
    }
}
fn signing_method(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.jose.method:{name}"))
            .is_some()
    }
}
pub(super) fn known_algorithm(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_target(&format!("source.jose.algorithm:{name}"))
            .is_some()
    }
}
pub(super) fn option_field<'k>(ctx: &'k Context<'_, '_>, field: &str) -> Option<&'k str> {
    {
        ctx.knowledge_values("source.jose.options")?
            .get(field)
            .map(String::as_str)
    }
}
pub(super) fn namespace_origin(
    ctx: &Context<'_, '_>,
    node: Node<'_>,
    depth: usize,
    unchanged: bool,
) -> bool {
    if depth > MAX_DEPTH {
        ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
        return false;
    }
    let node = unwrap_expression(node);
    if node.kind() == "identifier" {
        let Some(b) = ctx
            .lookup(node, ctx.source(node))
            .filter(|b| !unchanged || ctx.unchanged(b))
        else {
            return false;
        };
        return b.imported.as_deref() == Some("@jsonwebtoken")
            || b.projection.is_none()
                && b.value.is_some_and(|v| {
                    v.start_byte() < node.start_byte()
                        && namespace_origin(ctx, v, depth + 1, unchanged)
                });
    }
    if node.kind() != "call_expression" {
        return false;
    }
    let Some(function) = node.child_by_field_name("function") else {
        return false;
    };
    ctx.source(function) == "require"
        && ctx.lookup(function, "require").is_none()
        && node.child_by_field_name("arguments").is_some_and(|args| {
            args.named_child_count() == 1
                && args
                    .named_child(0)
                    .and_then(|n| literal(ctx.text, n))
                    .is_some_and(|s| module(ctx, s))
        })
}
// An alias write must not disappear merely because the write itself made that
// alias "changed". Follow possible origins without the unchanged filter here.
// Namespace escape into containers/calls/returns is conservatively unresolved.
pub(super) fn namespace_may_change(ctx: &Context<'_, '_>) -> bool {
    namespace_changes(ctx, false)
}

pub(super) fn namespace_changes(ctx: &Context<'_, '_>, graph: bool) -> bool {
    for &node in &ctx.nodes {
        if graph
            && node.kind() == "shorthand_property_identifier"
            && ctx.lookup(node, ctx.source(node)).is_some_and(|b| {
                b.imported.as_deref() == Some("@jsonwebtoken")
                    || (b.projection.is_none()
                        && b.value.is_some_and(|v| namespace_origin(ctx, v, 0, false)))
            })
        {
            return true;
        }
        if graph
            && node.parent().is_some_and(|p| {
                p.kind() == "nested_type_identifier"
                    || (p.kind() == "class" && p.child_by_field_name("name") == Some(node))
            })
        {
            continue;
        }
        if !matches!(node.kind(), "identifier" | "call_expression")
            || !namespace_origin(ctx, node, 0, false)
        {
            continue;
        }
        let Some(parent) = node.parent() else {
            return true;
        };
        if matches!(parent.kind(), "namespace_import" | "import_clause") {
            continue;
        }
        if parent.kind() == "variable_declarator"
            && parent
                .child_by_field_name("value")
                .is_some_and(|n| n.id() == node.id())
        {
            continue;
        }
        if !matches!(parent.kind(), "member_expression" | "subscript_expression")
            || parent
                .child_by_field_name("object")
                .is_none_or(|n| n.id() != node.id())
        {
            return true;
        }
        let mut access = parent;
        for depth in 0..=MAX_DEPTH {
            let Some(owner) = access.parent() else {
                return true;
            };
            if matches!(owner.kind(), "member_expression" | "subscript_expression")
                && owner
                    .child_by_field_name("object")
                    .is_some_and(|n| n.id() == access.id())
            {
                if depth == MAX_DEPTH {
                    ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
                    return true;
                }
                access = owner;
                continue;
            }
            if matches!(
                owner.kind(),
                "assignment_expression" | "augmented_assignment_expression"
            ) && owner
                .child_by_field_name("left")
                .is_some_and(|n| n.id() == access.id())
                || owner.kind() == "update_expression"
                || owner.kind() == "unary_expression"
                    && owner
                        .child_by_field_name("operator")
                        .is_some_and(|n| ctx.source(n) == "delete")
            {
                return true;
            }
            break;
        }
    }
    ctx.truncated.get()
}
pub(super) fn signing(ctx: &Context<'_, '_>, node: Node<'_>, depth: usize) -> bool {
    signing_origin(ctx, node, depth, true)
}
fn signing_origin(ctx: &Context<'_, '_>, node: Node<'_>, depth: usize, unchanged: bool) -> bool {
    if depth > MAX_DEPTH {
        ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
        return false;
    }
    let node = unwrap_expression(node);
    if node.kind() == "member_expression" {
        return node
            .child_by_field_name("property")
            .is_some_and(|n| signing_method(ctx, ctx.source(n)))
            && node
                .child_by_field_name("object")
                .is_some_and(|n| namespace_origin(ctx, n, depth + 1, unchanged));
    }
    if node.kind() != "identifier" {
        return false;
    }
    let Some(b) = ctx
        .lookup(node, ctx.source(node))
        .filter(|b| !unchanged || ctx.unchanged(b))
    else {
        return false;
    };
    b.imported
        .as_deref()
        .and_then(|s| s.strip_prefix("jwt:"))
        .is_some_and(|s| signing_method(ctx, s))
        || b.projection.is_none()
            && b.value.is_some_and(|v| {
                v.start_byte() < node.start_byte() && signing_origin(ctx, v, depth + 1, unchanged)
            })
}
pub(super) fn property<'a, 's>(
    ctx: &Context<'a, 's>,
    object: Node<'a>,
    wanted: &str,
) -> Option<Option<Node<'a>>> {
    if object.kind() != "object" {
        return None;
    }
    let mut seen = BTreeSet::new();
    let mut result = None;
    for pair in children(object) {
        if pair.kind() == "comment" {
            continue;
        }
        // Spreads, computed keys, accessors and shorthand can overwrite a
        // property or hide executable behavior. Do not guess their effects.
        if pair.kind() != "pair" {
            return None;
        }
        let key = pair.child_by_field_name("key")?;
        let name = if key.kind() == "property_identifier" {
            ctx.source(key)
        } else {
            literal(ctx.text, key)?
        };
        if !seen.insert(name) {
            return None;
        }
        if name == wanted {
            result = Some(pair.child_by_field_name("value")?);
        }
    }
    Some(result)
}
fn algorithm(ctx: &Context<'_, '_>, options: Node<'_>) -> Option<String> {
    let name = literal(
        ctx.text,
        property(ctx, options, option_field(ctx, "algorithm")?)??,
    )?;
    if !known_algorithm(ctx, name) {
        return None;
    }
    // jsonwebtoken's header can override the algorithm option. Require its
    // explicit value to agree and reject an unresolved or mutating header.
    if let Some(header) = property(ctx, options, option_field(ctx, "header")?)? {
        if let Some(alg) = property(ctx, header, option_field(ctx, "header_algorithm")?)? {
            if literal(ctx.text, alg) != Some(name) {
                return None;
            }
        }
    }
    Some(name.into())
}

// Public presentation is narrower than detection: only closed literal data can
// avoid the unresolved-key fallback. No variable, getter or expression is read.
fn closed_literal(node: Node<'_>, depth: usize) -> bool {
    if depth > MAX_DEPTH {
        return false;
    }
    match node.kind() {
        "string" | "number" | "true" | "false" | "null" => true,
        "object" => closed_object(node, depth),
        "array" => children(node)
            .into_iter()
            .all(|value| closed_literal(value, depth + 1)),
        _ => false,
    }
}

fn closed_object(node: Node<'_>, depth: usize) -> bool {
    children(node).into_iter().all(|pair| {
        pair.kind() == "pair"
            && pair
                .child_by_field_name("key")
                .is_some_and(|key| key.kind() == "property_identifier")
            && pair
                .child_by_field_name("value")
                .is_some_and(|value| closed_literal(value, depth + 1))
    })
}

fn literal_owner(ctx: &Context<'_, '_>, function: Node<'_>) -> bool {
    let owner = if function.kind() == "member_expression"
        && function
            .child_by_field_name("property")
            .is_some_and(|n| ctx.source(n) == "sign")
    {
        function.child_by_field_name("object")
    } else if function.kind() == "identifier" {
        Some(function)
    } else {
        None
    };
    let Some(owner) = owner.filter(|n| n.kind() == "identifier") else {
        return false;
    };
    let Some(binding) = ctx
        .lookup(owner, ctx.source(owner))
        .filter(|b| ctx.unchanged(b))
    else {
        return false;
    };
    if !matches!(
        binding.imported.as_deref(),
        Some("@jsonwebtoken" | "jwt:sign")
    ) {
        return false;
    }
    // A finite presentation-only exemption. Aliases or imports beyond this
    // envelope retain existing conservative masking, not guessed ownership.
    let Some(mut declaration) = ctx
        .nodes
        .iter()
        .take(512)
        .copied()
        .find(|n| n.id() == binding.id)
    else {
        return false;
    };
    for _ in 0..5 {
        if declaration.kind() == "import_statement" {
            return declaration
                .child_by_field_name("source")
                .is_some_and(|n| matches!(ctx.source(n), "'jsonwebtoken'" | "\"jsonwebtoken\""));
        }
        let Some(parent) = declaration.parent() else {
            return false;
        };
        declaration = parent;
    }
    false
}

fn literal_presentation(
    ctx: &Context<'_, '_>,
    args: Node<'_>,
) -> Option<Vec<std::ops::Range<usize>>> {
    if args.named_child_count() != 3
        || args.end_byte() - args.start_byte() > ctx.budget.max_ast_match_bytes
    {
        return None;
    }
    let payload = args.named_child(0)?;
    let key = args.named_child(1)?;
    let options = args.named_child(2)?;
    if ![payload, key, options]
        .into_iter()
        .all(|n| closed_literal(n, 0))
    {
        return None;
    }
    let name = algorithm(ctx, options)?;
    // These are public JOSE identifiers, not arbitrary catalog-supplied text.
    if !matches!(
        name.as_str(),
        "RS256" | "RS384" | "RS512" | "PS256" | "PS384" | "PS512"
    ) || option_field(ctx, "algorithm") != Some("algorithm")
        || option_field(ctx, "header") != Some("header")
        || option_field(ctx, "header_algorithm") != Some("alg")
    {
        return None;
    }
    let mut ranges = vec![key.byte_range()];
    check_payload(payload, &mut ranges);
    for pair in children(options) {
        let field = ctx.source(pair.child_by_field_name("key")?);
        if field == "__proto__" {
            return None;
        }
        let value = pair.child_by_field_name("value")?;
        match field {
            "algorithm" => {}
            "header" if value.kind() == "object" => {
                for pair in children(value) {
                    if ctx.source(pair.child_by_field_name("key")?) == "__proto__" {
                        return None;
                    }
                    if ctx.source(pair.child_by_field_name("key")?) != "alg" {
                        ranges.push(pair.child_by_field_name("value")?.byte_range());
                    }
                }
            }
            _ => ranges.push(value.byte_range()),
        }
    }
    Some(ranges)
}

fn check_payload(payload: Node<'_>, ranges: &mut Vec<std::ops::Range<usize>>) {
    if payload.kind() != "object" || payload.named_child_count() != 0 {
        ranges.push(payload.byte_range());
    }
}

mod references;
pub(crate) use references::SigningReferences;

pub(super) fn inspect(ctx: &Context<'_, '_>, facts: &mut Facts) {
    let changed = namespace_may_change(ctx);
    let bindings = std::cell::OnceCell::new();
    // Presentation protection is independent of algorithm resolution and
    // namespace stability. A possible known signing origin may hold key data.
    {
        for node in &ctx.nodes {
            if node.kind() == "call_expression"
                && node
                    .child_by_field_name("function")
                    .is_some_and(|f| signing_origin(ctx, f, 0, false))
            {
                if let Some(arguments) = node.child_by_field_name("arguments") {
                    let direct = !changed
                        && !ctx.truncated.get()
                        && !facts.truncated
                        && !facts.is_partial()
                        && node
                            .child_by_field_name("function")
                            .is_some_and(|n| signing(ctx, n, 0) && literal_owner(ctx, n));
                    let precise = direct
                        .then(|| literal_presentation(ctx, arguments))
                        .flatten();
                    if direct && precise.is_none() {
                        if let Some(ids) = bindings.get_or_init(|| references::Bindings::new(ctx)) {
                            ids.observe(ctx, arguments, &mut facts.signing_references);
                        }
                    }
                    protect_ranges(facts, precise, arguments);
                }
            }
        }
    }
    if changed {
        return;
    }
    let mut remaining_bytes = ctx.budget.max_ast_match_bytes;
    for (examined, &node) in ctx
        .nodes
        .iter()
        .filter(|n| n.kind() == "call_expression")
        .enumerate()
    {
        if examined >= ctx.budget.max_match_candidates {
            facts.truncated = true;
            break;
        }
        let Some(function) = node.child_by_field_name("function") else {
            continue;
        };
        if !signing(ctx, function, 0) {
            continue;
        }
        let Some(args) = node.child_by_field_name("arguments") else {
            continue;
        };
        if args.named_child_count() != 3 {
            continue;
        }
        let cost = args.end_byte() - args.start_byte();
        if cost > remaining_bytes {
            facts.truncated = true;
            break;
        }
        remaining_bytes -= cost;
        let Some(name) = args.named_child(2).and_then(|n| algorithm(ctx, n)) else {
            continue;
        };
        let next = facts.hits.get(ID).map_or(0, Vec::len);
        facts.callee(ID, node, "explicit_jsonwebtoken_signing_options");
        facts.bind_context(
            ID,
            node.start_byte(),
            "source.jose.method:sign".into(),
            pqc_scan_core::recommendation::context::SourceKind::ApiCall,
        );
        if let Some(hit) = facts.hits.get_mut(ID).and_then(|hits| hits.get_mut(next)) {
            hit.source_api_typed = true;
            hit.algorithm_references.push(name.clone());
        }
        {
            let options = args.named_child(2).unwrap();
            if let Some(Some(value)) =
                option_field(ctx, "algorithm").and_then(|field| property(ctx, options, field))
            {
                facts
                    .public_algorithm_ranges
                    .push((value.byte_range(), name.clone()));
            }
            if let Some(Some(header)) =
                option_field(ctx, "header").and_then(|field| property(ctx, options, field))
            {
                if let Some(Some(value)) = option_field(ctx, "header_algorithm")
                    .and_then(|field| property(ctx, header, field))
                {
                    facts
                        .public_algorithm_ranges
                        .push((value.byte_range(), name));
                }
            }
        }
    }
}

fn protect_ranges(
    facts: &mut Facts,
    precise: Option<Vec<std::ops::Range<usize>>>,
    arguments: Node<'_>,
) {
    if let Some(ranges) = precise {
        facts.jwt_literal_arguments.push(arguments.byte_range());
        facts.sensitive_ranges.extend(ranges);
    } else {
        facts.sensitive_ranges.push(arguments.byte_range());
    }
}
