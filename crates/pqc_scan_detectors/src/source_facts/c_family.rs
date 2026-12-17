//! Bounded C/C++ source references. No preprocessing, linking or crypto executes.
mod values;
use super::SourceRules;
use super::{
    builtin,
    context::{children, Context},
    Facts, PartialCause,
};
use tree_sitter::Node;
use values::{Role, Values};
const API: &str = "C_FAMILY_CRYPTO_API";
const PQC: &str = "C_FAMILY_PQC_API";
const TLS: &str = "C_FAMILY_TLS_REFERENCE";
fn rule_id(ctx: &Context<'_, '_>, algorithm: Option<&str>) -> &'static str {
    match algorithm
        .and_then(|name| ctx.knowledge_values(&format!("source.c.rule:{name}")))
        .and_then(|values| values.get("rule"))
        .map(String::as_str)
    {
        Some("C_FAMILY_PQC_API") => PQC,
        _ => API,
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum SelectorKind {
    EvpId,
    EvpName,
    RawEvpId,
    RawEvpName,
    OqsKem,
    OqsSig,
}
impl SelectorKind {
    fn knowledge_name(self) -> &'static str {
        match self {
            Self::EvpId => "evp_id",
            Self::EvpName => "evp_name",
            Self::RawEvpId => "raw_evp_id",
            Self::RawEvpName => "raw_evp_name",
            Self::OqsKem => "oqs_kem",
            Self::OqsSig => "oqs_sig",
        }
    }
}
fn low_level<'c>(ctx: &'c Context<'_, '_>, name: &str) -> Option<&'c str> {
    {
        let key = format!("source.c.api:{name}");
        if ctx
            .knowledge_values(&key)?
            .get("role")
            .is_none_or(|v| v != "low_level")
        {
            return None;
        }
        ctx.knowledge_target(&key)
    }
}
fn context_constructor(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.c.api:{name}"))
            .is_some_and(|v| v.get("role").is_some_and(|v| v == "context_constructor"))
    }
}
fn configuration(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.c.api:{name}"))
            .is_some_and(|v| v.get("role").is_some_and(|v| v == "configuration"))
    }
}
fn known(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.c.api:{name}"))
            .is_some()
    }
}
fn cpp_constructor_role(ctx: &Context<'_, '_>, name: &str) -> Option<Role> {
    {
        ctx.knowledge_values(&format!(
            "source.c.constructor:{}",
            name.trim_start_matches("::")
        ))
        .and_then(|v| v.get("role"))
        .and_then(|v| Role::from_knowledge(v))
        .filter(|r| matches!(r, Role::CppKem | Role::CppSig))
    }
}
fn cpp_operation_allowed(ctx: &Context<'_, '_>, role: Role, method: &str) -> bool {
    {
        let role = match role {
            Role::CppKem => "kem",
            Role::CppSig => "signature",
            _ => return false,
        };
        ctx.knowledge_values(&format!("source.cpp.operation:{role}:{method}"))
            .is_some()
    }
}
fn cpp_crypto_operation(ctx: &Context<'_, '_>, method: &str) -> bool {
    cpp_operation_allowed(ctx, Role::CppKem, method)
        || cpp_operation_allowed(ctx, Role::CppSig, method)
}
fn function_name(ctx: &Context<'_, '_>, node: Node<'_>) -> Option<String> {
    let mut stack = vec![node];
    let mut examined = 0;
    while let Some(part) = stack.pop() {
        examined += 1;
        if examined > 512 {
            ctx.limit("c_family_api_name_parts", 512, 512);
            return None;
        }
        match part.kind() {
            "identifier" | "type_identifier" | "namespace_identifier" => {}
            "qualified_identifier" => {
                let name = part.child_by_field_name("name")?;
                stack.push(name);
                if let Some(scope) = part.child_by_field_name("scope") {
                    stack.push(scope);
                }
            }
            _ => return None,
        }
    }
    let raw = ctx.source(node);
    if raw.len() > 512 {
        ctx.limit("c_family_api_identifier_bytes", 512, 512);
        return None;
    }
    Some(raw.split_whitespace().collect())
}
fn args(node: Node<'_>) -> Vec<Node<'_>> {
    if node.kind() == "parameter_declaration" {
        return node
            .child_by_field_name("declarator")
            .and_then(|d| d.child_by_field_name("parameters"))
            .map(children)
            .unwrap_or_default()
            .into_iter()
            .map(|n| {
                if n.child_by_field_name("declarator").is_none() {
                    n.child_by_field_name("type").unwrap_or(n)
                } else {
                    n
                }
            })
            .collect();
    }
    let arg = if matches!(node.kind(), "argument_list" | "initializer_list") {
        Some(node)
    } else {
        node.child_by_field_name("arguments")
    };
    arg.map(children)
        .unwrap_or_default()
        .into_iter()
        .filter(|n| !n.kind().contains("comment"))
        .collect()
}
// The C++ grammar can view an initializer's nested factory as a parameter.
// A reserved nullptr token cannot be a parameter type, so this bounded case
// is an expression. Possible declarations (including NULL/type names) stay out.
fn recovered_cpp_call<'a>(ctx: &Context<'a, '_>, declaration: Node<'a>) -> Option<Node<'a>> {
    if ctx.language != "cpp"
        || declaration.kind() != "declaration"
        || ctx.function_scope(ctx.scope(declaration)) == 0
    {
        return None;
    }
    let outer = declaration.child_by_field_name("declarator")?;
    if outer.kind() != "function_declarator" {
        return None;
    }
    let parameters = children(outer.child_by_field_name("parameters")?);
    if parameters.len() != 1 {
        return None;
    }
    let call = parameters[0];
    if call.kind() != "parameter_declaration" {
        return None;
    }
    let function = call.child_by_field_name("type")?;
    if !context_constructor(ctx, ctx.bounded_source(function)) {
        return None;
    }
    let declarator = call.child_by_field_name("declarator")?;
    if declarator.kind() != "abstract_function_declarator" {
        return None;
    }
    args(call)
        .iter()
        .any(|n| ctx.bounded_source(*n) == "nullptr")
        .then_some(call)
}
fn conditional(mut node: Node<'_>) -> bool {
    for _ in 0..64 {
        if matches!(
            node.kind(),
            "preproc_if"
                | "preproc_ifdef"
                | "preproc_elif"
                | "preproc_else"
                | "if_statement"
                | "conditional_expression"
                | "switch_statement"
                | "while_statement"
                | "for_statement"
                | "template_declaration"
        ) {
            return true;
        }
        let Some(parent) = node.parent() else {
            return false;
        };
        node = parent;
    }
    true
}
fn emit(
    ctx: &Context<'_, '_>,
    facts: &mut Facts,
    rules: &SourceRules<'_>,
    node: Node<'_>,
    id: &'static str,
    algorithm: Option<&str>,
    reason: &'static str,
) {
    if rules.get(id).is_some_and(|r| builtin(r, rules)) {
        let names: Vec<_> = algorithm.into_iter().collect();
        facts.source_api(
            id,
            node,
            reason,
            &names,
            if id == TLS {
                "C/C++ TLS or cryptographic include reference"
            } else {
                "C/C++ cryptographic source reference"
            },
        );
        if node.kind() == "call_expression" {
            if let Some(function) = node.child_by_field_name("function") {
                let Some(name) = function_name(ctx, function) else {
                    return;
                };
                let key = format!("source.c.api:{}", name.trim_start_matches("::"));
                if ctx.knowledge_values(&key).is_some() {
                    facts.bind_context(
                        id,
                        node.start_byte(),
                        key,
                        pqc_scan_core::recommendation::context::SourceKind::ApiCall,
                    );
                }
            }
        }
    }
}
fn standalone_token(text: &str, node: Node<'_>) -> bool {
    let before = &text[..node.start_byte()];
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let after = &text[node.end_byte()..];
    let line_end = after.find('\n').unwrap_or(after.len());
    text[line_start..node.start_byte()].trim().is_empty() && after[..line_end].trim().is_empty()
}
fn trailing_namespace_macro(ctx: &Context<'_, '_>, file: Option<&std::path::Path>) -> bool {
    if ctx.language != "cpp"
        || !file
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .is_some_and(|name| name.ends_with(".cc.inc"))
        || !ctx.text.trim_end().ends_with("BSSL_NAMESPACE_END")
    {
        return false;
    }
    let Some(root) = ctx
        .nodes
        .iter()
        .copied()
        .find(|n| n.kind() == "translation_unit" && n.parent().is_none())
    else {
        return false;
    };
    let Ok(count) = u32::try_from(root.named_child_count()) else {
        return false;
    };
    let Some(end) = count.checked_sub(1).and_then(|i| root.named_child(i)) else {
        return false;
    };
    let Some(wrapper) = count.checked_sub(2).and_then(|i| root.named_child(i)) else {
        return false;
    };
    if end.kind() != "expression_statement"
        || end.child_count() != 2
        || wrapper.kind() != "function_definition"
    {
        return false;
    }
    let (Some(token), Some(semicolon), Some(begin), Some(declarator)) = (
        end.child(0),
        end.child(1),
        wrapper.child_by_field_name("type"),
        wrapper.child_by_field_name("declarator"),
    ) else {
        return false;
    };
    if token.kind() != "identifier"
        || ctx.source(token) != "BSSL_NAMESPACE_END"
        || semicolon.kind() != ";"
        || !semicolon.is_missing()
        || semicolon.start_byte() != token.end_byte()
        || begin.kind() != "type_identifier"
        || ctx.source(begin) != "BSSL_NAMESPACE_BEGIN"
        || begin.start_byte() != wrapper.start_byte()
        || declarator.kind() != "function_declarator"
        || !declarator
            .child_by_field_name("declarator")
            .is_some_and(|n| n.kind() == "identifier" && ctx.source(n) == "DEFINE_METHOD_FUNCTION")
        || !standalone_token(ctx.text, begin)
        || !standalone_token(ctx.text, token)
        || !ctx.text[token.end_byte()..].trim().is_empty()
    {
        return false;
    }
    let byte_limit = ctx.budget.max_ast_match_bytes;
    if ctx.text.len() > byte_limit {
        ctx.limit("c_family_macro_proof_bytes", byte_limit, byte_limit);
        return false;
    }
    if ctx
        .text
        .match_indices("BSSL_NAMESPACE_BEGIN")
        .take(2)
        .count()
        != 1
        || ctx.text.match_indices("BSSL_NAMESPACE_END").take(2).count() != 1
    {
        return false;
    }
    let mut cursor = root.walk();
    let mut visited = 0;
    let mut missing = 0;
    loop {
        if visited == ctx.budget.max_ast_nodes {
            ctx.limit(
                "c_family_macro_proof_nodes",
                ctx.budget.max_ast_nodes,
                visited,
            );
            return false;
        }
        visited += 1;
        let node = cursor.node();
        if node.is_error() {
            return false;
        }
        if node.is_missing() {
            if node.id() != semicolon.id() {
                return false;
            }
            missing += 1;
        }
        if cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return missing == 1;
            }
        }
    }
}
/// Reuse the detector's bounded name and context resolution in the optional
/// graph. Its Context has its own work budget, separate from detection.
pub(super) struct OpenSslBindings<'a, 's, 'c>(Values<'a, 's, 'c>);

impl<'a, 's, 'c> OpenSslBindings<'a, 's, 'c> {
    pub(super) fn new(ctx: &'c Context<'a, 's>) -> Self {
        Self(Values::new(ctx))
    }

    pub(super) fn available(&self, name: &str, function: Node<'a>) -> bool {
        self.0.api_available(name, function)
    }

    pub(super) fn context_algorithm(&self, expression: Node<'a>, at: usize) -> Option<String> {
        self.0
            .key(expression, at, 0)
            .filter(|key| key.role == Role::Context)
            .map(|key| key.algorithm)
    }
}

pub(super) fn inspect(
    ctx: &Context<'_, '_>,
    facts: &mut Facts,
    rules: &SourceRules<'_>,
    file: Option<&std::path::Path>,
) {
    let values = Values::new(ctx);
    if trailing_namespace_macro(ctx, file) {
        facts.partial_causes.remove(PartialCause::ParserRecovery);
        facts.mark_partial(PartialCause::OpaqueMacro);
    }
    for node in &ctx.nodes {
        if !values.charge() {
            break;
        }
        if node.kind() == "function_definition" {
            if let Some(declarator) = node
                .child_by_field_name("declarator")
                .and_then(|d| d.child_by_field_name("declarator"))
            {
                let (name, scope) = declared_scope(declarator);
                if let Some(name) = name.filter(|n| n.kind() == "identifier") {
                    let spelling = ctx.bounded_source(name);
                    let key = format!("source.c.definition:{spelling}");
                    if let Some(descriptor) = ctx.knowledge_values(&key) {
                        let scope_matches = scope.is_none_or(|scope| {
                            descriptor
                                .get("qualified_scope")
                                .is_some_and(|v| v == ctx.bounded_source(scope))
                        });
                        let top_level = top_level_binding(node, descriptor);
                        let binding_available =
                            descriptor.get("binding").is_none_or(|v| v != "required")
                                || values.implementation_available(spelling);
                        if scope_matches && top_level && binding_available {
                            if let Some(algorithm) = ctx.knowledge_target(&key) {
                                emit(
                                    ctx,
                                    facts,
                                    rules,
                                    name,
                                    "SOURCE_IMPLEMENTATION_REFERENCE",
                                    Some(algorithm),
                                    "implementation_definition_not_api_call",
                                );
                            }
                        }
                    }
                }
            }
        }
        if node.kind() == "preproc_ifdef" {
            if let Some(name) = node.child_by_field_name("name") {
                let key = format!("source.c.conditional:{}", ctx.bounded_source(name));
                if let Some(algorithm) = ctx.knowledge_target(&key) {
                    emit(
                        ctx,
                        facts,
                        rules,
                        name,
                        "SOURCE_CONSTRUCTION_REFERENCE",
                        Some(algorithm),
                        "conditional_hybrid_reference_not_enabled_or_negotiated",
                    );
                }
            }
        }
        inspect_node_kind(facts, node);
        if node.kind() == "preproc_include" {
            if let Some(path) = node.child_by_field_name("path") {
                let raw = ctx.bounded_source(path);
                let label = {
                    ctx.knowledge_values(&format!("source.c.include:{raw}"))
                        .and_then(|v| v.get("label"))
                        .map(String::as_str)
                };
                if let Some(label) = label {
                    let before = facts.hits.get(TLS).map_or(0, Vec::len);
                    emit(
                        ctx,
                        facts,
                        rules,
                        *node,
                        TLS,
                        None,
                        "include_reference_not_linked_or_enabled",
                    );
                    record_argument(facts, before, label);
                }
            }
            continue;
        }
        if node.kind() == "declaration" {
            if let Some(call) = recovered_cpp_call(ctx, *node) {
                let function = call.child_by_field_name("type").unwrap();
                let name = ctx.bounded_source(function);
                if values.api_available(name, function) {
                    let key = values.constructor(call, 0);
                    let algorithm = key.as_ref().map(|k| k.algorithm.as_str());
                    emit(
                        ctx,
                        facts,
                        rules,
                        call,
                        rule_id(ctx, algorithm),
                        algorithm,
                        "cpp_unambiguous_nested_initializer_reference",
                    );
                    // Recovery already identified the factory and its bounded
                    // parameter list. Protect that uninspected argument list,
                    // retaining the public factory name in the source excerpt.
                    if let Some(parameters) = call
                        .child_by_field_name("declarator")
                        .and_then(|d| d.child_by_field_name("parameters"))
                    {
                        let mut range = parameters.byte_range();
                        if ctx.bounded_source(parameters).starts_with('(')
                            && ctx.bounded_source(parameters).ends_with(')')
                            && range.end - range.start >= 2
                        {
                            range.start += 1;
                            range.end -= 1;
                        }
                        if range.start < range.end {
                            facts.sensitive_ranges.push(range);
                        }
                    }
                    facts.mark_partial(PartialCause::OtherSourceUncertainty);
                }
            }
            if let Some(ty) = node.child_by_field_name("type") {
                let name = ctx.bounded_source(ty).replace(' ', "");
                if let Some(role) = cpp_constructor_role(ctx, &name) {
                    if !values.api_available(&name, ty) {
                        facts.mark_partial(PartialCause::UnresolvedCryptoBinding);
                        continue;
                    }
                    let mut cursor = node.walk();
                    for (i, decl) in node
                        .children_by_field_name("declarator", &mut cursor)
                        .enumerate()
                    {
                        if let Some(arguments) = decl
                            .child_by_field_name("value")
                            .filter(|n| matches!(n.kind(), "argument_list" | "initializer_list"))
                        {
                            let algorithm =
                                values.cpp_constructor(arguments, role).map(|k| k.algorithm);
                            if algorithm.is_none() {
                                facts.mark_partial(PartialCause::UnresolvedCryptoBinding);
                            }
                            if conditional(*node) {
                                facts.mark_partial(PartialCause::ConditionalSource);
                            }
                            let id = rule_id(ctx, algorithm.as_deref());
                            if rules.get(id).is_some_and(|r| builtin(r, rules)) {
                                let start = declaration_start(i, decl, ty);
                                let names: Vec<_> = algorithm.as_deref().into_iter().collect();
                                facts.source_api_range(
                                    id,
                                    start..decl.end_byte(),
                                    "qualified_cpp_constructor",
                                    &names,
                                    "C/C++ cryptographic source reference",
                                );
                                facts.sensitive_ranges.push(arguments.byte_range());
                            }
                        }
                    }
                }
            }
            continue;
        }
        if node.kind() == "new_expression" {
            if node.child_by_field_name("type").is_some_and(|t| {
                cpp_constructor_role(ctx, &ctx.bounded_source(t).replace(' ', "")).is_some()
            }) {
                let key = values.constructor(*node, 0);
                if key.is_none() {
                    facts.mark_partial(PartialCause::UnresolvedCryptoBinding);
                }
                if conditional(*node) {
                    facts.mark_partial(PartialCause::ConditionalSource);
                }
                let algorithm = key.as_ref().map(|k| k.algorithm.as_str());
                emit(
                    ctx,
                    facts,
                    rules,
                    *node,
                    rule_id(ctx, algorithm),
                    algorithm,
                    "qualified_cpp_new_reference_pointer_flow_unresolved",
                );
            }
            continue;
        }
        if node.kind() != "call_expression" {
            continue;
        }
        let Some(function) = node.child_by_field_name("function") else {
            continue;
        };
        let arguments = args(*node);
        if let Some((receiver, method)) = values.receiver(function) {
            if cpp_crypto_operation(ctx, method) {
                if let Some(key) = values.key(receiver, node.start_byte(), 0) {
                    if cpp_operation_allowed(ctx, key.role, method) {
                        emit(
                            ctx,
                            facts,
                            rules,
                            *node,
                            rule_id(ctx, Some(&key.algorithm)),
                            Some(&key.algorithm),
                            "bounded_cpp_receiver",
                        );
                    } else {
                        facts.mark_partial(PartialCause::UnresolvedCryptoBinding);
                    }
                } else {
                    facts.mark_partial(PartialCause::UnresolvedCryptoBinding);
                }
            }
            continue;
        }
        let Some(name) = function_name(ctx, function) else {
            continue;
        };
        let name = name.strip_prefix("::").unwrap_or(&name);
        if !known(ctx, name) {
            continue;
        }
        if !values.api_available(name, function) {
            facts.mark_partial(PartialCause::UnresolvedCryptoBinding);
            continue;
        }
        if conditional(*node) {
            facts.mark_partial(PartialCause::ConditionalSource)
        }
        if matches!(
            name,
            "X509_verify_cert" | "Botan::PK_Signer" | "Botan::PK_Verifier"
        ) {
            emit(
                ctx,
                facts,
                rules,
                *node,
                API,
                None,
                "canonical_request_key_or_chain_algorithm_unresolved",
            );
            continue;
        }
        if let Some(algorithm) = low_level(ctx, name) {
            emit(
                ctx,
                facts,
                rules,
                *node,
                API,
                Some(algorithm),
                "explicit_low_level_api",
            );
            continue;
        }
        if configuration(ctx, name) {
            let before = facts.hits.get(API).map_or(0, Vec::len);
            emit(
                ctx,
                facts,
                rules,
                *node,
                API,
                None,
                "configuration_reference_not_activation_or_negotiation",
            );
            let reference = arguments
                .get(1)
                .and_then(|n| values.literal(*n, node.start_byte(), 0))
                .and_then(|v| {
                    use pqc_scan_core::observation::SourceConfigurationReference as C;
                    let kb = ctx.knowledge.as_deref()?;
                    let kind = ctx
                        .knowledge_values(&format!("source.c.api:{name}"))?
                        .get("configuration_kind")?;
                    C::from_knowledge(kind, &v, kb, ctx.language, &mut facts.knowledge_record_ids)
                });
            if reference.is_none() {
                facts.mark_partial(PartialCause::OtherSourceUncertainty);
            }
            record_call(facts, before, reference);
            continue;
        }
        let constructor = {
            ctx.knowledge_values(&format!("source.c.constructor:{name}"))
                .is_some()
        };
        if constructor {
            let key = values.constructor(*node, 0);
            if key.is_none() {
                facts.mark_partial(PartialCause::UnresolvedCryptoBinding)
            }
            let algorithm = key.as_ref().map(|k| k.algorithm.as_str());
            emit(
                ctx,
                facts,
                rules,
                *node,
                rule_id(ctx, algorithm),
                algorithm,
                "explicit_algorithm_or_unresolved_selector",
            );
            continue;
        }
        let operation = { ctx.knowledge_values(&format!("source.c.operation:{name}")) };
        let (key_node, role) = {
            let Some(fields) = operation else {
                continue;
            };
            let Some(role) = fields.get("role").and_then(|v| Role::from_knowledge(v)) else {
                continue;
            };
            let Some(index) = fields.get("index").and_then(|v| v.parse::<usize>().ok()) else {
                continue;
            };
            (arguments.get(index).copied(), role)
        };
        let mut key = key_node
            .and_then(|n| values.key(n, node.start_byte(), 0))
            .filter(|k| k.role == role);
        if let Some(key) = &mut key {
            {
                if let Some(target) = ctx.knowledge_target(&format!(
                    "source.c.operation_target:{name}:{}",
                    key.algorithm
                )) {
                    key.algorithm = target.into();
                }
            }
        }
        if key.is_none() {
            let cause = match (name, arguments.len()) {
                ("EVP_DigestVerifyInit_ex", 7) | ("EVP_DigestVerifyInit", 5)
                    if role == Role::Key =>
                {
                    PartialCause::UnknownVerificationKey
                }
                _ => PartialCause::UnresolvedCryptoBinding,
            };
            facts.mark_partial(cause);
        }
        let algorithm = key.as_ref().map(|k| k.algorithm.as_str());
        let unknown_pqc = unknown_operation(operation);
        let id = if unknown_pqc && algorithm.is_none() {
            PQC
        } else {
            rule_id(ctx, algorithm)
        };
        emit(
            ctx,
            facts,
            rules,
            *node,
            id,
            algorithm,
            "bounded_key_or_context_operation",
        );
    }
}

fn declaration_start(i: usize, decl: Node<'_>, ty: Node<'_>) -> usize {
    if i == 0 {
        ty.start_byte()
    } else {
        decl.start_byte()
    }
}

fn declared_scope(declarator: Node<'_>) -> (Option<Node<'_>>, Option<Node<'_>>) {
    if declarator.kind() == "qualified_identifier" {
        (
            declarator.child_by_field_name("name"),
            declarator.child_by_field_name("scope"),
        )
    } else {
        (Some(declarator), None)
    }
}

fn inspect_node_kind(facts: &mut Facts, node: &Node<'_>) {
    if node.kind().starts_with("preproc_")
        && !matches!(node.kind(), "preproc_include" | "preproc_arg")
    {
        facts.mark_partial(match node.kind() {
            "preproc_if" | "preproc_ifdef" | "preproc_elif" | "preproc_elifdef"
            | "preproc_else" | "preproc_defined" => PartialCause::ConditionalSource,
            "preproc_def" | "preproc_function_def" | "preproc_undef" | "preproc_params" => {
                PartialCause::OpaqueMacro
            }
            _ => PartialCause::OtherSourceUncertainty,
        });
    }
}

fn record_argument(facts: &mut Facts, before: usize, label: &str) {
    if let Some(hit) = facts.hits.get_mut(TLS).and_then(|h| h.get_mut(before)) {
        hit.safe_preview = Some(label.into());
        hit.source_library = None;
    }
}

fn record_call(
    facts: &mut Facts,
    before: usize,
    reference: Option<pqc_scan_core::observation::SourceConfigurationReference>,
) {
    if let Some(hit) = facts.hits.get_mut(API).and_then(|h| h.get_mut(before)) {
        if let Some(reference) = &reference {
            hit.safe_preview = Some(reference.label());
            if let Some(groups) = reference.marker().strip_prefix("source_tls_group_ref:") {
                hit.context_algorithms = groups.split(':').map(str::to_owned).collect();
            }
        }
        hit.source_configuration = reference;
    }
}

fn top_level_binding(
    node: &Node<'_>,
    descriptor: &std::collections::BTreeMap<String, String>,
) -> bool {
    descriptor.get("top_level").is_none_or(|v| v != "required")
        || node
            .parent()
            .is_some_and(|p| p.kind() == "translation_unit")
}

fn unknown_operation(operation: Option<&std::collections::BTreeMap<String, String>>) -> bool {
    operation
        .and_then(|fields| fields.get("unknown_rule"))
        .is_some_and(|v| v == "pqc")
}
