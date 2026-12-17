//! Narrow grammar-specific graph facts. No package loading or filesystem access.
mod api;
mod declarations;
mod direct;
use super::super::c_family::OpenSslBindings;
use super::super::context::{children, Context};
use super::parse::{export, Positions};
use super::*;
use tree_sitter::Node;

pub(super) fn compatible(from: &str, to: &str) -> bool {
    match from {
        "js" | "ts" | "mts" | "mjs" | "tsx" => matches!(to, "js" | "ts" | "mts" | "mjs" | "tsx"),
        "c" | "h" | "C" | "cc" | "cpp" | "cxx" | "hh" | "hpp" | "hxx" => {
            matches!(to, "h" | "hpp" | "hh" | "hxx")
        }
        "php" | "phtml" => to == "php",
        _ => from == to,
    }
}

fn ident(s: &str) -> bool {
    s.len() <= 64
        && s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn field<'a>(n: Node<'a>, key: &str) -> Option<Node<'a>> {
    n.child_by_field_name(key)
}
fn single(n: Node<'_>) -> Option<Node<'_>> {
    let kids = children(n);
    if let [one] = kids.as_slice() {
        Some(*one)
    } else {
        None
    }
}

struct Facts<'a, 's, 'b> {
    ctx: &'b Context<'a, 's>,
    pos: &'b Positions<'s>,
    module: Module,
    // Local binding -> source file or library, exported name, location.
    imports: BTreeMap<String, (String, String, Site)>,
    includes: Vec<(String, Site)>,
    blocked: BTreeSet<&'s str>,
    owners: BTreeMap<usize, Point>,
    php_methods: BTreeMap<(usize, String), Option<(usize, Point)>>,

    package: Option<Site>,
    visible: BTreeSet<usize>,
    openssl: Option<OpenSslBindings<'a, 's, 'b>>,
    guard: Option<(Node<'a>, Node<'a>)>,
}

pub(super) fn module<'a, 's>(
    ctx: &Context<'a, 's>,
    pos: &Positions<'s>,
    path: &str,
) -> Result<Module, Reason> {
    let mut f = Facts {
        ctx,
        pos,
        module: Module::default(),
        imports: BTreeMap::new(),
        includes: vec![],
        blocked: BTreeSet::new(),
        owners: BTreeMap::new(),
        php_methods: BTreeMap::new(),
        package: None,
        visible: BTreeSet::new(),
        openssl: None,
        guard: None,
    };
    // Unsupported imports must not publish partial exports. Independently
    // witnessed API calls may still survive, with the file gap preserved.
    let damaged = matches!(ctx.language, "c" | "cpp")
        && ctx
            .nodes
            .iter()
            .any(|n| n.parent().is_none() && n.has_error());
    let declarations = if damaged {
        let root = ctx
            .nodes
            .iter()
            .copied()
            .find(|n| n.parent().is_none())
            .ok_or(Reason::Unsupported)?;
        f.shadows(root);
        Err(Reason::Unsupported)
    } else {
        f.declarations(path)
    };
    if let Err(reason) = declarations {
        if !matches!(reason, Reason::Unsupported | Reason::Ambiguous) {
            return Err(reason);
        }
        f.module = Module {
            declaration_gap: Some(reason),
            ..Module::default()
        };
        f.owners.clear();
        f.imports.clear();
        f.visible.clear();
    }
    let c_family = matches!(ctx.language, "c" | "cpp");
    let statics =
        (c_family && !damaged && (f.module.declaration_gap.is_some() || !f.includes.is_empty()))
            .then(|| c_syntax::Statics::collect(ctx))
            .transpose()
            .unwrap_or_else(|node| {
                f.module.overflow = Some(pos.site(node, 0));
                None
            });
    let direct = direct::Imports::collect(ctx, f.guard.map(|(n, _)| n));
    if let Some(n) = direct.macro_limit {
        f.module.overflow.get_or_insert(pos.site(n, 0));
    }
    if ctx.language == "php" {
        f.module.php_scope = direct.php_scope.clone();
        f.module.php_overrides = direct.php_functions.clone();
    }
    for &n in &ctx.nodes {
        if !matches!(
            n.kind(),
            "call"
                | "call_expression"
                | "method_invocation"
                | "invocation_expression"
                | "function_call_expression"
                | "member_call_expression"
                | "scoped_call_expression"
        ) {
            continue;
        }
        if ctx.language == "ruby"
            && n.parent().is_some_and(|p| p.parent().is_none())
            && field(n, "method")
                .is_some_and(|m| matches!(ctx.source(m), "require" | "require_relative"))
        {
            continue;
        }
        let args = field(n, "arguments");
        let name = args
            .map(|a| ctx.text[n.start_byte()..a.start_byte()].trim())
            .unwrap_or("");
        if let Some(args) = args {
            if f.direct_call(&direct, n, name, args) {
                continue;
            }
            if let Some((caller, target)) = statics.as_ref().and_then(|s| s.resolve(n, name, args))
            {
                f.module.record_call(Call {
                    owner: pos.declaration(Kind::Function, caller, ctx),
                    at: pos.site(n, 0),
                    target: Target::Local(pos.declaration(Kind::Function, target, ctx)),
                    java_arity: None,
                });
                continue;
            }
        }
        if f.module.declaration_gap.is_some() {
            continue;
        }
        let possible =
            candidate_name(name) || field(n, "name").is_some_and(|m| candidate_name(ctx.source(m)));
        // Keep computed dispatch explicit. An ordinary call on a local object
        // is not evidence of mutation or a choice between crypto providers.
        let dispatch = name.trim_end_matches(')').ends_with(']')
            && (ctx.language != "go" || !name.contains('.'))
            || name.starts_with("(*")
            || name.starts_with('$') && !name.contains("->")
            || name.ends_with(".apply")
            || name.ends_with(".call");
        match f.call(n) {
            Ok((owner, target)) => {
                let at = pos.site(n, 0);
                if ctx.language == "java" {
                    if let Some(args) = args {
                        if matches!(
                            target,
                            Target::Api {
                                scheme: Scheme::Unknown,
                                ..
                            }
                        ) && f.forwards_parameter(n, args)
                        {
                            f.module.java_forward.insert(owner.clone());
                        }
                        if matches!(target, Target::Direct(_) | Target::Local(_))
                            && f.module.arguments.len() < MAX_FACTS
                        {
                            if let Some((label, site)) =
                                single(args).and_then(|v| f.java_argument(v))
                            {
                                f.module.arguments.insert(at.clone(), (label, site));
                            }
                        }
                    }
                }
                let java_arity = args
                    .filter(|_| ctx.language == "java")
                    .map(|a| children(a).len());
                f.module.record_call(Call {
                    owner,
                    at,
                    target,
                    java_arity,
                })
            }
            Err(reason) if possible || dispatch || reason == Reason::Limit => {
                f.module.record_stop(
                    pos.site(n, 0),
                    if dispatch && !possible {
                        Reason::Dynamic
                    } else {
                        reason
                    },
                );
            }
            Err(_) => {}
        }
    }
    if let Some(reason) = f.module.declaration_gap {
        if f.module.calls.is_empty()
            && ctx.language != "php"
            && (!c_family || f.module.overflow.is_none())
        {
            return Err(reason);
        }
    }
    // Keep only parser-verified public literals. Mask opaque syntax as a unit,
    // including fragments whose opening delimiter lies outside the window.
    for &n in &ctx.nodes {
        let k = n.kind();
        if f.visible.contains(&n.id()) || n.kind() == "interpreted_string_literal_content" {
            continue;
        }
        if k.contains("comment")
            || k.contains("heredoc")
            || k.contains("nowdoc")
            || k.contains("literal")
            || k.contains("string")
                && !matches!(
                    k,
                    "string_content" | "string_start" | "string_end" | "string_fragment"
                )
            || matches!(
                k,
                "integer"
                    | "float"
                    | "complex"
                    | "regex"
                    | "symbol"
                    | "simple_symbol"
                    | "delimited_symbol"
                    | "character"
                    | "text"
                    | "preproc_arg"
                    | "token_tree"
                    | "shell_command"
                    | "bare_string"
                    | "__end__"
                    | "uninterpreted"
            )
        {
            f.module.masks.push(n.byte_range());
        }
    }
    if ctx.truncated.get() {
        return Err(Reason::Limit);
    }
    Ok(f.module)
}

impl<'a, 's> Facts<'a, 's, '_> {
    fn text(&self, n: Node<'_>) -> &'s str {
        self.ctx.source(n)
    }
    fn owner(&self, n: Node<'a>) -> Result<(Node<'a>, Point), Reason> {
        for parent in std::iter::successors(n.parent(), Node::parent).take(64) {
            // A Go receiver method can own calls without occupying a package
            // function name or consuming the bounded declaration index.
            if self.ctx.language == "go"
                && parent.kind() == "method_declaration"
                && parent.parent().is_some_and(|p| p.parent().is_none())
            {
                let id = field(parent, "name").ok_or(Reason::Unsupported)?;
                return Ok((parent, self.pos.declaration(Kind::Function, id, self.ctx)));
            }
            if let Some(p) = self.owners.get(&parent.id()) {
                return Ok((parent, p.clone()));
            }
            if matches!(
                parent.kind(),
                "function_definition"
                    | "function_declaration"
                    | "method"
                    | "method_declaration"
                    | "function_item"
                    | "func_literal"
                    | "lambda"
                    | "lambda_expression"
                    | "closure_expression"
                    | "anonymous_method_expression"
                    | "local_function_statement"
                    | "anonymous_function"
                    | "arrow_function"
                    | "do_block"
                    | "class"
                    | "class_declaration"
                    | "block_argument"
                    | "singleton_method"
            ) || (self.ctx.language == "ruby" && parent.kind() == "block")
            {
                return Err(Reason::Unsupported);
            }
        }
        Err(Reason::Unsupported)
    }

    fn call(&mut self, n: Node<'a>) -> Result<(Point, Target), Reason> {
        let (body, owner) = self.owner(n)?;
        let args = field(n, "arguments").ok_or(Reason::Dynamic)?;
        let name = self.ctx.text[n.start_byte()..args.start_byte()].trim();
        if name.len() > 140 || name.contains(['[', '(', '$', '-']) {
            return Err(Reason::Dynamic);
        }
        if self.ctx.language == "php" {
            if let Some(method) = name
                .strip_prefix('\\')
                .filter(|_| n.kind() == "function_call_expression")
            {
                let method = match method {
                    "openssl_sign" => "openssl_sign",
                    "openssl_verify" => "openssl_verify",
                    _ => return Err(Reason::Unsupported),
                };
                let values = children(args);
                let scheme = if values.len() == 4 {
                    self.scheme(method, &values, 3)
                        .filter(|s| matches!(s, Scheme::Literal(_)))
                } else {
                    None
                };
                return Ok((
                    owner,
                    Target::Api {
                        method,
                        import: self.pos.site(n, 0),
                        scheme: scheme.unwrap_or(Scheme::Unknown),
                    },
                ));
            }
            if let Some(method) = name.strip_prefix("self::").filter(|m| {
                n.kind() == "scoped_call_expression"
                    && ident(m)
                    && body.kind() == "method_declaration"
            }) {
                let class = body
                    .parent()
                    .and_then(|p| p.parent())
                    .ok_or(Reason::Unsupported)?;
                let values = children(args);
                if let Some(Some((arity, target))) = self
                    .php_methods
                    .get(&(class.id(), method.to_ascii_lowercase()))
                {
                    if *arity == values.len()
                        && values.iter().all(|a| {
                            a.kind() == "argument"
                                && single(*a).is_some_and(|v| v.kind() != "variadic_unpacking")
                        })
                    {
                        return Ok((owner, Target::Local(target.clone())));
                    }
                }
                return Err(Reason::Ambiguous);
            }
            if self.module.php_namespace {
                return Err(Reason::Unsupported);
            }
        }
        // Java variables and methods have distinct namespaces. A local
        // variable called hash cannot intercept a direct hash(...) call.
        if self.ctx.language == "java" {
            let local = name.strip_prefix("this.").unwrap_or(name);
            if let Some(method) = self.module.java_methods.get(local) {
                return match method {
                    Some((arity, target)) if children(args).len() == *arity => {
                        Ok((owner, Target::Local(target.clone())))
                    }
                    _ => Ok((owner, Target::AmbiguousLocal(local.into()))),
                };
            }
        }
        let root = name.split(['.', ':']).next().unwrap_or_default();
        if self.blocked.contains(root)
            && !(self.ctx.language == "csharp"
                && name.contains('.')
                && self.rsa_parameter(body, root))
        {
            return Err(Reason::Ambiguous);
        }
        if let Some(target) = self.api(body, name, args)? {
            return Ok((owner, target));
        }
        let at = self.pos.site(n, 0);
        if ident(name) {
            match self.module.exports.get(name) {
                Some(Export::Function(p))
                    if self.module.scope.is_none()
                        && self.includes.is_empty()
                        && !self.imports.contains_key(name) =>
                {
                    return Ok((owner, Target::Local(p.clone())))
                }
                Some(Export::Duplicate) => return Err(Reason::Ambiguous),
                _ => {}
            }
        }
        let r = self.reference(name, at)?;
        Ok((owner, Target::Direct(r)))
    }

    fn reference(&self, name: &str, at: Site) -> Result<Reference, Reason> {
        let lang = self.ctx.language;
        let root = name.split('.').next().ok_or(Reason::Dynamic)?;
        if self.blocked.contains(root) {
            return Err(Reason::Ambiguous);
        }
        let (source, symbol, import) = match lang {
            "java" | "csharp" => {
                let (class, member) = name.split_once('.').ok_or(Reason::Dynamic)?;
                if lang == "java" && ident(class) && ident(member) {
                    if let Some((qualified, _, import)) = self.imports.get(class) {
                        let (package, _) = qualified.rsplit_once('.').ok_or(Reason::Unavailable)?;
                        return Ok(Reference {
                            source: format!("java:{package}"),
                            name: name.to_owned(),
                            import: import.clone(),
                        });
                    }
                }
                if lang == "java"
                    && class.starts_with(|c: char| c.is_ascii_lowercase())
                    && self.module.class.as_deref() != Some(class)
                {
                    return Err(Reason::Dynamic);
                }
                if !ident(class) || !ident(member) || self.imports.contains_key(class) {
                    return Err(Reason::Dynamic);
                }
                (String::new(), name.to_owned(), at.clone())
            }
            "go" if ident(name) && !self.imports.contains_key(name) => (
                String::new(),
                name.to_owned(),
                self.package.clone().ok_or(Reason::Unavailable)?,
            ),
            "python" | "rust" if ident(name) => {
                let (file, symbol, site) = self.imports.get(name).ok_or(Reason::Dynamic)?;
                if symbol.is_empty() || self.module.exports.contains_key(name) {
                    return Err(Reason::Ambiguous);
                }
                (file.clone(), symbol.clone(), site.clone())
            }
            "ruby" | "php" | "c" | "cpp" if ident(name) => {
                if self.module.exports.contains_key(name) || self.imports.contains_key(name) {
                    return Err(Reason::Ambiguous);
                }
                let [(file, site)] = self.includes.as_slice() else {
                    return Err(if self.includes.is_empty() {
                        Reason::Dynamic
                    } else {
                        Reason::Ambiguous
                    });
                };
                (file.clone(), name.to_owned(), site.clone())
            }
            _ => return Err(Reason::Dynamic),
        };
        if import.byte_start > at.byte_start
            && matches!(lang, "ruby" | "php" | "python" | "c" | "cpp")
        {
            return Err(Reason::Unavailable);
        }
        Ok(Reference {
            source,
            name: symbol,
            import,
        })
    }
}
