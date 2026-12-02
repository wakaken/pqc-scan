use super::{
    context::{children, literal, pattern_names, unwrap_expression, Context, MAX_DEPTH},
    Facts,
};
use tree_sitter::Node;

fn api(ctx: &Context<'_, '_>, name: &str) -> bool {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.node.api:{name}"))
            .is_some();
    }
    matches!(
        name,
        "generateKeyPair"
            | "generateKeyPairSync"
            | "createSign"
            | "createVerify"
            | "privateEncrypt"
            | "publicDecrypt"
    )
}
fn module(ctx: &Context<'_, '_>, name: &str) -> bool {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.node.module:{name}"))
            .is_some();
    }
    matches!(name, "crypto" | "node:crypto")
}
fn api_role(ctx: &Context<'_, '_>, name: &str, role: &str) -> bool {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.node.api:{name}"))
            .and_then(|v| v.get("role"))
            .is_some_and(|v| v == role);
    }
    match role {
        "keypair" => matches!(name, "generateKeyPair" | "generateKeyPairSync"),
        "signer_factory" => matches!(name, "createSign" | "createVerify"),
        _ => false,
    }
}
fn selector_index(ctx: &Context<'_, '_>, name: &str) -> Option<usize> {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.node.api:{name}"))?
            .get("selector_index")?
            .parse()
            .ok();
    }
    Some(0)
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct TrackedKey<'a> {
    algorithm: &'a str,
    legacy_tag: bool,
}
impl TrackedKey<'_> {
    fn generation_reason(self) -> &'static str {
        if self.legacy_tag {
            "explicit_rsa_generation"
        } else {
            "explicit_key_generation"
        }
    }
    fn usage_reason(self) -> &'static str {
        if self.legacy_tag {
            "local_rsa_key_provenance"
        } else {
            "local_generated_key_provenance"
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct FactoryReference<'a> {
    algorithm: Option<&'a str>,
    legacy_tag: bool,
}
impl FactoryReference<'_> {
    fn reason(self) -> &'static str {
        if self.legacy_tag {
            "explicit_rsa_factory"
        } else {
            "explicit_algorithm_selector_reference"
        }
    }
}
fn tracked_key_type<'c>(ctx: &'c Context<'_, '_>, value: &str) -> Option<TrackedKey<'c>> {
    if ctx.knowledge.is_some() {
        let key = format!("source.node.type:{value}");
        let values = ctx.knowledge_values(&key)?;
        let legacy_tag = values.get("tracked_rsa").is_some_and(|v| v == "true");
        if !legacy_tag && values.get("tracked_key").is_none_or(|v| v != "true") {
            return None;
        }
        return Some(TrackedKey {
            algorithm: ctx.knowledge_target(&key)?,
            legacy_tag,
        });
    }
    (value == "rsa").then_some(TrackedKey {
        algorithm: "RSA",
        legacy_tag: true,
    })
}
fn key_property(ctx: &Context<'_, '_>, name: &str) -> bool {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.node.key_property:{name}"))
            .is_some();
    }
    matches!(name, "privateKey" | "publicKey")
}
fn signer_operation<'c>(ctx: &'c Context<'_, '_>, name: &str) -> Option<&'c str> {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.node.api:{name}"))?
            .get("operation")
            .map(String::as_str);
    }
    match name {
        "createSign" => Some("sign"),
        "createVerify" => Some("verify"),
        _ => None,
    }
}
fn receiver_operation<'c>(ctx: &'c Context<'_, '_>, name: &'c str) -> Option<&'c str> {
    if ctx.knowledge.is_some() {
        ctx.knowledge_values(&format!("source.node.receiver:{name}"))?
            .get("operation")
            .map(String::as_str)
    } else {
        matches!(name, "sign" | "verify").then_some(name)
    }
}
fn receiver_key_index(ctx: &Context<'_, '_>, name: &str) -> Option<usize> {
    if ctx.knowledge.is_some() {
        return ctx
            .knowledge_values(&format!("source.node.receiver:{name}"))?
            .get("key_index")
            .map_or(Some(0), |v| v.parse().ok());
    }
    Some(0)
}
fn factory_selector<'c>(
    ctx: &'c Context<'_, '_>,
    api: &str,
    value: &str,
) -> Option<FactoryReference<'c>> {
    if let Some(kb) = &ctx.knowledge {
        let mut selected: Option<FactoryReference<'c>> = None;
        let namespace = format!("source.node.factory_prefix:{api}:");
        let exact_namespace = format!("source.node.factory_literal:{api}:");
        for record in kb
            .detections_with_prefix("lookup.v1", &namespace, &kb.manifest().reference_date)
            .chain(kb.detections_with_prefix(
                "lookup.v1",
                &exact_namespace,
                &kb.manifest().reference_date,
            ))
        {
            let pqc_scan_knowledge::Body::Detection { key, values, .. } = &record.body else {
                unreachable!()
            };
            let matches = key
                .strip_prefix(&namespace)
                .is_some_and(|prefix| value.starts_with(prefix))
                || key
                    .strip_prefix(&exact_namespace)
                    .is_some_and(|literal| value == literal);
            if matches {
                ctx.knowledge_values(key)?;
                let target = FactoryReference {
                    algorithm: if values.get("reference_only").is_some_and(|v| v == "true") {
                        None
                    } else {
                        Some(ctx.knowledge_target(key)?)
                    },
                    legacy_tag: values.get("legacy_tag").is_some_and(|v| v == "rsa_v1"),
                };
                selected = Some(match selected {
                    Some(previous) => {
                        if previous
                            .algorithm
                            .zip(target.algorithm)
                            .is_some_and(|(a, b)| a != b)
                        {
                            return None;
                        }
                        FactoryReference {
                            algorithm: previous.algorithm.or(target.algorithm),
                            legacy_tag: previous.legacy_tag || target.legacy_tag,
                        }
                    }
                    None => target,
                });
            }
        }
        return selected;
    }
    value.starts_with("RSA").then_some(FactoryReference {
        algorithm: Some("RSA"),
        legacy_tag: true,
    })
}
fn crypto_module(ctx: &Context<'_, '_>, node: Node<'_>) -> bool {
    let node = unwrap_expression(node);
    if node.kind() != "call_expression" {
        return false;
    }
    let Some(function) = node.child_by_field_name("function") else {
        return false;
    };
    let name = ctx.source(function);
    if !matches!(name, "require" | "import")
        || (name == "require" && ctx.lookup(function, name).is_some())
    {
        return false;
    }
    node.child_by_field_name("arguments")
        .and_then(|n| n.named_child(0))
        .and_then(|n| literal(ctx.text, n))
        .is_some_and(|s| module(ctx, s))
}
fn namespace(ctx: &Context<'_, '_>, node: Node<'_>, depth: usize) -> bool {
    if depth > MAX_DEPTH {
        ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
        return false;
    }
    let node = unwrap_expression(node);
    if node.kind() != "identifier" {
        return crypto_module(ctx, node);
    }
    let Some(b) = ctx.lookup(node, ctx.source(node)) else {
        return false;
    };
    if !ctx.unchanged(b) {
        return false;
    }
    if b.imported.as_deref() == Some("@crypto") {
        return true;
    }
    b.value.is_some_and(|v| {
        v.start_byte() < node.start_byte()
            && (crypto_module(ctx, v) || namespace(ctx, v, depth + 1))
    })
}
fn canonical(ctx: &Context<'_, '_>, node: Node<'_>, depth: usize) -> Option<String> {
    if depth > MAX_DEPTH {
        ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
        return None;
    }
    let node = unwrap_expression(node);
    if node.kind() == "member_expression" {
        let object = node.child_by_field_name("object")?;
        let name = ctx.source(node.child_by_field_name("property")?);
        return (namespace(ctx, object, depth + 1) && api(ctx, name)).then(|| name.to_string());
    }
    if node.kind() != "identifier" {
        return None;
    }
    let name = ctx.source(node);
    let Some(b) = ctx.lookup(node, name) else {
        return api(ctx, name).then(|| name.to_string());
    };
    if !ctx.unchanged(b) {
        return None;
    }
    if let Some(imported) = &b.imported {
        return imported
            .strip_prefix("api:")
            .filter(|n| api(ctx, n))
            .map(str::to_string);
    }
    let value = b.value?;
    if value.start_byte() >= node.start_byte() {
        return None;
    }
    if crypto_module(ctx, value) {
        return b
            .projection
            .as_deref()
            .filter(|n| api(ctx, n))
            .map(str::to_string);
    }
    if b.projection.is_some() {
        return None;
    }
    canonical(ctx, value, depth + 1)
}
fn scalar_values(ctx: &Context<'_, '_>, node: Node<'_>, depth: usize) -> Option<Vec<String>> {
    if depth > MAX_DEPTH {
        ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
        return None;
    }
    let node = unwrap_expression(node);
    if let Some(value) = literal(ctx.text, node) {
        if value.len() > 256 {
            return None;
        }
        return Some(vec![value.into()]);
    }
    if node.kind() != "identifier" {
        return None;
    }
    let b = ctx.lookup(node, ctx.source(node))?;
    if !ctx.unchanged(b) {
        return None;
    }
    let value = b.value?;
    if value.start_byte() >= node.start_byte() {
        return None;
    }
    if b.imported.as_deref() == Some("@loop") {
        let values = unwrap_expression(value);
        let values = if values.kind() == "identifier" {
            let bound = ctx.lookup(values, ctx.source(values))?;
            if !ctx.unchanged(bound) {
                return None;
            }
            unwrap_expression(bound.value?)
        } else {
            values
        };
        if values.kind() != "array" {
            return None;
        }
        let items = array_elements(values)?;
        if items.len() > 32 {
            ctx.limit("literal_array_items", 32, 0);
            return None;
        }
        let projection = b
            .projection
            .as_deref()
            .map(str::parse::<usize>)
            .transpose()
            .ok()?;
        let mut result = Vec::new();
        for item in items {
            let item = if let Some(i) = projection {
                if item.kind() != "array" {
                    return None;
                }
                *array_elements(item)?.get(i)?
            } else {
                item
            };
            if literal(ctx.text, item)?.len() > 256 {
                return None;
            }
            result.push(literal(ctx.text, item)?.to_string());
        }
        return (!result.is_empty()).then_some(result);
    }
    if b.projection.is_some() {
        return None;
    }
    scalar_values(ctx, value, depth + 1)
}
fn array_elements(node: Node<'_>) -> Option<Vec<Node<'_>>> {
    let mut result = Vec::new();
    let mut present = false;
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "," {
            if !present {
                return None;
            }
            present = false;
        }
        if child.is_named() && !child.kind().contains("comment") {
            result.push(child);
            present = true;
        }
    }
    Some(result)
}
fn selected_argument(rule: Option<&pqc_scan_rules::Rule>, callee: &str, value: &str) -> bool {
    let Some(pattern) = rule.and_then(|r| r.compiled_pattern()) else {
        return false;
    };
    ['\'', '"']
        .into_iter()
        .any(|quote| super::exact_match(pattern, &format!("{callee}({quote}{value}{quote}")))
}
fn arguments(node: Node<'_>) -> Vec<Node<'_>> {
    node.child_by_field_name("arguments")
        .map_or_else(Vec::new, children)
}
fn argument_at(node: Node<'_>, index: usize) -> Option<Node<'_>> {
    let args = arguments(node);
    if args
        .iter()
        .take(index + 1)
        .any(|n| n.kind() == "spread_element")
    {
        return None;
    }
    args.get(index).copied()
}
fn generated_key<'c>(
    ctx: &'c Context<'_, '_>,
    node: Node<'_>,
    depth: usize,
) -> Option<TrackedKey<'c>> {
    if depth > MAX_DEPTH {
        ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
        return None;
    }
    let node = unwrap_expression(node);
    if node.kind() != "call_expression" {
        return None;
    }
    let function = node.child_by_field_name("function")?;
    let name = canonical(ctx, function, depth + 1)?;
    let returns_pair = if ctx.knowledge.is_some() {
        ctx.knowledge_values(&format!("source.node.api:{name}"))
            .and_then(|v| v.get("returns_keypair"))
            .is_some_and(|v| v == "true")
    } else {
        name == "generateKeyPairSync"
    };
    if !returns_pair || !api_role(ctx, &name, "keypair") {
        return None;
    }
    let node = argument_at(node, selector_index(ctx, &name)?)?;
    let values = scalar_values(ctx, node, depth + 1)?;
    if values.len() != 1 {
        return None;
    }
    tracked_key_type(ctx, &values[0])
}
fn tracked_key<'c>(
    ctx: &'c Context<'_, '_>,
    node: Node<'_>,
    depth: usize,
) -> Option<TrackedKey<'c>> {
    if depth > MAX_DEPTH {
        ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
        return None;
    }
    let node = unwrap_expression(node);
    if node.kind() == "member_expression" {
        let property = node.child_by_field_name("property")?;
        if !key_property(ctx, ctx.source(property)) {
            return None;
        }
        return node
            .child_by_field_name("object")
            .and_then(|o| ctx.lookup(o, ctx.source(o)))
            .filter(|b| ctx.unchanged(b))
            .and_then(|b| b.value)
            .and_then(|v| generated_key(ctx, v, depth + 1));
    }
    if node.kind() != "identifier" {
        return None;
    }
    let b = ctx.lookup(node, ctx.source(node))?;
    if !ctx.unchanged(b) {
        return None;
    }
    let value = b.value.filter(|v| v.start_byte() < node.start_byte())?;
    if b.projection
        .as_deref()
        .is_some_and(|p| key_property(ctx, p))
    {
        return generated_key(ctx, value, depth + 1);
    }
    if b.projection.is_none() {
        return tracked_key(ctx, value, depth + 1);
    }
    None
}
fn signer<'a>(
    ctx: &Context<'a, '_>,
    node: Node<'a>,
    method: &str,
    depth: usize,
) -> Option<(Node<'a>, usize)> {
    if depth > MAX_DEPTH {
        ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
        return None;
    }
    let b = ctx.lookup(node, ctx.source(node))?;
    if !ctx.unchanged(b) {
        return None;
    }
    let value = unwrap_expression(b.value?);
    if value.start_byte() >= node.start_byte() {
        return None;
    }
    if value.kind() == "identifier" {
        return signer(ctx, value, method, depth + 1);
    }
    if value.kind() != "call_expression" {
        return None;
    }
    let function = value.child_by_field_name("function")?;
    let name = canonical(ctx, function, depth + 1)?;
    (signer_operation(ctx, &name) == Some(method)).then_some((value, selector_index(ctx, &name)?))
}
pub(super) fn inspect<'a>(
    ctx: &mut Context<'a, '_>,
    facts: &mut Facts,
    rules: &pqc_scan_rules::RuleSet,
) {
    let nodes = ctx.nodes.clone();
    for node in &nodes {
        let scope = ctx.scope(*node);
        match node.kind() {
            "import_statement" => {
                let source = node
                    .child_by_field_name("source")
                    .and_then(|n| literal(ctx.text, n));
                let trusted = source.is_some_and(|s| module(ctx, s));
                let jwt = source.is_some_and(|s| super::jwt::module(ctx, s));
                let first = nodes.partition_point(|n| n.start_byte() < node.start_byte());
                let last = nodes.partition_point(|n| n.start_byte() < node.end_byte());
                for n in nodes[first..last]
                    .iter()
                    .filter(|n| n.end_byte() <= node.end_byte())
                {
                    match n.kind() {
                        "import_specifier" => {
                            let Some(name) = n.child_by_field_name("name") else {
                                continue;
                            };
                            let alias = n.child_by_field_name("alias").unwrap_or(name);
                            ctx.add(
                                scope,
                                ctx.source(alias),
                                None,
                                None,
                                if jwt {
                                    Some(format!("jwt:{}", ctx.source(name)))
                                } else {
                                    trusted.then(|| format!("api:{}", ctx.source(name)))
                                },
                                alias.id(),
                            );
                        }
                        "namespace_import" => {
                            if let Some(name) = n.named_child(0) {
                                ctx.add(
                                    scope,
                                    ctx.source(name),
                                    None,
                                    None,
                                    if jwt {
                                        Some("@jsonwebtoken".into())
                                    } else {
                                        trusted.then(|| "@crypto".into())
                                    },
                                    name.id(),
                                );
                            }
                        }
                        "import_clause" => {
                            for name in children(*n)
                                .into_iter()
                                .filter(|n| n.kind() == "identifier")
                            {
                                ctx.add(
                                    scope,
                                    ctx.source(name),
                                    None,
                                    None,
                                    if jwt {
                                        Some("@jsonwebtoken".into())
                                    } else {
                                        trusted.then(|| "@crypto".into())
                                    },
                                    name.id(),
                                );
                            }
                        }
                        _ => {}
                    }
                }
            }
            "variable_declarator" => {
                let Some(pattern) = node.child_by_field_name("name") else {
                    continue;
                };
                let value = node.child_by_field_name("value");
                let scope = if node
                    .parent()
                    .is_some_and(|p| p.kind() == "variable_declaration")
                {
                    ctx.function_scope(scope)
                } else {
                    scope
                };
                for (name, projection) in pattern_names(pattern, ctx.text, 0) {
                    let projection = if pattern.kind() == "object_pattern" {
                        Some(projection.unwrap_or_else(|| name.clone()))
                    } else {
                        projection
                    };
                    ctx.add(scope, &name, value, projection, None, pattern.id());
                }
            }
            "function_declaration" | "generator_function_declaration" => {
                if let Some(name) = node.child_by_field_name("name") {
                    ctx.add(
                        ctx.parent_scope(*node),
                        ctx.source(name),
                        None,
                        None,
                        None,
                        name.id(),
                    );
                }
            }
            "function_expression" | "generator_function" | "class_declaration" => {
                if let Some(name) = node.child_by_field_name("name") {
                    ctx.add(scope, ctx.source(name), None, None, None, name.id());
                }
            }
            "formal_parameters" => {
                for (name, _) in pattern_names(*node, ctx.text, 0) {
                    ctx.add(scope, &name, None, None, None, node.id());
                }
            }
            "arrow_function" => {
                if let Some(name) = node.child_by_field_name("parameter") {
                    ctx.add(scope, ctx.source(name), None, None, None, name.id());
                }
            }
            "catch_clause" => {
                if let Some(name) = node.child_by_field_name("parameter") {
                    for (name, _) in pattern_names(name, ctx.text, 0) {
                        ctx.add(scope, &name, None, None, None, node.id());
                    }
                }
            }
            "for_in_statement" => {
                if let (Some(left), Some(right)) = (
                    node.child_by_field_name("left"),
                    node.child_by_field_name("right"),
                ) {
                    let is_of = node
                        .child_by_field_name("operator")
                        .is_some_and(|op| ctx.source(op) == "of");
                    for (name, projection) in pattern_names(left, ctx.text, 0) {
                        ctx.add(
                            scope,
                            &name,
                            is_of.then_some(right),
                            projection,
                            is_of.then(|| "@loop".into()),
                            left.id(),
                        );
                    }
                }
            }
            _ => {}
        }
    }
    for node in &nodes {
        if matches!(
            node.kind(),
            "assignment_expression" | "augmented_assignment_expression" | "update_expression"
        ) {
            if let Some(left) = node
                .child_by_field_name("left")
                .or_else(|| node.child_by_field_name("argument"))
            {
                for (name, _) in pattern_names(left, ctx.text, 0) {
                    ctx.mark_write(left, &name);
                }
                if left.kind() == "member_expression" {
                    if let Some(object) = left.child_by_field_name("object") {
                        ctx.mark_write(object, ctx.source(object));
                    }
                }
            }
        }
    }
    for (examined, node) in nodes
        .iter()
        .filter(|n| n.kind() == "call_expression")
        .enumerate()
    {
        if examined >= ctx.budget.max_match_candidates {
            facts.truncated = true;
            break;
        }
        let Some(function) = node.child_by_field_name("function") else {
            continue;
        };
        if let Some(name) = canonical(ctx, function, 0) {
            if ctx.knowledge.is_some() {
                if let Some(arguments) = node.child_by_field_name("arguments") {
                    facts.sensitive_ranges.push(arguments.byte_range());
                }
            }
            if api_role(ctx, &name, "keypair") {
                if let Some(values) = selector_index(ctx, &name)
                    .and_then(|index| argument_at(*node, index))
                    .and_then(|n| scalar_values(ctx, n, 0))
                {
                    let selected: Vec<_> = values
                        .iter()
                        .filter(|v| selected_argument(rules.get("PQC_NODE_API"), &name, v))
                        .collect();
                    if !selected.is_empty() {
                        if ctx.knowledge.is_some() {
                            let targets: std::collections::BTreeSet<_> = selected
                                .iter()
                                .filter_map(|value| {
                                    ctx.knowledge_target(&format!("source.node.type:{value}"))
                                })
                                .collect();
                            if !targets.is_empty() {
                                if let Some(value) = selector_index(ctx, &name)
                                    .and_then(|index| argument_at(*node, index))
                                    .filter(|n| literal(ctx.text, *n).is_some())
                                {
                                    for target in &targets {
                                        facts
                                            .public_algorithm_ranges
                                            .push((value.byte_range(), (*target).into()));
                                    }
                                }
                                let next = facts.hits.get("PQC_NODE_API").map_or(0, Vec::len);
                                facts.call_with_algorithm(
                                    "PQC_NODE_API",
                                    *node,
                                    "bounded_import_scope_and_literal_set",
                                    targets.first().copied(),
                                    selector_index(ctx, &name).unwrap_or(0),
                                );
                                if let Some(hit) = facts
                                    .hits
                                    .get_mut("PQC_NODE_API")
                                    .and_then(|hits| hits.get_mut(next))
                                {
                                    hit.algorithm_references =
                                        targets.into_iter().map(str::to_owned).collect();
                                }
                            }
                        } else {
                            facts.call(
                                "PQC_NODE_API",
                                *node,
                                "bounded_import_scope_and_literal_set",
                            );
                        }
                    }
                    if let [value] = values.as_slice() {
                        if let Some(key) = tracked_key_type(ctx, value) {
                            if ctx.knowledge.is_some() {
                                facts.call_with_algorithm(
                                    "TS_NODE_RSA_USAGE",
                                    *node,
                                    key.generation_reason(),
                                    Some(key.algorithm),
                                    selector_index(ctx, &name).unwrap_or(0),
                                );
                            } else {
                                facts.call("TS_NODE_RSA_USAGE", *node, key.generation_reason());
                            }
                        }
                    }
                }
            }
            if let Some(key) = selector_index(ctx, &name)
                .and_then(|index| argument_at(*node, index))
                .and_then(|n| literal(ctx.text, n))
                .filter(|_| api_role(ctx, &name, "signer_factory"))
                .and_then(|s| factory_selector(ctx, &name, s))
            {
                if ctx.knowledge.is_some() {
                    if let (Some(algorithm), Some(value)) = (
                        key.algorithm,
                        selector_index(ctx, &name).and_then(|index| argument_at(*node, index)),
                    ) {
                        facts
                            .public_algorithm_ranges
                            .push((value.byte_range(), algorithm.into()));
                    }
                    facts.call_with_algorithm(
                        "API_NODE_CRYPTO_SIGN_RSA",
                        *node,
                        key.reason(),
                        key.algorithm,
                        selector_index(ctx, &name).unwrap_or(0),
                    );
                } else {
                    facts.call("API_NODE_CRYPTO_SIGN_RSA", *node, key.reason());
                }
            }
        }
        if function.kind() != "member_expression" {
            continue;
        }
        let (Some(object), Some(property)) = (
            function.child_by_field_name("object"),
            function.child_by_field_name("property"),
        ) else {
            continue;
        };
        let method = ctx.source(property);
        let Some(operation) = receiver_operation(ctx, method) else {
            continue;
        };
        let Some((factory, factory_index)) = signer(ctx, object, operation, 0) else {
            continue;
        };
        let Some(key_index) = receiver_key_index(ctx, method) else {
            continue;
        };
        if let Some(key) = argument_at(*node, key_index).and_then(|key| tracked_key(ctx, key, 0)) {
            for id in ["TS_NODE_RSA_USAGE", "API_NODE_CRYPTO_SIGN_RSA"] {
                for (reference, index) in [(factory, factory_index), (*node, key_index)] {
                    if ctx.knowledge.is_some() {
                        facts.call_with_algorithm(
                            id,
                            reference,
                            key.usage_reason(),
                            Some(key.algorithm),
                            index,
                        );
                    } else {
                        facts.call(id, reference, key.usage_reason());
                    }
                }
            }
        }
    }
}
