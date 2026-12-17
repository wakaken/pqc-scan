use super::{
    context::{children, literal, pattern_names, unwrap_expression, Context, MAX_DEPTH},
    Facts,
};
use tree_sitter::Node;

/// Treat require as a loader only when there are no other uses of that
/// identifier (including parameters and assignment targets) in the module.
pub(crate) fn other_require_use(node: Node<'_>, text: &str) -> bool {
    matches!(
        node.kind(),
        "identifier" | "shorthand_property_identifier_pattern"
    ) && &text[node.byte_range()] == "require"
        && node.parent().is_none_or(|p| {
            p.kind() != "call_expression" || p.child_by_field_name("function") != Some(node)
        })
}

/// A module source is not a key initializer. Check the exact field, since
/// import attributes and other arguments can contain arbitrary strings.
pub(crate) fn module_source(node: Node<'_>, text: &str, free_require: bool) -> bool {
    if node.kind() != "string" {
        return false;
    }
    let Some(parent) = node.parent() else {
        return false;
    };
    let source = match parent.kind() {
        "import_statement" | "export_statement" => {
            parent.child_by_field_name("source") == Some(node)
        }
        "arguments" if parent.named_child_count() == 1 => parent
            .parent()
            .filter(|p| p.kind() == "call_expression")
            .and_then(|p| p.child_by_field_name("function"))
            .is_some_and(|f| {
                f.kind() == "import"
                    || (free_require
                        && f.kind() == "identifier"
                        && &text[f.byte_range()] == "require")
            }),
        _ => false,
    };
    source && pqc_scan_core::crypto_graph::public_module_literal(&text[node.byte_range()])
}

fn api(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.node.api:{name}"))
            .is_some()
    }
}
fn module(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.node.module:{name}"))
            .is_some()
    }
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
    {
        let key = format!("source.node.type:{value}");
        let values = ctx.knowledge_values(&key)?;
        let legacy_tag = values.get("tracked_rsa").is_some_and(|v| v == "true");
        if !legacy_tag && values.get("tracked_key").is_none_or(|v| v != "true") {
            return None;
        }
        Some(TrackedKey {
            algorithm: ctx.knowledge_target(&key)?,
            legacy_tag,
        })
    }
}
fn key_property(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_values(&format!("source.node.key_property:{name}"))
            .is_some()
    }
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
            let matches = matches_selector(value, &namespace, &exact_namespace, key);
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
    None
}

fn matches_selector(value: &str, namespace: &str, exact_namespace: &str, key: &str) -> bool {
    key.strip_prefix(namespace)
        .is_some_and(|prefix| value.starts_with(prefix))
        || key
            .strip_prefix(exact_namespace)
            .is_some_and(|literal| value == literal)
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
// Node-owned namespaces only. A browser/global `crypto` is never assumed.
fn webcrypto_namespace(ctx: &Context<'_, '_>, node: Node<'_>, subtle: bool, depth: usize) -> bool {
    if depth > MAX_DEPTH {
        return false;
    }
    let node = unwrap_expression(node);
    let wanted = if subtle { "subtle" } else { "webcrypto" };
    if node.kind() == "member_expression" {
        let Some(object) = node.child_by_field_name("object") else {
            return false;
        };
        let Some(property) = node.child_by_field_name("property") else {
            return false;
        };
        return ctx.source(property) == wanted
            && if subtle {
                webcrypto_namespace(ctx, object, false, depth + 1)
            } else {
                namespace(ctx, object, depth + 1)
            };
    }
    if node.kind() != "identifier" {
        return false;
    }
    let Some(binding) = ctx
        .lookup(node, ctx.source(node))
        .filter(|b| ctx.unchanged(b))
    else {
        return false;
    };
    if !subtle && binding.imported.as_deref() == Some("api:webcrypto") {
        return true;
    }
    let Some(value) = binding.value.filter(|v| v.start_byte() < node.start_byte()) else {
        return false;
    };
    if let Some(projection) = binding.projection.as_deref() {
        return projection == wanted
            && if subtle {
                webcrypto_namespace(ctx, value, false, depth + 1)
            } else {
                crypto_module(ctx, value) || namespace(ctx, value, depth + 1)
            };
    }
    webcrypto_namespace(ctx, value, subtle, depth + 1)
}

fn webcrypto_member_write(ctx: &Context<'_, '_>, left: Node<'_>) -> bool {
    let mut root = left;
    for _ in 0..MAX_DEPTH {
        if !matches!(root.kind(), "member_expression" | "subscript_expression") {
            break;
        }
        let Some(object) = root.child_by_field_name("object") else {
            return true;
        };
        root = object;
    }
    matches!(root.kind(), "member_expression" | "subscript_expression")
        || left.id() != root.id()
            && (namespace(ctx, root, 0)
                || webcrypto_namespace(ctx, root, false, 0)
                || webcrypto_namespace(ctx, root, true, 0))
}

fn static_property_name<'c>(ctx: &'c Context<'_, '_>, node: Node<'_>) -> Option<&'c str> {
    // An escaped spelling can overwrite a canonical property at runtime.
    // Leave the whole object unresolved rather than treating it as another name.
    if node.kind() == "property_identifier" {
        let name = ctx.source(node);
        return (!name.is_empty()
            && name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$')))
        .then_some(name);
    }
    literal(ctx.text, node).filter(|name| name.is_ascii())
}

fn webcrypto_reference(
    ctx: &Context<'_, '_>,
    node: Node<'_>,
    mutated: bool,
) -> Option<(String, Vec<String>)> {
    if mutated {
        return None;
    }
    let function = node.child_by_field_name("function")?;
    if function.kind() != "member_expression" {
        return None;
    }
    let property = function.child_by_field_name("property")?;
    let object = function.child_by_field_name("object")?;
    if ctx.source(property) != "generateKey" || !webcrypto_namespace(ctx, object, true, 0) {
        return None;
    }
    let algorithm = argument_at(node, 0)?;
    if algorithm.kind() != "object" {
        return None;
    }
    let pairs: Vec<_> = children(algorithm);
    if pairs.iter().any(|n| n.kind() != "pair") {
        return None;
    }
    let mut keys = std::collections::BTreeSet::new();
    let mut names = Vec::new();
    for pair in &pairs {
        let key = pair.child_by_field_name("key")?;
        let key = static_property_name(ctx, key)?;
        if !keys.insert(key) {
            return None;
        }
        if key == "name" {
            names.push(pair);
        }
    }
    if names.len() != 1 {
        return None;
    }
    let name = names[0]
        .child_by_field_name("value")
        .and_then(|n| literal(ctx.text, n))?;
    let values = ctx.knowledge_values(&format!("source.node.webcrypto.algorithm:{name}"))?;
    Some((
        values.get("api")?.clone(),
        vec![values.get("source_api")?.clone()],
    ))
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
    let NodeApi::KeyPair {
        index,
        returns_pair: true,
    } = NodeApi::resolve(ctx, &name)?
    else {
        return None;
    };
    let node = argument_at(node, index)?;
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
fn signature_key<'c>(ctx: &'c Context<'_, '_>, node: Node<'_>) -> Option<TrackedKey<'c>> {
    let node = unwrap_expression(node);
    // Native Sign/Verify accept an options object containing the actual key.
    // Only an unambiguous literal is safe: spreads, accessors and duplicate
    // key properties can replace the apparent key at runtime.
    if node.kind() == "object" {
        let mut key = None;
        for property in children(node) {
            if property.kind() != "pair" {
                return None;
            }
            let name = static_property_name(ctx, property.child_by_field_name("key")?)?;
            if name == "key" {
                if key.is_some() {
                    return None;
                }
                key = property.child_by_field_name("value");
            }
        }
        return key.and_then(|key| tracked_key(ctx, key, 0));
    }
    tracked_key(ctx, node, 0)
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
    let value = ctx
        .lookup(node, ctx.source(node))
        .filter(|b| ctx.unchanged(b))
        .and_then(|b| b.value)
        .map(unwrap_expression)
        .filter(|v| v.start_byte() < node.start_byte())?;
    if value.kind() == "identifier" {
        return signer(ctx, value, method, depth + 1);
    }
    if value.kind() != "call_expression" {
        return None;
    }
    let name = value
        .child_by_field_name("function")
        .and_then(|f| canonical(ctx, f, depth + 1))?;
    let NodeApi::Signer { index, operation } = NodeApi::resolve(ctx, &name)? else {
        return None;
    };
    (operation == method).then_some((value, index))
}
enum NodeApi<'a> {
    KeyPair { index: usize, returns_pair: bool },
    Signer { index: usize, operation: &'a str },
}

impl<'a> NodeApi<'a> {
    fn resolve(ctx: &'a Context<'_, '_>, name: &str) -> Option<Self> {
        let values = ctx.knowledge_values(&format!("source.node.api:{name}"))?;
        let index = values.get("selector_index")?.parse().ok()?;
        match values.get("role")?.as_str() {
            "keypair" => Some(Self::KeyPair {
                index,
                returns_pair: values.get("returns_keypair")? == "true",
            }),
            "signer_factory" => Some(Self::Signer {
                index,
                operation: values.get("operation")?,
            }),
            _ => None,
        }
    }
}

// One canonical call selects one argument. The same index governs the
// reported span, the public selector and the source binding.
struct SelectedCall<'a, 's> {
    node: Node<'a>,
    selector: Node<'a>,
    index: usize,
    name: &'s str,
}
impl SelectedCall<'_, '_> {
    fn record<'target>(
        &self,
        facts: &mut Facts,
        id: &'static str,
        reason: &'static str,
        algorithm: Option<&str>,
        public: impl IntoIterator<Item = &'target str>,
    ) {
        facts.public_algorithm_ranges.extend(
            public
                .into_iter()
                .map(|name| (self.selector.byte_range(), name.to_owned())),
        );
        facts.call_with_algorithm(id, self.node, reason, algorithm, self.index);
        facts.bind_context(
            id,
            self.node.start_byte(),
            format!("source.node.api:{}", self.name),
            pqc_scan_core::recommendation::context::SourceKind::ApiCall,
        );
    }
    fn key_pair(&self, ctx: &Context<'_, '_>, facts: &mut Facts, rules: &super::SourceRules<'_>) {
        let Some(values) = scalar_values(ctx, self.selector, 0) else {
            return;
        };
        let rule = rules.get("PQC_NODE_API");
        let targets: std::collections::BTreeSet<_> = values
            .iter()
            .filter(|value| selected_argument(rule, self.name, value))
            .filter_map(|value| ctx.knowledge_target(&format!("source.node.type:{value}")))
            .collect();
        if let Some(first) = targets.first() {
            let public = literal(ctx.text, self.selector)
                .map(|_| targets.iter().copied())
                .into_iter()
                .flatten();
            let next = facts.hits.get("PQC_NODE_API").map_or(0, Vec::len);
            self.record(
                facts,
                "PQC_NODE_API",
                "bounded_import_scope_and_literal_set",
                Some(first),
                public,
            );
            if let Some(hit) = facts
                .hits
                .get_mut("PQC_NODE_API")
                .and_then(|hits| hits.get_mut(next))
            {
                hit.algorithm_references = targets.into_iter().map(str::to_owned).collect();
            }
        }
        if let [value] = values.as_slice() {
            if let Some(key) = tracked_key_type(ctx, value) {
                self.record(
                    facts,
                    "TS_NODE_RSA_USAGE",
                    key.generation_reason(),
                    Some(key.algorithm),
                    None,
                );
            }
        }
    }
    fn signer_factory(&self, ctx: &Context<'_, '_>, facts: &mut Facts) {
        let Some(key) = literal(ctx.text, self.selector)
            .and_then(|value| factory_selector(ctx, self.name, value))
        else {
            return;
        };
        self.record(
            facts,
            "API_NODE_CRYPTO_SIGN_RSA",
            key.reason(),
            key.algorithm,
            key.algorithm,
        );
    }
}

fn inspect_api(
    ctx: &Context<'_, '_>,
    facts: &mut Facts,
    rules: &super::SourceRules<'_>,
    node: Node<'_>,
    name: &str,
) {
    if let Some(arguments) = node.child_by_field_name("arguments") {
        facts.sensitive_ranges.push(arguments.byte_range());
    }
    let Some(api) = NodeApi::resolve(ctx, name) else {
        return;
    };
    let index = match api {
        NodeApi::KeyPair { index, .. } | NodeApi::Signer { index, .. } => index,
    };
    let Some(selector) = argument_at(node, index) else {
        return;
    };
    let call = SelectedCall {
        node,
        selector,
        index,
        name,
    };
    match api {
        NodeApi::KeyPair { .. } => call.key_pair(ctx, facts, rules),
        NodeApi::Signer { .. } => call.signer_factory(ctx, facts),
    }
}

fn inspect_receiver<'a>(
    ctx: &Context<'a, '_>,
    facts: &mut Facts,
    node: Node<'a>,
    function: Node<'a>,
) {
    let (Some(object), Some(property)) = (
        function.child_by_field_name("object"),
        function.child_by_field_name("property"),
    ) else {
        return;
    };
    let method = ctx.source(property);
    let receiver = format!("source.node.receiver:{method}");
    let Some(values) = ctx.knowledge_values(&receiver) else {
        return;
    };
    let Some((factory, factory_index)) = values
        .get("operation")
        .and_then(|operation| signer(ctx, object, operation, 0))
    else {
        return;
    };
    let Some(key_index) = values.get("key_index").map_or(Some(0), |v| v.parse().ok()) else {
        return;
    };
    let Some(key) = argument_at(node, key_index).and_then(|key| signature_key(ctx, key)) else {
        return;
    };
    let origin = factory
        .child_by_field_name("function")
        .and_then(|f| canonical(ctx, f, 0))
        .map(|name| format!("source.node.api:{name}"));
    for id in ["TS_NODE_RSA_USAGE", "API_NODE_CRYPTO_SIGN_RSA"] {
        for (reference, index, binding) in [
            (factory, factory_index, origin.as_ref()),
            (node, key_index, Some(&receiver)),
        ] {
            facts.call_with_algorithm(
                id,
                reference,
                key.usage_reason(),
                Some(key.algorithm),
                index,
            );
            if let Some(binding) = binding {
                facts.bind_context(
                    id,
                    reference.start_byte(),
                    binding.clone(),
                    pqc_scan_core::recommendation::context::SourceKind::ApiCall,
                );
            }
        }
    }
}

pub(super) fn inspect<'a>(
    ctx: &mut Context<'a, '_>,
    facts: &mut Facts,
    rules: &super::SourceRules<'_>,
) {
    let nodes = ctx.nodes.clone();
    bind_declarations(ctx, &nodes);
    let webcrypto_mutated = mark_writes(ctx, &nodes);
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
        if let Some((api, algorithms)) = webcrypto_reference(ctx, *node, webcrypto_mutated) {
            facts
                .reference_contexts
                .push((node.start_byte(), node.end_byte(), api, algorithms));
        }

        if let Some(name) = canonical(ctx, function, 0) {
            inspect_api(ctx, facts, rules, *node, &name);
        }
        if function.kind() == "member_expression" {
            inspect_receiver(ctx, facts, *node, function);
        }
    }
}

pub(super) fn mark_writes<'a>(ctx: &mut Context<'a, '_>, nodes: &[Node<'a>]) -> bool {
    let mut webcrypto_mutated = false;
    for node in nodes {
        let left = match node.kind() {
            "unary_expression" if ctx.source(*node).trim_start().starts_with("delete ") => {
                webcrypto_mutated |= node
                    .child_by_field_name("argument")
                    .is_some_and(|left| webcrypto_member_write(ctx, left));
                continue;
            }
            "assignment_expression" | "augmented_assignment_expression" | "update_expression" => {
                node.child_by_field_name("left")
                    .or_else(|| node.child_by_field_name("argument"))
            }
            _ => continue,
        };
        let Some(left) = left else {
            continue;
        };
        webcrypto_mutated |= webcrypto_member_write(ctx, left);
        for (name, _) in pattern_names(left, ctx.text, 0) {
            ctx.mark_write(left, &name);
        }
        if let ("member_expression", Some(object)) =
            (left.kind(), left.child_by_field_name("object"))
        {
            ctx.mark_write(object, ctx.source(object));
        }
    }
    webcrypto_mutated
}
pub(super) fn bind_declarations<'a>(ctx: &mut Context<'a, '_>, nodes: &[Node<'a>]) {
    for node in nodes {
        let scope = ctx.scope(*node);
        match node.kind() {
            "import_statement" => bind_import(ctx, nodes, *node, scope),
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
            "function_declaration"
            | "generator_function_declaration"
            | "function_expression"
            | "generator_function"
            | "class_declaration"
            | "arrow_function" => {
                let field = if node.kind() == "arrow_function" {
                    "parameter"
                } else {
                    "name"
                };
                if let Some(name) = node.child_by_field_name(field) {
                    let scope = if matches!(
                        node.kind(),
                        "function_declaration" | "generator_function_declaration"
                    ) {
                        ctx.parent_scope(*node)
                    } else {
                        scope
                    };
                    ctx.add(scope, ctx.source(name), None, None, None, name.id());
                }
            }
            "formal_parameters" => {
                for (name, _) in pattern_names(*node, ctx.text, 0) {
                    ctx.add(scope, &name, None, None, None, node.id());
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
}

fn bind_import<'a>(ctx: &mut Context<'a, '_>, nodes: &[Node<'a>], node: Node<'a>, scope: usize) {
    let source = node
        .child_by_field_name("source")
        .and_then(|n| literal(ctx.text, n));
    let trusted = source.is_some_and(|s| module(ctx, s));
    let jwt = source.is_some_and(|s| super::jwt::module(ctx, s));
    let namespace = if jwt {
        Some("@jsonwebtoken")
    } else {
        trusted.then_some("@crypto")
    };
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
                let imported = if jwt {
                    Some(format!("jwt:{}", ctx.source(name)))
                } else {
                    trusted.then(|| format!("api:{}", ctx.source(name)))
                };
                ctx.add(scope, ctx.source(alias), None, None, imported, alias.id());
            }
            "namespace_import" => {
                if let Some(name) = n.named_child(0) {
                    ctx.add(
                        scope,
                        ctx.source(name),
                        None,
                        None,
                        namespace.map(str::to_owned),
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
                        namespace.map(str::to_owned),
                        name.id(),
                    );
                }
            }
            _ => {}
        }
    }
}
