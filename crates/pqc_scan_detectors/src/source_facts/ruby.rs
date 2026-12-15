//! Candidate references through bounded same-class Ruby data flow. No execution,
//! generated accessors, inheritance, external files or runtime dispatch inference.
use super::{
    context::{children, literal, Context, MAX_DEPTH},
    Facts,
};
use std::collections::HashMap;
use tree_sitter::Node;
const ID: &str = "API_RUBY_OPENSSL_CIPHER";
type Variables<'a> = HashMap<(usize, bool, usize, String), Vec<Node<'a>>>;
type Methods<'a> = HashMap<(usize, bool, String), Vec<Node<'a>>>;

fn cipher_class(ctx: &Context<'_, '_>, name: &str) -> bool {
    {
        ctx.knowledge_values(&format!(
            "source.ruby.class:{}",
            name.trim_start_matches("::")
        ))
        .is_some()
    }
}
fn shadows_namespace(ctx: &Context<'_, '_>, name: &str) -> bool {
    let root = name
        .trim_start_matches("::")
        .split("::")
        .next()
        .unwrap_or("");
    {
        ctx.knowledge_values(&format!("source.ruby.namespace:{root}"))
            .is_some()
    }
}
fn cipher_constructor(ctx: &Context<'_, '_>, node: Node<'_>) -> bool {
    let (Some(receiver), Some(method)) = (
        node.child_by_field_name("receiver"),
        node.child_by_field_name("method"),
    ) else {
        return false;
    };
    let class = ctx.source(receiver);
    if !cipher_class(ctx, class) {
        return false;
    }
    {
        ctx.knowledge_values(&format!(
            "source.ruby.constructor:{}:{}",
            class.trim_start_matches("::"),
            ctx.source(method)
        ))
        .is_some()
    }
}

fn owners(node: Node<'_>) -> (usize, usize, bool) {
    let mut parent = node.parent();
    let (mut method, mut singleton) = (0, false);
    for _ in 0..64 {
        let Some(n) = parent else { break };
        match n.kind() {
            "method" | "singleton_method" if method == 0 => {
                method = n.id();
                singleton = n.kind() == "singleton_method";
            }
            "singleton_class" => singleton = true,
            "class" | "module" => return (n.id(), method, singleton),
            _ => {}
        }
        parent = n.parent();
    }
    (0, method, singleton)
}
// Blocks can introduce locals or change self (for example instance_eval).
// Until receiver/block binding analysis is implemented, resolve only direct
// literal arguments there. Do not borrow an outer method's values or dispatch.
fn opaque_scope(node: Node<'_>) -> bool {
    let mut parent = node.parent();
    for _ in 0..64 {
        let Some(n) = parent else { break };
        match n.kind() {
            "block" | "do_block" | "lambda" | "for" => return true,
            "singleton_class"
                if n.child_by_field_name("value")
                    .is_none_or(|v| v.kind() != "self")
                    || owners(n).1 != 0 =>
            {
                return true
            }
            "class" | "module" => return false,
            _ => {}
        }
        parent = n.parent();
    }
    false
}
struct Resolver<'a, 'c, 's> {
    ctx: &'c Context<'a, 's>,
    variables: Variables<'a>,
    methods: Methods<'a>,
    constants: HashMap<(usize, String), Vec<Node<'a>>>,
    changed_constants: std::collections::HashSet<String>,
    dynamic_constants: bool,
    remaining: usize,
}
impl<'a> Resolver<'a, '_, '_> {
    fn values(&mut self, node: Node<'a>, depth: usize, out: &mut Vec<String>) {
        if depth > MAX_DEPTH || self.remaining == 0 || out.len() >= 16 {
            if depth > MAX_DEPTH {
                self.ctx.limit("source_alias_depth", MAX_DEPTH, MAX_DEPTH);
            } else if self.remaining == 0 {
                self.ctx.limit(
                    "ruby_value_candidates",
                    self.ctx.budget.max_ast_candidates,
                    self.ctx.budget.max_ast_candidates,
                );
            } else {
                self.ctx.limit("ruby_algorithm_values", 16, out.len());
            }
            return;
        }
        self.remaining -= 1;
        if let Some(value) = literal(self.ctx.text, node) {
            // Interpolated Ruby strings are not literal algorithm selections.
            let allowed = self.allowed_values(value);
            if allowed {
                out.push(value.to_owned());
            }
            return;
        }
        if opaque_scope(node) {
            return;
        }
        let (class, method, singleton) = owners(node);
        if node.kind() == "constant" {
            let name = self.ctx.source(node);
            self.class_members(depth, out, class, name);
            return;
        }
        // Class/eigenclass bodies and their instance-variable storage have
        // different receivers. Only ordinary instance-method @ivar flow is
        // modeled; class methods can still return literal candidates.
        if method == 0 || node.kind() == "instance_variable" && singleton {
            return;
        }
        let class_receiver = singleton;
        match node.kind() {
            "identifier" | "instance_variable" => {
                self.local_assignment(node, depth, out, class, method, class_receiver);
            }
            "call" => {
                // Only a zero-argument same-class method reference is modeled.
                if node
                    .child_by_field_name("arguments")
                    .is_some_and(|n| n.named_child_count() != 0)
                {
                    return;
                }
                let Some(name) = node.child_by_field_name("method") else {
                    return;
                };
                let name = self.ctx.source(name).to_string();
                let receiver = node
                    .child_by_field_name("receiver")
                    .map(|n| self.ctx.source(n));
                let dispatch = match receiver {
                    Some("self.class") if !class_receiver => true,
                    Some("self") | None => class_receiver,
                    _ => return,
                };
                self.method(class, dispatch, &name, depth, out);
            }
            "binary"
                if node
                    .child_by_field_name("operator")
                    .is_some_and(|n| matches!(self.ctx.source(n), "||" | "or")) =>
            {
                self.child_values(node, depth, out, ["left", "right"]);
            }
            "if" | "elsif" | "unless" => {
                self.child_values(node, depth, out, ["consequence", "alternative"]);
            }
            "body_statement"
            | "then"
            | "else"
            | "parenthesized_statements"
            | "return"
            | "argument_list" => {
                if let Some(n) = children(node).last() {
                    self.values(*n, depth + 1, out);
                }
            }
            _ => {}
        }
    }

    fn local_assignment(
        &mut self,
        node: Node<'a>,
        depth: usize,
        out: &mut Vec<String>,
        class: usize,
        method: usize,
        class_receiver: bool,
    ) {
        let name = self.ctx.source(node).to_string();
        let local = if node.kind() == "instance_variable" {
            0
        } else {
            method
        };
        if let Some(assignments) = self
            .variables
            .get(&(class, class_receiver, local, name.clone()))
        {
            // Reassignment is deliberately unresolved, never last-write guessing.
            if assignments.len() == 1 {
                let value = assignments[0];
                if local == 0 || value.start_byte() < node.start_byte() {
                    self.values(value, depth + 1, out);
                }
            }
        } else if node.kind() == "identifier" {
            self.method(class, class_receiver, &name, depth, out);
        }
    }

    fn allowed_values(&mut self, value: &str) -> bool {
        self.ctx
            .knowledge_values(&format!("source.recognized:{value}"))
            .is_some_and(|values| {
                values
                    .get("selector.ruby_cipher")
                    .is_some_and(|v| v == "true")
            })
    }

    fn child_values(
        &mut self,
        node: Node<'a>,
        depth: usize,
        out: &mut Vec<String>,
        fields: [&str; 2],
    ) {
        for field in fields {
            if let Some(n) = node.child_by_field_name(field) {
                self.values(n, depth + 1, out);
            }
        }
    }
    fn class_members(&mut self, depth: usize, out: &mut Vec<String>, class: usize, name: &str) {
        if class != 0 && !self.dynamic_constants && !self.changed_constants.contains(name) {
            if let Some(values) = self.constants.get(&(class, name.to_owned())) {
                if values.len() == 1 && literal(self.ctx.text, values[0]).is_some() {
                    self.values(values[0], depth + 1, out);
                }
            }
        }
    }
    fn method(
        &mut self,
        class: usize,
        singleton: bool,
        name: &str,
        depth: usize,
        out: &mut Vec<String>,
    ) {
        if let Some(methods) = self.methods.get(&(class, singleton, name.to_owned())) {
            if methods.len() == 1 {
                let method = methods[0];
                if opaque_scope(method) {
                    return;
                }
                if method
                    .child_by_field_name("parameters")
                    .is_none_or(|n| n.named_child_count() == 0)
                {
                    if let Some(body) = method.child_by_field_name("body") {
                        self.values(body, depth + 1, out);
                    }
                }
            }
        }
    }
}
pub(super) fn inspect(ctx: &Context<'_, '_>, facts: &mut Facts) {
    let mut resolver = Resolver {
        ctx,
        variables: HashMap::new(),
        methods: HashMap::new(),
        constants: HashMap::new(),
        changed_constants: std::collections::HashSet::new(),
        dynamic_constants: false,
        remaining: ctx.budget.max_ast_candidates,
    };
    let mut shadowed = false;
    for &node in &ctx.nodes {
        let (class, method, singleton) = owners(node);
        match node.kind() {
            "binary"
                if node
                    .child_by_field_name("operator")
                    .is_some_and(|n| ctx.source(n) == "<<") =>
            {
                if let Some(left) = node.child_by_field_name("left") {
                    for name in ctx
                        .source(left)
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                    {
                        if name.starts_with(char::is_uppercase) {
                            resolver.changed_constants.insert(name.to_owned());
                        }
                    }
                }
            }
            "call" => {
                if let Some(receiver) = node.child_by_field_name("receiver") {
                    if matches!(receiver.kind(), "constant" | "scope_resolution") {
                        if let Some(name) = ctx.source(receiver).rsplit("::").next() {
                            resolver.changed_constants.insert(name.to_owned());
                        }
                    }
                }
                if node.child_by_field_name("method").is_some_and(|n| {
                    matches!(
                        ctx.source(n),
                        "const_set"
                            | "remove_const"
                            | "autoload"
                            | "class_eval"
                            | "module_eval"
                            | "instance_eval"
                            | "eval"
                            | "send"
                            | "public_send"
                            | "__send__"
                    )
                }) {
                    resolver.dynamic_constants = true;
                }
            }
            "operator_assignment" | "multiple_assignment" => {
                if let Some(left) = node.child_by_field_name("left") {
                    for name in ctx
                        .source(left)
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                    {
                        if name.starts_with(char::is_uppercase) {
                            resolver.changed_constants.insert(name.to_owned());
                        }
                    }
                }
            }
            "method_parameters" => {
                // A parameter shadows a same-named method, even when its value
                // or default is dynamic. Do not treat a bare parameter as a call.
                for child in children(node) {
                    let name = parameter_name(child);
                    if let Some(name) = name {
                        let values = resolver
                            .variables
                            .entry((
                                class,
                                singleton || method == 0,
                                method,
                                ctx.source(name).to_owned(),
                            ))
                            .or_default();
                        if child.kind() == "optional_parameter" {
                            if let Some(value) = child.child_by_field_name("value") {
                                // A default is a possible reference, not the
                                // actual argument supplied by any caller.
                                values.push(value);
                            }
                        }
                    }
                }
            }
            "assignment" => {
                if let (Some(left), Some(right)) = (
                    node.child_by_field_name("left"),
                    node.child_by_field_name("right"),
                ) {
                    let name = ctx.source(left);
                    if shadows_namespace(ctx, name) {
                        shadowed = true;
                    }
                    if left.kind() == "constant" && method == 0 && !singleton {
                        resolver
                            .constants
                            .entry((class, name.to_owned()))
                            .or_default()
                            .push(if opaque_scope(node) { left } else { right });
                    } else if left.kind() == "scope_resolution" {
                        if let Some(name) = name.rsplit("::").next() {
                            resolver.changed_constants.insert(name.to_owned());
                        }
                    } else if !matches!(left.kind(), "identifier" | "instance_variable") {
                        // Ruby multiple assignment is assignment plus a
                        // left_assignment_list. Indexing may mutate the value.
                        for name in ctx
                            .source(left)
                            .split(|c: char| !c.is_alphanumeric() && c != '_')
                        {
                            if name.starts_with(char::is_uppercase) {
                                resolver.changed_constants.insert(name.to_owned());
                                if shadows_namespace(ctx, name) {
                                    shadowed = true;
                                }
                            }
                        }
                    }
                    if matches!(left.kind(), "identifier" | "instance_variable") {
                        resolver
                            .variables
                            .entry(receiver_scope(class, method, singleton, name, left))
                            .or_default()
                            // Keep opaque writes as unresolved rather than
                            // borrowing a block-local or rebound receiver value.
                            .push(if opaque_scope(node) { left } else { right });
                    }
                }
            }
            "method" | "singleton_method" => {
                if let Some(name) = node.child_by_field_name("name") {
                    let own_singleton = node.kind() == "singleton_method" || singleton;
                    if node.kind() != "singleton_method"
                        || node
                            .child_by_field_name("object")
                            .is_some_and(|n| ctx.source(n) == "self")
                    {
                        resolver
                            .methods
                            .entry((class, own_singleton, ctx.source(name).to_owned()))
                            .or_default()
                            .push(node);
                    }
                }
            }
            "class" | "module" => {
                if node.child_by_field_name("name").is_some_and(|n| {
                    let name = ctx.source(n).trim_start_matches("::");
                    cipher_class(ctx, name)
                        || ctx
                            .knowledge_values(&format!("source.ruby.namespace:{name}"))
                            .is_some()
                }) {
                    shadowed = true;
                }
            }
            _ => {}
        }
    }
    if shadowed {
        return;
    }
    // A Ruby literal String remains mutable. Do not follow its value after it
    // escapes to a local alias, container or arbitrary call. The one trusted
    // consumption modeled here is the exact OpenSSL cipher constructor.
    for &node in &ctx.nodes {
        if node.kind() != "constant" {
            continue;
        }
        let name = ctx.source(node);
        let (class, _, _) = owners(node);
        if !resolver.constants.contains_key(&(class, name.to_owned())) {
            continue;
        }
        let Some(parent) = node.parent() else {
            continue;
        };
        let definition = is_assignment_target(node, parent);
        let constructor = parent.kind() == "argument_list"
            && parent.named_child_count() == 1
            && parent
                .parent()
                .is_some_and(|call| call.kind() == "call" && cipher_constructor(ctx, call));
        if !definition && !constructor {
            resolver.changed_constants.insert(name.to_owned());
        }
    }
    for &node in &ctx.nodes {
        if node.kind() != "call" || !cipher_constructor(ctx, node) {
            continue;
        }
        let Some(args) = node.child_by_field_name("arguments") else {
            continue;
        };
        let args = children(args);
        if args.len() != 1 {
            continue;
        }
        let mut values = vec![];
        resolver.values(args[0], 0, &mut values);
        values.sort();
        values.dedup();
        // The match/native facts retain only the callee and allowlisted names.
        // Legacy surrounding snippets still use the existing privacy sanitizer.
        let end = node.child_by_field_name("method").unwrap().end_byte();
        let before = facts.hits.get(ID).map_or(0, Vec::len);
        facts.push(
            ID,
            node.start_byte(),
            end,
            "ruby_openssl_cipher_candidate_references",
        );
        record_reference(facts, values, before);
        facts.bind_context(
            ID,
            node.start_byte(),
            "source.ruby.constructor:OpenSSL::Cipher:new".into(),
            pqc_scan_core::recommendation::context::SourceKind::ApiCall,
        );
    }
}

fn is_assignment_target(node: Node<'_>, parent: Node<'_>) -> bool {
    parent.kind() == "assignment"
        && parent
            .child_by_field_name("left")
            .is_some_and(|n| n.id() == node.id())
}

fn parameter_name(child: Node<'_>) -> Option<Node<'_>> {
    if child.kind() == "identifier" {
        Some(child)
    } else {
        child.child_by_field_name("name")
    }
}

fn receiver_scope(
    class: usize,
    method: usize,
    singleton: bool,
    name: &str,
    left: Node<'_>,
) -> (usize, bool, usize, String) {
    (
        class,
        singleton || method == 0,
        if left.kind() == "instance_variable" {
            0
        } else {
            method
        },
        name.to_owned(),
    )
}

fn record_reference(facts: &mut Facts, values: Vec<String>, before: usize) {
    if let Some(hit) = facts.hits.get_mut(ID).and_then(|v| v.get_mut(before)) {
        hit.algorithm_references = values;
    }
}

/// Only literal algorithm arguments in admitted nominal API calls are references.
pub(super) fn inspect_pqc(
    ctx: &Context<'_, '_>,
    facts: &mut Facts,
    rules: &super::SourceRules<'_>,
) {
    let Some(pattern) = rules.get("PQC_RUBY_API").and_then(|r| r.compiled_pattern()) else {
        return;
    };
    // Context sorts candidate positions child-first for equal starts. Build a
    // bounded parent-first view explicitly for lexical ownership.
    let mut lexical_nodes = ctx.nodes.clone();
    lexical_nodes.sort_by_key(|node| (node.start_byte(), std::cmp::Reverse(node.end_byte())));
    let mut scopes = HashMap::new();
    let mut scope_parents = HashMap::new();
    for node in &lexical_nodes {
        let parent = if let Some(parent) = node.parent() {
            let Some(scope) = scopes.get(&parent.id()).copied() else {
                ctx.limit(
                    "ruby_namespace_owner",
                    ctx.budget.max_ast_nodes,
                    scopes.len(),
                );
                return;
            };
            scope
        } else {
            0
        };
        let scope = if matches!(node.kind(), "class" | "module") {
            scope_parents.insert(node.id(), parent);
            node.id()
        } else {
            parent
        };
        scopes.insert(node.id(), scope);
    }
    let mut shadowed = std::collections::BTreeSet::new();
    for node in &ctx.nodes {
        let target = match node.kind() {
            "assignment" | "operator_assignment" => node.child_by_field_name("left"),
            "class" | "module" => node.child_by_field_name("name"),
            "singleton_method" => node.child_by_field_name("object"),
            "singleton_class" => node.child_by_field_name("value"),
            _ => None,
        };
        // Every target subnode is already in the bounded Context node list.
        // Only constant targets bind a namespace, never index/member operands.
        let mut targets = target.into_iter().collect::<Vec<_>>();
        while let Some(target) = targets.pop() {
            match target.kind() {
                "constant" | "scope_resolution" => {
                    let path = ctx
                        .bounded_source(target)
                        .split_whitespace()
                        .collect::<String>();
                    let scope = path_scope(&scopes, node, &path);
                    shadowed.insert((scope, path.trim_start_matches("::").to_owned()));
                }
                "left_assignment_list" | "destructured_left_assignment" | "rest_assignment" => {
                    targets.extend(children(target))
                }
                _ => {}
            }
        }
    }
    let mut namespace_work = ctx.budget.max_ast_nodes;
    'calls: for &node in &ctx.nodes {
        if node.kind() != "call" {
            continue;
        }
        let (Some(receiver), Some(method), Some(args)) = (
            node.child_by_field_name("receiver"),
            node.child_by_field_name("method"),
            node.child_by_field_name("arguments"),
        ) else {
            continue;
        };
        if !matches!(receiver.kind(), "constant" | "scope_resolution") {
            continue;
        }
        let receiver = ctx
            .bounded_source(receiver)
            .split_whitespace()
            .collect::<String>();
        let key = format!(
            "source.ruby.pqc_call:{}.{}",
            receiver.trim_start_matches("::"),
            ctx.source(method)
        );
        if ctx.knowledge_values(&key).is_none() {
            continue;
        }
        // A visible namespace definition/write invalidates nominal provenance.
        // No Ruby code, constant lookup or dynamic dispatch is executed.
        let mut scope = if receiver.starts_with("::") {
            0
        } else {
            scopes[&node.id()]
        };
        loop {
            if namespace_work == 0 {
                ctx.limit(
                    "ruby_namespace_ancestors",
                    ctx.budget.max_ast_nodes,
                    ctx.budget.max_ast_nodes,
                );
                break 'calls;
            }
            namespace_work -= 1;
            let mut owner = receiver.trim_start_matches("::");
            loop {
                if shadowed.contains(&(scope, owner.to_owned())) {
                    continue 'calls;
                }
                let Some((parent, _)) = owner.rsplit_once("::") else {
                    break;
                };
                owner = parent;
            }
            if scope == 0 {
                break;
            }
            scope = scope_parents[&scope];
        }
        let Some(arg) = args.named_child(0).filter(|n| n.kind() == "string") else {
            continue;
        };
        if literal(ctx.text, arg).is_none() || !super::exact_match(pattern, ctx.source(arg)) {
            continue;
        }
        facts.push(
            "PQC_RUBY_API",
            arg.start_byte(),
            arg.end_byte(),
            "ruby_pqc_algorithm_argument_reference",
        );
    }
}

fn path_scope(scopes: &HashMap<usize, usize>, node: &Node<'_>, path: &str) -> usize {
    if path.starts_with("::") {
        0
    } else {
        node.parent()
            .and_then(|p| scopes.get(&p.id()).copied())
            .unwrap_or(0)
    }
}
