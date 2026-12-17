//! API evidence that does not depend on resolving other declarations.
//! Never export declarations from a file that failed the regular pass.
use super::*;

#[derive(Default)]
pub(super) struct Imports<'a> {
    bindings: BTreeMap<&'static str, Option<Node<'a>>>,
    blocked: BTreeSet<&'static str>,
    wildcard: bool,
    sha2_digest: bool,
    php_namespaces: usize,
    php_alias_risk: bool,
    pub(super) php_scope: Option<String>,
    pub(super) php_functions: BTreeSet<&'static str>,
    first_macro: Option<usize>,
    macros: BTreeSet<String>,
    opaque_macro: bool,
    pub(super) macro_limit: Option<Node<'a>>,
    damaged_from: Option<usize>,
    inherited: BTreeSet<usize>,
    evp_types: BTreeMap<usize, usize>,
}

impl<'a> Imports<'a> {
    fn add(&mut self, name: &'static str, node: Node<'a>) {
        self.bindings
            .entry(name)
            .and_modify(|v| *v = None)
            .or_insert(Some(node));
    }

    pub(super) fn collect(ctx: &Context<'a, '_>, guard: Option<Node<'a>>) -> Self {
        let mut index = Self::default();
        for &n in &ctx.nodes {
            let top = n
                .parent()
                .is_some_and(|p| p.parent().is_none() || Some(p) == guard);
            let text = ctx.source(n);
            match (ctx.language, n.kind()) {
                ("python", "import_statement" | "import_from_statement") => {
                    if text.contains('*') {
                        index.wildcard = true;
                    }
                    if top && text == "import hashlib" {
                        index.add("hashlib", n);
                    }
                    if top && text == "import hmac" {
                        index.add("hmac", n);
                    }
                    if top && text == "import jwt" {
                        index.add("jwt", n);
                    }
                    if top && n.kind() == "import_from_statement" {
                        let module = field(n, "module_name").map(|m| ctx.source(m));
                        for id in n.children_by_field_name("name", &mut n.walk()) {
                            if id.kind() != "dotted_name" {
                                continue;
                            }
                            let name = ctx.source(id);
                            let key = match (module, name) {
                                (Some("hashlib"), s) => hashlib(s).map(|r| r.0),
                                (Some("Crypto.Cipher"), "AES") => Some("AES"),
                                (Some("Crypto.PublicKey"), "RSA") => Some("RSA"),
                                (Some("cryptography.hazmat.primitives.asymmetric"), "rsa") => {
                                    Some("rsa")
                                }
                                (Some("cryptography.hazmat.primitives.asymmetric"), "ec") => {
                                    Some("ec")
                                }
                                _ => None,
                            };
                            if let Some(key) = key {
                                index.add(key, n);
                            }
                        }
                    }
                }
                ("python", "aliased_import") => {
                    // The alias can replace a named constructor within this very import.
                    if let Some(id) = field(n, "alias") {
                        let alias = ctx.source(id);
                        if let Some(&key) = ["AES", "RSA", "rsa", "ec", "hmac", "jwt", "hashlib"]
                            .iter()
                            .find(|&&k| k == alias)
                        {
                            index.blocked.insert(key);
                        }
                        if let Some((key, _, _)) = hashlib(alias) {
                            index.blocked.insert(key);
                        }
                    }
                }
                ("rust", "mod_item" | "extern_crate_declaration")
                    if matches!(
                        field(n, "name").map(|id| ctx.source(id)),
                        Some("sha2" | "graviola")
                    ) =>
                {
                    index.wildcard = true
                }
                ("rust", "use_declaration")
                    if (text.contains('*')
                        && !(text == "use super::*;"
                            && n.parent().and_then(|p| p.parent()).is_some_and(|p| {
                                p.kind() == "mod_item"
                                    && p.parent().is_some_and(|v| v.parent().is_none())
                            })))
                        || ["sha2", "graviola"]
                            .iter()
                            .any(|name| text.trim_end_matches(';').ends_with(name)) =>
                {
                    index.wildcard = true
                }
                ("rust", "use_declaration") if top => match text {
                    "use graviola::hashing::sha2::Sha256Context;" => index.add("Sha256Context", n),
                    "use sha2::Digest;" | "use sha2::Digest as _;" | "use digest::Digest;" => {
                        index.sha2_digest = true
                    }
                    _ if text.starts_with("use sha2::{") && text.ends_with("};") => {
                        let names = &text["use sha2::{".len()..text.len() - 2];
                        if names.contains(['/', '{', '}'])
                            || names
                                .split(',')
                                .any(|v| v.contains(" as ") && v.trim() != "Digest as _")
                        {
                            index.wildcard = true;
                            continue;
                        }
                        for part in names.split(',').map(str::trim) {
                            match part {
                                "Digest" | "digest::Digest" | "Digest as _" => {
                                    index.sha2_digest = true
                                }
                                "Sha256" => index.add("Sha256", n),
                                "Sha384" => index.add("Sha384", n),
                                "Sha512" => index.add("Sha512", n),
                                _ => {}
                            }
                        }
                    }
                    "use sha2::Sha256;" => index.add("Sha256", n),
                    "use sha2::Sha384;" => index.add("Sha384", n),
                    "use sha2::Sha512;" => index.add("Sha512", n),
                    _ => {}
                },
                ("php", "namespace_definition") => {
                    // A file-wide import cannot describe multiple or bracketed scopes.
                    index.php_scope =
                        if index.php_namespaces == 0 && top && field(n, "body").is_none() {
                            field(n, "name")
                                .map(|id| ctx.source(id))
                                .filter(|s| s.is_ascii() && s.len() <= MAX_PATH)
                                .map(str::to_ascii_lowercase)
                        } else {
                            None
                        };
                    index.php_namespaces += if top && field(n, "body").is_none() {
                        1
                    } else {
                        2
                    };
                }
                ("php", "function_definition") => {
                    if let Some(api) = field(n, "name")
                        .and_then(|id| php_api(&ctx.source(id).to_ascii_lowercase()))
                    {
                        index.php_functions.insert(api);
                    }
                }
                ("php", "namespace_use_declaration") => {
                    if let Some(api) = text
                        .strip_prefix("use function ")
                        .and_then(|t| t.strip_suffix(';'))
                        .and_then(php_api)
                        .filter(|_| top)
                    {
                        index.add(api, n);
                    } else if text.to_ascii_lowercase().contains("function") {
                        index.php_alias_risk = true;
                    }
                }
                ("java", "identifier") if matches!(text, "java" | "javax") => {
                    // A package prefix must not be a variable, type or alias.
                    if !n.parent().is_some_and(|p| {
                        p.start_byte() == n.start_byte()
                            && matches!(
                                p.kind(),
                                "field_access" | "scoped_identifier" | "scoped_type_identifier"
                            )
                    }) {
                        index
                            .blocked
                            .insert(if text == "java" { "java" } else { "javax" });
                    }
                }
                ("java", "import_declaration")
                    if top
                        && text == "import org.apache.sshd.common.util.security.SecurityUtils;" =>
                {
                    index.add("SecurityUtils", n)
                }
                ("csharp", "using_directive")
                    if top && text == "using System.Security.Cryptography;" =>
                {
                    index.add("Cryptography", n)
                }
                ("cpp", "base_class_clause") => {
                    if let Some(class) = n.parent() {
                        index.inherited.insert(class.id());
                    }
                }
                ("c" | "cpp", "type_identifier")
                    if matches!(
                        text,
                        "EVP_PKEY" | "EVP_PKEY_CTX" | "EVP_MD_CTX" | "EVP_CIPHER_CTX"
                    ) =>
                {
                    if !n.parent().is_some_and(|p| {
                        matches!(p.kind(), "parameter_declaration" | "declaration")
                            && field(p, "type") == Some(n)
                    }) {
                        continue;
                    }
                    if let Some(owner) = evp_owner(n) {
                        index.evp_types.entry(owner.id()).or_insert(n.start_byte());
                    }
                }
                ("c" | "cpp", "ERROR") => {
                    // Recovery after a lexical error can turn an unterminated
                    // comment or string into apparently independent code.
                    index.damaged_from.get_or_insert(n.start_byte());
                }
                ("c" | "cpp", "preproc_def" | "preproc_function_def" | "preproc_call") => {
                    if let Some(name) = field(n, "name") {
                        if index.macros.len() >= MAX_FACTS {
                            index.macro_limit.get_or_insert(n);
                            index.opaque_macro = true;
                        } else {
                            index.macros.insert(ctx.source(name).into());
                        }
                    } else if text.trim_start().starts_with("#undef") || text.contains("undef") {
                        index.opaque_macro = true;
                    }
                    index.first_macro = Some(
                        index
                            .first_macro
                            .map_or(n.start_byte(), |start| start.min(n.start_byte())),
                    );
                }
                ("c" | "cpp", "preproc_include") if top => {
                    if let Some(path) = field(n, "path") {
                        if n.has_error() {
                            continue;
                        }
                        let raw = ctx.source(path);
                        match raw {
                            "<openssl/pem.h>" => index.add("openssl/pem.h", n),
                            "<openssl/rand.h>" | "<wolfssl/openssl/rand.h>" => {
                                index.add("openssl/rand.h", n)
                            }
                            "<openssl/sha.h>" | "<wolfssl/openssl/sha.h>" => {
                                index.add("openssl/sha.h", n)
                            }
                            "<openssl/hmac.h>" | "<wolfssl/openssl/hmac.h>" => {
                                index.add("openssl/hmac.h", n)
                            }
                            "<openssl/rsa.h>" | "<wolfssl/openssl/rsa.h>" => {
                                index.add("openssl/rsa.h", n)
                            }
                            "<openssl/evp.h>" | "<wolfssl/openssl/evp.h>" => index.add("evp", n),
                            "<openssl/digest.h>" | "<wolfssl/openssl/digest.h>" => {
                                index.add("openssl/digest.h", n)
                            }
                            s if s.starts_with('"') => index.add("quoted/header", n),
                            _ => {}
                        }
                    }
                }
                ("go", "import_spec") => {
                    if let Some(path) = field(n, "path") {
                        let root = match ctx.source(path) {
                            "\"crypto/aes\"" => "aes",
                            "\"crypto/cipher\"" => "cipher",
                            "\"crypto/x509\"" => "x509",
                            "\"crypto/hmac\"" => "hmac",
                            "\"crypto/rsa\"" => "rsa",
                            "\"crypto/ecdsa\"" => "ecdsa",
                            "\"crypto/md5\"" => "md5",
                            "\"crypto/sha1\"" => "sha1",
                            "\"crypto/sha256\"" => "sha256",
                            "\"crypto/sha512\"" => "sha512",
                            "\"crypto/ed25519\"" => "ed25519",
                            "\"github.com/cloudflare/circl/internal/sha3\"" => "sha3",
                            _ => continue,
                        };
                        if field(n, "name").is_none() {
                            index.add(root, n);
                        }
                    }
                }
                _ => {}
            }
        }
        // Require every occurrence of a receiver to be its import or a
        // qualified read. This rejects aliases, shadowing and reassignments
        // even if another unsupported declaration aborted the main pass.
        for &n in &ctx.nodes {
            if !matches!(
                n.kind(),
                "identifier" | "type_identifier" | "constant" | "field_identifier"
            ) {
                continue;
            }
            let name = ctx.source(n);
            let root = match (ctx.language, name) {
                ("ruby", "OpenSSL") => "OpenSSL",
                ("csharp", "SHA1") => "SHA1",
                ("csharp", "MD5") => "MD5",
                ("csharp", "TripleDES") => "TripleDES",
                ("csharp", "DES") => "DES",
                ("csharp", "ECDiffieHellman") => "ECDiffieHellman",
                ("csharp", "Rfc2898DeriveBytes") => "Rfc2898DeriveBytes",
                ("csharp", "SHA256") => "SHA256",
                ("csharp", "SHA384") => "SHA384",
                ("csharp", "SHA512") => "SHA512",
                ("csharp", "RSA") => "RSA",
                ("csharp", "ECDsa") => "ECDsa",
                ("csharp", "Aes") => "Aes",
                ("csharp", "RandomNumberGenerator") => "RandomNumberGenerator",
                _ => match index.bindings.get_key_value(name) {
                    Some((&key, _)) if !matches!(key, "evp" | "Cryptography") => key,
                    _ => continue,
                },
            };
            if let Some(Some(import)) = index.bindings.get(root) {
                if n.start_byte() >= import.start_byte() && n.end_byte() <= import.end_byte() {
                    continue;
                }
            }
            let Some(parent) = n.parent() else { continue };
            let read = match ctx.language {
                "python" if name == "jwt" => {
                    parent.kind() == "attribute"
                        && field(parent, "object") == Some(n)
                        && !parent.parent().is_some_and(|p| {
                            field(p, "left") == Some(parent) || p.kind() == "delete_statement"
                        })
                        || parent.kind() == "dotted_name"
                            && parent.parent().is_some_and(|p| {
                                p.kind() == "import_from_statement"
                                    && field(p, "module_name") == Some(parent)
                            })
                }
                "python"
                    if name == "AES"
                        && parent.kind() == "attribute"
                        && field(parent, "object") == Some(n)
                        && field(parent, "attribute")
                            .is_some_and(|m| ctx.source(m).starts_with("MODE_")) =>
                {
                    !parent
                        .parent()
                        .is_some_and(|p| field(p, "left") == Some(parent))
                }
                "python" if hashlib(name).is_some() => {
                    parent.kind() == "argument_list"
                        || parent.kind() == "call" && field(parent, "function") == Some(n)
                }
                "python" => {
                    parent.kind() == "attribute"
                        && field(parent, "object") == Some(n)
                        && parent.parent().is_some_and(|p| {
                            p.kind() == "call" && field(p, "function") == Some(parent)
                        })
                }
                "ruby" => {
                    parent.kind() == "scope_resolution"
                        && (field(parent, "scope") == Some(n) || ctx.source(parent) == "::OpenSSL")
                        && !std::iter::successors(Some(parent), Node::parent)
                            .take_while(|node| node.kind() == "scope_resolution")
                            .any(|node| {
                                node.parent().is_some_and(|p| {
                                    matches!(p.kind(), "assignment" | "operator_assignment")
                                        && field(p, "left") == Some(node)
                                        || field(p, "name") == Some(node)
                                            && matches!(p.kind(), "class" | "module")
                                })
                            })
                        || parent.kind() == "call"
                            && field(parent, "receiver") == Some(n)
                            && field(parent, "method").is_some_and(|m| {
                                ident(ctx.source(m))
                                    && !matches!(
                                        ctx.source(m),
                                        "const_set"
                                            | "remove_const"
                                            | "define_singleton_method"
                                            | "autoload"
                                            | "module_eval"
                                            | "class_eval"
                                            | "send"
                                            | "public_send"
                                    )
                            })
                }
                "rust" => {
                    matches!(
                        parent.kind(),
                        "scoped_identifier" | "scoped_type_identifier"
                    ) && field(parent, "path") == Some(n)
                        || root == "Sha256Context"
                            && parent.kind() == "impl_item"
                            && field(parent, "type") == Some(n)
                }
                "java" => {
                    parent.kind() == "method_invocation" && field(parent, "object") == Some(n)
                }
                "csharp" => {
                    // A type position cannot rebind a receiver. Nor can the
                    // property in a comparison with HashAlgorithmName.SHA256.
                    match parent.kind() {
                        "member_access_expression" => {
                            field(parent, "expression") == Some(n)
                                || field(parent, "name") == Some(n)
                                    && field(parent, "expression")
                                        .is_some_and(|v| ctx.source(v) == "HashAlgorithmName")
                        }
                        "variable_declaration" | "parameter" | "delegate_declaration" => {
                            field(parent, "type") == Some(n)
                        }
                        "method_declaration" => field(parent, "returns") == Some(n),
                        _ => false,
                    }
                }
                "go" => {
                    parent.kind() == "selector_expression" && field(parent, "operand") == Some(n)
                }
                _ => false,
            };
            if !read {
                index.blocked.insert(root);
            }
        }
        index
    }
}

// In a namespaced method an unqualified built-in is a fallback, never a
// declaration. Keep ordinary free functions and indirect calls unresolved.
fn php_method_builtin(n: Node<'_>, args: Node<'_>, api: &str) -> bool {
    let owner = std::iter::successors(n.parent(), Node::parent)
        .take(64)
        .find(|p| {
            matches!(
                p.kind(),
                "method_declaration"
                    | "function_definition"
                    | "anonymous_function"
                    | "arrow_function"
            )
        });
    if owner.is_none_or(|p| p.kind() != "method_declaration") {
        return false;
    }
    let range = match api {
        "hash" | "hash_file" => 2..=4,
        "hash_hmac" => 3..=4,
        "hash_init" => 1..=4,
        "hash_update" => 2..=2,
        "hash_final" => 1..=2,
        "openssl_encrypt" => 3..=8,
        "openssl_decrypt" => 3..=7,
        "openssl_digest" => 2..=3,
        "openssl_pkey_export" => 2..=4,
        "openssl_pkey_new" => 0..=1,
        "openssl_pkey_get_private" | "openssl_random_pseudo_bytes" => 1..=2,
        "openssl_pkey_get_public" | "openssl_x509_read" => 1..=1,
        "openssl_public_encrypt" | "openssl_private_decrypt" => 3..=4,
        _ => return false,
    };
    let values = children(args);
    range.contains(&values.len())
        && values.iter().all(|&v| {
            v.kind() == "argument" && single(v).is_some_and(|a| a.kind() != "variadic_unpacking")
        })
}

fn evp_owner(node: Node<'_>) -> Option<Node<'_>> {
    for n in std::iter::successors(node.parent(), Node::parent).take(64) {
        if n.kind() == "function_definition" {
            return Some(n);
        }
        if n.kind().starts_with("preproc_")
            || matches!(
                n.kind(),
                "lambda_expression"
                    | "class_specifier"
                    | "struct_specifier"
                    | "qualified_identifier"
            )
        {
            return None;
        }
    }
    None
}

fn php_api(name: &str) -> Option<&'static str> {
    const NAMES: &[&str] = &[
        "hash",
        "hash_file",
        "hash_init",
        "hash_update",
        "hash_final",
        "hash_hmac",
        "sodium_crypto_sign_detached",
        "sodium_crypto_sign_verify_detached",
        "openssl_encrypt",
        "openssl_decrypt",
        "openssl_digest",
        "openssl_pkey_new",
        "openssl_pkey_get_private",
        "openssl_pkey_get_public",
        "openssl_pkey_export",
        "openssl_random_pseudo_bytes",
        "openssl_x509_read",
        "openssl_public_encrypt",
        "openssl_private_decrypt",
    ];
    let bare = name.strip_prefix('\\').unwrap_or(name);
    NAMES.iter().copied().find(|&v| v == bare)
}

fn hashlib(s: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match s {
        "md5" => ("md5", "hashlib.md5", "MD5"),
        "sha1" => ("sha1", "hashlib.sha1", "SHA1"),
        "sha224" => ("sha224", "hashlib.sha224", "SHA224"),
        "sha256" => ("sha256", "hashlib.sha256", "SHA256"),
        "sha384" => ("sha384", "hashlib.sha384", "SHA384"),
        "sha512" => ("sha512", "hashlib.sha512", "SHA512"),
        _ => return None,
    })
}

impl<'a, 's> Facts<'a, 's, '_> {
    fn direct_owner(&self, n: Node<'a>) -> Option<Point> {
        for parent in std::iter::successors(n.parent(), Node::parent).take(64) {
            let id = match parent.kind() {
                "function_definition" if matches!(self.ctx.language, "c" | "cpp") => {
                    let mut d = field(parent, "declarator")?;
                    for _ in 0..8 {
                        if d.kind() == "identifier"
                            || self.ctx.language == "cpp" && d.kind() == "field_identifier"
                        {
                            break;
                        }
                        if d.kind() == "qualified_identifier" && self.ctx.language == "cpp" {
                            // Keep this name local to the evidence site. It must
                            // not become a candidate for an unqualified call.
                            d = field(d, "name")?;
                            break;
                        }
                        d = field(d, "declarator")?;
                    }
                    if d.kind() != "identifier"
                        && !(self.ctx.language == "cpp" && d.kind() == "field_identifier")
                    {
                        return None;
                    }
                    d
                }
                "method"
                | "singleton_method"
                | "method_declaration"
                | "constructor_declaration"
                | "function_definition"
                | "function_item"
                | "function_declaration"
                | "local_function_statement" => field(parent, "name")?,
                "func_literal"
                | "lambda"
                | "lambda_expression"
                | "closure_expression"
                | "anonymous_function"
                | "arrow_function"
                | "anonymous_method_expression" => {
                    let body = field(parent, "body")?;
                    if n.start_byte() < body.start_byte() || n.end_byte() > body.end_byte() {
                        return None;
                    }
                    return Some(Point {
                        kind: Kind::Function,
                        label: "…".into(),
                        site: Some(self.pos.site(parent, 0)),
                    });
                }
                "do_block"
                | "decorator"
                | "parameters"
                | "formal_parameters"
                | "class"
                | "class_definition"
                | "class_declaration"
                | "module"
                | "argument_list_pattern" => return None,
                "block" if self.ctx.language == "ruby" => return None,
                _ => continue,
            };
            if let Some(body) = field(parent, "body") {
                if n.start_byte() < body.start_byte() || n.end_byte() > body.end_byte() {
                    return None;
                }
            }
            return Some(self.pos.declaration(Kind::Function, id, self.ctx));
        }
        None
    }

    fn qualified_factory(
        &mut self,
        imports: &Imports<'a>,
        n: Node<'a>,
        name: &str,
        args: Node<'a>,
    ) -> bool {
        let Some((package, tail)) = name
            .strip_suffix(".getInstance")
            .and_then(|s| s.rsplit_once('.'))
        else {
            return false;
        };
        let Some(&method) = api::JAVA_FACTORIES.iter().find(|m| {
            m.strip_suffix(".getInstance") == Some(tail)
                && pqc_scan_core::crypto_graph::api_library(m) == Some(package)
        }) else {
            return false;
        };
        let prefix = package.split('.').next().unwrap_or("");
        if imports.blocked.contains(prefix)
            || self.blocked.contains(prefix)
            || self.imports.contains_key(prefix)
            || !matches!(children(args).len(), 1 | 2)
        {
            return false;
        }
        let Some(owner) = self.direct_owner(n) else {
            return false;
        };
        let at = self.pos.site(n, 0);
        let args = children(args);
        let scheme = if matches!(method, "KeyStore.getInstance" | "SecureRandom.getInstance")
            || package == "java.security.cert"
        {
            Scheme::ContextOnly
        } else {
            args.first()
                .and_then(|&v| self.value(v))
                .map(|v| Scheme::Literal(vec![v]))
                .unwrap_or(Scheme::Unknown)
        };
        self.module.record_call(Call {
            owner,
            at: at.clone(),
            target: Target::Api {
                method,
                import: at,
                scheme,
            },
            java_arity: None,
        });
        true
    }

    pub(super) fn direct_call(
        &mut self,
        imports: &Imports<'a>,
        n: Node<'a>,
        name: &str,
        args: Node<'a>,
    ) -> bool {
        let lang = self.ctx.language;
        if name.len() > 90 {
            return false;
        }
        if lang == "java" && name.starts_with("java") && name.ends_with(".getInstance") {
            return self.qualified_factory(imports, n, name, args);
        }
        let mut php_import = None;
        let mut php_fallback = false;
        let (root, api, scheme): (&str, &'static str, Option<&'static str>) = match (lang, name) {
            ("go", "sha256.New") => ("sha256", "sha256.New", Some("SHA256")),
            ("go", "sha256.Sum256") => ("sha256", "sha256.Sum256", Some("SHA256")),
            ("go", "sha512.New") => ("sha512", "sha512.New", Some("SHA512")),
            ("go", "sha512.Sum512") => ("sha512", "sha512.Sum512", Some("SHA512")),
            ("go", "sha512.New384") => ("sha512", "sha512.New384", Some("SHA384")),
            ("go", "sha512.Sum384") => ("sha512", "sha512.Sum384", Some("SHA384")),
            ("go", "sha3.NewShake128") => ("sha3", "sha3.NewShake128", Some("SHAKE128")),
            ("go", "sha3.NewShake256") => ("sha3", "sha3.NewShake256", Some("SHAKE256")),
            ("go", "ed25519.Sign") => ("ed25519", "ed25519.Sign", Some("Ed25519")),
            ("go", "ed25519.Verify") => ("ed25519", "ed25519.Verify", Some("Ed25519")),
            ("go", "ed25519.GenerateKey") => ("ed25519", "ed25519.GenerateKey", Some("Ed25519")),
            ("go", "ed25519.NewKeyFromSeed") => {
                ("ed25519", "ed25519.NewKeyFromSeed", Some("Ed25519"))
            }
            ("python", "jwt.encode" | "jwt.decode")
                if self.module.declaration_gap.is_some() || self.owner(n).is_err() =>
            {
                (
                    "jwt",
                    if name == "jwt.encode" {
                        "jwt.encode"
                    } else {
                        "jwt.decode"
                    },
                    None,
                )
            }
            ("go", "aes.NewCipher") => ("aes", "aes.NewCipher", Some("AES")),
            ("go", "cipher.NewGCM") => ("cipher", "cipher.NewGCM", None),
            ("go", "x509.ParseCertificate") => ("x509", "x509.ParseCertificate", None),
            ("go", "x509.CreateCertificate") => ("x509", "x509.CreateCertificate", None),
            ("go", "x509.ParsePKCS8PrivateKey") => ("x509", "x509.ParsePKCS8PrivateKey", None),
            ("go", "hmac.New") => ("hmac", "hmac.New", None),
            ("go", "rsa.GenerateKey") => ("rsa", "rsa.GenerateKey", Some("RSA")),
            ("go", "rsa.EncryptOAEP") => ("rsa", "rsa.EncryptOAEP", Some("RSA")),
            ("go", "rsa.DecryptOAEP") => ("rsa", "rsa.DecryptOAEP", Some("RSA")),
            ("go", "ecdsa.GenerateKey") => ("ecdsa", "ecdsa.GenerateKey", Some("ECDSA")),
            ("go", "ecdsa.Sign") => ("ecdsa", "ecdsa.Sign", Some("ECDSA")),
            ("go", "ecdsa.Verify") => ("ecdsa", "ecdsa.Verify", Some("ECDSA")),
            ("go", "ecdsa.SignASN1") => ("ecdsa", "ecdsa.SignASN1", Some("ECDSA")),
            ("go", "ecdsa.VerifyASN1") => ("ecdsa", "ecdsa.VerifyASN1", Some("ECDSA")),
            ("go", "md5.New") => ("md5", "md5.New", Some("MD5")),
            ("go", "md5.Sum") => ("md5", "md5.Sum", Some("MD5")),
            ("go", "sha1.New") => ("sha1", "sha1.New", Some("SHA1")),
            ("go", "sha1.Sum") => ("sha1", "sha1.Sum", Some("SHA1")),
            ("python", "AES.new") => ("AES", "AES.new", Some("AES")),
            ("python", "RSA.generate") => ("RSA", "RSA.generate", Some("RSA")),
            ("python", "RSA.import_key") => ("RSA", "RSA.import_key", Some("RSA")),
            ("python", "rsa.generate_private_key") => {
                ("rsa", "rsa.generate_private_key", Some("RSA"))
            }
            ("python", "ec.generate_private_key") => ("ec", "ec.generate_private_key", Some("EC")),
            ("python", "hmac.new") => ("hmac", "hmac.new", None),
            ("python", "hmac.digest") => ("hmac", "hmac.digest", None),
            ("ruby", "OpenSSL::Cipher.new") => ("OpenSSL", "OpenSSL::Cipher.new", None),
            ("ruby", "OpenSSL::PKey::RSA.new") => {
                ("OpenSSL", "OpenSSL::PKey::RSA.new", Some("RSA"))
            }
            ("ruby", "OpenSSL::PKey::RSA.generate") => {
                ("OpenSSL", "OpenSSL::PKey::RSA.generate", Some("RSA"))
            }
            ("ruby", "OpenSSL::PKey::EC.new") => ("OpenSSL", "OpenSSL::PKey::EC.new", Some("EC")),
            ("ruby", "OpenSSL::PKey::EC.generate") => {
                ("OpenSSL", "OpenSSL::PKey::EC.generate", Some("EC"))
            }
            ("ruby", "OpenSSL::PKey.read") => ("OpenSSL", "OpenSSL::PKey.read", None),
            ("ruby", "OpenSSL::X509::Certificate.new") => {
                ("OpenSSL", "OpenSSL::X509::Certificate.new", None)
            }
            ("ruby", "OpenSSL::Random.random_bytes") => {
                ("OpenSSL", "OpenSSL::Random.random_bytes", None)
            }
            ("ruby", "OpenSSL::HMAC.hexdigest") => ("OpenSSL", "OpenSSL::HMAC.hexdigest", None),
            ("ruby", "OpenSSL::KDF.hkdf") => ("OpenSSL", "OpenSSL::KDF.hkdf", None),
            ("ruby", "OpenSSL::KDF.pbkdf2_hmac") => ("OpenSSL", "OpenSSL::KDF.pbkdf2_hmac", None),
            ("ruby", "OpenSSL::Digest.digest") => ("OpenSSL", "OpenSSL::Digest.digest", None),
            ("ruby", "OpenSSL::Digest.hexdigest") => ("OpenSSL", "OpenSSL::Digest.hexdigest", None),
            ("ruby", "OpenSSL::Digest::SHA1.digest") => {
                ("OpenSSL", "OpenSSL::Digest::SHA1.digest", Some("SHA1"))
            }
            ("ruby", "OpenSSL::Digest::SHA1.hexdigest") => {
                ("OpenSSL", "OpenSSL::Digest::SHA1.hexdigest", Some("SHA1"))
            }
            ("ruby", "OpenSSL::Digest::SHA1.new") => {
                ("OpenSSL", "OpenSSL::Digest::SHA1.new", Some("SHA1"))
            }
            ("ruby", "OpenSSL::Digest::SHA256.digest") => {
                ("OpenSSL", "OpenSSL::Digest::SHA256.digest", Some("SHA256"))
            }
            ("ruby", "OpenSSL::Digest::SHA256.new") => {
                ("OpenSSL", "OpenSSL::Digest::SHA256.new", Some("SHA256"))
            }
            ("ruby", "OpenSSL::Digest::SHA384.digest") => {
                ("OpenSSL", "OpenSSL::Digest::SHA384.digest", Some("SHA384"))
            }
            ("ruby", "OpenSSL::Digest::SHA384.new") => {
                ("OpenSSL", "OpenSSL::Digest::SHA384.new", Some("SHA384"))
            }
            ("ruby", "OpenSSL::Digest::SHA512.digest") => {
                ("OpenSSL", "OpenSSL::Digest::SHA512.digest", Some("SHA512"))
            }
            ("ruby", "OpenSSL::Digest::SHA512.new") => {
                ("OpenSSL", "OpenSSL::Digest::SHA512.new", Some("SHA512"))
            }
            ("ruby", "OpenSSL::Digest::MD5.digest") => {
                ("OpenSSL", "OpenSSL::Digest::MD5.digest", Some("MD5"))
            }
            ("ruby", "OpenSSL::Digest::MD5.hexdigest") => {
                ("OpenSSL", "OpenSSL::Digest::MD5.hexdigest", Some("MD5"))
            }
            ("ruby", "OpenSSL::Digest::MD5.new") => {
                ("OpenSSL", "OpenSSL::Digest::MD5.new", Some("MD5"))
            }
            ("csharp", "RandomNumberGenerator.Create") => (
                "RandomNumberGenerator",
                "RandomNumberGenerator.Create",
                None,
            ),
            ("csharp", "RandomNumberGenerator.Fill") => {
                ("RandomNumberGenerator", "RandomNumberGenerator.Fill", None)
            }
            ("csharp", "MD5.Create") => ("MD5", "MD5.Create", Some("MD5")),
            ("csharp", "MD5.HashData") => ("MD5", "MD5.HashData", Some("MD5")),
            ("csharp", "SHA1.Create") => ("SHA1", "SHA1.Create", Some("SHA1")),
            ("csharp", "SHA1.HashData") => ("SHA1", "SHA1.HashData", Some("SHA1")),
            ("csharp", "ECDiffieHellman.Create") => (
                "ECDiffieHellman",
                "ECDiffieHellman.Create",
                Some("ECDiffieHellman"),
            ),
            ("csharp", "TripleDES.Create") => ("TripleDES", "TripleDES.Create", Some("TripleDES")),
            ("csharp", "DES.Create") => ("DES", "DES.Create", Some("DES")),
            ("csharp", "Rfc2898DeriveBytes.Pbkdf2") => (
                "Rfc2898DeriveBytes",
                "Rfc2898DeriveBytes.Pbkdf2",
                Some("PBKDF2"),
            ),
            ("rust", "Sha256::new") => ("Sha256", "Sha256::new", Some("SHA256")),
            ("rust", "Sha384::new") => ("Sha384", "Sha384::new", Some("SHA384")),
            ("rust", "Sha512::new") => ("Sha512", "Sha512::new", Some("SHA512")),
            ("python", "hashlib.new") => ("hashlib", "hashlib.new", None),
            ("python", s) => {
                let Some((hash, api, scheme)) = hashlib(s.strip_prefix("hashlib.").unwrap_or(s))
                else {
                    return false;
                };
                (
                    if s.contains('.') { "hashlib" } else { hash },
                    api,
                    Some(scheme),
                )
            }
            ("java", "SecurityUtils.getSignature") => {
                ("SecurityUtils", "SecurityUtils.getSignature", None)
            }
            ("java", "SecurityUtils.getMessageDigest") => {
                ("SecurityUtils", "SecurityUtils.getMessageDigest", None)
            }
            ("java", "SecurityUtils.getEDDSASigner") => (
                "SecurityUtils",
                "SecurityUtils.getEDDSASigner",
                Some("EdDSA"),
            ),
            ("rust", "Sha256Context::new") => {
                ("Sha256Context", "Sha256Context::new", Some("SHA256"))
            }
            ("rust", "Sha256::digest") => ("Sha256", "Sha256::digest", Some("SHA256")),
            ("rust", "Sha384::digest") => ("Sha384", "Sha384::digest", Some("SHA384")),
            ("rust", "Sha512::digest") => ("Sha512", "Sha512::digest", Some("SHA512")),
            ("ruby", "OpenSSL::HMAC.digest") => ("OpenSSL", "OpenSSL::HMAC.digest", None),
            ("ruby", "OpenSSL::Digest.new") => ("OpenSSL", "OpenSSL::Digest.new", None),
            ("ruby", "OpenSSL::Digest::SHA256.hexdigest") => (
                "OpenSSL",
                "OpenSSL::Digest::SHA256.hexdigest",
                Some("SHA256"),
            ),
            ("ruby", "OpenSSL::Digest::SHA384.hexdigest") => (
                "OpenSSL",
                "OpenSSL::Digest::SHA384.hexdigest",
                Some("SHA384"),
            ),
            ("ruby", "OpenSSL::Digest::SHA512.hexdigest") => (
                "OpenSSL",
                "OpenSSL::Digest::SHA512.hexdigest",
                Some("SHA512"),
            ),
            ("php", name) => {
                if children(args)
                    .iter()
                    .any(|v| v.kind() == "variadic_placeholder")
                {
                    return false;
                }
                let Some(api) = php_api(name) else {
                    return false;
                };
                // A namespaced definition cannot replace an explicit global call.
                if imports.php_functions.contains(api)
                    && !(name.starts_with('\\') && imports.php_namespaces == 1)
                {
                    return false;
                }
                if !name.starts_with('\\') {
                    if imports.php_namespaces > 1 || imports.php_alias_risk {
                        return false;
                    }
                    match imports.bindings.get(api) {
                        Some(Some(site)) if site.end_byte() <= n.start_byte() => {
                            php_import = Some(self.pos.site(*site, 0));
                        }
                        None if imports.php_namespaces == 0 => {}
                        None if imports.php_scope.is_some() && php_method_builtin(n, args, api) => {
                            php_fallback = true;
                        }
                        _ => return false,
                    }
                }
                (
                    "",
                    api,
                    api.starts_with("sodium_crypto_sign_").then_some("Ed25519"),
                )
            }
            ("csharp", "SHA256.Create") => ("SHA256", "SHA256.Create", Some("SHA256")),
            ("csharp", "SHA256.HashData") => ("SHA256", "SHA256.HashData", Some("SHA256")),
            ("csharp", "SHA384.Create") => ("SHA384", "SHA384.Create", Some("SHA384")),
            ("csharp", "SHA384.HashData") => ("SHA384", "SHA384.HashData", Some("SHA384")),
            ("csharp", "SHA512.Create") => ("SHA512", "SHA512.Create", Some("SHA512")),
            ("csharp", "SHA512.HashData") => ("SHA512", "SHA512.HashData", Some("SHA512")),
            ("csharp", "RSA.Create") => ("RSA", "RSA.Create", Some("RSA")),
            ("csharp", "ECDsa.Create") => ("ECDsa", "ECDsa.Create", Some("ECDSA")),
            ("csharp", "Aes.Create") => ("Aes", "Aes.Create", Some("AES")),
            ("csharp", "RandomNumberGenerator.GetBytes") => (
                "RandomNumberGenerator",
                "RandomNumberGenerator.GetBytes",
                None,
            ),
            ("c" | "cpp", "EVP_PKEY_keygen_init" | "EVP_PKEY_keygen" | "EVP_PKEY_generate")
                if !imports.bindings.contains_key("evp")
                    && imports.bindings.contains_key("openssl/pem.h") =>
            {
                let (api, arity) = match name {
                    "EVP_PKEY_keygen_init" => ("EVP_PKEY_keygen_init", 1),
                    "EVP_PKEY_keygen" => ("EVP_PKEY_keygen", 2),
                    _ => ("EVP_PKEY_generate", 2),
                };
                if children(args).len() != arity {
                    return false;
                }
                ("evp", api, None)
            }
            ("c" | "cpp", "EVP_PKEY_CTX_new_id") if !imports.bindings.contains_key("evp") => {
                ("evp", "EVP_PKEY_CTX_new_id", None)
            }
            ("c" | "cpp", "EVP_PKEY_CTX_new") => ("evp", "EVP_PKEY_CTX_new", None),
            ("c" | "cpp", "EVP_PKEY_sign_init") => ("evp", "EVP_PKEY_sign_init", None),
            ("c" | "cpp", "EVP_PKEY_verify_init") => ("evp", "EVP_PKEY_verify_init", None),
            ("c" | "cpp", "EVP_PKEY_encrypt") => ("evp", "EVP_PKEY_encrypt", None),
            ("c" | "cpp", "EVP_PKEY_decrypt") => ("evp", "EVP_PKEY_decrypt", None),
            ("c" | "cpp", "EVP_PKEY_derive") => ("evp", "EVP_PKEY_derive", None),
            ("c" | "cpp", "EVP_DigestUpdate") => ("evp", "EVP_DigestUpdate", None),
            ("c" | "cpp", "EVP_DigestFinal_ex") => ("evp", "EVP_DigestFinal_ex", None),
            ("c" | "cpp", "EVP_DigestFinal") => ("evp", "EVP_DigestFinal", None),
            ("c" | "cpp", "EVP_Digest") => ("evp", "EVP_Digest", None),
            ("c" | "cpp", "EVP_DigestInit") => ("evp", "EVP_DigestInit", None),
            ("c" | "cpp", "EVP_DigestSignUpdate") => ("evp", "EVP_DigestSignUpdate", None),
            ("c" | "cpp", "EVP_DigestSignFinal") => ("evp", "EVP_DigestSignFinal", None),
            ("c" | "cpp", "EVP_DigestVerifyUpdate") => ("evp", "EVP_DigestVerifyUpdate", None),
            ("c" | "cpp", "EVP_DigestVerifyFinal") => ("evp", "EVP_DigestVerifyFinal", None),
            ("c" | "cpp", "EVP_EncryptUpdate") => ("evp", "EVP_EncryptUpdate", None),
            ("c" | "cpp", "EVP_EncryptFinal_ex") => ("evp", "EVP_EncryptFinal_ex", None),
            ("c" | "cpp", "EVP_EncryptFinal") => ("evp", "EVP_EncryptFinal", None),
            ("c" | "cpp", "EVP_DecryptUpdate") => ("evp", "EVP_DecryptUpdate", None),
            ("c" | "cpp", "EVP_DecryptFinal_ex") => ("evp", "EVP_DecryptFinal_ex", None),
            ("c" | "cpp", "EVP_DecryptFinal") => ("evp", "EVP_DecryptFinal", None),
            ("c" | "cpp", "EVP_CipherInit_ex") => ("evp", "EVP_CipherInit_ex", None),
            ("c" | "cpp", "EVP_CipherUpdate") => ("evp", "EVP_CipherUpdate", None),
            ("c" | "cpp", "EVP_CipherFinal_ex") => ("evp", "EVP_CipherFinal_ex", None),
            ("c" | "cpp", "EVP_Cipher") => ("evp", "EVP_Cipher", None),
            ("c" | "cpp", "EVP_EncryptInit") => ("evp", "EVP_EncryptInit", None),
            ("c" | "cpp", "EVP_DecryptInit") => ("evp", "EVP_DecryptInit", None),
            ("c" | "cpp", "EVP_CipherInit") => ("evp", "EVP_CipherInit", None),
            ("c" | "cpp", "EVP_EncryptInit_ex2") => ("evp", "EVP_EncryptInit_ex2", None),
            ("c" | "cpp", "EVP_DecryptInit_ex2") => ("evp", "EVP_DecryptInit_ex2", None),
            ("c" | "cpp", "EVP_CipherInit_ex2") => ("evp", "EVP_CipherInit_ex2", None),
            ("c" | "cpp", "EVP_DigestInit_ex2") => ("evp", "EVP_DigestInit_ex2", None),
            ("c" | "cpp", "EVP_md5") => ("evp", "EVP_md5", Some("MD5")),
            ("c" | "cpp", "EVP_aes_128_cbc") => ("evp", "EVP_aes_128_cbc", Some("AES")),
            ("c" | "cpp", "EVP_aes_192_cbc") => ("evp", "EVP_aes_192_cbc", Some("AES")),
            ("c" | "cpp", "EVP_aes_256_cbc") => ("evp", "EVP_aes_256_cbc", Some("AES")),
            ("c" | "cpp", "EVP_aes_128_gcm") => ("evp", "EVP_aes_128_gcm", Some("AES")),
            ("c" | "cpp", "EVP_aes_192_gcm") => ("evp", "EVP_aes_192_gcm", Some("AES")),
            ("c" | "cpp", "EVP_aes_256_gcm") => ("evp", "EVP_aes_256_gcm", Some("AES")),
            ("c" | "cpp", "EVP_aes_128_ctr") => ("evp", "EVP_aes_128_ctr", Some("AES")),
            ("c" | "cpp", "EVP_aes_192_ctr") => ("evp", "EVP_aes_192_ctr", Some("AES")),
            ("c" | "cpp", "EVP_aes_256_ctr") => ("evp", "EVP_aes_256_ctr", Some("AES")),
            ("c" | "cpp", "RAND_bytes") => ("openssl/rand.h", "RAND_bytes", None),
            ("c" | "cpp", "SHA1") => ("openssl/sha.h", "SHA1", Some("SHA1")),
            ("c" | "cpp", "SHA224") => ("openssl/sha.h", "SHA224", Some("SHA224")),
            ("c" | "cpp", "SHA256") => ("openssl/sha.h", "SHA256", Some("SHA256")),
            ("c" | "cpp", "SHA384") => ("openssl/sha.h", "SHA384", Some("SHA384")),
            ("c" | "cpp", "SHA512") => ("openssl/sha.h", "SHA512", Some("SHA512")),
            ("c" | "cpp", "SHA1_Init") => ("openssl/sha.h", "SHA1_Init", Some("SHA1")),
            ("c" | "cpp", "SHA224_Init") => ("openssl/sha.h", "SHA224_Init", Some("SHA224")),
            ("c" | "cpp", "SHA256_Init") => ("openssl/sha.h", "SHA256_Init", Some("SHA256")),
            ("c" | "cpp", "SHA384_Init") => ("openssl/sha.h", "SHA384_Init", Some("SHA384")),
            ("c" | "cpp", "SHA512_Init") => ("openssl/sha.h", "SHA512_Init", Some("SHA512")),
            ("c" | "cpp", "SHA1_Update") => ("openssl/sha.h", "SHA1_Update", Some("SHA1")),
            ("c" | "cpp", "SHA224_Update") => ("openssl/sha.h", "SHA224_Update", Some("SHA224")),
            ("c" | "cpp", "SHA256_Update") => ("openssl/sha.h", "SHA256_Update", Some("SHA256")),
            ("c" | "cpp", "SHA384_Update") => ("openssl/sha.h", "SHA384_Update", Some("SHA384")),
            ("c" | "cpp", "SHA512_Update") => ("openssl/sha.h", "SHA512_Update", Some("SHA512")),
            ("c" | "cpp", "SHA1_Final") => ("openssl/sha.h", "SHA1_Final", Some("SHA1")),
            ("c" | "cpp", "SHA224_Final") => ("openssl/sha.h", "SHA224_Final", Some("SHA224")),
            ("c" | "cpp", "SHA256_Final") => ("openssl/sha.h", "SHA256_Final", Some("SHA256")),
            ("c" | "cpp", "SHA384_Final") => ("openssl/sha.h", "SHA384_Final", Some("SHA384")),
            ("c" | "cpp", "SHA512_Final") => ("openssl/sha.h", "SHA512_Final", Some("SHA512")),
            ("c" | "cpp", "HMAC") => ("openssl/hmac.h", "HMAC", None),
            ("c" | "cpp", "HMAC_Init_ex") => ("openssl/hmac.h", "HMAC_Init_ex", None),
            ("c" | "cpp", "HMAC_Update") => ("openssl/hmac.h", "HMAC_Update", None),
            ("c" | "cpp", "HMAC_Final") => ("openssl/hmac.h", "HMAC_Final", None),
            ("c" | "cpp", "RSA_generate_key_ex") => {
                ("openssl/rsa.h", "RSA_generate_key_ex", Some("RSA"))
            }
            ("c" | "cpp", "RSA_sign") => ("openssl/rsa.h", "RSA_sign", Some("RSA")),
            ("c" | "cpp", "RSA_verify") => ("openssl/rsa.h", "RSA_verify", Some("RSA")),
            ("c" | "cpp", "RSA_public_encrypt") => {
                ("openssl/rsa.h", "RSA_public_encrypt", Some("RSA"))
            }
            ("c" | "cpp", "RSA_private_decrypt") => {
                ("openssl/rsa.h", "RSA_private_decrypt", Some("RSA"))
            }
            ("c" | "cpp", "EVP_PKEY_sign") => ("evp", "EVP_PKEY_sign", None),
            ("c" | "cpp", "EVP_PKEY_verify") => ("evp", "EVP_PKEY_verify", None),
            ("c" | "cpp", "EVP_DigestSign") => ("evp", "EVP_DigestSign", None),
            ("c" | "cpp", "EVP_DigestVerify") => ("evp", "EVP_DigestVerify", None),
            ("c" | "cpp", "EVP_DigestSignInit" | "EVP_DigestVerifyInit")
                if !imports.bindings.contains_key("evp")
                    || self.module.declaration_gap.is_some()
                    || self.owner(n).is_err() =>
            {
                (
                    "evp",
                    if name == "EVP_DigestSignInit" {
                        "EVP_DigestSignInit"
                    } else {
                        "EVP_DigestVerifyInit"
                    },
                    None,
                )
            }
            ("c" | "cpp", "EVP_sha1") => ("evp", "EVP_sha1", Some("SHA1")),
            ("c" | "cpp", "EVP_sha224") => ("evp", "EVP_sha224", Some("SHA224")),
            ("c" | "cpp", "EVP_sha256") => ("evp", "EVP_sha256", Some("SHA256")),
            ("c" | "cpp", "EVP_sha384") => ("evp", "EVP_sha384", Some("SHA384")),
            ("c" | "cpp", "EVP_sha512") => ("evp", "EVP_sha512", Some("SHA512")),
            ("c" | "cpp", "EVP_DigestInit_ex") => ("evp", "EVP_DigestInit_ex", None),
            ("c" | "cpp", "EVP_EncryptInit_ex") => ("evp", "EVP_EncryptInit_ex", None),
            ("c" | "cpp", "EVP_DecryptInit_ex") => ("evp", "EVP_DecryptInit_ex", None),
            ("c" | "cpp", "EVP_MD_fetch") => ("evp", "EVP_MD_fetch", None),
            ("c" | "cpp", "EVP_CIPHER_fetch") => ("evp", "EVP_CIPHER_fetch", None),
            ("c" | "cpp", "PKCS5_PBKDF2_HMAC") => ("evp", "PKCS5_PBKDF2_HMAC", Some("PBKDF2")),
            _ => return false,
        };
        let key = if lang == "csharp" {
            "Cryptography"
        } else {
            root
        };
        let at = self.pos.site(n, 0);
        let source = if matches!(lang, "ruby" | "php") {
            n
        } else if let Some(Some(import)) = imports.bindings.get(key) {
            *import
        } else if root == "evp" && !imports.bindings.contains_key("evp") {
            // The digest header only supplies digest functions. For a
            // sibling header defer checking its import until collection ends.
            if let Some(Some(header)) = imports.bindings.get("openssl/digest.h").filter(|_| {
                api.starts_with("EVP_sha")
                    || matches!(
                        api,
                        "EVP_DigestInit_ex"
                            | "EVP_DigestUpdate"
                            | "EVP_DigestFinal_ex"
                            | "EVP_Digest"
                            | "EVP_md5"
                    )
            }) {
                *header
            } else if let Some(Some(header)) = imports.bindings.get("openssl/pem.h").filter(|_| {
                // An indirect OpenSSL header alone does not identify an EVP call.
                evp_owner(n)
                    .and_then(|p| imports.evp_types.get(&p.id()))
                    .is_some_and(|&at| at < n.start_byte())
            }) {
                *header
            } else {
                let Some(Some(header)) = imports.bindings.get("quoted/header") else {
                    return false;
                };
                // Earlier macros can disable the sibling's include guard.
                // Later API redefinitions are checked by OpenSslBindings.
                if imports
                    .first_macro
                    .is_some_and(|offset| offset < header.start_byte())
                {
                    return false;
                }
                let Some(path) = field(*header, "path") else {
                    return false;
                };
                let raw = self.text(path);
                if !pqc_scan_core::crypto_graph::public_module_literal(raw)
                    || raw.contains(['/', '\\'])
                {
                    return false;
                }
                let filename = &raw[1..raw.len() - 1];
                if !c_syntax::header(filename) {
                    return false;
                }
                self.module.evp_via = Some((filename.into(), self.pos.site(*header, 0)));
                *header
            }
        } else {
            return false;
        };
        // Conditional C code can change both visibility and symbol identity.
        let c_family = matches!(lang, "c" | "cpp");
        let mut conditional = false;
        if c_family {
            if imports
                .damaged_from
                .is_some_and(|start| start <= n.start_byte())
            {
                return false;
            }
            let mut inside_body = true;
            let mut features = BTreeSet::new();
            for (depth, p) in std::iter::successors(n.parent(), Node::parent)
                .take(65)
                .enumerate()
            {
                if depth == 64 {
                    self.module.overflow.get_or_insert(at);
                    return true;
                }
                if imports.inherited.contains(&p.id())
                    || p.is_error()
                    || p.has_error()
                        && matches!(
                            p.kind(),
                            "function_definition"
                                | "class_specifier"
                                | "struct_specifier"
                                | "lambda_expression"
                                | "namespace_definition"
                        )
                {
                    return false;
                }
                if p.kind() == "function_definition" {
                    inside_body = false;
                }
                if p.kind().starts_with("preproc_") && !self.guard.is_some_and(|(g, _)| p == g) {
                    if inside_body
                        && !imports.opaque_macro
                        && c_syntax::feature_test(p, self.ctx.text, &imports.macros, &mut features)
                        && field(p, "condition")
                            .is_none_or(|cond| n.start_byte() >= cond.end_byte())
                    {
                        conditional = true;
                        continue;
                    }
                    self.module.record_stop(at, Reason::Unsupported);
                    return true;
                }
            }
        }
        let available = if c_family {
            let openssl = self
                .openssl
                .get_or_insert_with(|| OpenSslBindings::new(self.ctx));
            !self.blocked.contains(api)
                && field(n, "function")
                    .is_some_and(|f| f.kind() == "identifier" && openssl.available(api, f))
        } else {
            (lang != "rust" || root == "Sha256Context" || imports.sha2_digest)
                && !imports.wildcard
                && !imports.blocked.contains(root)
                // For an explicit hashlib import the per-identifier pass
                // requires every use to be a qualified call. An enclosing
                // except clause alone is not evidence of reassignment.
                && (lang == "ruby"
                    || lang == "python" && root == "hashlib"
                    || !self.blocked.contains(root))
                && !self.module.exports.contains_key(root)
        };
        if !available || source.start_byte() > n.start_byte() {
            self.module.record_stop(at, Reason::Ambiguous);
            return true;
        }
        let Some(owner) = self.direct_owner(n) else {
            self.module.record_stop(at, Reason::Unsupported);
            return true;
        };
        let selector = api.starts_with("EVP_sha");
        let scheme = if selector
            && n.parent().and_then(|a| a.parent()).is_some_and(|outer| {
                let outer_site = self.pos.site(outer, 0);
                self.module.calls.iter().any(|c| {
                    c.at == outer_site
                        && matches!(
                            c.target,
                            Target::Api {
                                method: "EVP_DigestSignInit" | "EVP_DigestVerifyInit",
                                scheme: Scheme::Literal(_),
                                ..
                            }
                        )
                        && field(outer, "arguments").and_then(|a| children(a).get(2).copied())
                            == Some(n)
                })
            }) {
            // The enclosing signature API already recorded this selector.
            Scheme::ContextOnly
        } else if let Some(label) = scheme {
            Scheme::Literal(vec![(label.into(), at.clone())])
        } else if matches!(
            api,
            "SecurityUtils.getSignature" | "SecurityUtils.getMessageDigest"
        ) && self.module.declaration_gap.is_none()
            && single(args).is_some_and(|v| {
                v.kind() == "field_access"
                    && field(v, "object").is_some_and(|obj| {
                        obj.kind() == "identifier"
                            && !self.module.exports.contains_key(self.text(obj))
                    })
            })
        {
            self.scheme(api, &children(args), 0)
                .unwrap_or(Scheme::Unknown)
        } else if api == "hashlib.new" {
            let values = children(args);
            values
                .first()
                .filter(|v| v.kind() == "string")
                .and_then(|v| {
                    let raw = self.text(*v);
                    let name = raw
                        .strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .or_else(|| raw.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))?;
                    let (_, _, label) = hashlib(name)?;
                    Some(Scheme::Literal(vec![(label.into(), self.pos.site(*v, 1))]))
                })
                .unwrap_or(Scheme::Unknown)
        } else if matches!(
            api,
            "EVP_PKEY_CTX_new_id"
                | "EVP_PKEY_keygen_init"
                | "EVP_PKEY_keygen"
                | "EVP_PKEY_generate"
                | "EVP_PKEY_sign"
                | "EVP_PKEY_verify"
                | "EVP_DigestSign"
                | "EVP_DigestVerify"
                | "EVP_DigestSignInit"
                | "EVP_DigestVerifyInit"
        ) {
            // No algorithm follows from a context pointer or message bytes.
            Scheme::Unknown
        } else if root == "jwt" {
            let values = children(args);
            if values.len() == 3 {
                self.scheme(api, &values, 2)
                    .filter(|s| matches!(s, Scheme::Literal(_)))
                    .unwrap_or(Scheme::Unknown)
            } else {
                Scheme::Unknown
            }
        } else if matches!(
            api,
            "EVP_DigestInit_ex" | "EVP_EncryptInit_ex" | "EVP_DecryptInit_ex"
        ) {
            // The first argument is a context. A nested direct digest selector
            // provides its own evidence; do not infer from the context.
            if api == "EVP_DigestInit_ex"
                && children(args).get(1).is_some_and(|v| {
                    matches!(
                        self.ctx.source(*v),
                        "EVP_sha1()"
                            | "EVP_sha224()"
                            | "EVP_sha256()"
                            | "EVP_sha384()"
                            | "EVP_sha512()"
                    ) && field(*v, "function").is_some_and(|f| {
                        self.openssl
                            .as_ref()
                            .is_some_and(|o| o.available(self.ctx.source(f), f))
                    })
                })
            {
                Scheme::ContextOnly
            } else {
                Scheme::Unknown
            }
        } else if api.starts_with("RandomNumberGenerator.")
            || matches!(
                api,
                "RAND_bytes" | "OpenSSL::Random.random_bytes" | "hash_update" | "hash_final"
            )
        {
            Scheme::ContextOnly
        } else if lang == "php" && api.starts_with("openssl_") {
            Scheme::Unknown
        } else if c_family && !matches!(api, "EVP_MD_fetch" | "EVP_CIPHER_fetch")
            || lang == "go"
            || lang == "python"
            || lang == "ruby"
                && !matches!(
                    api,
                    "OpenSSL::Digest.new"
                        | "OpenSSL::HMAC.digest"
                        | "OpenSSL::HMAC.hexdigest"
                        | "OpenSSL::Digest.digest"
                        | "OpenSSL::Digest.hexdigest"
                )
        {
            Scheme::ContextOnly
        } else {
            let index = usize::from(matches!(api, "EVP_MD_fetch" | "EVP_CIPHER_fetch"));
            let label = children(args)
                .get(index)
                .copied()
                .and_then(|v| {
                    if v.kind() == "argument" {
                        single(v)
                    } else {
                        Some(v)
                    }
                })
                .and_then(|v| {
                    let raw = self.text(v);
                    let label = raw
                        .strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .or_else(|| raw.strip_prefix('\'')?.strip_suffix('\''))?;
                    matches!(
                        label,
                        "SHA-1"
                            | "SHA-256"
                            | "SHA-384"
                            | "SHA-512"
                            | "SHA1"
                            | "SHA256"
                            | "SHA384"
                            | "SHA512"
                            | "sha256"
                            | "sha384"
                            | "sha512"
                    )
                    .then(|| (label.to_owned(), self.pos.site(v, 1)))
                });
            label
                .map(|v| Scheme::Literal(vec![v]))
                .unwrap_or(Scheme::Unknown)
        };
        let import = php_import.unwrap_or_else(|| self.pos.site(source, 0));
        // record_call can replace a lower-priority fact at capacity. Preserve
        // the binding restrictions for every API it can still admit.
        if self.module.calls.len() < MAX_FACTS
            || self
                .module
                .calls
                .iter()
                .any(|c| !matches!(c.target, Target::Api { .. }))
        {
            if php_fallback {
                self.module.php_fallback.insert(at.clone());
            }
            if c_family
                && field(source, "path")
                    .is_some_and(|p| self.text(p).starts_with("<wolfssl/openssl/"))
            {
                self.module.compatibility_headers.insert(import.clone());
            }
            if conditional {
                self.module.conditional_calls.insert(at.clone());
            }
        }
        self.module.record_call(Call {
            owner,
            at,
            target: Target::Api {
                method: api,
                import,
                scheme,
            },
            java_arity: None,
        });
        true
    }
}
