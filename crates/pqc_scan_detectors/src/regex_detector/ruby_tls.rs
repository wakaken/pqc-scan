//! Bounded syntax context for an existing regex finding; never adds detections.
use pqc_scan_core::{
    recommendation::context::{SourceKind, SourceOccurrence},
    Detection, ScannableFile,
};
use pqc_scan_rules::RuleSet;
use tree_sitter::Node;

pub(super) struct Prepared {
    spans: Vec<(usize, usize, &'static str)>,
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
// Admit a direct program statement or the direct body of a top-level if.
// Constructor and setter must share this exact block; do not infer across arms.
fn context_block(node: Node<'_>) -> Option<usize> {
    let parent = node.parent()?;
    if parent.kind() == "program"
        || (parent.kind() == "then"
            && parent.parent().is_some_and(|p| {
                p.kind() == "if" && p.parent().is_some_and(|q| q.kind() == "program")
            }))
    {
        Some(parent.id())
    } else {
        None
    }
}
fn native_constructor(node: Node<'_>, text: &str, class: &str) -> bool {
    node.kind() == "call"
        && node
            .child_by_field_name("receiver")
            .is_some_and(|n| path_is(n, text, class))
        && node
            .child_by_field_name("method")
            .is_some_and(|n| raw(n, text) == "new")
        && node.child_by_field_name("block").is_none()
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
        if !all.iter().any(|n| {
            n.kind() == "call"
                && n.child_by_field_name("receiver").is_none()
                && n.child_by_field_name("method")
                    .is_some_and(|m| raw(m, text) == "require")
                && n.child_by_field_name("block").is_none()
                && n.child_by_field_name("arguments").is_some_and(|args| {
                    let mut cursor = args.walk();
                    let mut values = args
                        .named_children(&mut cursor)
                        .filter(|n| !n.kind().contains("comment"));
                    values.next().is_some_and(|n| {
                        n.kind() == "string" && matches!(raw(n, text), "'openssl'" | "\"openssl\"")
                    }) && values.next().is_none()
                })
        }) {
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
            if context_block(*node).is_some()
                && left.kind() == "identifier"
                && native_constructor(right, text, "OpenSSL::SSL::SSLContext")
                && right.child_by_field_name("arguments").is_none_or(|args| {
                    !args
                        .named_children(&mut args.walk())
                        .any(|n| !n.kind().contains("comment"))
                })
            {
                bindings.push((
                    raw(left, text),
                    node.end_byte(),
                    context_block(*node).unwrap(),
                ));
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
            check_receiver(text, receiver, method)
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
        // DEFAULT_PARAMS is admitted only as a direct read-only index, never
        // an alias, mutation target or value passed to an opaque call.
        if all.iter().any(|n| {
            if !path_is(*n, text, "OpenSSL::SSL::SSLContext::DEFAULT_PARAMS") {
                return false;
            }
            !n.parent().is_some_and(|p| {
                p.kind() == "element_reference"
                    && p.named_child(0).is_some_and(|v| v.id() == n.id())
                    && !p.parent().is_some_and(|a| {
                        matches!(a.kind(), "assignment" | "operator_assignment")
                            && a.child_by_field_name("left")
                                .is_some_and(|v| v.id() == p.id())
                    })
            })
        }) {
            return result;
        }
        // A class value escaping to an alias/argument could replace its methods.
        // Accept these nominal classes only as the direct receivers checked above.
        if all.iter().any(|n| {
            if n.kind() != "scope_resolution"
                || !(path_is(*n, text, "OpenSSL::SSL::SSLContext")
                    || path_is(*n, text, "OpenSSL::SSL::SSLSocket")
                    || path_is(*n, text, "OpenSSL::SSL::SSLServer"))
            {
                return false;
            }
            !n.parent().is_some_and(|p| {
                (p.kind() == "scope_resolution"
                    && path_is(*n, text, "OpenSSL::SSL::SSLContext")
                    && p.child_by_field_name("scope")
                        .is_some_and(|v| v.id() == n.id())
                    && p.child_by_field_name("name")
                        .is_some_and(|v| raw(v, text) == "DEFAULT_PARAMS"))
                    || p.kind() == "call"
                        && p.child_by_field_name("receiver")
                            .is_some_and(|v| v.id() == n.id())
            })
        }) {
            return result;
        }
        for (name, initialized, block) in bindings {
            let writes = count_writes(text, &all, name);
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
                                            | "cert"
                                            | "key"
                                            | "ssl_version"
                                            | "options"
                                            | "ciphers"
                                            | "alpn_protocols"
                                            | "alpn_select_cb"
                                            | "min_version"
                                            | "max_version"
                                            | "verify_mode"
                                            | "verify_hostname"
                                            | "ca_file"
                                            | "respond_to?"
                                    )
                                })
                            || is_call_argument(text, p)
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
                if context_block(*node) == Some(block)
                    && initialized < node.start_byte()
                    && left.kind() == "call"
                    && left
                        .child_by_field_name("receiver")
                        .is_some_and(|n| n.kind() == "identifier" && raw(n, text) == name)
                    && left
                        .child_by_field_name("method")
                        .is_some_and(|n| raw(n, text) == "groups")
                    && matches!(
                        raw(right, text),
                        "'X25519'" | "\"X25519\"" | "'P-256'" | "\"P-256\""
                    )
                {
                    curve_selector(&mut result, text, node, right);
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
            || !self
                .spans
                .iter()
                .any(|(s, e, _)| span.0 <= *s && *e <= span.1)
        {
            return None;
        }
        SourceOccurrence::from_source_binding(
            d,
            span,
            "ruby",
            SourceKind::ApiCall,
            "rule:PQC_RUBY_CLASSICAL_GROUPS:OpenSSL::SSL::SSLContext.groups",
            &[self
                .spans
                .iter()
                .find(|(s, e, _)| span.0 <= *s && *e <= span.1)?
                .2
                .into()],
            rules,
        )
    }
}

fn curve_selector(result: &mut Prepared, text: &str, node: &Node<'_>, right: Node<'_>) {
    let selector = if raw(right, text).contains("P-256") {
        "P-256"
    } else {
        "X25519"
    };
    result
        .spans
        .push((node.start_byte(), node.end_byte(), selector));
}

fn is_call_argument(text: &str, p: Node<'_>) -> bool {
    p.kind() == "argument_list"
        && p.parent().is_some_and(|call| {
            native_constructor(call, text, "OpenSSL::SSL::SSLSocket")
                || native_constructor(call, text, "OpenSSL::SSL::SSLServer")
        })
}

fn check_receiver(text: &str, receiver: Node<'_>, method: &str) -> bool {
    if path_is(receiver, text, "OpenSSL::SSL::SSLContext")
        || path_is(receiver, text, "OpenSSL::SSL::SSLServer")
    {
        method != "new"
    } else if path_is(receiver, text, "OpenSSL::SSL::SSLSocket") {
        !matches!(method, "new" | "method_defined?")
    } else {
        false
    }
}

fn count_writes(text: &str, all: &Vec<Node<'_>>, name: &str) -> usize {
    all.iter()
        .filter(|n| {
            matches!(n.kind(), "assignment" | "operator_assignment")
                && n.child_by_field_name("left")
                    .is_some_and(|v| raw(v, text) == name)
        })
        .count()
}
