//! Exact PHP API identities over the shared bounded Tree-sitter context.
mod names;
mod values;
use super::SourceRules;
use super::{
    builtin,
    context::{children, Context},
    Facts, PartialCause,
};
use names::{Names, CLASS, FUNCTION};
use tree_sitter::Node;
use values::{argument, Value, Values};
const API: &str = "PHP_CRYPTO_API";
const PQC: &str = "PHP_PQC_API";
const REFERENCE: &str = "PHP_CRYPTO_REFERENCE";
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    OpenSsl,
    Encap,
    Decap,
    Sign,
    Verify,
    Reference,
    XmlSignature,
}
#[derive(Clone, Copy)]
struct Key<'k> {
    algorithm: &'k str,
    role: Role,
}
#[derive(Clone, Copy)]
enum ClassInfo<'k> {
    Factory(&'k str),
    Key(Key<'k>),
    Compat,
    Reference(Option<&'k str>),
    XmlSignature,
}
fn class_info<'k>(ctx: &'k Context<'_, '_>, name: &str) -> Option<ClassInfo<'k>> {
    {
        let key = format!("source.php.class:{name}");
        let values = ctx.knowledge_values(&key)?;
        let target = ctx.knowledge_target(&key);
        Some(match values.get("role")?.as_str() {
            "factory" => ClassInfo::Factory(target?),
            "sign" => ClassInfo::Key(Key {
                algorithm: target?,
                role: Role::Sign,
            }),
            "verify" => ClassInfo::Key(Key {
                algorithm: target?,
                role: Role::Verify,
            }),
            "encap" => ClassInfo::Key(Key {
                algorithm: target?,
                role: Role::Encap,
            }),
            "decap" => ClassInfo::Key(Key {
                algorithm: target?,
                role: Role::Decap,
            }),
            "compat" => ClassInfo::Compat,
            "reference" => ClassInfo::Reference(target),
            "xml_signature" => ClassInfo::XmlSignature,
            _ => return None,
        })
    }
}
/// Reuse the detector's canonical namespace/import resolution for presentation
/// privacy. Only names/positions survive; no argument text or new crypto facts.
pub(crate) fn privacy_callees(
    root: Node<'_>,
    text: &str,
    max_nodes: usize,
) -> (std::collections::BTreeMap<usize, String>, bool) {
    let ctx = Context::new(
        root,
        text,
        "php",
        crate::DetectorBudget {
            max_ast_nodes: max_nodes,
            ..Default::default()
        },
    );
    let names = Names::new(&ctx);
    let mut out = std::collections::BTreeMap::new();
    for node in &ctx.nodes {
        match node.kind() {
            "function_call_expression" => {
                if let Some(function) = node.child_by_field_name("function") {
                    if let Some(name) = names.resolve(function, FUNCTION) {
                        out.insert(node.id(), name);
                    } else if names.function_import_alias(function) {
                        out.insert(node.id(), "?unresolved-function-import".into());
                    }
                }
            }
            "scoped_call_expression" => {
                if let (Some(class), Some(method)) = (
                    node.child_by_field_name("scope"),
                    node.child_by_field_name("name"),
                ) {
                    if let (Some(class), Some(method)) =
                        (names.resolve(class, CLASS), names.token(method, FUNCTION))
                    {
                        out.insert(node.id(), format!("{class}::{method}"));
                    }
                }
            }
            _ => {}
        }
    }
    (out, ctx.truncated.get())
}

fn compat_method<'k>(ctx: &'k Context<'_, '_>, method: &str) -> Option<(&'k str, bool)> {
    {
        let key = format!("source.php.compat:{method}");
        let values = ctx.knowledge_values(&key)?;
        Some((
            ctx.knowledge_target(&key)?,
            values.get("operation")? == "keygen",
        ))
    }
}
fn sodium<'k>(ctx: &'k Context<'_, '_>, name: &str) -> Option<(&'k str, bool)> {
    {
        let key = format!("source.php.function:{name}");
        let values = ctx.knowledge_values(&key)?;
        if values.get("role")?.as_str() != "fixed" {
            return None;
        }
        Some((ctx.knowledge_target(&key)?, values.get("rule")? == PQC))
    }
}
fn static_operation<'k>(ctx: &'k Context<'_, '_>, class: &str, method: &str) -> Option<&'k str> {
    {
        ctx.knowledge_values(&format!("source.php.static:{class}::{method}"))?
            .get("operation")
            .map(String::as_str)
    }
}
fn member_role(ctx: &Context<'_, '_>, method: &str) -> Option<Role> {
    let role = {
        ctx.knowledge_values(&format!("source.php.member:{method}"))?
            .get("role")?
            .as_str()
    };
    match role {
        "sign" => Some(Role::Sign),
        "verify" => Some(Role::Verify),
        "encapsulate" => Some(Role::Encap),
        "decapsulate" => Some(Role::Decap),
        _ => None,
    }
}
fn xml_method(ctx: &Context<'_, '_>, method: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.php.xml_method:{method}"))
            .is_some()
    }
}
fn tracks_reference(ctx: &Context<'_, '_>, class: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.php.class:{class}"))
            .and_then(|v| v.get("track_reference"))
            .is_some_and(|v| v == "true")
    }
}
fn function_role<'k>(ctx: &'k Context<'_, '_>, name: &str) -> Option<&'k str> {
    {
        ctx.knowledge_values(&format!("source.php.function:{name}"))?
            .get("role")
            .map(String::as_str)
    }
}
fn function_index(ctx: &Context<'_, '_>, name: &str, field: &str) -> Option<usize> {
    {
        ctx.knowledge_values(&format!("source.php.function:{name}"))?
            .get(field)?
            .parse()
            .ok()
    }
}
fn function_label<'k>(ctx: &'k Context<'_, '_>, name: &str, field: &str) -> Option<&'k str> {
    {
        ctx.knowledge_values(&format!("source.php.function:{name}"))?
            .get(field)
            .map(String::as_str)
    }
}
fn known_function(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.php.function:{name}"))
            .is_some()
    }
}
fn emit(
    facts: &mut Facts,
    rules: &SourceRules<'_>,
    id: &'static str,
    node: Node<'_>,
    algorithm: Option<&str>,
    reason: &'static str,
    label: &str,
) {
    if !rules.get(id).is_some_and(|r| builtin(r, rules)) {
        return;
    }
    let refs = algorithm.into_iter().collect::<Vec<_>>();
    facts.source_api(id, node, reason, &refs, label);
}
pub(super) fn inspect(ctx: &Context<'_, '_>, facts: &mut Facts, rules: &SourceRules<'_>) {
    let names = Names::new(ctx);
    if ctx.truncated.get() {
        return;
    }
    let values = Values::new(&names);
    if ctx.truncated.get() {
        return;
    }
    for (node, target) in &names.import_references {
        if let Some(ClassInfo::Reference(algorithm)) = class_info(ctx, target) {
            emit_reference(ctx, facts, rules, *node, target, algorithm);
        }
    }
    for n in &ctx.nodes {
        if !names.charge() {
            break;
        }
        if in_error(*n, ctx) {
            continue;
        }
        match n.kind() {
            "class_constant_access_expression" => {
                let parts = children(*n);
                if parts.len() == 2 && ctx.source(parts[1]).eq_ignore_ascii_case("class") {
                    if let Some(class) = names.resolve(parts[0], CLASS) {
                        if let Some(ClassInfo::Reference(algorithm)) = class_info(ctx, &class) {
                            emit_reference(ctx, facts, rules, *n, &class, algorithm);
                        }
                    }
                }
            }
            "function_call_expression" => {
                let Some(function) = n.child_by_field_name("function") else {
                    continue;
                };
                if !matches!(function.kind(), "name" | "qualified_name" | "relative_name") {
                    names.mark_partial(PartialCause::OtherSourceUncertainty);
                    continue;
                }
                let Some(name) = names.resolve(function, FUNCTION) else {
                    continue;
                };
                if let Some((algorithm, pqc)) = sodium(ctx, &name) {
                    emit(
                        facts,
                        rules,
                        if pqc { PQC } else { API },
                        *n,
                        Some(algorithm),
                        "explicit_fixed_primitive_request",
                        {
                            function_label(ctx, &name, "label")
                                .unwrap_or("PHP cryptographic API reference")
                        },
                    );
                } else if function_role(ctx, &name) == Some("key_generation") {
                    let key = values.value(*n, 0).and_then(|v| match v {
                        Value::Key(k) => Some(k),
                        _ => None,
                    });
                    if key.is_none() {
                        names.mark_partial(PartialCause::OtherSourceUncertainty);
                    }
                    emit(
                        facts,
                        rules,
                        API,
                        *n,
                        key.map(|k| k.algorithm),
                        if key.is_some() {
                            "explicit_key_type_request"
                        } else {
                            "unresolved_key_type"
                        },
                        function_label(ctx, &name, "label").unwrap_or("PHP OpenSSL key request"),
                    );
                } else if function_role(ctx, &name) == Some("signature") {
                    let key = function_index(ctx, &name, "key_index")
                        .zip(function_label(ctx, &name, "key_label"))
                        .and_then(|(index, label)| argument(*n, index, label, ctx.text))
                        .and_then(|n| values.key(n))
                        .filter(|k| k.role == Role::OpenSsl);
                    emit(
                        facts,
                        rules,
                        API,
                        *n,
                        key.map(|k| k.algorithm),
                        if key.is_some() {
                            "locally_typed_signature_request"
                        } else {
                            "unknown_signature_key_type"
                        },
                        function_label(ctx, &name, "label")
                            .unwrap_or("PHP OpenSSL signature operation"),
                    );
                } else if function_role(ctx, &name) == Some("agreement") {
                    let key = |index, label| {
                        function_index(ctx, &name, index)
                            .zip(function_label(ctx, &name, label))
                            .and_then(|(index, label)| argument(*n, index, label, ctx.text))
                            .and_then(|n| values.key(n))
                    };
                    let a = key("public_key_index", "public_key_label");
                    let b = key("private_key_index", "private_key_label");
                    let algorithm = match (a, b) {
                        (Some(a), Some(b))
                            if a.role == Role::OpenSsl
                                && b.role == Role::OpenSsl
                                && a.algorithm == b.algorithm =>
                        {
                            ctx.knowledge_target(&format!(
                                "source.php.agreement_type:{}",
                                a.algorithm
                            ))
                        }
                        _ => None,
                    };
                    emit(
                        facts,
                        rules,
                        API,
                        *n,
                        algorithm,
                        if algorithm.is_some() {
                            "locally_typed_key_agreement_request"
                        } else {
                            "unknown_key_agreement_type"
                        },
                        function_label(ctx, &name, "label").unwrap_or("PHP OpenSSL key agreement"),
                    );
                } else if matches!(
                    name.as_str(),
                    "call_user_func"
                        | "call_user_func_array"
                        | "forward_static_call"
                        | "forward_static_call_array"
                ) {
                    names.mark_partial(PartialCause::OtherSourceUncertainty);
                }
                for id in [API, PQC] {
                    facts.bind_context(
                        id,
                        n.start_byte(),
                        format!("source.php.function:{name}"),
                        pqc_scan_core::recommendation::context::SourceKind::ApiCall,
                    );
                }
            }
            "scoped_call_expression" => {
                let (Some(scope), Some(method)) = (
                    n.child_by_field_name("scope"),
                    n.child_by_field_name("name"),
                ) else {
                    continue;
                };
                if !matches!(scope.kind(), "name" | "qualified_name" | "relative_name")
                    || method.kind() != "name"
                {
                    names.mark_partial(PartialCause::OtherSourceUncertainty);
                    continue;
                }
                let (Some(class), Some(method)) =
                    (names.resolve(scope, CLASS), names.token(method, FUNCTION))
                else {
                    continue;
                };
                if class == "ffi" {
                    names.mark_partial(PartialCause::OtherSourceUncertainty);
                    continue;
                }
                if ctx
                    .knowledge_values(&format!("source.php.opaque_static:{class}::{method}"))
                    .is_some()
                {
                    emit(
                        facts,
                        rules,
                        API,
                        *n,
                        None,
                        "canonical_jose_request_algorithm_unresolved",
                        "PHP JOSE library request",
                    );
                    continue;
                }
                match class_info(ctx, &class) {
                    Some(ClassInfo::Factory(algorithm))
                        if static_operation(ctx, &class, &method) == Some("generate") =>
                    {
                        emit(
                            facts,
                            rules,
                            PQC,
                            *n,
                            Some(algorithm),
                            "explicit_pqc_keypair_request",
                            "PHP ParagonIE key generation",
                        )
                    }
                    Some(ClassInfo::Key(key))
                        if static_operation(ctx, &class, &method) == Some("import") =>
                    {
                        emit(
                            facts,
                            rules,
                            PQC,
                            *n,
                            Some(key.algorithm),
                            "qualified_key_import_reference",
                            "PHP ParagonIE key import",
                        )
                    }
                    Some(ClassInfo::Compat) => {
                        if let Some((algorithm, _)) = compat_method(ctx, &method) {
                            emit(
                                facts,
                                rules,
                                PQC,
                                *n,
                                Some(algorithm),
                                "qualified_compat_request",
                                "PHP ParagonIE Compat request",
                            );
                        }
                    }
                    Some(ClassInfo::Reference(algorithm)) => {
                        let id = { wrapper_id(ctx, &class) };
                        emit(
                            facts,
                            rules,
                            id,
                            *n,
                            algorithm,
                            "qualified_library_reference",
                            if algorithm.is_none() {
                                wrapper_label(ctx, &class)
                            } else {
                                "PHP qualified library reference"
                            },
                        );
                    }
                    _ => {}
                }
                for id in [API, PQC, REFERENCE] {
                    facts.bind_context(
                        id,
                        n.start_byte(),
                        format!("source.php.class:{class}"),
                        pqc_scan_core::recommendation::context::SourceKind::ApiCall,
                    );
                }
            }
            "object_creation_expression" => {
                let class = children(*n)
                    .into_iter()
                    .find(|n| matches!(n.kind(), "name" | "qualified_name" | "relative_name"));
                let Some(class) = class else {
                    if children(*n).iter().any(|n| n.kind() == "variable_name") {
                        names.mark_partial(PartialCause::OtherSourceUncertainty);
                    }
                    continue;
                };
                let Some(class) = names.resolve(class, CLASS) else {
                    continue;
                };
                if class.starts_with("reflection") {
                    names.mark_partial(PartialCause::OtherSourceUncertainty);
                }
                if let Some(ClassInfo::Reference(algorithm)) = class_info(ctx, &class) {
                    if let Some(arguments) = n.child_by_field_name("arguments") {
                        facts.sensitive_ranges.push(arguments.byte_range());
                    }
                    let id = { wrapper_id(ctx, &class) };
                    emit(
                        facts,
                        rules,
                        id,
                        if algorithm.is_none() {
                            children(*n)
                                .into_iter()
                                .find(|n| {
                                    matches!(n.kind(), "name" | "qualified_name" | "relative_name")
                                })
                                .expect("resolved class node")
                        } else {
                            *n
                        },
                        algorithm,
                        "qualified_library_reference",
                        if algorithm.is_none() {
                            wrapper_label(ctx, &class)
                        } else {
                            "PHP qualified library reference"
                        },
                    );
                }
            }
            "member_call_expression" | "nullsafe_member_call_expression" => {
                let (Some(object), Some(method)) = (
                    n.child_by_field_name("object"),
                    n.child_by_field_name("name"),
                ) else {
                    continue;
                };
                let Some(method) = names.token(method, FUNCTION) else {
                    names.mark_partial(PartialCause::OtherSourceUncertainty);
                    continue;
                };
                if xml_method(ctx, &method)
                    && values
                        .key(object)
                        .is_some_and(|k| k.role == Role::XmlSignature)
                {
                    emit(
                        facts,
                        rules,
                        API,
                        *n,
                        None,
                        "canonical_xml_signature_request_algorithm_unresolved",
                        "PHP XML signature library request",
                    );
                    continue;
                }
                if member_role(ctx, &method) == Some(Role::Sign)
                    && values.guarded_signer_reference(object, n.start_byte())
                {
                    emit(
                        facts,
                        rules,
                        API,
                        *n,
                        None,
                        "local_key_type_check_receiver_relation_unresolved",
                        "PHP type-checked key signature reference",
                    );
                    names.mark_partial(PartialCause::OtherSourceUncertainty);
                    continue;
                }
                let Some(expected) = member_role(ctx, &method) else {
                    continue;
                };
                let key = values.key(object);
                if let Some(key) = key.filter(|k| k.role == expected) {
                    emit(
                        facts,
                        rules,
                        PQC,
                        *n,
                        Some(key.algorithm),
                        "bounded_key_receiver_request",
                        "PHP ParagonIE key operation",
                    );
                } else {
                    names.mark_partial(PartialCause::OtherSourceUncertainty);
                }
            }
            _ => {}
        }
    }
    if values.binding_limited {
        ctx.limit("php_same_name_bindings", 64, 64);
    }
    facts.extend_partial_causes(names.partial_causes());
}
fn in_error(mut node: Node<'_>, ctx: &Context<'_, '_>) -> bool {
    for _ in 0..64 {
        if node.kind() == "ERROR" {
            return true;
        }
        let Some(parent) = node.parent() else {
            return false;
        };
        node = parent;
    }
    ctx.limit("php_ancestor_depth", 64, 64);
    true
}

fn emit_reference(
    ctx: &Context<'_, '_>,
    facts: &mut Facts,
    rules: &SourceRules<'_>,
    node: Node<'_>,
    class: &str,
    algorithm: Option<&str>,
) {
    let id = { wrapper_id(ctx, class) };
    emit(
        facts,
        rules,
        id,
        node,
        algorithm,
        "qualified_library_reference",
        if algorithm.is_none() {
            wrapper_label(ctx, class)
        } else {
            "PHP qualified library reference"
        },
    );
}
fn wrapper_id(ctx: &Context<'_, '_>, name: &str) -> &'static str {
    {
        match ctx
            .knowledge_values(&format!("source.php.class:{name}"))
            .and_then(|v| v.get("rule"))
            .map(String::as_str)
        {
            Some("PHP_CRYPTO_API") => API,
            Some("PHP_PQC_API") => PQC,
            _ => REFERENCE,
        }
    }
}
fn wrapper_label<'k>(ctx: &'k Context<'_, '_>, name: &str) -> &'k str {
    {
        ctx.knowledge_values(&format!("source.php.class:{name}"))
            .and_then(|v| v.get("label"))
            .map(String::as_str)
            .unwrap_or("PHP library reference")
    }
}
