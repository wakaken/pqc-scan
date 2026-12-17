use super::*;

pub(super) const JAVA_FACTORIES: &[&str] = &[
    "Signature.getInstance",
    "KeyFactory.getInstance",
    "KeyPairGenerator.getInstance",
    "KeyAgreement.getInstance",
    "KeyGenerator.getInstance",
    "MessageDigest.getInstance",
    "Cipher.getInstance",
    "SecretKeyFactory.getInstance",
    "Mac.getInstance",
    "SecureRandom.getInstance",
    "KeyStore.getInstance",
    "AlgorithmParameters.getInstance",
    "CertificateFactory.getInstance",
    "CertPathBuilder.getInstance",
    "CertPathValidator.getInstance",
    "CertStore.getInstance",
];

impl<'a, 's> Facts<'a, 's, '_> {
    // Do not make a literal visible in the excerpt merely because it is
    // passed to a possible wrapper. Publish it only after resolving the call.
    pub(super) fn java_argument(&self, arg: Node<'a>) -> Option<(String, Site)> {
        if arg.kind() != "string_literal" || arg.byte_range().len() > 80 {
            return None;
        }
        let label = self.text(arg).strip_prefix('"')?.strip_suffix('"')?;
        pqc_scan_core::crypto_graph::java_selector(label)
            .then(|| (label.into(), self.pos.site(arg, 1)))
    }

    pub(super) fn forwards_parameter(&self, n: Node<'a>, args: Node<'a>) -> bool {
        let Some(arg) = single(args).filter(|v| v.kind() == "identifier") else {
            return false;
        };
        let Some(ret) = n.parent().filter(|v| v.kind() == "return_statement") else {
            return false;
        };
        let Some(block) = ret.parent().filter(|b| single(*b) == Some(ret)) else {
            return false;
        };
        let Some(method) = block.parent().filter(|v| v.kind() == "method_declaration") else {
            return false;
        };
        let Some(param) = field(method, "parameters").and_then(single) else {
            return false;
        };
        param.kind() == "formal_parameter"
            && field(param, "type").is_some_and(|t| self.text(t) == "String")
            && field(param, "name").is_some_and(|id| self.text(id) == self.text(arg))
    }

    fn library(&self, name: &str, source: &str) -> Option<Site> {
        let (path, symbol, at) = self.imports.get(name)?;
        (path == source
            && symbol.is_empty()
            && !self.blocked.contains(name)
            && !self.module.exports.contains_key(name))
        .then(|| at.clone())
    }
    pub(super) fn rsa_parameter(&self, body: Node<'a>, name: &str) -> bool {
        field(body, "parameters").is_some_and(|p| {
            children(p).into_iter().any(|param| {
                field(param, "type").is_some_and(|n| self.text(n) == "RSA")
                    && field(param, "name").is_some_and(|n| self.text(n) == name)
            })
        })
    }
    pub(super) fn api(
        &mut self,
        body: Node<'a>,
        name: &str,
        args: Node<'a>,
    ) -> Result<Option<Target>, Reason> {
        let (method, local, source, index, count) = match (self.ctx.language, name) {
            ("java", factory) => {
                let Some(&method) = JAVA_FACTORIES.iter().find(|&&m| m == factory) else {
                    return Ok(None);
                };
                let class = method.strip_suffix(".getInstance").unwrap();
                let package = pqc_scan_core::crypto_graph::api_library(method).unwrap();
                let import = self
                    .library(class, &format!("{package}.{class}"))
                    .ok_or(Reason::Unavailable)?;
                let values = children(args);
                let scheme = match method {
                    // A store type, certificate format or PRNG name is not a signing scheme.
                    "KeyStore.getInstance"
                    | "CertificateFactory.getInstance"
                    | "CertPathBuilder.getInstance"
                    | "CertPathValidator.getInstance"
                    | "CertStore.getInstance"
                    | "SecureRandom.getInstance" => Scheme::ContextOnly,
                    _ if matches!(values.len(), 1 | 2) => {
                        self.scheme(method, &values, 0).unwrap_or(Scheme::Unknown)
                    }
                    _ => Scheme::Unknown,
                };
                return Ok(Some(Target::Api {
                    method,
                    import,
                    scheme,
                }));
            }
            ("go", "rsa.SignPKCS1v15") => ("rsa.SignPKCS1v15", "rsa", "crypto/rsa", 2, 4),
            ("go", "rsa.VerifyPKCS1v15") => ("rsa.VerifyPKCS1v15", "rsa", "crypto/rsa", 1, 4),
            ("go", "rsa.SignPSS") => ("rsa.SignPSS", "rsa", "crypto/rsa", 2, 5),
            ("go", "rsa.VerifyPSS") => ("rsa.VerifyPSS", "rsa", "crypto/rsa", 1, 5),
            ("python", "jwt.encode") => ("jwt.encode", "jwt", "jwt", 2, 3),
            ("python", "jwt.decode") => ("jwt.decode", "jwt", "jwt", 2, 3),
            ("ruby", "JWT.encode") => ("JWT.encode", "jwt", "jwt", 2, 3),
            ("ruby", "JWT.decode") => ("JWT.decode", "jwt", "jwt", 3, 4),
            ("rust", "Header::new") => ("Header::new", "Header", "jsonwebtoken", 0, 1),
            ("rust", "Validation::new") => ("Validation::new", "Validation", "jsonwebtoken", 0, 1),
            ("php", "openssl_sign") => ("openssl_sign", "openssl_sign", "openssl_sign", 3, 4),
            ("php", "openssl_verify") => {
                ("openssl_verify", "openssl_verify", "openssl_verify", 3, 4)
            }
            ("c" | "cpp", "EVP_PKEY_CTX_new_from_name") => {
                ("EVP_PKEY_CTX_new_from_name", "evp", "OpenSSL", 1, 3)
            }
            ("c" | "cpp", "EVP_PKEY_generate") => ("EVP_PKEY_generate", "evp", "OpenSSL", 0, 2),
            ("c" | "cpp", "EVP_PKEY_CTX_new_id") => ("EVP_PKEY_CTX_new_id", "evp", "OpenSSL", 0, 2),
            ("c" | "cpp", "EVP_PKEY_keygen_init") => {
                ("EVP_PKEY_keygen_init", "evp", "OpenSSL", 0, 1)
            }
            ("c" | "cpp", "EVP_PKEY_keygen") => ("EVP_PKEY_keygen", "evp", "OpenSSL", 0, 2),
            ("c" | "cpp", "EVP_DigestSignInit_ex") => {
                ("EVP_DigestSignInit_ex", "evp", "OpenSSL", 2, 7)
            }
            ("c" | "cpp", "EVP_DigestVerifyInit_ex") => {
                ("EVP_DigestVerifyInit_ex", "evp", "OpenSSL", 2, 7)
            }
            ("c" | "cpp", "EVP_DigestSignInit") => ("EVP_DigestSignInit", "evp", "OpenSSL", 2, 5),
            ("c" | "cpp", "EVP_DigestVerifyInit") => {
                ("EVP_DigestVerifyInit", "evp", "OpenSSL", 2, 5)
            }
            ("csharp", _) => {
                let Some((receiver, method)) = name.split_once('.') else {
                    return Ok(None);
                };
                if !self.rsa_parameter(body, receiver) || self.blocked.contains("RSA") {
                    return Ok(None);
                }
                match method {
                    "SignData" => (
                        "RSA.SignData",
                        "Cryptography",
                        "System.Security.Cryptography",
                        1,
                        3,
                    ),
                    "VerifyData" => (
                        "RSA.VerifyData",
                        "Cryptography",
                        "System.Security.Cryptography",
                        2,
                        4,
                    ),
                    _ => return Ok(None),
                }
            }
            _ => return Ok(None),
        };
        let import = self.library(local, source).ok_or(Reason::Unavailable)?;
        if self.module.exports.contains_key(name)
            || (matches!(self.ctx.language, "ruby" | "php" | "c" | "cpp")
                && import.byte_start > self.pos.site(args, 0).byte_start)
        {
            return Err(Reason::Ambiguous);
        }
        if local == "evp" {
            let call = args.parent().ok_or(Reason::Unsupported)?;
            let function = field(call, "function").ok_or(Reason::Unsupported)?;
            let bindings = self
                .openssl
                .get_or_insert_with(|| OpenSslBindings::new(self.ctx));
            if function.kind() != "identifier" || !bindings.available(method, function) {
                return Err(Reason::Ambiguous);
            }
        }
        let values = children(args);
        let scheme = if values.len() == count
            && !values.iter().any(|v| {
                v.kind().contains("splat")
                    || v.kind() == "variadic_argument"
                    || v.kind() == "argument"
                        && (field(*v, "name").is_some() || single(*v).is_none())
            }) {
            match method {
                "EVP_PKEY_CTX_new_id"
                | "EVP_PKEY_CTX_new_from_name"
                | "EVP_PKEY_keygen_init"
                | "EVP_PKEY_keygen"
                | "EVP_PKEY_generate" => self.key_generation(method, args, values[index]),
                _ => self.scheme(method, &values, index),
            }
        } else {
            None
        };
        Ok(Some(Target::Api {
            method,
            import,
            scheme: scheme.unwrap_or(Scheme::Unknown),
        }))
    }
    fn key_generation(&self, method: &str, args: Node<'a>, selector: Node<'a>) -> Option<Scheme> {
        let call = args.parent()?;
        let bindings = self.openssl.as_ref()?;
        // Only a direct registered selector establishes a selection site.
        // An alias or a later use of a context must not duplicate it.
        let raw = self.text(selector);
        let (key, offset) = match method {
            "EVP_PKEY_CTX_new_id"
                if selector.kind() == "identifier"
                    && ident(raw)
                    && raw.starts_with("EVP_PKEY_") =>
            {
                (format!("source.c.selector:evp_id:constant:{raw}"), 0)
            }
            "EVP_PKEY_CTX_new_from_name"
                if selector.kind() == "string_literal" && raw.len() <= 66 =>
            {
                let label = raw.strip_prefix('"')?.strip_suffix('"')?;
                (format!("source.c.selector:evp_name:literal:{label}"), 1)
            }
            "EVP_PKEY_CTX_new_id" | "EVP_PKEY_CTX_new_from_name" => return None,
            _ => {
                bindings.context_algorithm(selector, call.start_byte())?;
                return Some(Scheme::ContextOnly);
            }
        };
        let expected = self.ctx.knowledge_target(&key)?;
        let algorithm = bindings.context_algorithm(call, call.start_byte())?;
        if algorithm != expected || !pqc_scan_core::crypto_graph::valid_scheme_label(&algorithm) {
            return None;
        }
        Some(Scheme::Literal(vec![(
            algorithm,
            self.pos.site(selector, offset),
        )]))
    }

    pub(super) fn scheme(
        &mut self,
        method: &str,
        values: &[Node<'a>],
        index: usize,
    ) -> Option<Scheme> {
        let mut value = values[index];
        if value.kind() == "argument" {
            value = single(value)?;
        }
        if method.starts_with("jwt.") {
            if values[..index]
                .iter()
                .any(|v| v.kind() == "keyword_argument")
            {
                return None;
            }
            if value.kind() == "keyword_argument" {
                let key = if method == "jwt.encode" {
                    "algorithm"
                } else {
                    "algorithms"
                };
                if self.text(field(value, "name")?) != key {
                    return None;
                }
                value = field(value, "value")?;
            }
            if method == "jwt.decode" {
                if value.kind() != "list" {
                    return None;
                }
                value = single(value)?;
            }
        }
        if method == "JWT.decode" {
            if self.text(values[2]) != "true" {
                return None;
            }
            let pair = if value.kind() == "hash" {
                single(value)?
            } else {
                value
            };
            if pair.kind() != "pair" || self.text(field(pair, "key")?) != "algorithm" {
                return None;
            }
            value = field(pair, "value")?;
        }
        if matches!(method, "EVP_DigestSignInit" | "EVP_DigestVerifyInit")
            && value.kind() != "call_expression"
        {
            return None;
        }
        if method.ends_with("Init_ex") && value.kind() == "call_expression" {
            return None;
        }
        if let Some(choice) = self.value(value) {
            return Some(Scheme::Literal(vec![choice]));
        }
        let name = self.text(value);
        if name.len() > 130 || self.blocked.contains(name) {
            return None;
        }
        let at = self.pos.site(value, 0);
        if let Some(Export::Constant(p, label, site)) = self.module.exports.get(name) {
            if self.module.scope.is_none()
                && self.includes.is_empty()
                && !self.imports.contains_key(name)
                && site.byte_start < at.byte_start
            {
                return Some(Scheme::Local(Box::new((
                    p.clone(),
                    at,
                    vec![(label.clone(), site.clone())],
                ))));
            }
        }
        Some(Scheme::Imported(self.reference(name, at.clone()).ok()?, at))
    }

    pub(super) fn value(&mut self, n: Node<'a>) -> Option<(String, Site)> {
        if n.byte_range().len() > 80 {
            return None;
        }
        let raw = self.text(n);
        let lang = self.ctx.language;
        let quoted = matches!(n.kind(), "string" | "string_literal" | "encapsed_string")
            && raw.len() > 2
            && raw.starts_with(['\'', '"'])
            && raw.as_bytes().first() == raw.as_bytes().last();
        let label = match lang {
            "python" | "ruby" | "java" | "php" | "c" | "cpp" if quoted => &raw[1..raw.len() - 1],
            "rust" if self.library("Algorithm", "jsonwebtoken").is_some() => {
                raw.strip_prefix("Algorithm::")?
            }
            "go" if self.library("crypto", "crypto").is_some() => raw.strip_prefix("crypto.")?,
            "csharp"
                if self
                    .library("Cryptography", "System.Security.Cryptography")
                    .is_some()
                    && !self.blocked.contains("HashAlgorithmName") =>
            {
                raw.strip_prefix("HashAlgorithmName.")?
            }
            "php" if self.module.php_namespace => raw.strip_prefix("\\OPENSSL_ALGO_")?,
            "php" => raw.strip_prefix("OPENSSL_ALGO_")?,
            "c" | "cpp" if self.library("evp", "OpenSSL").is_some() => {
                raw.strip_prefix("EVP_")?.strip_suffix("()")?
            }
            _ => return None,
        };
        let allowed = match lang {
            "python" | "ruby" | "rust" => {
                matches!(label, "HS256" | "HS384" | "HS512")
                    || super::super::super::jwt::known_algorithm(self.ctx, label)
            }
            "java" => pqc_scan_core::crypto_graph::java_selector(label),
            _ => matches!(
                label,
                "SHA256" | "SHA384" | "SHA512" | "sha256" | "sha384" | "sha512"
            ),
        };
        if !allowed {
            return None;
        }
        self.visible.insert(n.id());
        Some((
            label.into(),
            self.pos.site(n, if quoted { 1 } else { raw.find(label)? }),
        ))
    }
}
