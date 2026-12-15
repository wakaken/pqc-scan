//! Purpose binding for existing module-level Python RSA generation findings.
//! Deliberately excludes aliases, nested scopes and mutation; never adds findings.
use pqc_scan_core::{
    recommendation::context::{SourceKind, SourceOccurrence},
    Detection,
};
use pqc_scan_rules::RuleSet;
use std::collections::BTreeMap;
use tree_sitter::{Node, Tree};

const API: &str = "rsa.generate_private_key";
fn raw<'a>(node: Node<'_>, text: &'a str) -> &'a str {
    text.get(node.byte_range()).unwrap_or("")
}
fn compact(node: Node<'_>, text: &str) -> String {
    raw(node, text)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

pub(super) struct Prepared {
    generations: Vec<(usize, usize)>,
}
pub(super) fn prepare(tree: &Tree, text: &str, language: &str) -> Prepared {
    let empty = || Prepared {
        generations: Vec::new(),
    };
    if language != "python" || text.len() > 512 * 1024 || tree.root_node().has_error() {
        return empty();
    }
    let mut pending = vec![tree.root_node()];
    let mut all = Vec::new();
    while let Some(n) = pending.pop() {
        if all.len() >= 100_000
            || matches!(
                n.kind(),
                "function_definition"
                    | "class_definition"
                    | "lambda"
                    | "if_statement"
                    | "for_statement"
                    | "while_statement"
                    | "with_statement"
                    | "try_statement"
                    | "list_comprehension"
                    | "generator_expression"
                    | "augmented_assignment"
                    | "delete_statement"
                    | "named_expression"
                    | "import_statement"
                    | "wildcard_import"
            )
        {
            return empty();
        }
        if n.kind() == "assignment"
            && n.child_by_field_name("left")
                .is_none_or(|left| left.kind() != "identifier")
        {
            return empty();
        }
        all.push(n);
        pending.extend(n.named_children(&mut n.walk()));
    }
    let calls: Vec<_> = all.iter().copied().filter(|n| n.kind() == "call").collect();
    if calls.len() > 256 {
        return empty();
    }
    let imports: Vec<_> = collect_imports(text, &all);
    if !imports.iter().any(|s| {
        s == "fromcryptography.hazmat.primitives.asymmetricimportpadding,rsa"
            || s == "fromcryptography.hazmat.primitives.asymmetricimportrsa,padding"
    }) {
        return empty();
    }
    let mut identifiers: BTreeMap<&str, Vec<Node<'_>>> = BTreeMap::new();
    for n in all.iter().filter(|n| n.kind() == "identifier") {
        identifiers.entry(raw(*n, text)).or_default().push(*n);
    }
    if [
        "exec",
        "eval",
        "globals",
        "locals",
        "vars",
        "__import__",
        "setattr",
        "delattr",
    ]
    .iter()
    .any(|name| identifiers.contains_key(name))
    {
        return empty();
    }
    if !imports
        .iter()
        .any(|s| s == "fromcryptography.hazmat.primitivesimporthashes")
    {
        return empty();
    }
    // A namespace may only be imported once and used as the direct attribute root.
    for name in ["rsa", "padding", "hashes"] {
        if identifiers.get(name).into_iter().flatten().any(|n| {
            n.parent().is_none_or(|p| {
                p.kind() != "import_from_statement"
                    && !(p.kind() == "dotted_name"
                        && p.parent()
                            .is_some_and(|v| v.kind() == "import_from_statement")
                        && raw(p, text) == name)
                    && !(p.kind() == "attribute"
                        && p.child_by_field_name("object")
                            .is_some_and(|o| o.id() == n.id()))
            })
        }) || imports.iter().filter(|s| s.contains(name)).count() != 1
        {
            return empty();
        }
    }
    let mut generations = Vec::new();
    for assignment in all.iter().filter(|n| n.kind() == "assignment") {
        let (Some(left), Some(right)) = (
            assignment.child_by_field_name("left"),
            assignment.child_by_field_name("right"),
        ) else {
            continue;
        };
        if left.kind() != "identifier"
            || right.kind() != "call"
            || right
                .child_by_field_name("function")
                .is_none_or(|f| compact(f, text) != API)
        {
            continue;
        }
        let name = raw(left, text);
        let mut signed = false;
        let safe = identifiers.get(name).into_iter().flatten().all(|n| {
            if n.id() == left.id() {
                return true;
            }
            let Some(attribute) = n.parent().filter(|p| p.kind() == "attribute") else {
                return false;
            };
            if attribute
                .child_by_field_name("object")
                .is_none_or(|o| o.id() != n.id())
            {
                return false;
            }
            let Some(call) = attribute.parent().filter(|p| p.kind() == "call") else {
                return false;
            };
            let method = attribute
                .child_by_field_name("attribute")
                .map(|v| raw(v, text));
            if method == Some("public_key") {
                return true;
            }
            if method != Some("sign") || call.start_byte() <= right.end_byte() {
                return false;
            }
            let Some(args) = call.child_by_field_name("arguments") else {
                return false;
            };
            let args: Vec<_> = args.named_children(&mut args.walk()).collect();
            if args.len() != 3
                || args[1].kind() != "call"
                || args[1]
                    .child_by_field_name("function")
                    .is_none_or(|f| compact(f, text) != "padding.PSS")
            {
                return false;
            }
            // Unknown calls before signing can mutate imported modules or local
            // bindings. Only the directly reviewed namespace/receiver calls are
            // admitted by this deliberately narrow module-level pattern.
            if calls
                .iter()
                .filter(|n| n.start_byte() < call.end_byte())
                .any(|n| {
                    let Some(function) = n.child_by_field_name("function") else {
                        return true;
                    };
                    let callee = compact(function, text);
                    ![API, "padding.PSS", "padding.MGF1", "hashes.SHA256"]
                        .contains(&callee.as_str())
                        && callee != format!("{name}.sign")
                        && callee != format!("{name}.public_key")
                })
            {
                return false;
            }
            signed = true;
            true
        });
        if safe && signed {
            generations.push((right.start_byte(), right.end_byte()));
        }
    }
    Prepared { generations }
}

fn collect_imports(text: &str, all: &Vec<Node<'_>>) -> Vec<String> {
    all.iter()
        .filter(|n| n.kind() == "import_from_statement")
        .map(|n| compact(*n, text))
        .collect()
}
pub(super) fn occurrence(
    ready: &Prepared,
    detection: &Detection,
    span: (usize, usize),
    rules: &RuleSet,
) -> Option<SourceOccurrence> {
    if detection.rule_id != "TS_PY_RSA_USAGE"
        || !ready
            .generations
            .iter()
            .any(|(start, end)| *start <= span.0 && span.1 <= *end)
    {
        return None;
    }
    SourceOccurrence::from_source_binding(
        detection,
        span,
        "python",
        SourceKind::ApiCall,
        &format!("rule:TS_PY_RSA_USAGE:{API}"),
        &["RSA".into()],
        rules,
    )
}
