mod crypto;
use super::super::{
    context::{children, literal, Context},
    cross_file, javascript, jwt,
};
use super::*;
use crypto::{direct_webcrypto_uses, node_assignment};
use tree_sitter::{Node, Parser};

pub(super) struct Positions<'a> {
    path: &'a str,
    offsets: Option<Vec<(usize, usize)>>,
    text: &'a str,
}
struct Bindings<'a> {
    pos: Positions<'a>,
    imports: BTreeMap<String, (String, String, usize)>,
    import_sites: BTreeMap<usize, Site>,
    functions: BTreeMap<usize, Point>,
    jwt_changed: bool,
    webcrypto_uncertain: bool,
    escaped_node: BTreeSet<usize>,
    node_assignment: Option<(usize, Site)>,
    require_uncertain: bool,
}

impl Positions<'_> {
    pub(super) fn site(&self, n: Node<'_>, skip: usize) -> Site {
        let pos = n.start_position();
        let offset = n.start_byte() + skip;
        let byte_start = match &self.offsets {
            None => Some(offset),
            Some(map) => map
                .binary_search_by_key(&offset, |pair| pair.0)
                .ok()
                .map(|i| map[i].1),
        };
        Site {
            path: self.path.into(),
            line: pos.row + 1,
            column: self.text[n.start_byte() - pos.column..offset]
                .chars()
                .count()
                + 1,
            byte_start,
        }
    }
    pub(super) fn declaration(&self, kind: Kind, name: Node<'_>, ctx: &Context<'_, '_>) -> Point {
        let text = ctx.source(name);
        let label = if text.len() <= 64
            && text
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_$".contains(&c))
            && !pqc_scan_core::privacy::is_sensitive_name(text)
        {
            text
        } else {
            "…"
        };
        Point {
            kind,
            label: label.into(),
            site: Some(self.site(name, 0)),
        }
    }
}
fn token(n: Node<'_>, kind: &str) -> bool {
    let mut cursor = n.walk();
    let found = n
        .children(&mut cursor)
        .any(|c| !c.is_named() && c.kind() == kind);
    found
}

// No syntax-based redaction was possible. Keep the include fact alone.
fn include_only(reason: Reason, text: &str, header_guard: Option<String>) -> Module {
    let mut module = Module {
        forwards_evp: true,
        header_guard,
        declaration_gap: Some(reason),
        ..Module::default()
    };
    module.masks.push(0..text.len());
    module
}

// Decode escapes only to veto an apparent binding. Never establish a new
// target from an alternate spelling. Tree-sitter has checked the token syntax.
fn identifier_name(mut raw: &str) -> Option<String> {
    let mut name = String::new();
    while let Some((prefix, escape)) = raw.split_once("\\u") {
        name.push_str(prefix);
        let (hex, rest) = if let Some(braced) = escape.strip_prefix('{') {
            braced.split_once('}')?
        } else {
            escape.split_at_checked(4)?
        };
        name.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?)?);
        raw = rest;
    }
    name.push_str(raw);
    Some(name)
}

pub(super) fn module(path: &str, file: &ScannableFile, rules: &RuleSet) -> Result<Module, Reason> {
    if file.bytes.len() > 64 * 1024 {
        return Err(Reason::Limit);
    }
    let text = file.text.as_deref().ok_or(Reason::Unavailable)?;
    let (lang, name) = crate::tree_sitter_detector::resolve_language(&file.path, text)
        .ok_or(Reason::Unsupported)?;
    let mut parser = Parser::new();
    parser
        .set_language(&lang)
        .map_err(|_| Reason::Unsupported)?;
    let tree = parser.parse(text, None).ok_or(Reason::Unavailable)?;
    let mut remaining = 100_000;
    let tree = if name == "cpp" && tree.root_node().has_error() {
        remaining = 100_000usize
            .checked_sub(tree.root_node().descendant_count())
            .ok_or(Reason::Limit)?;
        match c_syntax::namespace_tree(&mut parser, text, remaining) {
            Ok(tree) => tree,
            Err(Reason::Unsupported)
                if !text.contains("_NAMESPACE_BEGIN") && !text.contains("_NAMESPACE_END") =>
            {
                // No replacement parse for ordinary C++ files.
                remaining = 100_000;
                tree
            }
            Err(reason) => return Err(reason),
        }
    } else {
        tree
    };
    let root = tree.root_node();
    let header = matches!(name, "c" | "cpp") && c_syntax::header(path);
    if header && root.descendant_count() > remaining {
        return Err(Reason::Limit);
    }
    let header_guard = header
        .then(|| c_syntax::guard(root, text))
        .flatten()
        .map(|(_, d)| {
            text[d.byte_range()]
                .trim()
                .trim_start_matches("#define ")
                .trim()
                .to_owned()
        });
    let forwards_evp = header && c_syntax::forwards_evp(root, text);
    let damaged = root.has_error() && !header && matches!(name, "c" | "cpp");
    if root.has_error() && !damaged {
        if forwards_evp {
            return Ok(include_only(Reason::Unsupported, text, header_guard));
        }
        return Err(Reason::Unsupported);
    }
    let budget = crate::DetectorBudget {
        max_ast_nodes: remaining,
        ..Default::default()
    };
    let mut ctx = Context::new(root, text, name, budget);
    ctx.knowledge = rules
        .shared_knowledge()
        .cloned()
        .or_else(|| Some(pqc_scan_knowledge::bundled_shared()));
    if ctx.truncated.get() {
        return Err(Reason::Limit);
    }
    let pos = Positions {
        path,
        text,
        offsets: file.decoded_source_offsets(),
    };
    if !matches!(name, "javascript" | "typescript") {
        let mut module = match languages::module(&ctx, &pos, path) {
            Ok(module) => module,
            Err(reason @ (Reason::Unsupported | Reason::Ambiguous)) if forwards_evp => {
                return Ok(include_only(reason, text, header_guard))
            }
            Err(reason) => return Err(reason),
        };
        if damaged {
            // No excerpts, exports, settings or review hints from an incomplete tree.
            module.masks.clear();
            module.masks.push(0..text.len());
            return Ok(module);
        }
        module.forwards_evp = forwards_evp;
        module.header_guard = header_guard;
        if header {
            module.evp_next = c_syntax::forwarded_header(root, text);
        }
        collect_review_sites(&mut module, &ctx, &pos);
        return Ok(module);
    }
    let nodes = ctx.nodes.clone();
    javascript::bind_declarations(&mut ctx, &nodes);
    // Defaulted shorthand patterns can shadow an outer function or import.
    // Keep this extra conservative binding local to graph extraction.
    for node in &nodes {
        // The name of a class expression shadows an import only inside
        // that class. TypeScript parses the name as a type_identifier.
        if node.kind() == "class" {
            if let (Some(name), Some(body)) = (
                node.child_by_field_name("name"),
                node.child_by_field_name("body"),
            ) {
                ctx.add(
                    ctx.scope(body),
                    ctx.source(name),
                    None,
                    None,
                    None,
                    name.id(),
                );
            }
        }
        if node.kind() == "object_assignment_pattern" {
            if let Some(left) = node.child_by_field_name("left") {
                ctx.add(
                    ctx.scope(*node),
                    ctx.source(left),
                    None,
                    None,
                    None,
                    left.id(),
                );
            }
        }
    }
    if ctx.ambiguous_module_bindings() {
        return Err(Reason::Ambiguous);
    }
    javascript::mark_writes(&mut ctx, &nodes);
    let mut namespace_changed = jwt::namespace_changes(&ctx, true);
    for &n in &nodes {
        if !matches!(
            n.kind(),
            "identifier"
                | "shorthand_property_identifier"
                | "shorthand_property_identifier_pattern"
                | "type_identifier"
        ) || !ctx.source(n).contains("\\u")
        {
            continue;
        }
        let name = identifier_name(ctx.source(n)).ok_or(Reason::Unsupported)?;
        // An escaped options variable or parameter cannot invalidate an
        // unrelated import. Propagate only a possible namespace alias.
        for spelling in [ctx.source(n), name.as_str()] {
            if ctx.lookup(n, spelling).is_some_and(|b| {
                b.imported.as_deref() == Some("@jsonwebtoken")
                    || (b.projection.is_none()
                        && b.value
                            .is_some_and(|v| jwt::namespace_origin(&ctx, v, 0, false)))
            }) {
                namespace_changed = true;
            }
            ctx.mark_write(n, spelling);
        }
    }
    let mut b = Bindings {
        imports: cross_file::imports(&nodes, text),
        import_sites: BTreeMap::new(),
        functions: BTreeMap::new(),
        jwt_changed: namespace_changed,
        webcrypto_uncertain: text.contains("\\u") || !direct_webcrypto_uses(&ctx),
        node_assignment: node_assignment(&ctx, &pos),
        escaped_node: crypto::node_escapes(&ctx),
        pos,

        // Only accept a free loader name used exclusively for direct calls.
        require_uncertain: nodes
            .iter()
            .any(|&n| javascript::other_require_use(n, text)),
    };
    let mut m = Module {
        jwt_changed: namespace_changed,
        ..Module::default()
    };
    for &node in &nodes {
        let source = match node.kind() {
            "import_statement" | "export_statement" if !token(node, "type") => {
                node.child_by_field_name("source")
            }
            "call_expression"
                if node.child_by_field_name("function").is_some_and(|n| {
                    ctx.source(n) == "require" && ctx.lookup(n, "require").is_none()
                }) =>
            {
                node.child_by_field_name("arguments")
                    .and_then(|args| args.named_child(0))
            }
            _ => None,
        };
        let source = source.and_then(|n| literal(text, n));
        if let Some(source) = source.filter(|s| s.starts_with("./") || s.starts_with("../")) {
            if source.len() > MAX_PATH || m.js_dependencies.len() >= MAX_FACTS {
                return Err(Reason::Limit);
            }
            m.js_dependencies.insert(source.to_owned());
        }
    }
    for top in children(root) {
        if top.kind() == "import_statement" {
            if token(top, "type") {
                continue;
            }
            let start = nodes.partition_point(|n| n.start_byte() < top.start_byte());
            for node in nodes[start..]
                .iter()
                .take_while(|n| n.start_byte() < top.end_byte())
            {
                if node.kind() == "identifier"
                    && !node
                        .parent()
                        .is_some_and(|p| p.kind() == "import_specifier" && token(p, "type"))
                {
                    b.import_sites.insert(node.id(), b.pos.site(top, 0));
                }
            }
            if b.import_sites.len() > MAX_FACTS {
                return Err(Reason::Limit);
            }
            continue;
        }
        let exported = top.kind() == "export_statement";
        let decl = top.child_by_field_name("declaration").unwrap_or(top);
        if decl.kind() == "function_declaration" {
            let Some(id) = decl.child_by_field_name("name") else {
                continue;
            };
            let point = b.pos.declaration(Kind::Function, id, &ctx);
            if ctx
                .lookup(id, ctx.source(id))
                .is_some_and(|binding| ctx.unchanged(binding) && binding.id == id.id())
            {
                b.functions.insert(id.id(), point.clone());
                if exported && !token(top, "default") {
                    export(&mut m, ctx.source(id), Export::Function(point));
                }
            }
        } else if exported
            && decl.kind() == "lexical_declaration"
            && decl.child(0).is_some_and(|k| k.kind() == "const")
        {
            for var in children(decl) {
                let (Some(id), Some(val)) = (
                    var.child_by_field_name("name"),
                    var.child_by_field_name("value"),
                ) else {
                    continue;
                };
                if id.kind() != "identifier"
                    || !ctx
                        .lookup(id, ctx.source(id))
                        .is_some_and(|binding| binding.id == id.id() && ctx.unchanged(binding))
                {
                    continue;
                }
                if let Some((name, at)) = b.value(&ctx, val) {
                    let point = b.pos.declaration(Kind::Setting, id, &ctx);
                    export(&mut m, ctx.source(id), Export::Constant(point, name, at));
                }
            }
        }
        if m.exports.len() + b.functions.len() > MAX_FACTS {
            return Err(Reason::Limit);
        }
    }
    for &call in nodes.iter().filter(|n| n.kind() == "call_expression") {
        let at = b.pos.site(call, 0);
        match b.call(&ctx, call) {
            Ok(Some(target)) => match b.owner(&ctx, call) {
                Some(owner) => m.record_call(Call {
                    owner,
                    at,
                    target,
                    java_arity: None,
                }),
                None => m.record_stop(at, Reason::Unsupported),
            },
            Err(reason) => m.record_stop(at, reason),
            Ok(None) => {}
        }
    }
    // A use declaration identifies a line, not a column. A second
    // declaration may have no edges at all, or stop on a later line.
    let mut declarations = BTreeMap::new();
    let mut collisions = BTreeMap::new();
    for &n in &nodes {
        if matches!(
            n.kind(),
            "function_declaration"
                | "function_expression"
                | "arrow_function"
                | "method_definition"
                | "generator_function"
                | "generator_function_declaration"
        ) {
            let name = n
                .child_by_field_name("name")
                .or_else(|| {
                    n.parent()
                        .filter(|p| p.kind() == "variable_declarator")?
                        .child_by_field_name("name")
                })
                .unwrap_or(n);
            let line = name.start_position().row + 1;
            if declarations.insert(line, name).is_some() {
                collisions.insert(line, name);
            }
        }
    }
    let mut relevant = BTreeSet::new();
    for call in &m.calls {
        relevant.insert(call.at.line);
        if let Some(owner) = &call.owner.site {
            relevant.insert(owner.line);
            if let Some(&name) = declarations.get(&call.at.line) {
                if *owner != b.pos.site(name, 0) {
                    collisions.insert(call.at.line, name);
                }
            }
        }
    }
    for line in relevant {
        if let Some(&name) = collisions.get(&line) {
            m.record_stop(b.pos.site(name, 0), Reason::Ambiguous);
        }
    }
    if ctx.truncated.get() {
        return Err(Reason::Limit);
    }
    collect_review_sites(&mut m, &ctx, &b.pos);
    // Graph callers may have no finding. Omit arbitrary literals and comments
    // even there, in addition to the pipeline's full-snapshot masking.
    let free_require = !b.require_uncertain && !text.contains("\\u");
    for node in nodes {
        let mask = match node.kind() {
            "comment" | "hash_bang_line" | "regex" | "number" | "template_string" | "jsx_text" => {
                true
            }
            "string" => {
                !(pqc_scan_core::crypto_graph::public_literal(ctx.source(node))
                    || javascript::module_source(node, text, free_require))
            }
            _ => false,
        };
        if mask {
            m.masks.push(node.byte_range());
        }
    }
    Ok(m)
}
// Only explicit public scheme tokens in a small set of AST roles. Never
// extrapolate a binding from a method name, string occurrence or switch.
// A setter and a signature factory in one method are useful to compare.
// Never infer a value transfer or cross a lambda or nested class boundary.
fn enclosing_method(call: Node<'_>) -> Option<usize> {
    let owner = std::iter::successors(call.parent(), Node::parent)
        .take(64)
        .find(|p| {
            matches!(
                p.kind(),
                "method_declaration"
                    | "lambda_expression"
                    | "class_body"
                    | "constructor_declaration"
            )
        })?;
    (owner.kind() == "method_declaration").then(|| owner.id())
}

fn signature_sites(
    module: &Module,
    ctx: &Context<'_, '_>,
    pos: &Positions<'_>,
) -> BTreeMap<usize, Option<Site>> {
    let mut signatures = BTreeMap::new();
    if ctx.language != "java" || module.overflow.is_some() {
        return signatures;
    }
    let calls: BTreeSet<_> = module
        .calls
        .iter()
        .filter(|c| {
            matches!(
                c.target,
                Target::Api {
                    method: "Signature.getInstance",
                    ..
                }
            )
        })
        .map(|c| &c.at)
        .collect();
    if calls.is_empty() {
        return signatures;
    }
    for &n in &ctx.nodes {
        if n.kind() != "method_invocation"
            || n.child_by_field_name("name")
                .is_none_or(|v| ctx.source(v) != "getInstance")
            || n.child_by_field_name("object")
                .is_none_or(|v| ctx.source(v) != "Signature")
        {
            continue;
        }
        let at = pos.site(n, 0);
        if calls.contains(&at) {
            if let Some(owner) = enclosing_method(n) {
                signatures
                    .entry(owner)
                    .and_modify(|v| *v = None)
                    .or_insert(Some(at));
            }
        }
    }
    signatures
}

fn collect_review_sites(module: &mut Module, ctx: &Context<'_, '_>, pos: &Positions<'_>) {
    if !matches!(ctx.language, "java" | "php" | "typescript" | "javascript") {
        return;
    }
    let signatures = signature_sites(module, ctx, pos);
    let remaining = MAX_FACTS.saturating_sub(module.calls.len() + module.stops.len());
    for &node in &ctx.nodes {
        let Some(value) = literal(ctx.text, node) else {
            continue;
        };
        if !pqc_scan_core::crypto_graph::review_scheme(value) {
            continue;
        }
        let Some(parent) = node.parent() else {
            continue;
        };
        let eligible = match (ctx.language, parent.kind()) {
            ("java", "switch_label") => true,
            ("java", "argument_list") => parent.parent().is_some_and(|call| {
                if call.kind() != "method_invocation" {
                    return false;
                }
                let Some(method) = call.child_by_field_name("name") else {
                    return false;
                };
                let slot = match ctx.source(method) {
                    "setAlgorithm" => {
                        if module.comparisons.len() < MAX_FACTS
                            && children(parent).as_slice() == [node]
                        {
                            if let Some(Some(api)) =
                                enclosing_method(call).and_then(|id| signatures.get(&id))
                            {
                                module.comparisons.push((
                                    value.to_owned(),
                                    pos.site(node, 1),
                                    api.clone(),
                                ));
                            }
                        }
                        return false;
                    }
                    "decodePublicKey" | "decodePrivateKey" => 1,
                    "getKeyPairGen" | "getKeyFactory" | "getSignature" | "getKeyAgreement" => 0,
                    _ => return false,
                };
                let mut cursor = parent.walk();
                let argument = parent
                    .named_children(&mut cursor)
                    .filter(|n| !n.is_extra())
                    .nth(slot);
                argument == Some(node)
            }),
            ("typescript" | "javascript", "switch_case") => {
                parent.child_by_field_name("value") == Some(node)
            }
            ("typescript" | "javascript", "pair") => {
                parent.child_by_field_name("value") == Some(node)
                    && parent
                        .child_by_field_name("key")
                        .is_some_and(|key| matches!(ctx.source(key), "name" | "alg" | "algorithm"))
                    && parent
                        .parent()
                        .and_then(|o| o.parent())
                        .is_some_and(|pair| {
                            pair.kind() == "pair"
                                && pair
                                    .child_by_field_name("key")
                                    .is_some_and(|k| ctx.source(k) == "subtle")
                        })
            }
            ("php", "array_element_initializer") => {
                parent.named_child(0) == Some(node)
                    && parent
                        .named_child(1)
                        .is_some_and(|v| v.kind() == "array_creation_expression")
                    && parent
                        .parent()
                        .and_then(|p| p.parent())
                        .is_some_and(|decl| {
                            decl.kind() == "property_element"
                                && decl
                                    .child_by_field_name("name")
                                    .is_some_and(|n| ctx.source(n) == "$supported_algs")
                        })
            }
            _ => false,
        };
        if eligible {
            if module.review.len() >= remaining {
                module.review_limited = true;
                break;
            }
            module.review.push((value.to_owned(), pos.site(node, 1)));
        }
    }
}

pub(super) fn export(m: &mut Module, name: &str, item: Export) {
    m.exports
        .entry(name.to_owned())
        .and_modify(|v| *v = Export::Duplicate)
        .or_insert(item);
}

impl Bindings<'_> {
    fn owner(&self, ctx: &Context<'_, '_>, call: Node<'_>) -> Option<Point> {
        for node in std::iter::successors(call.parent(), Node::parent).take(64) {
            match node.kind() {
                "function_declaration" => {
                    let id = node.child_by_field_name("name")?;
                    // A nested declaration may own a call to an established
                    // binding. Never publish it as a module-level target.
                    if node.parent()?.kind() == "statement_block" {
                        return Some(self.pos.declaration(Kind::Function, id, ctx));
                    }
                    return self.functions.get(&id.id()).cloned();
                }
                "method_definition" | "arrow_function" | "function_expression" => {
                    // Never attribute a callback's body to its enclosing method.
                    let name = node.child_by_field_name("name").or_else(|| {
                        let var = node.parent()?;
                        if var.kind() != "variable_declarator" {
                            return None;
                        }
                        var.child_by_field_name("name")
                    });
                    if let Some(id) =
                        name.filter(|n| matches!(n.kind(), "identifier" | "property_identifier"))
                    {
                        return Some(self.pos.declaration(Kind::Function, id, ctx));
                    }
                    return Some(Point {
                        kind: Kind::Function,
                        label: "…".into(),
                        site: Some(self.pos.site(node, 0)),
                    });
                }
                "generator_function" | "generator_function_declaration" => return None,
                "program" => {
                    return Some(Point {
                        kind: Kind::Function,
                        label: "<module>".into(),
                        site: Some(self.pos.site(call, 0)),
                    })
                }
                _ => {}
            }
        }
        None
    }
    fn reference(&self, ctx: &Context<'_, '_>, node: Node<'_>) -> Option<Reference> {
        if !matches!(node.kind(), "identifier" | "shorthand_property_identifier") {
            return None;
        }
        let (source, name, id) = self.imports.get(ctx.source(node))?;
        let binding = ctx.lookup(node, ctx.source(node))?;
        if binding.id != *id
            || !ctx.unchanged(binding)
            || source.len() > MAX_PATH
            || name.len() > 128
        {
            return None;
        }
        Some(Reference {
            source: source.clone(),
            name: name.clone(),
            import: self.import_sites.get(id)?.clone(),
        })
    }
    fn value(&self, ctx: &Context<'_, '_>, n: Node<'_>) -> Option<(String, Site)> {
        let v = literal(ctx.text, n)?;
        // The migration KB need not classify a literal HMAC choice as a finding.
        // Keep these explicit JWS labels local to the dependency view.
        if v.len() > 64
            || !(jwt::known_algorithm(ctx, v) || matches!(v, "HS256" | "HS384" | "HS512"))
        {
            return None;
        }
        let pos = self.pos.site(n, 1);
        Some((v.into(), pos))
    }
    fn local_const<'a>(
        &self,
        ctx: &Context<'a, '_>,
        reference: Node<'a>,
    ) -> Option<(Point, Node<'a>)> {
        if !matches!(
            reference.kind(),
            "identifier" | "shorthand_property_identifier"
        ) {
            return None;
        }
        let binding = ctx.lookup(reference, ctx.source(reference))?;
        let value = binding.value?;
        let var = value.parent()?;
        let id = var.child_by_field_name("name")?;
        let decl = var.parent()?;
        if !ctx.unchanged(binding)
            || id.id() != binding.id
            || id.kind() != "identifier"
            || value.end_byte() > reference.start_byte()
            || decl.kind() != "lexical_declaration"
            || decl.child(0)?.kind() != "const"
        {
            return None;
        }
        // Objects are mutable even through a const binding. Accept only a
        // private object used once, directly as the options argument.
        if value.kind() == "object"
            && (decl.parent()?.kind() == "export_statement"
                || ctx.nodes.iter().any(|n| {
                    matches!(n.kind(), "identifier" | "shorthand_property_identifier")
                        && n.id() != id.id()
                        && n.id() != reference.id()
                        && ctx.source(*n) == ctx.source(id)
                        && ctx
                            .lookup(*n, ctx.source(id))
                            .is_some_and(|b| b.id == id.id())
                }))
        {
            return None;
        }
        Some((self.pos.declaration(Kind::Setting, id, ctx), value))
    }

    fn scheme<'a>(&self, ctx: &Context<'a, '_>, call: Node<'a>, sign: bool) -> Option<Scheme> {
        let args = children(call.child_by_field_name("arguments")?);
        if !matches!(args.len(), 3 | 4) || args.iter().any(|a| a.kind() == "spread_element") {
            return None;
        }
        let local = self.local_const(ctx, args[2]);
        let opts = local.as_ref().map_or(args[2], |(_, value)| *value);
        if sign {
            let field = jwt::option_field(ctx, "algorithm")?;
            let alg = option(ctx, opts, field)??;
            let literal = self.value(ctx, alg);
            if let Some(header) = option(ctx, opts, jwt::option_field(ctx, "header")?)? {
                let explicit = option(ctx, header, jwt::option_field(ctx, "header_algorithm")?)??;
                if self.value(ctx, explicit)?.0 != literal.as_ref()?.0 {
                    return None;
                }
            }
            if let Some((name, at)) = literal {
                if let Some((setting, _)) = local {
                    return Some(Scheme::Local(Box::new((
                        setting,
                        self.pos.site(args[2], 0),
                        vec![(name, at)],
                    ))));
                }
                return Some(Scheme::Literal(vec![(name, at)]));
            }
            if local.is_some() {
                return None;
            }
            if let Some((setting, value)) = self.local_const(ctx, alg) {
                let (name, at) = self.value(ctx, value)?;
                return Some(Scheme::Local(Box::new((
                    setting,
                    self.pos.site(alg, 0),
                    vec![(name, at)],
                ))));
            }
            Some(Scheme::Imported(
                self.reference(ctx, alg)?,
                self.pos.site(alg, 0),
            ))
        } else {
            let array = option(ctx, opts, "algorithms")??;
            if array.kind() != "array" {
                return None;
            }
            let values = children(array);
            if values.is_empty() || values.len() > 16 {
                return None;
            }
            let choices = values
                .into_iter()
                .map(|v| self.value(ctx, v))
                .collect::<Option<Vec<_>>>()?;
            Some(match local {
                Some((setting, _)) => {
                    Scheme::Local(Box::new((setting, self.pos.site(args[2], 0), choices)))
                }
                None => Scheme::Literal(choices),
            })
        }
    }
    // Resolve only lexical imports or a single unshadowed literal require.
    fn namespace_site(&self, ctx: &Context<'_, '_>, value: Node<'_>) -> Option<Site> {
        if value.kind() == "identifier" {
            let b = ctx.lookup(value, ctx.source(value))?;
            if !ctx.unchanged(b) || b.projection.is_some() {
                return None;
            }
            if b.imported.as_deref() == Some("@jsonwebtoken") {
                return self.import_sites.get(&b.id).cloned();
            }
            return self.require_site(ctx, b.value?, value);
        }
        None
    }

    fn require_site(
        &self,
        ctx: &Context<'_, '_>,
        call: Node<'_>,
        use_site: Node<'_>,
    ) -> Option<Site> {
        let decl = call.parent()?.parent()?;
        if call.kind() != "call_expression"
            || decl.kind() != "lexical_declaration"
            || decl.child(0)?.kind() != "const"
            || call.end_byte() > use_site.start_byte()
        {
            return None;
        }
        let f = call.child_by_field_name("function")?;
        let args = children(call.child_by_field_name("arguments")?);
        if self.require_uncertain
            || ctx.source(f) != "require"
            || ctx.lookup(f, "require").is_some()
            || args.len() != 1
            || literal(ctx.text, args[0]) != Some("jsonwebtoken")
            || !jwt::module(ctx, "jsonwebtoken")
        {
            return None;
        }
        Some(self.pos.site(call, 0))
    }

    fn destructured(&self, ctx: &Context<'_, '_>, f: Node<'_>) -> Option<(String, Site)> {
        let binding = ctx.lookup(f, ctx.source(f))?;
        let method = binding.projection.as_deref()?;
        if !matches!(method, "sign" | "verify") {
            return None;
        }
        let value = binding.value?;
        let decl = value.parent()?;
        let pattern = decl.child_by_field_name("name")?;
        if pattern.kind() != "object_pattern"
            || pattern.id() != binding.id
            || value.end_byte() > f.start_byte()
            || decl.parent()?.child(0)?.kind() != "const"
            || !children(pattern).iter().all(|n| {
                n.kind() == "shorthand_property_identifier_pattern"
                    || (n.kind() == "pair_pattern"
                        && n.child_by_field_name("value")
                            .is_some_and(|v| v.kind() == "identifier")
                        && n.child_by_field_name("key")
                            .is_some_and(|v| v.kind() == "property_identifier"))
            })
        {
            return None;
        }
        let site = self
            .namespace_site(ctx, value)
            .or_else(|| self.require_site(ctx, value, f))?;
        Some((method.to_owned(), site))
    }

    fn call<'a>(&self, ctx: &Context<'a, '_>, call: Node<'a>) -> Result<Option<Target>, Reason> {
        let f = call
            .child_by_field_name("function")
            .ok_or(Reason::Unsupported)?;
        if matches!(
            f.kind(),
            "subscript_expression" | "parenthesized_expression" | "call_expression"
        ) {
            return Err(Reason::Dynamic);
        }
        if let Some(target) = self.crypto_call(ctx, call, f)? {
            return Ok(Some(target));
        }
        if f.kind() == "identifier" {
            if let Some((method, import)) = self.destructured(ctx, f) {
                if self.jwt_changed
                    || !ctx
                        .lookup(f, ctx.source(f))
                        .is_some_and(|b| ctx.unchanged(b))
                {
                    return Err(Reason::Ambiguous);
                }
                return Ok(Some(self.jwt_call(ctx, call, &method, import)));
            }
            if let Some(r) = self.reference(ctx, f) {
                return Ok(Some(Target::Direct(r)));
            }
            if self.imports.contains_key(ctx.source(f)) {
                return Err(Reason::Ambiguous);
            }
            if let Some(binding) = ctx.lookup(f, ctx.source(f)) {
                if !ctx.unchanged(binding) {
                    return Err(Reason::Dynamic);
                }
                if binding.value.is_some_and(|v| {
                    matches!(
                        super::super::context::unwrap_expression(v).kind(),
                        "ternary_expression"
                            | "subscript_expression"
                            | "call_expression"
                            | "binary_expression"
                    )
                }) {
                    return Err(Reason::Dynamic);
                }
                if let Some(target) = self.functions.get(&binding.id) {
                    return Ok(Some(Target::Local(target.clone())));
                }
            }
        }
        let (receiver, method) = match f.kind() {
            "member_expression" => (
                f.child_by_field_name("object").ok_or(Reason::Unsupported)?,
                ctx.source(
                    f.child_by_field_name("property")
                        .ok_or(Reason::Unsupported)?,
                ),
            ),
            "identifier" => (
                f,
                ctx.lookup(f, ctx.source(f))
                    .and_then(|b| b.imported.as_deref()?.strip_prefix("jwt:"))
                    .unwrap_or(""),
            ),
            _ => return Ok(None),
        };
        if !matches!(method, "sign" | "verify") {
            return Ok(None);
        }
        let Some(binding) = ctx.lookup(receiver, ctx.source(receiver)) else {
            return Ok(None);
        };
        let import = if f.kind() == "member_expression" {
            let Some(import) = self.namespace_site(ctx, receiver) else {
                return if binding.imported.as_deref() == Some("@jsonwebtoken") {
                    Err(Reason::Ambiguous)
                } else {
                    Ok(None)
                };
            };
            import
        } else {
            self.import_sites
                .get(&binding.id)
                .ok_or(Reason::Unsupported)?
                .clone()
        };
        if self.jwt_changed || !ctx.unchanged(binding) {
            return Err(Reason::Ambiguous);
        }
        if method == "sign" && !jwt::signing(ctx, f, 0) {
            return Err(Reason::Unsupported);
        }
        Ok(Some(self.jwt_call(ctx, call, method, import)))
    }

    fn jwt_call<'a>(
        &self,
        ctx: &Context<'a, '_>,
        call: Node<'a>,
        method: &str,
        import: Site,
    ) -> Target {
        let sign = method == "sign";
        Target::Api {
            method: if sign { "jwt.sign" } else { "jwt.verify" },
            import,
            scheme: self.scheme(ctx, call, sign).unwrap_or(Scheme::Unknown),
        }
    }
}

// A shorthand property can only set its own key. Unknown keys, duplicate
// fields, accessors and spreads must still stop graph resolution.
fn option<'a>(ctx: &Context<'a, '_>, object: Node<'a>, wanted: &str) -> Option<Option<Node<'a>>> {
    if object.kind() != "object" {
        return None;
    }
    let mut names = BTreeSet::new();
    let mut result = None;
    for n in children(object) {
        let (name, value) = match n.kind() {
            "pair" => {
                let key = n.child_by_field_name("key")?;
                let name = if key.kind() == "property_identifier" {
                    ctx.source(key)
                } else {
                    literal(ctx.text, key)?
                };
                (name, n.child_by_field_name("value")?)
            }
            "shorthand_property_identifier" if !ctx.source(n).contains('\\') => (ctx.source(n), n),
            _ => return None,
        };
        if name.contains('\\') || name == "__proto__" || !names.insert(name) {
            return None;
        }
        if name == wanted {
            result = Some(value);
        }
    }
    Some(result)
}

#[test]
fn include_only_headers_mask_all_source() {
    for extra in ["int broken(;", "#define OTHER 1"] {
        let text = format!("#ifndef COMMON_H\n#define COMMON_H\n#include <openssl/evp.h>\n/*\nCANARY_INTERNAL_NOTE\n*/\n{extra}\n#endif\n");
        let file = ScannableFile::from_bytes("common.h".into(), text.as_bytes().to_vec());
        let m = module("common.h", &file, &RuleSet::default()).unwrap();
        assert!(m.forwards_evp && m.declaration_gap.is_some());
        assert_eq!(m.masks.len(), 1);
        assert_eq!(m.masks[0], 0..text.len());
        assert!(m.review.is_empty() && m.calls.is_empty());
    }
}
