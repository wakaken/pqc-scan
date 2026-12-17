//! Structural C-family wrappers only. No macro expansion or filesystem access.
use super::super::context::{children, Context};
use super::{BTreeMap, BTreeSet, Reason, MAX_FACTS};
use tree_sitter::{Node, Parser, Tree};

fn marker(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.starts_with(|c: char| c.is_ascii_uppercase() || c == '_')
        && s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

// Recognize one matched pair of standalone namespace markers. Use an anonymous
// namespace so declaration recovery cannot export these names. Keep every byte
// position, require the braces to delimit one real top-level syntax node, and
// reject markers in comments, strings, conditional branches or macro bodies.
fn namespace_input(text: &str) -> Option<(Vec<u8>, usize, usize)> {
    let mut lines = text
        .split_inclusive('\n')
        .scan(0, |pos, line| {
            let start = *pos;
            *pos += line.len();
            Some((start, line.trim_end()))
        })
        .filter(|(_, line)| line.ends_with("_NAMESPACE_BEGIN") || line.ends_with("_NAMESPACE_END"));
    let (start, begin) = lines.next()?;
    let (end, finish) = lines.next()?;
    let prefix = begin.strip_suffix("_NAMESPACE_BEGIN")?;
    if lines.next().is_some()
        || !marker(prefix)
        || Some(prefix) != finish.strip_suffix("_NAMESPACE_END")
        || text.matches(begin).count() != 1
        || text.matches(finish).count() != 1
    {
        return None;
    }
    let mut input = text.as_bytes().to_vec();
    input[start..start + begin.len()].fill(b' ');
    input[start..start + 11].copy_from_slice(b"namespace {");
    input[end..end + finish.len()].fill(b' ');
    input[end] = b'}';
    Some((input, start, end))
}

pub(super) fn namespace_tree(
    parser: &mut Parser,
    text: &str,
    remaining: usize,
) -> Result<Tree, Reason> {
    let (input, start, end) = namespace_input(text).ok_or(Reason::Unsupported)?;
    let tree = parser.parse(input, None).ok_or(Reason::Unavailable)?;
    let root = tree.root_node();
    if root.descendant_count() > remaining {
        return Err(Reason::Limit);
    }
    if root.has_error() {
        return Err(Reason::Unsupported);
    }
    let matched = children(root)
        .into_iter()
        .any(|n| n.kind() == "namespace_definition" && n.byte_range() == (start..end + 1));
    matched.then_some(tree).ok_or(Reason::Unsupported)
}

pub(super) fn header(path: &str) -> bool {
    matches!(path.rsplit_once('.'), Some((_, "h" | "hh" | "hpp" | "hxx")))
}

// An include guard must wrap the whole header, define the same conventional
// guard name first, and have no alternative. It never makes an inner #if true.
pub(super) fn guard<'a>(root: Node<'a>, text: &str) -> Option<(Node<'a>, Node<'a>)> {
    let outer = children(root);
    let &[wrapper] = outer.as_slice() else {
        return None;
    };
    if !matches!(wrapper.kind(), "preproc_ifdef" | "preproc_if")
        || !text[wrapper.byte_range()].trim_end().ends_with("#endif")
        || wrapper.child_by_field_name("alternative").is_some()
    {
        return None;
    }
    let start = text[wrapper.byte_range()].lines().next()?.trim_end();
    let name = start
        .strip_prefix("#ifndef ")
        .map(str::trim)
        .or_else(|| start.strip_prefix("#if !defined(")?.strip_suffix(')'))?;
    let base = name.trim_end_matches('_');
    if !marker(name)
        || !["_H", "_HPP", "_HH", "_HXX", "_INCLUDED"]
            .iter()
            .any(|s| base.ends_with(s))
    {
        return None;
    }
    let define = *children(wrapper).get(1)?;
    if define.kind() != "preproc_def"
        || define.has_error()
        || text[define.byte_range()]
            .trim()
            .strip_prefix("#define ")?
            .trim()
            != name
        || text[define.end_byte()..wrapper.end_byte()].contains(name)
    {
        return None;
    }
    Some((wrapper, define))
}

// Only an inert forwarding header can supply another hop. Never follow
// paths with directories, aliases, guard overrides or competing includes.
pub(super) fn forwarded_header(root: Node<'_>, text: &str) -> Option<String> {
    if root.has_error() {
        return None;
    }
    let (scope, define) = guard(root, text).map_or((root, None), |(g, d)| (g, Some(d)));
    let mut target = None;
    for n in children(scope) {
        if Some(n) == define
            || Some(n) == scope.child_by_field_name("name")
            || Some(n) == scope.child_by_field_name("condition")
        {
            continue;
        }
        if n.kind() != "preproc_include" || target.is_some() {
            return None;
        }
        let raw = &text[n.child_by_field_name("path")?.byte_range()];
        let file = raw.strip_prefix('"')?.strip_suffix('"')?;
        if !pqc_scan_core::crypto_graph::public_module_literal(raw)
            || file.contains(['/', '\\'])
            || !header(file)
        {
            return None;
        }
        target = Some(file.to_owned());
    }
    target
}

// Only record an in-body feature test as a conditional call. Never
// recover a conditional declaration, an alternative or a disabled branch.
pub(super) fn feature_test<'s>(
    n: Node<'_>,
    text: &'s str,
    macros: &BTreeSet<String>,
    features: &mut BTreeSet<&'s str>,
) -> bool {
    if n.has_error() {
        return false;
    }
    let condition = match n.kind() {
        "preproc_ifdef" => n.child_by_field_name("name"),
        "preproc_if" => n.child_by_field_name("condition"),
        _ => None,
    };
    let Some(condition) = condition.filter(|v| v.byte_range().len() <= 512) else {
        return false;
    };
    let mut pending = vec![condition];
    while let Some(v) = pending.pop() {
        match v.kind() {
            "binary_expression"
                if v.child_by_field_name("operator")
                    .is_some_and(|op| matches!(op.kind(), "&&" | "||")) =>
            {
                pending.extend(children(v))
            }
            "parenthesized_expression" => pending.extend(children(v)),
            "unary_expression"
                if v.child_by_field_name("operator")
                    .is_some_and(|op| op.kind() == "!") =>
            {
                pending.extend(children(v))
            }
            "identifier"
                if v.parent()
                    .is_some_and(|p| matches!(p.kind(), "preproc_defined" | "preproc_ifdef")) =>
            {
                let id = &text[v.byte_range()];
                if features.len() >= 32 || macros.contains(id) || !features.insert(id) {
                    return false;
                }
            }
            "preproc_defined" => pending.extend(children(v)),
            _ => return false,
        }
    }
    true
}

// An umbrella header may have unrelated declaration errors. Only attest to
// the direct preprocessing directive, never to declarations from such a file.
// Reject even a possible API replacement or token paste in this header.
pub(super) fn forwards_evp(root: Node<'_>, text: &str) -> bool {
    if ["EVP_", "PKCS5_", "##", "#undef"]
        .iter()
        .any(|s| text.contains(s))
    {
        return false;
    }
    let scope = guard(root, text).map_or(root, |(g, _)| g);
    // Never use a damaged preprocessor structure as include evidence.
    if root.has_error()
        && (scope == root
            || children(scope).into_iter().any(|n| {
                n.has_error()
                    && (n.kind().starts_with("preproc_") || text[n.byte_range()].contains('#'))
            }))
    {
        return false;
    }
    children(scope)
        .into_iter()
        .filter(|n| {
            n.kind() == "preproc_include"
                && !n.has_error()
                && n.child_by_field_name("path")
                    .is_some_and(|p| &text[p.byte_range()] == "<openssl/evp.h>")
        })
        .count()
        == 1
}

// A local static definition can own an implementation even when an include
// prevents resolving external names. Index only direct free functions. Veto
// competing declarations, references through variables, and macro bindings.

#[derive(Default)]
pub(super) struct Statics<'a, 's>(BTreeMap<&'s str, (Node<'a>, Node<'a>, usize)>);

fn plain_declarator(def: Node<'_>) -> Option<Node<'_>> {
    let mut decl = def.child_by_field_name("declarator")?;
    for _ in 0..8 {
        match decl.kind() {
            "pointer_declarator" => decl = decl.child_by_field_name("declarator")?,
            "function_declarator" => {
                return (decl.child_by_field_name("declarator")?.kind() == "identifier")
                    .then_some(decl)
            }
            _ => return None,
        }
    }
    None
}

impl<'a, 's> Statics<'a, 's> {
    pub(super) fn collect(ctx: &Context<'a, 's>) -> Result<Self, Node<'a>> {
        // A subsequent include can replace a name with a macro.
        let imports_end = ctx
            .nodes
            .iter()
            .filter(|n| n.kind() == "preproc_include")
            .map(Node::end_byte)
            .max()
            .unwrap_or(0);
        let mut out = Self::default();
        for &def in &ctx.nodes {
            if def.kind().starts_with("preproc_") && def.kind() != "preproc_include" {
                return Ok(Self::default());
            }
            if def.kind() != "function_definition"
                || def.start_byte() < imports_end
                || !def.parent().is_some_and(|p| {
                    p.kind() == "translation_unit"
                        || p.kind() == "declaration_list"
                            && p.parent()
                                .is_some_and(|v| v.kind() == "namespace_definition")
                })
                || !children(def)
                    .iter()
                    .any(|n| n.kind() == "storage_class_specifier" && ctx.source(*n) == "static")
            {
                continue;
            }
            let Some(decl) = plain_declarator(def) else {
                continue;
            };
            let Some(id) = decl.child_by_field_name("declarator") else {
                continue;
            };
            let Some(params) = decl.child_by_field_name("parameters") else {
                continue;
            };
            let params = children(params);
            if !params.iter().all(|p| p.kind() == "parameter_declaration")
                || ctx.source(id).len() > 64
            {
                continue;
            }
            let arity = if params.len() == 1 && ctx.source(params[0]) == "void" {
                0
            } else {
                params.len()
            };
            if out.0.len() >= MAX_FACTS {
                return Err(id);
            }
            out.0.insert(ctx.source(id), (def, id, arity));
        }
        if !out.0.is_empty() {
            for &n in &ctx.nodes {
                if !matches!(
                    n.kind(),
                    "identifier" | "field_identifier" | "type_identifier"
                ) {
                    continue;
                }
                let name = ctx.source(n);
                if let Some((_, id, _)) = out.0.get(name) {
                    if n != *id
                        && !n.parent().is_some_and(|p| {
                            p.kind() == "call_expression"
                                && p.child_by_field_name("function") == Some(n)
                        })
                    {
                        out.0.remove(name);
                    }
                }
            }
        }
        Ok(out)
    }
    pub(super) fn resolve(
        &self,
        n: Node<'a>,
        name: &str,
        args: Node<'a>,
    ) -> Option<(Node<'a>, Node<'a>)> {
        let &(def, id, arity) = self.0.get(name)?;
        if def.end_byte() > n.start_byte()
            || children(args).len() != arity
            || n.child_by_field_name("function")?.kind() != "identifier"
        {
            return None;
        }
        let caller = std::iter::successors(n.parent(), Node::parent)
            .take(64)
            .find(|p| {
                matches!(
                    p.kind(),
                    "function_definition" | "lambda_expression" | "parameter_list"
                )
            })?;
        if caller.kind() != "function_definition"
            || caller.parent() != def.parent()
            || !caller
                .child_by_field_name("body")?
                .byte_range()
                .contains(&n.start_byte())
        {
            return None;
        }
        Some((
            plain_declarator(caller)?.child_by_field_name("declarator")?,
            id,
        ))
    }
}
