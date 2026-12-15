//! Context only for an already accepted finding. This never adds detections.
use pqc_scan_core::{
    recommendation::context::{SourceKind, SourceOccurrence},
    Detection,
};
use pqc_scan_knowledge::Body;
use pqc_scan_rules::RuleSet;
use tree_sitter::{Node, Tree};

pub(super) fn java_call(
    tree: &Tree,
    text: &str,
    detection: &Detection,
    span: (usize, usize),
    rules: &RuleSet,
    language: &str,
    ready: &JavaContext,
) -> Option<(SourceOccurrence, Vec<String>)> {
    if language != "java" || !ready.qualified {
        return None;
    }
    let mut node = tree.root_node().descendant_for_byte_range(span.0, span.1)?;
    while node.kind() != "method_invocation" {
        node = node.parent()?;
    }
    let object = node.child_by_field_name("object")?;
    let name = node.child_by_field_name("name")?;
    let object_text = text.get(object.byte_range())?;
    if object_text != "java.security.Signature"
        && !(object_text == "Signature" && ready.signature_import)
    {
        return None;
    }
    let api = format!("java.security.Signature.{}", text.get(name.byte_range())?);
    let key = format!("rule:{}:{api}", detection.rule_id);
    let descriptor = rules
        .knowledge()
        .detection("lookup.v1", &format!("source.remediation.{key}"))?;
    let Body::Detection { values, .. } = &descriptor.body else {
        return None;
    };
    // Only a fully qualified API is accepted. Imports and nominal class names
    // do not prove ownership. Any declaration of its root name makes it ambiguous.
    if values.get("api")? != &api || !api.starts_with("java.") {
        return None;
    }
    let arguments = node.child_by_field_name("arguments")?;
    let mut cursor = arguments.walk();
    let args: Vec<_> = arguments.named_children(&mut cursor).collect();
    if !(1..=2).contains(&args.len()) {
        return None;
    }
    let first = args.first()?;
    if first.kind() != "string_literal" {
        return None;
    }
    let selector = text
        .get(first.byte_range())?
        .strip_prefix('"')?
        .strip_suffix('"')?;
    // The existing selected rule must accept this exact selector, but only the
    // independently described API supplies signing purpose and library identity.
    let rule = rules.get(&detection.rule_id)?;
    if !rule.compiled_pattern()?.is_match(text.get(span.0..span.1)?) {
        return None;
    }
    let alias = rules
        .knowledge()
        .detection("lookup.v1", &format!("source.java.signature:{selector}"))?;
    let Body::Detection {
        values: algorithm, ..
    } = &alias.body
    else {
        return None;
    };
    let context = SourceOccurrence::from_source_binding(
        detection,
        span,
        language,
        SourceKind::ApiCall,
        &key,
        &[algorithm.get("source_api")?.clone()],
        rules,
    )?;
    let mut consulted = vec![alias.id.clone()];
    consulted.extend(alias.evidence.iter().map(|e| e.source_ref.clone()));
    if !rules
        .knowledge()
        .manifest()
        .required_capabilities
        .iter()
        .any(|c| c == "remediation-transition.v1")
    {
        return Some((context, consulted));
    }
    let selector = match args.get(1) {
        None => "default",
        Some(arg) if arg.kind() == "string_literal" => text
            .get(arg.byte_range())?
            .strip_prefix('"')?
            .strip_suffix('"')?,
        Some(arg) if arg.kind() == "object_creation_expression" => {
            if arg
                .child_by_field_name("arguments")
                .is_none_or(|a| a.named_child_count() != 0)
            {
                return None;
            }
            let kind = arg.child_by_field_name("type")?;
            let type_name = text.get(kind.byte_range())?;
            provider_type(ready, type_name)
        }
        _ => "dynamic",
    };
    let context = context.with_implementation_binding(
        &format!("source.implementation.java.provider:{selector}"),
        rules,
    )?;
    Some((context, consulted))
}

fn provider_type(ready: &JavaContext, type_name: &str) -> &'static str {
    if type_name == "org.bouncycastle.jce.provider.BouncyCastleProvider" && ready.bc_qualified
        || type_name == "BouncyCastleProvider" && ready.bc_import
    {
        "BC-object"
    } else {
        "dynamic"
    }
}

pub(super) struct JavaContext {
    qualified: bool,
    signature_import: bool,
    bc_qualified: bool,
    bc_import: bool,
}
pub(super) fn java_ready(tree: &Tree, text: &str, language: &str) -> JavaContext {
    let qualified = qualified_call(tree, text, language);
    if !qualified {
        return JavaContext {
            qualified: false,
            signature_import: false,
            bc_qualified: false,
            bc_import: false,
        };
    }
    let imports: Vec<_> = tree
        .root_node()
        .named_children(&mut tree.root_node().walk())
        .filter(|n| n.kind() == "import_declaration")
        .filter_map(|n| text.get(n.byte_range()))
        .map(str::trim)
        .collect();
    JavaContext {
        qualified,
        signature_import: qualified
            && !shadowed(tree.root_node(), text, "Signature")
            && imports.contains(&"import java.security.Signature;"),
        bc_qualified: qualified && !shadowed(tree.root_node(), text, "org"),
        bc_import: qualified
            && !shadowed(tree.root_node(), text, "BouncyCastleProvider")
            && imports.contains(&"import org.bouncycastle.jce.provider.BouncyCastleProvider;"),
    }
}

fn qualified_call(tree: &Tree, text: &str, language: &str) -> bool {
    language == "java"
        && text.len() <= 512 * 1024
        && !tree.root_node().has_error()
        && !shadowed(tree.root_node(), text, "java")
}

fn shadowed(root: Node<'_>, text: &str, name: &str) -> bool {
    let mut stack = vec![root];
    let mut visited = 0;
    while let Some(node) = stack.pop() {
        visited += 1;
        if visited > 100_000 {
            return true;
        }
        if matches!(
            node.kind(),
            "superclass" | "super_interfaces" | "extends_interfaces"
        ) {
            return true;
        }
        if node.kind() == "class_body"
            && node
                .parent()
                .is_some_and(|p| p.kind() == "object_creation_expression")
        {
            return true;
        }
        if node.kind() == "identifier" && text.get(node.byte_range()) == Some(name) {
            let owned_use = owned_use(node);
            if !owned_use {
                return true;
            }
        }
        if node.kind() == "import_declaration" {
            let raw = text.get(node.byte_range()).unwrap_or("");
            if raw.contains("static")
                || raw.contains('*') && raw.trim() != "import java.security.*;"
            {
                return true;
            }
        }
        if matches!(
            node.kind(),
            "variable_declarator"
                | "formal_parameter"
                | "spread_parameter"
                | "catch_formal_parameter"
                | "class_declaration"
                | "interface_declaration"
                | "enum_declaration"
                | "record_declaration"
                | "type_parameter"
        ) && node
            .child_by_field_name("name")
            .is_some_and(|n| text.get(n.byte_range()) == Some(name))
        {
            return true;
        }
        if node.kind() == "import_declaration"
            && text.get(node.byte_range()).is_some_and(|s| {
                let raw = s.trim();
                raw.trim_end_matches(';').ends_with(&format!(".{name}"))
                    && !matches!(
                        raw,
                        "import java.security.Signature;"
                            | "import org.bouncycastle.jce.provider.BouncyCastleProvider;"
                    )
            })
        {
            return true;
        }
        let mut cursor = node.walk();
        stack.extend(node.named_children(&mut cursor));
    }
    false
}

fn owned_use(node: Node<'_>) -> bool {
    node.parent().is_some_and(|parent| {
        matches!(parent.kind(), "field_access" | "scoped_identifier")
            || parent.kind() == "method_invocation"
                && parent
                    .child_by_field_name("object")
                    .is_some_and(|object| object.id() == node.id())
    })
}
