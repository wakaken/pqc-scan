//! Exact PHP API identities over the shared bounded Tree-sitter context.
mod names;
mod values;
use super::{
    builtin,
    context::{children, Context},
    Facts, PartialCause,
};
use names::{Names, CLASS, FUNCTION};
use pqc_scan_rules::RuleSet;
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
    if ctx.knowledge.is_some() {
        let key = format!("source.php.class:{name}");
        let values = ctx.knowledge_values(&key)?;
        let target = ctx.knowledge_target(&key);
        return Some(match values.get("role")?.as_str() {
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
        });
    }
    match name {
        "robrichards\\xmlseclibs\\xmlsecuritydsig" => return Some(ClassInfo::XmlSignature),
        "phpseclib3\\crypt\\rsa" => return Some(ClassInfo::Reference(Some("RSA"))),
        "phpseclib3\\crypt\\ec" => return Some(ClassInfo::Reference(Some("EC"))),
        "phpseclib3\\crypt\\dh" => return Some(ClassInfo::Reference(Some("DH"))),
        "oqs_keyencapsulation" | "oqs_signature" | "oqs\\oqskem" | "oqs\\oqssig" => {
            return Some(ClassInfo::Reference(None))
        }
        _ => {}
    }
    let (rest, native) = if let Some(n) = name.strip_prefix("pqcrypto\\") {
        (n, true)
    } else {
        (name.strip_prefix("paragonie\\pqcrypto\\")?, false)
    };
    if rest == "compat" && !native {
        return Some(ClassInfo::Compat);
    }
    if rest == "slhdsa" && native {
        return Some(ClassInfo::Reference(Some("SLH-DSA")));
    }
    let (family, tail) = rest.split_once('\\').unwrap_or((rest, ""));
    let algorithm = match family {
        "mlkem512" => "ML-KEM-512",
        "mlkem768" => "ML-KEM-768",
        "mlkem1024" => "ML-KEM-1024",
        "mldsa44" => "ML-DSA-44",
        "mldsa65" => "ML-DSA-65",
        "mldsa87" => "ML-DSA-87",
        "xwing" => "X-Wing",
        _ => return None,
    };
    if tail.is_empty() {
        return Some(ClassInfo::Factory(algorithm));
    }
    let role = if algorithm.starts_with("ML-DSA") {
        match tail {
            "signingkey" => Role::Sign,
            "verifyingkey" if native => Role::Verify,
            "verificationkey" if !native => Role::Verify,
            _ => return None,
        }
    } else {
        match tail {
            "encapsulationkey" => Role::Encap,
            "decapsulationkey" => Role::Decap,
            _ => return None,
        }
    };
    Some(ClassInfo::Key(Key { algorithm, role }))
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
    if ctx.knowledge.is_some() {
        let key = format!("source.php.compat:{method}");
        let values = ctx.knowledge_values(&key)?;
        return Some((
            ctx.knowledge_target(&key)?,
            values.get("operation")? == "keygen",
        ));
    }
    let (algorithm, operation) = method.split_once('_')?;
    let algorithm = match algorithm {
        "mlkem512" => "ML-KEM-512",
        "mlkem768" => "ML-KEM-768",
        "mlkem1024" => "ML-KEM-1024",
        "mldsa44" => "ML-DSA-44",
        "mldsa65" => "ML-DSA-65",
        "mldsa87" => "ML-DSA-87",
        "xwing" => "X-Wing",
        _ => return None,
    };
    let valid = if algorithm.starts_with("ML-DSA") {
        matches!(operation, "keygen" | "sign" | "verify")
    } else {
        matches!(operation, "keygen" | "encaps" | "decaps")
    };
    valid.then_some((algorithm, operation == "keygen"))
}
fn sodium<'k>(ctx: &'k Context<'_, '_>, name: &str) -> Option<(&'k str, bool)> {
    if ctx.knowledge.is_some() {
        let key = format!("source.php.function:{name}");
        let values = ctx.knowledge_values(&key)?;
        if values.get("role")?.as_str() != "fixed" {
            return None;
        }
        return Some((ctx.knowledge_target(&key)?, values.get("rule")? == PQC));
    }
    let suffix = name.strip_prefix("sodium_crypto_")?;
    if let Some(kem) = suffix.strip_prefix("kem_") {
        let (algorithm, operation) = kem
            .strip_prefix("mlkem768_")
            .map_or(("X-Wing", kem), |op| ("ML-KEM-768", op));
        return matches!(
            operation,
            "keypair" | "seed_keypair" | "secretkey" | "publickey" | "enc" | "dec"
        )
        .then_some((algorithm, true));
    }
    let algorithm = match suffix {
        "sign"
        | "sign_detached"
        | "sign_verify_detached"
        | "sign_keypair"
        | "sign_seed_keypair"
        | "sign_open"
        | "sign_publickey"
        | "sign_secretkey"
        | "sign_publickey_from_secretkey"
        | "sign_keypair_from_secretkey_and_publickey" => "Ed25519",
        "scalarmult"
        | "scalarmult_base"
        | "box"
        | "box_open"
        | "box_keypair"
        | "box_seed_keypair"
        | "box_keypair_from_secretkey_and_publickey"
        | "box_publickey"
        | "box_publickey_from_secretkey"
        | "box_secretkey"
        | "box_seal"
        | "box_seal_open"
        | "kx_keypair"
        | "kx_seed_keypair"
        | "kx_publickey"
        | "kx_secretkey"
        | "kx_client_session_keys"
        | "kx_server_session_keys" => "X25519",
        _ => return None,
    };
    Some((algorithm, false))
}
fn static_operation<'k>(ctx: &'k Context<'_, '_>, class: &str, method: &str) -> Option<&'k str> {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.php.static:{class}::{method}"))?
            .get("operation")
            .map(String::as_str);
    }
    match method {
        "generatekeypair" => Some("generate"),
        "frombytes" => Some("import"),
        _ => None,
    }
}
fn member_role(ctx: &Context<'_, '_>, method: &str) -> Option<Role> {
    let role = if ctx.knowledge.is_some() {
        ctx.knowledge_values(&format!("source.php.member:{method}"))?
            .get("role")?
            .as_str()
    } else {
        method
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
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.php.xml_method:{method}"))
            .is_some();
    }
    matches!(method, "sign" | "validatereference" | "verify")
}
fn tracks_reference(ctx: &Context<'_, '_>, class: &str, algorithm: &str) -> bool {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.php.class:{class}"))
            .and_then(|v| v.get("track_reference"))
            .is_some_and(|v| v == "true");
    }
    algorithm == "SLH-DSA"
}
fn function_role<'k>(ctx: &'k Context<'_, '_>, name: &str) -> Option<&'k str> {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.php.function:{name}"))?
            .get("role")
            .map(String::as_str);
    }
    match name {
        "openssl_pkey_new" => Some("key_generation"),
        "openssl_public_encrypt"
        | "openssl_private_decrypt"
        | "openssl_private_encrypt"
        | "openssl_public_decrypt" => Some("fixed"),
        "openssl_sign" | "openssl_verify" => Some("signature"),
        "openssl_pkey_derive" => Some("agreement"),
        _ => None,
    }
}
fn function_index(ctx: &Context<'_, '_>, name: &str, field: &str) -> Option<usize> {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.php.function:{name}"))?
            .get(field)?
            .parse()
            .ok();
    }
    match field {
        "options_index" | "public_key_index" => Some(0),
        "private_key_index" => Some(1),
        "key_index" => Some(2),
        "output_index"
            if matches!(
                name,
                "openssl_sign"
                    | "openssl_public_encrypt"
                    | "openssl_private_encrypt"
                    | "openssl_private_decrypt"
                    | "openssl_public_decrypt"
            ) =>
        {
            Some(1)
        }
        _ => None,
    }
}
fn function_label<'k>(ctx: &'k Context<'_, '_>, name: &str, field: &str) -> Option<&'k str> {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.php.function:{name}"))?
            .get(field)
            .map(String::as_str);
    }
    match field {
        "options_label" => Some("options"),
        "type_option" => Some("private_key_type"),
        "key_label" => Some(if name == "openssl_sign" {
            "private_key"
        } else {
            "public_key"
        }),
        "public_key_label" => Some("public_key"),
        "private_key_label" => Some("private_key"),
        "output_label" => Some(if name == "openssl_sign" {
            "signature"
        } else if name.ends_with("decrypt") {
            "decrypted_data"
        } else {
            "encrypted_data"
        }),
        _ => None,
    }
}
fn known_function(ctx: &Context<'_, '_>, name: &str) -> bool {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.php.function:{name}"))
            .is_some();
    }
    sodium(ctx, name).is_some()
        || matches!(
            name,
            "openssl_pkey_new"
                | "openssl_pkey_derive"
                | "openssl_public_encrypt"
                | "openssl_private_decrypt"
                | "openssl_private_encrypt"
                | "openssl_public_decrypt"
                | "openssl_sign"
                | "openssl_verify"
        )
}
fn emit(
    facts: &mut Facts,
    rules: &RuleSet,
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
pub(super) fn inspect(ctx: &Context<'_, '_>, facts: &mut Facts, rules: &RuleSet) {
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
                        if ctx.knowledge.is_some() {
                            function_label(ctx, &name, "label")
                                .unwrap_or("PHP cryptographic API reference")
                        } else {
                            "PHP Sodium API request"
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
                } else if ctx.knowledge.is_none()
                    && matches!(
                        name.as_str(),
                        "openssl_public_encrypt"
                            | "openssl_private_decrypt"
                            | "openssl_private_encrypt"
                            | "openssl_public_decrypt"
                    )
                {
                    emit(
                        facts,
                        rules,
                        API,
                        *n,
                        Some("RSA"),
                        "rsa_only_api_request",
                        "PHP OpenSSL RSA operation",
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
                            if ctx.knowledge.is_some() {
                                ctx.knowledge_target(&format!(
                                    "source.php.agreement_type:{}",
                                    a.algorithm
                                ))
                            } else {
                                match a.algorithm {
                                    "DH" => Some("DH"),
                                    "EC" => Some("ECDH"),
                                    _ => None,
                                }
                            }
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
                if (ctx.knowledge.is_some()
                    && ctx
                        .knowledge_values(&format!("source.php.opaque_static:{class}::{method}"))
                        .is_some())
                    || (ctx.knowledge.is_none()
                        && class == "firebase\\jwt\\jwt"
                        && matches!(method.as_str(), "decode" | "encode"))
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
                        let id = if ctx.knowledge.is_some() {
                            wrapper_id(ctx, &class)
                        } else if algorithm == Some("SLH-DSA") {
                            PQC
                        } else if algorithm.is_some() {
                            API
                        } else {
                            wrapper_id(ctx, &class)
                        };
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
                    let id = if ctx.knowledge.is_some() {
                        wrapper_id(ctx, &class)
                    } else if algorithm == Some("SLH-DSA") {
                        PQC
                    } else if algorithm.is_some() {
                        API
                    } else {
                        wrapper_id(ctx, &class)
                    };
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
    rules: &RuleSet,
    node: Node<'_>,
    class: &str,
    algorithm: Option<&str>,
) {
    let id = if ctx.knowledge.is_some() {
        wrapper_id(ctx, class)
    } else {
        match algorithm {
            Some("SLH-DSA") => PQC,
            Some(_) => API,
            None => wrapper_id(ctx, class),
        }
    };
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
    if ctx.knowledge.is_some() {
        return match ctx
            .knowledge_values(&format!("source.php.class:{name}"))
            .and_then(|v| v.get("rule"))
            .map(String::as_str)
        {
            Some("PHP_CRYPTO_API") => API,
            Some("PHP_PQC_API") => PQC,
            _ => REFERENCE,
        };
    }
    if matches!(name, "oqs_signature" | "oqs\\oqssig") {
        API
    } else {
        REFERENCE
    }
}
fn wrapper_label<'k>(ctx: &'k Context<'_, '_>, name: &str) -> &'k str {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.php.class:{name}"))
            .and_then(|v| v.get("label"))
            .map(String::as_str)
            .unwrap_or("PHP library reference");
    }

    if name.starts_with("oqs\\") {
        "mir-evgenii/liboqs-php FFI wrapper reference"
    } else {
        "Muzosh oqsphp wrapper reference"
    }
}
