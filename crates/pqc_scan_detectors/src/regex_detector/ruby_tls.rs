//! Bounded syntax context for an existing regex finding; never adds detections.
use pqc_scan_core::{
    recommendation::context::{SourceKind, SourceOccurrence},
    Detection, ScannableFile,
};
use pqc_scan_rules::RuleSet;
use tree_sitter::Node;

pub(super) struct Prepared {
    spans: Vec<(usize, usize)>,
}
fn raw<'a>(node: Node<'_>, text: &'a str) -> &'a str {
    text.get(node.byte_range()).unwrap_or("")
}
// Match at most the fixed path length using syntax fields, never source spacing.
fn path_is(mut node: Node<'_>, text: &str, expected: &str) -> bool {
    let mut names = expected.rsplit("::").peekable();
    while let Some(name) = names.next() {
        match node.kind() {
            "constant" => return raw(node, text) == name && names.peek().is_none(),
            "scope_resolution" => {
                if node
                    .child_by_field_name("name")
                    .is_none_or(|n| raw(n, text) != name)
                {
                    return false;
                }
                let scope = node.child_by_field_name("scope");
                if names.peek().is_none() {
                    return scope.is_none();
                }
                let Some(parent) = scope else { return false };
                node = parent;
            }
            _ => return false,
        }
    }
    false
}
impl Prepared {
    pub(super) fn parse(file: &ScannableFile, rules: &RuleSet, max_nodes: usize) -> Self {
        let mut result = Self { spans: Vec::new() };
        let Some(text) = file.text.as_deref().filter(|s| s.len() <= 512 * 1024) else {
            return result;
        };
        if file.ext() != Some("rb") || rules.knowledge().detection("lookup.v1", "source.remediation.rule:PQC_RUBY_CLASSICAL_GROUPS:OpenSSL::SSL::SSLContext.groups").is_none() { return result; }
        let mut parser = tree_sitter::Parser::new();
        if parser
            .set_language(&tree_sitter_ruby::LANGUAGE.into())
            .is_err()
        {
            return result;
        }
        let Some(tree) = parser.parse(text, None) else {
            return result;
        };
        if tree.root_node().has_error() {
            return result;
        }
        let mut pending = vec![tree.root_node()];
        let mut all = Vec::new();
        while let Some(node) = pending.pop() {
            if all.len() >= max_nodes.min(100_000) {
                return result;
            }
            if matches!(
                node.kind(),
                "class"
                    | "module"
                    | "method"
                    | "singleton_method"
                    | "singleton_class"
                    | "alias"
                    | "call_operator"
            ) {
                return result;
            }
            all.push(node);
            pending.extend(node.named_children(&mut node.walk()));
        }
        if !all
            .iter()
            .any(|n| n.kind() == "call" && raw(*n, text) == "require 'openssl'")
        {
            return result;
        }
        // No constant assignment or namespace rebinding can establish this API.
        if all.iter().any(|n| {
            n.kind() == "assignment"
                && n.child_by_field_name("left")
                    .is_some_and(|v| matches!(v.kind(), "constant" | "scope_resolution"))
        }) {
            return result;
        }
        let mut bindings = Vec::new();
        for node in &all {
            if node.kind() != "assignment" {
                continue;
            }
            let (Some(left), Some(right)) = (
                node.child_by_field_name("left"),
                node.child_by_field_name("right"),
            ) else {
                continue;
            };
            if node.parent().is_some_and(|p| p.kind() == "program")
                && left.kind() == "identifier"
                && raw(right, text) == "OpenSSL::SSL::SSLContext.new"
            {
                bindings.push((raw(left, text), node.end_byte()));
            }
        }
        if bindings.len() > 16 {
            return result;
        }
        if all.iter().any(|n| {
            n.kind() == "call"
                && n.child_by_field_name("method").is_some_and(|m| {
                    matches!(
                        raw(m, text),
                        "eval"
                            | "class_eval"
                            | "module_eval"
                            | "instance_eval"
                            | "define_method"
                            | "define_singleton_method"
                            | "const_set"
                            | "send"
                            | "public_send"
                            | "load"
                            | "__send__"
                            | "prepend"
                            | "include"
                            | "extend"
                            | "instance_exec"
                            | "class_exec"
                            | "module_exec"
                            | "const_get"
                            | "remove_const"
                            | "autoload"
                            | "attr"
                            | "attr_reader"
                            | "attr_writer"
                            | "attr_accessor"
                            | "alias_method"
                            | "remove_method"
                            | "undef_method"
                            | "module_function"
                    )
                })
        }) {
            return result;
        }
        if all.iter().any(|n| {
            if n.kind() != "call" {
                return false;
            }
            let Some(receiver) = n.child_by_field_name("receiver") else {
                return false;
            };
            let method = n
                .child_by_field_name("method")
                .map(|m| raw(m, text))
                .unwrap_or("");
            if path_is(receiver, text, "OpenSSL::SSL::SSLContext") {
                method != "new"
            } else if path_is(receiver, text, "OpenSSL::SSL::SSLSocket") {
                !matches!(method, "new" | "method_defined?")
            } else {
                false
            }
        }) {
            return result;
        }
        if all.iter().any(|n| {
            if !matches!(n.kind(), "constant" | "scope_resolution")
                || !(path_is(*n, text, "OpenSSL") || path_is(*n, text, "OpenSSL::SSL"))
            {
                return false;
            }
            n.parent().is_none_or(|p| p.kind() != "scope_resolution")
        }) {
            return result;
        }
        // A qualified OpenSSL name (including Object::OpenSSL) can alias the
        // same root. Only an unqualified/absolute root is supported here.
        if all.iter().any(|n| {
            n.kind() == "constant"
                && raw(*n, text) == "OpenSSL"
                && n.parent().is_some_and(|p| {
                    p.kind() == "scope_resolution"
                        && p.child_by_field_name("scope").is_some()
                        && p.child_by_field_name("name")
                            .is_some_and(|v| v.id() == n.id())
                })
        }) {
            return result;
        }
        // A class value escaping to an alias/argument could replace its methods.
        // Accept these nominal classes only as the direct receivers checked above.
        if all.iter().any(|n| {
            if n.kind() != "scope_resolution"
                || !(path_is(*n, text, "OpenSSL::SSL::SSLContext")
                    || path_is(*n, text, "OpenSSL::SSL::SSLSocket"))
            {
                return false;
            }
            !n.parent().is_some_and(|p| {
                p.kind() == "call"
                    && p.child_by_field_name("receiver")
                        .is_some_and(|v| v.id() == n.id())
            })
        }) {
            return result;
        }
        for (name, initialized) in bindings {
            let writes = all
                .iter()
                .filter(|n| {
                    matches!(n.kind(), "assignment" | "operator_assignment")
                        && n.child_by_field_name("left")
                            .is_some_and(|v| raw(v, text) == name)
                })
                .count();
            if writes != 1
                || all.iter().any(|n| {
                    matches!(
                        n.kind(),
                        "block_parameters" | "lambda_parameters" | "destructured_parameter" | "for"
                    ) && raw(*n, text)
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .any(|s| s == name)
                })
            {
                continue;
            }
            let safe = all
                .iter()
                .filter(|n| n.kind() == "identifier" && raw(**n, text) == name)
                .all(|n| {
                    n.parent().is_some_and(|p| {
                        p.kind() == "assignment"
                            && p.child_by_field_name("left")
                                .is_some_and(|v| v.id() == n.id())
                            || p.kind() == "call"
                                && p.child_by_field_name("receiver")
                                    .is_some_and(|v| v.id() == n.id())
                                && p.child_by_field_name("method").is_some_and(|m| {
                                    matches!(
                                        raw(m, text),
                                        "groups"
                                            | "min_version"
                                            | "max_version"
                                            | "verify_mode"
                                            | "verify_hostname"
                                            | "ca_file"
                                            | "respond_to?"
                                    )
                                })
                            || p.kind() == "argument_list"
                                && p.parent().is_some_and(|call| {
                                    raw(call, text).starts_with("OpenSSL::SSL::SSLSocket.new(")
                                })
                    })
                });
            if !safe {
                continue;
            }
            for node in &all {
                if node.kind() != "assignment" {
                    continue;
                }
                let (Some(left), Some(right)) = (
                    node.child_by_field_name("left"),
                    node.child_by_field_name("right"),
                ) else {
                    continue;
                };
                if node.parent().is_some_and(|p| p.kind() == "program")
                    && initialized < node.start_byte()
                    && raw(left, text) == format!("{name}.groups")
                    && matches!(raw(right, text), "'X25519'" | "\"X25519\"")
                {
                    result.spans.push((node.start_byte(), node.end_byte()));
                }
            }
        }
        result.spans.sort_unstable();
        result
    }
    pub(super) fn occurrence(
        &self,
        d: &Detection,
        span: (usize, usize),
        rules: &RuleSet,
    ) -> Option<SourceOccurrence> {
        if d.rule_id != "PQC_RUBY_CLASSICAL_GROUPS"
            || !self.spans.iter().any(|(s, e)| *s == span.0 && *e <= span.1)
        {
            return None;
        }
        SourceOccurrence::from_source_binding(
            d,
            span,
            "ruby",
            SourceKind::ApiCall,
            "rule:PQC_RUBY_CLASSICAL_GROUPS:OpenSSL::SSL::SSLContext.groups",
            &["X25519".into()],
            rules,
        )
    }
}
