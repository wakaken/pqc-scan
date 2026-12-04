// One-time development migration aid; not a product build or runtime input.
use std::{env, fs};
use tree_sitter::{Node, Parser};

fn selected(node: Node<'_>, source: &[u8]) -> Option<bool> {
    match node.utf8_text(source).ok()? {
        "ctx.knowledge.is_some()" | "self.ctx.knowledge.is_some()"
        | "self.names.ctx.knowledge.is_some()" | "self.knowledge.is_some()" => Some(true),
        "ctx.knowledge.is_none()" | "self.ctx.knowledge.is_none()"
        | "self.names.ctx.knowledge.is_none()" | "self.knowledge.is_none()" => Some(false),
        _ => None,
    }
}

fn diverges(node: Node<'_>, source: &[u8]) -> bool {
    if node.kind() == "return_expression" { return true; }
    if node.kind() == "expression_statement" || node.kind() == "block" {
        let mut cursor = node.walk();
        return node.named_children(&mut cursor).filter(|n| !n.kind().ends_with("comment"))
            .last().is_some_and(|n| diverges(n, source));
    }
    if node.kind() == "if_expression" {
        if node.child_by_field_name("condition").and_then(|c| selected(c, source)) == Some(true) {
            return diverges(node.child_by_field_name("consequence").unwrap(), source);
        }
    }
    false
}

fn rewrite(node: Node<'_>, source: &[u8], count: &mut usize) -> Vec<u8> {
    if node.kind() == "block" && node.named_child_count() == 1 {
        let child = node.named_child(0).unwrap();
        if child.kind() == "block" {
            *count += 1;
            return rewrite(child, source, count);
        }
    }
    if node.kind() == "if_expression" {
        if let Some(keep) = node.child_by_field_name("condition").and_then(|c| selected(c, source)) {
            *count += 1;
            if keep {
                return rewrite(node.child_by_field_name("consequence").unwrap(), source, count);
            }
            return node.child_by_field_name("alternative")
                .map(|alternative| {
                    // The Rust grammar wraps the alternative in an else_clause.
                    let child = alternative.named_child(0).unwrap();
                    rewrite(child, source, count)
                }).unwrap_or_else(|| b"{}".to_vec());
        }
    }
    let mut result = Vec::new();
    let mut position = node.start_byte();
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        result.extend_from_slice(&source[position..child.start_byte()]);
        result.extend(rewrite(child, source, count));
        position = child.end_byte();
        if node.kind() == "block" && diverges(child, source) {
            // Only an unconditional return in the selected branch permits
            // dropping the old fallback statements after it.
            result.extend_from_slice(&source[node.end_byte()-1..node.end_byte()]);
            return result;
        }
    }
    result.extend_from_slice(&source[position..node.end_byte()]);
    result
}

fn main() {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let mut apply = false;
    for path in env::args().skip(1) {
        if path == "--apply" { apply = true; continue; }
        let source = fs::read(&path).unwrap();
        let tree = parser.parse(&source, None).unwrap();
        if tree.root_node().has_error() {
            println!("{path}: skipped (grammar cannot fully parse this source)");
            continue;
        }
        let mut count = 0;
        let result = rewrite(tree.root_node(), &source, &mut count);
        let check = parser.parse(&result, None).unwrap();
        assert!(!check.root_node().has_error(), "invalid rewrite: {path}");
        if count > 0 {
            println!("{path}: {count} selected-snapshot rewrites");
            if apply { fs::write(path, result).unwrap(); }
        }
    }
}
