//! Display only the syntax of an explicit signing setting. Keep the original
//! detection spans until alias and key-initializer protection has completed.
use super::{Context, Node};
use pqc_scan_core::{DetectorOutcome, DetectorStatus};
use std::{collections::BTreeSet, ops::Range};

#[derive(Default)]
pub(crate) struct SigningReferences {
    envelopes: BTreeSet<(usize, usize)>,
    protected: Vec<Range<usize>>,
}

impl SigningReferences {
    pub(crate) fn for_snippets(&self, outcome: DetectorOutcome) -> DetectorOutcome {
        if self.envelopes.is_empty() || outcome.status() != DetectorStatus::Complete {
            return outcome;
        }
        // Exact matches only. Preserve enclosing calls, inner secrets and
        // alias initializers. Detection still uses the full original spans.
        let ranges = outcome
            .sensitive_ranges()
            .iter()
            .filter(|r| !self.envelopes.contains(&(r.start, r.end)))
            .chain(&self.protected)
            .cloned()
            .collect();
        outcome.with_snippet_ranges(ranges)
    }
}

#[derive(Default)]
pub(super) struct Bindings {
    imports: BTreeSet<usize>,
    parameters: BTreeSet<usize>,
}

fn type_only(node: Node<'_>) -> bool {
    let mut cursor = node.walk();
    let result = node
        .children(&mut cursor)
        .any(|n| !n.is_named() && n.kind() == "type");
    result
}

impl Bindings {
    pub(super) fn new(ctx: &Context<'_, '_>) -> Option<Self> {
        if ctx.ambiguous_module_bindings() {
            return None;
        }
        // Nodes are in source order. Retain only IDs, never a copy of the
        // module path for every imported name.
        let mut ids = Self::default();
        let mut import_end = 0;
        for &node in &ctx.nodes {
            match node.kind() {
                // Defaulted shorthand and escaped bindings can hide an import.
                "object_assignment_pattern" => return None,
                "identifier" | "shorthand_property_identifier_pattern"
                    if ctx.source(node).contains('\\') =>
                {
                    return None
                }
                "formal_parameters" => {
                    ids.parameters.insert(node.id());
                }
                "import_statement" if !type_only(node) => {
                    if node
                        .child_by_field_name("source")
                        .filter(|n| n.byte_range().len() <= 514)
                        .and_then(|n| super::literal(ctx.text, n))
                        .is_some_and(|s| s.starts_with("./") || s.starts_with("../"))
                    {
                        import_end = node.end_byte();
                    }
                }
                "import_specifier" if node.end_byte() <= import_end && !type_only(node) => {
                    if let Some(id) = node
                        .child_by_field_name("alias")
                        .or_else(|| node.child_by_field_name("name"))
                    {
                        ids.imports.insert(id.id());
                    }
                }
                _ => {}
            }
        }
        Some(ids)
    }

    pub(super) fn observe(
        &self,
        ctx: &Context<'_, '_>,
        args: Node<'_>,
        out: &mut SigningReferences,
    ) {
        if args.named_child_count() != 3 || args.byte_range().len() > ctx.budget.max_ast_match_bytes
        {
            return;
        }
        let (Some(payload), Some(key), Some(options)) = (
            args.named_child(0),
            args.named_child(1),
            args.named_child(2),
        ) else {
            return;
        };
        if [payload, key]
            .iter()
            .any(|v| matches!(v.kind(), "comment" | "spread_element"))
            || options.kind() != "object"
            || options.named_child_count() > 32
        {
            return;
        }
        // An override, duplicate key or computed property invalidates the
        // entire exception. Never expose the contents of sibling options.
        let mut seen = BTreeSet::new();
        let mut protected = Vec::new();
        let mut cursor = options.walk();
        for pair in options.named_children(&mut cursor) {
            let (Some(field), Some(value)) = (
                pair.child_by_field_name("key"),
                pair.child_by_field_name("value"),
            ) else {
                return;
            };
            let name = ctx.source(field);
            if pair.kind() != "pair"
                || pair.named_child_count() != 2
                || field.kind() != "property_identifier"
                || name.contains('\\')
                || matches!(name, "__proto__" | "header")
                || !seen.insert(name)
            {
                return;
            }
            if name != "algorithm" {
                protected.push(pair.byte_range());
                continue;
            }
            if !self.setting(ctx, value) {
                return;
            }
        }
        if !seen.contains("algorithm") {
            return;
        }
        // Leave simple formal parameter names in place, never their values.
        for arg in [payload, key] {
            if arg.kind() != "identifier"
                || !ctx
                    .lookup(arg, ctx.source(arg))
                    .is_some_and(|b| self.parameters.contains(&b.id) && ctx.unchanged(b))
            {
                protected.push(arg.byte_range());
            }
        }
        for span in [args, options] {
            out.envelopes.insert((span.start_byte(), span.end_byte()));
        }
        out.protected.extend(protected);
    }

    fn setting(&self, ctx: &Context<'_, '_>, value: Node<'_>) -> bool {
        let name = ctx.source(value);
        if value.kind() != "identifier"
            || name.len() > 64
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_$".contains(&c))
            || pqc_scan_core::privacy::is_sensitive_name(name)
        {
            return false;
        }
        let Some(binding) = ctx.lookup(value, name).filter(|b| ctx.unchanged(b)) else {
            return false;
        };
        if self.imports.contains(&binding.id) {
            return true;
        }
        let Some(v) = binding.value else { return false };
        let Some(var) = v.parent() else { return false };
        v.kind() == "string"
            && v.end_byte() < value.start_byte()
            && super::literal(ctx.text, v) != Some("jsonwebtoken")
            && pqc_scan_core::crypto_graph::public_literal(ctx.source(v))
            && var
                .child_by_field_name("name")
                .is_some_and(|n| n.kind() == "identifier" && n.id() == binding.id)
            && var.parent().is_some_and(|decl| {
                decl.kind() == "lexical_declaration"
                    && decl.child(0).is_some_and(|n| n.kind() == "const")
            })
    }
}
