use super::*;
use pqc_scan_core::crypto_graph::public_module_literal;

impl<'a, 's> Facts<'a, 's, '_> {
    pub(super) fn declarations(&mut self, path: &str) -> Result<(), Reason> {
        let lang = self.ctx.language;
        let mut package = "";
        let root = self
            .ctx
            .nodes
            .iter()
            .copied()
            .find(|n| n.parent().is_none())
            .ok_or(Reason::Unsupported)?;
        if matches!(lang, "c" | "cpp") && c_syntax::header(path) {
            self.guard = c_syntax::guard(root, self.ctx.text);
        }
        let root = self.guard.map_or(root, |(g, _)| g);
        self.shadows(root);
        for &n in &self.ctx.nodes {
            if self.guard.is_some_and(|(g, d)| n == g || n == d) {
                continue;
            }
            let top = n.parent() == Some(root);
            match n.kind() {
                "package_clause" | "package_declaration" | "file_scoped_namespace_declaration"
                    if top =>
                {
                    package = self.text(single(n).ok_or(Reason::Unsupported)?);
                    if self.package.is_some()
                        || package.len() > 200
                        || !package.split('.').all(ident)
                    {
                        return Err(Reason::Ambiguous);
                    }
                    self.package = Some(self.pos.site(n, 0));
                }
                "class_declaration" | "interface_declaration" | "enum_declaration"
                    if top
                        && (lang == "java"
                            || (lang == "csharp" && n.kind() == "class_declaration")) =>
                {
                    self.module.public_type = self.modifier(n, "public");
                    let name = self.text(field(n, "name").ok_or(Reason::Unsupported)?);
                    if !ident(name) || self.module.class.replace(name.into()).is_some() {
                        return Err(Reason::Ambiguous);
                    }
                }
                _ => {
                    self.import_or_directive(n, root, path)?;
                    self.definition(n, root);
                }
            }
            if self.imports.len() + self.includes.len() > MAX_FACTS
                || self.owners.len() > MAX_FACTS
                || self.module.java_methods.len() > MAX_FACTS
                || self.module.exports.len() > MAX_FACTS
            {
                return Err(Reason::Limit);
            }
        }
        if matches!(lang, "java" | "csharp" | "go") {
            if lang != "go" && self.module.class.is_none() {
                return Err(Reason::Unsupported);
            }
            if lang == "go" && self.package.is_none() {
                return Err(Reason::Unsupported);
            }
            let dir = path.rsplit_once('/').map_or("", |(d, _)| d);
            if lang == "java" && !package.is_empty() {
                self.module.java_package = Some(package.into());
            }
            self.module.scope = Some(format!("{lang}:{dir}:{package}"));
        }
        if lang == "ruby"
            && ["require", "require_relative", "JWT"]
                .iter()
                .any(|s| self.blocked.contains(s) || self.module.exports.contains_key(*s))
        {
            return Err(Reason::Ambiguous);
        }
        for name in &self.blocked {
            if let Some(item) = self.module.exports.get_mut(*name) {
                *item = Export::Duplicate;
            }
        }
        Ok(())
    }

    fn import_or_directive(
        &mut self,
        n: Node<'a>,
        root: Node<'a>,
        path: &str,
    ) -> Result<(), Reason> {
        let lang = self.ctx.language;
        let top = n.parent() == Some(root);
        match n.kind() {
            "import_spec" if lang == "go" => {
                let raw = field(n, "path").ok_or(Reason::Unsupported)?;
                let path = self.text(raw);
                if !public_module_literal(path) {
                    return Err(Reason::Unsupported);
                }
                self.visible.insert(raw.id());
                let source = &path[1..path.len() - 1];
                let name = field(n, "name")
                    .map(|v| self.text(v))
                    .unwrap_or_else(|| source.rsplit('/').next().unwrap());
                self.bind(name, source, "", n)?;
            }
            "import_statement"
            | "import_from_statement"
            | "import_declaration"
            | "using_directive"
            | "use_declaration"
            | "namespace_use_declaration"
                if lang != "go" =>
            {
                if !top {
                    return Err(Reason::Ambiguous);
                }
                self.import(n, path)?;
            }
            "call"
                if lang == "ruby"
                    && field(n, "method").is_some_and(|m| {
                        matches!(self.text(m), "require" | "require_relative")
                    }) =>
            {
                if !top || field(n, "receiver").is_some() {
                    return Err(Reason::Ambiguous);
                }
                let raw = field(n, "arguments")
                    .and_then(single)
                    .ok_or(Reason::Unsupported)?;
                self.include(n, raw)?;
            }
            "require_once_expression" | "require_expression" if lang == "php" => {
                if n.parent().and_then(|p| p.parent()) != Some(root) {
                    return Err(Reason::Ambiguous);
                }
                self.include(n, single(n).ok_or(Reason::Unsupported)?)?;
            }
            "preproc_include" if top => {
                self.include(n, field(n, "path").ok_or(Reason::Unsupported)?)?
            }
            "namespace_definition" if lang == "php" && top && field(n, "body").is_none() => {
                self.module.php_namespace = true;
            }
            "namespace_definition"
            | "namespace_declaration"
            | "preproc_if"
            | "preproc_ifdef"
            | "preproc_def"
            | "preproc_function_def"
            | "include_expression"
            | "include_once_expression"
            | "decorated_definition"
            | "wildcard_import" => return Err(Reason::Unsupported),
            _ => {}
        }
        Ok(())
    }

    fn definition(&mut self, n: Node<'a>, root: Node<'a>) {
        let lang = self.ctx.language;
        let top = n.parent() == Some(root);
        match n.kind() {
            "method" | "function_definition" | "function_declaration" | "function_item" if top => {
                let id = field(n, "name").or_else(|| {
                    let mut decl = field(n, "declarator")?;
                    // A pointer return wraps the function declarator. Do not unwrap
                    // parenthesized function pointers or publish qualified C++ names.
                    for _ in 0..8 {
                        if decl.kind() != "pointer_declarator" {
                            break;
                        }
                        decl = field(decl, "declarator")?;
                    }
                    field(decl, "declarator")
                });
                if let Some(id) = id.filter(|i| ident(self.text(*i))) {
                    if lang == "rust"
                        && !children(n)
                            .iter()
                            .any(|m| m.kind() == "visibility_modifier")
                    {
                        let point = self.pos.declaration(Kind::Function, id, self.ctx);
                        self.owners.insert(n.id(), point);
                    } else {
                        self.function(n, id, true)
                    }
                }
            }
            "method_declaration" if self.member(n, root) => {
                if let Some(id) = field(n, "name") {
                    if lang == "php" {
                        let owner = self.pos.declaration(Kind::Function, id, self.ctx);
                        self.owners.insert(n.id(), owner.clone());
                        // PHP method names are case insensitive and class-local.
                        let Some(class) = n.parent().and_then(|p| p.parent()) else {
                            return;
                        };
                        let target = field(n, "parameters")
                            .filter(|_| self.modifier(n, "private") && self.modifier(n, "static"))
                            .map(children)
                            .filter(|params| params.iter().all(|p| p.kind() == "simple_parameter"))
                            .map(|params| (params.len(), owner));
                        self.php_methods
                            .entry((class.id(), self.text(id).to_ascii_lowercase()))
                            .and_modify(|m| *m = None)
                            .or_insert(target);
                        return;
                    }
                    if lang == "java" && self.modifier(n, "static") && self.modifier(n, "public") {
                        self.module.public_members.insert(self.text(id).into());
                    }
                    self.function(
                        n,
                        id,
                        self.modifier(n, "static") && !self.modifier(n, "private"),
                    );
                    if lang == "java" {
                        // A virtual receiver can select an override. Local resolution
                        // requires one non-overridable declaration and exact arity.
                        let local = field(n, "parameters")
                            .filter(|_| {
                                self.modifier(n, "private")
                                    || self.modifier(n, "static")
                                    || self.modifier(n, "final")
                            })
                            .map(children)
                            .filter(|params| params.iter().all(|p| p.kind() == "formal_parameter"))
                            // Inherited overloads may take precedence even over
                            // private helpers. Without type resolution, only the
                            // zero-argument signature is unique in that case.
                            .filter(|params| {
                                params.is_empty()
                                    || n.parent().and_then(|b| b.parent()).is_some_and(|ty| {
                                        !children(ty).iter().any(|c| {
                                            matches!(
                                                c.kind(),
                                                "superclass"
                                                    | "super_interfaces"
                                                    | "extends_interfaces"
                                            )
                                        })
                                    })
                            })
                            .map(|params| (params.len(), self.owners[&n.id()].clone()));
                        self.module
                            .java_methods
                            .entry(self.ctx.source(id).to_owned())
                            .and_modify(|m| *m = None)
                            .or_insert(local);
                    }
                }
            }
            "assignment"
                if (lang == "ruby" && top)
                    || (lang == "python" && n.parent().and_then(|p| p.parent()) == Some(root)) =>
            {
                if let (Some(id), Some(v)) = (field(n, "left"), field(n, "right")) {
                    if self.ctx.text[id.end_byte()..v.start_byte()].trim() == "=" {
                        self.constant(id, v)
                    } else {
                        self.block(id)
                    }
                }
            }
            "const_spec" if lang == "go" && n.parent().and_then(|p| p.parent()) == Some(root) => {
                if let (Some(id), Some(v)) = (field(n, "name"), field(n, "value").and_then(single))
                {
                    self.constant(id, v)
                }
            }
            "const_item"
                if top
                    && children(n)
                        .iter()
                        .any(|m| m.kind() == "visibility_modifier") =>
            {
                if let (Some(id), Some(v)) = (field(n, "name"), field(n, "value")) {
                    self.constant(id, v)
                }
            }
            "const_element" if n.parent().and_then(|p| p.parent()) == Some(root) => {
                if let [id, v] = children(n).as_slice() {
                    self.constant(*id, *v)
                }
            }
            "field_declaration" if self.member(n, root) => {
                let constant = self.modifier(n, "static")
                    && (self.modifier(n, "final") || self.modifier(n, "readonly"))
                    || self.modifier(n, "const");
                let decl = children(n)
                    .into_iter()
                    .find(|d| d.kind() == "variable_declaration")
                    .unwrap_or(n);
                for var in children(decl)
                    .into_iter()
                    .filter(|v| v.kind() == "variable_declarator")
                {
                    if constant && !self.modifier(n, "private") {
                        if let [id, v] = children(var).as_slice() {
                            if lang == "java" && self.modifier(n, "public") {
                                self.module.public_members.insert(self.text(*id).into());
                            }
                            self.constant(*id, *v);
                            continue;
                        }
                    }
                    if let Some(id) = field(var, "name") {
                        self.block(id)
                    }
                }
            }
            "declaration" if top && matches!(lang, "c" | "cpp") => {
                if let Some(var) = field(n, "declarator") {
                    if let (Some(id), Some(v)) = (
                        field(var, "declarator").and_then(|d| field(d, "declarator")),
                        field(var, "value"),
                    ) {
                        if self.modifier(n, "const")
                            && field(var, "declarator")
                                .is_some_and(|d| d.kind() == "array_declarator")
                        {
                            self.constant(id, v)
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn member(&self, n: Node<'_>, root: Node<'_>) -> bool {
        n.parent().and_then(|b| b.parent()).is_some_and(|c| {
            (c.kind() == "class_declaration"
                || self.ctx.language == "java" && c.kind() == "interface_declaration")
                && c.parent() == Some(root)
        })
    }
    fn modifier(&self, n: Node<'_>, wanted: &str) -> bool {
        children(n).into_iter().any(|c| match c.kind() {
            "modifiers" => {
                let mut cursor = c.walk();
                let found = c.children(&mut cursor).any(|child| child.kind() == wanted);
                found
            }
            "modifier" | "type_qualifier" | "visibility_modifier" | "static_modifier" => {
                self.text(c) == wanted
            }
            _ => false,
        })
    }
    fn function(&mut self, n: Node<'a>, id: Node<'a>, exported: bool) {
        let p = self.pos.declaration(Kind::Function, id, self.ctx);
        self.owners.insert(n.id(), p.clone());
        let name = self.text(id);
        if ident(name) {
            export(
                &mut self.module,
                name,
                if exported {
                    Export::Function(p)
                } else {
                    Export::Duplicate
                },
            )
        }
    }
    fn constant(&mut self, id: Node<'a>, v: Node<'a>) {
        let name = self.text(id);
        if !ident(name) {
            self.block(id);
            return;
        }
        let item = if let Some((label, site)) = self.value(v) {
            Export::Constant(
                self.pos.declaration(Kind::Setting, id, self.ctx),
                label,
                site,
            )
        } else {
            Export::Duplicate
        };
        export(&mut self.module, name, item)
    }
    fn bind(&mut self, local: &str, source: &str, symbol: &str, n: Node<'_>) -> Result<(), Reason> {
        if !ident(local) || source.len() > MAX_PATH || symbol.len() > 64 {
            return Err(Reason::Unsupported);
        }
        if self
            .imports
            .insert(
                local.into(),
                (source.into(), symbol.into(), self.pos.site(n, 0)),
            )
            .is_some()
        {
            return Err(Reason::Ambiguous);
        }
        Ok(())
    }
    fn import(&mut self, n: Node<'a>, file: &str) -> Result<(), Reason> {
        if n.byte_range().len() > MAX_PATH {
            return Err(Reason::Limit);
        }
        let words: Vec<_> = self
            .text(n)
            .trim_end_matches(';')
            .split_whitespace()
            .collect();
        match (self.ctx.language, words.as_slice()) {
            ("python", ["import", name]) => self.bind(name, name, "", n),
            ("python", ["from", module, "import", name])
                if ident(module.trim_start_matches('.'))
                    && !module.starts_with("..")
                    && (module.starts_with('.') || !file.contains('/')) =>
            {
                self.bind(
                    name,
                    &format!("{}.py", module.trim_start_matches('.')),
                    name,
                    n,
                )
            }
            // An explicit static import can shadow a local or platform name.
            // Never resolve it as a type or invent an edge for the member.
            ("java", ["import", "static", name]) => {
                let id = name
                    .rsplit('.')
                    .next()
                    .filter(|s| ident(s))
                    .ok_or(Reason::Unsupported)?;
                self.blocked.insert(id);
                self.module.java_methods.insert(id.into(), None);
                Ok(())
            }
            ("java", ["import", name]) => self.bind(name.rsplit('.').next().unwrap(), name, "", n),
            ("csharp", ["using", name]) => self.bind(name.rsplit('.').next().unwrap(), name, "", n),
            ("php", ["use", _]) if self.module.php_namespace => Ok(()),
            ("php", ["use", "function", name]) => self.bind(name, name, "", n),
            ("rust", ["use", path]) => match path.split("::").collect::<Vec<_>>().as_slice() {
                [prefix @ ("crate" | "super"), module, name]
                    if ident(module)
                        && (*prefix == "super"
                            || !file.contains('/')
                            || file
                                .rsplit_once('/')
                                .is_some_and(|(dir, _)| dir == "src" || dir.ends_with("/src")))
                        && !file.ends_with("/mod.rs") =>
                {
                    self.bind(name, &format!("{module}.rs"), name, n)
                }
                ["sha2", name @ ("Sha256" | "Sha384" | "Sha512" | "Digest")] => {
                    self.bind(name, "sha2", "", n)
                }
                ["graviola", "hashing", "sha2", "Sha256Context"] => {
                    self.bind("Sha256Context", "graviola", "", n)
                }
                ["jsonwebtoken", name] => self.bind(name, "jsonwebtoken", "", n),
                _ => Err(Reason::Unsupported),
            },
            _ => Err(Reason::Unsupported),
        }
    }
    fn include(&mut self, n: Node<'a>, raw: Node<'a>) -> Result<(), Reason> {
        let value = self.text(raw);
        if value == "<openssl/evp.h>" {
            self.visible.insert(raw.id());
            return self.bind("evp", "OpenSSL", "", n);
        }
        if raw.kind() == "system_lib_string" {
            return Ok(());
        }
        if !matches!(raw.kind(), "string" | "string_literal" | "encapsed_string")
            || !public_module_literal(value)
        {
            return Err(Reason::Unsupported);
        }
        self.visible.insert(raw.id());
        let file = &value[1..value.len() - 1];
        if self.ctx.language == "ruby" {
            if field(n, "method").is_some_and(|m| self.text(m) == "require") {
                return self.bind(file, file, "", n);
            }
            if !file.ends_with(".rb") {
                self.includes
                    .push((format!("{file}.rb"), self.pos.site(n, 0)));
                return Ok(());
            }
        }
        self.includes.push((file.into(), self.pos.site(n, 0)));
        Ok(())
    }

    fn block(&mut self, n: Node<'_>) {
        for part in self
            .text(n)
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .filter(|s| ident(s))
        {
            self.blocked.insert(part);
        }
    }
    // A binding or write anywhere in the file can veto a link. Do not guess
    // which branch ran or substitute another same-named declaration.
    pub(super) fn shadows(&mut self, root: Node<'a>) {
        for &n in &self.ctx.nodes {
            match n.kind() {
                // A member or a prototype may participate in C++ overload
                // resolution even if only one definition has a visible body.
                "function_declarator" if self.ctx.language == "cpp" => {
                    if let Some(id) = field(n, "declarator") {
                        let container = std::iter::successors(n.parent(), Node::parent)
                            .take(10)
                            .find(|p| p.kind() != "pointer_declarator");
                        if id.kind() == "qualified_identifier"
                            || !container.is_some_and(|p| {
                                p.kind() == "function_definition" && p.parent() == Some(root)
                            })
                        {
                            self.block(field(id, "name").unwrap_or(id));
                        }
                    }
                }
                "field_identifier"
                    if self.ctx.language == "cpp"
                        && n.parent().is_some_and(|p| p.kind() != "field_expression") =>
                {
                    self.block(n)
                }
                "const_item" if n.parent() != Some(root) => {
                    if let Some(id) = field(n, "name") {
                        self.block(id)
                    }
                }
                "const_spec" if n.parent().and_then(|p| p.parent()) != Some(root) => self.block(n),
                // Receiver type arguments declare local type parameters.
                // A conversion T(value) must not resolve to a package function T.
                "method_declaration" if self.ctx.language == "go" => {
                    if let Some(receiver) =
                        field(n, "receiver").filter(|r| self.text(*r).contains('['))
                    {
                        self.block(receiver)
                    }
                }
                "type_switch_statement" if self.ctx.language == "go" => {
                    if let Some(alias) = field(n, "alias") {
                        self.block(alias)
                    }
                }
                "type_alias"
                | "type_parameter_declaration"
                | "variadic_parameter_declaration"
                | "parameter_declaration"
                | "var_spec"
                    if self.ctx.language == "go" =>
                {
                    let mut cursor = n.walk();
                    for name in n.children_by_field_name("name", &mut cursor) {
                        self.block(name)
                    }
                }
                "parameters"
                | "parameter_list"
                | "formal_parameters"
                | "method_parameters"
                | "lambda_parameters"
                | "parameter_declaration"
                | "parameter"
                | "formal_parameter" => {
                    if matches!(self.ctx.language, "python" | "ruby" | "c" | "cpp") {
                        self.block(n)
                    } else if let Some(name) = field(n, "name").or_else(|| field(n, "pattern")) {
                        self.block(name)
                    }
                }
                "assignment"
                    if n.parent() == Some(root)
                        || n.parent().and_then(|p| p.parent()) == Some(root)
                            && self.ctx.language == "python" => {}
                "assignment"
                | "receive_statement"
                | "assignment_statement"
                | "assignment_expression"
                | "augmented_assignment"
                | "operator_assignment"
                | "short_var_declaration"
                | "for_statement"
                | "named_expression"
                | "for_in_clause" => {
                    if let Some(v) = field(n, "left").or_else(|| field(n, "name")) {
                        self.block(v)
                    }
                }
                "lambda_expression" if self.ctx.language == "java" => {
                    if let Some(params) = field(n, "parameters") {
                        self.block(params)
                    }
                }
                "type_pattern" | "record_pattern_component" if self.ctx.language == "java" => {
                    self.block(n)
                }
                "enum_constant" | "instanceof_expression" | "resource"
                    if self.ctx.language == "java" =>
                {
                    if let Some(id) = field(n, "name") {
                        self.block(id)
                    }
                }
                "variable_declarator"
                    if self.ctx.language == "java"
                        && n.parent().is_some_and(|p| {
                            p.kind() == "field_declaration" && !self.member(p, root)
                        }) =>
                {
                    if let Some(id) = field(n, "name") {
                        self.block(id)
                    }
                }
                "variable_declarator"
                    if !n.parent().is_some_and(|p| {
                        p.kind() == "field_declaration"
                            || p.parent().is_some_and(|d| d.kind() == "field_declaration")
                    }) =>
                {
                    if let Some(id) = field(n, "name") {
                        self.block(id)
                    }
                }
                "declaration" if n.parent() != Some(root) => {
                    if let Some(d) = field(n, "declarator") {
                        self.block(field(d, "declarator").unwrap_or(d))
                    }
                }
                "delete_statement"
                | "with_item"
                | "except_clause"
                | "range_clause"
                | "catch_formal_parameter"
                | "enhanced_for_statement"
                | "for_each_statement"
                | "foreach_statement"
                | "type_parameter"
                | "as_pattern" => self.block(n),
                "class_declaration"
                | "interface_declaration"
                | "enum_declaration"
                | "record_declaration"
                | "annotation_type_declaration"
                    if n.parent() != Some(root) =>
                {
                    if let Some(id) = field(n, "name") {
                        self.block(id)
                    }
                }
                "let_declaration"
                | "var_spec"
                | "type_spec"
                | "local_function_statement"
                | "class_definition"
                | "class"
                | "module"
                | "mod_item" => {
                    if let Some(id) = field(n, "pattern").or_else(|| field(n, "name")) {
                        self.block(id)
                    }
                }
                "singleton_method" | "alias" | "undef" if self.ctx.language == "ruby" => {
                    self.block(n)
                }
                "function_definition" | "function_item" | "method" if n.parent() != Some(root) => {
                    if let Some(id) = field(n, "name") {
                        self.block(id)
                    }
                }
                _ => {}
            }
        }
    }
}
