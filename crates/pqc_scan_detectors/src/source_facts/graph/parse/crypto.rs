//! Explicit Node bindings and direct Web Crypto interface references.
use super::*;

// A platform guard may disable the module but cannot substitute another
// provider. Keep the import evidence on the actual loader expression.
fn node_loader<'a>(ctx: &Context<'a, '_>, value: Node<'a>) -> Option<Node<'a>> {
    let loader = if value.kind() == "ternary_expression"
        && value.child_by_field_name("alternative")?.kind() == "null"
    {
        value.child_by_field_name("consequence")?
    } else {
        value
    };
    matches!(
        ctx.source(loader),
        "require('crypto')"
            | "require(\"crypto\")"
            | "require('node:crypto')"
            | "require(\"node:crypto\")"
    )
    .then_some(loader)
}

// Resolve a Node namespace only when all references are direct member
// calls. A computed write or an escaped alias invalidates that identity.
pub(super) fn node_escapes(ctx: &Context<'_, '_>) -> BTreeSet<usize> {
    let mut escaped = BTreeSet::new();
    for &n in &ctx.nodes {
        if !matches!(
            n.kind(),
            "identifier"
                | "shorthand_property_identifier"
                | "shorthand_property_identifier_pattern"
        ) {
            continue;
        }
        let Some(binding) = ctx.lookup(n, ctx.source(n)) else {
            continue;
        };
        if binding.id == n.id()
            || !(binding.imported.as_deref() == Some("@crypto")
                || binding.value.and_then(|v| node_loader(ctx, v)).is_some())
        {
            continue;
        }
        let direct = n
            .parent()
            .filter(|p| {
                p.kind() == "member_expression" && p.child_by_field_name("object") == Some(n)
            })
            .is_some_and(|member| {
                member.parent().is_some_and(|p| {
                    p.kind() == "call_expression"
                        && p.child_by_field_name("function") == Some(member)
                })
            });
        let feature_check = n.parent().is_some_and(|p| {
            p.kind() == "subscript_expression"
                && p.child_by_field_name("object") == Some(n)
                && p.parent().is_some_and(|u| {
                    u.kind() == "unary_expression"
                        && u.child(0).is_some_and(|op| op.kind() == "typeof")
                })
        });
        if !direct && !feature_check {
            escaped.insert(binding.id);
        }
    }
    escaped
}

// A CommonJS module can guard its only loader with a platform check.
// Link only the one explicit assignment to a previously empty local.
// The graph says nothing about whether the branch ran.
pub(super) fn node_assignment(ctx: &Context<'_, '_>, pos: &Positions<'_>) -> Option<(usize, Site)> {
    let mut declaration = None;
    let mut source = None;
    for &n in &ctx.nodes {
        if javascript::other_require_use(n, ctx.text) {
            return None;
        }
        if !matches!(
            n.kind(),
            "identifier"
                | "shorthand_property_identifier"
                | "shorthand_property_identifier_pattern"
        ) || ctx.source(n) != "crypto"
        {
            continue;
        }
        let parent = n.parent()?;
        match parent.kind() {
            "variable_declarator"
                if parent.child_by_field_name("name") == Some(n)
                    && parent.child_by_field_name("value").is_none()
                    && declaration.is_none()
                    && parent.parent()?.parent()?.kind() == "program" =>
            {
                declaration = Some(n.id())
            }
            "assignment_expression"
                if parent.child_by_field_name("left") == Some(n)
                    && source.is_none()
                    && declaration.is_some() =>
            {
                let value = parent.child_by_field_name("right")?;
                let guard = parent.parent()?.parent()?;
                if guard.kind() != "statement_block"
                    || guard.parent()?.kind() != "if_statement"
                    || guard.parent()?.parent()?.kind() != "program"
                    || !matches!(
                        ctx.source(value),
                        "require('crypto')"
                            | "require(\"crypto\")"
                            | "require('node:crypto')"
                            | "require(\"node:crypto\")"
                    )
                {
                    return None;
                }
                source = Some(pos.site(value, 0));
            }
            "member_expression"
                if parent.child_by_field_name("object") == Some(n) && source.is_some() =>
            {
                let next = parent.parent()?;
                let property = parent.child_by_field_name("property")?;
                if !matches!(ctx.source(property), "pbkdf2" | "pbkdf2Sync") {
                    return None;
                }
                let read = next.kind() == "call_expression"
                    && next.child_by_field_name("function") == Some(parent)
                    || next.kind() == "binary_expression"
                    || next.kind() == "member_expression"
                        && next
                            .child_by_field_name("property")
                            .is_some_and(|p| ctx.source(p) == "length");
                if !read {
                    return None;
                }
            }
            _ => return None,
        }
    }
    Some((declaration?, source?))
}

// A read-only TypeScript cast can coexist with direct calls. It is not
// authority for a separate call through the alias.
fn readonly_subtle_alias(ctx: &Context<'_, '_>, member: Node<'_>) -> bool {
    let Some(cast) = member.parent().filter(|n| n.kind() == "as_expression") else {
        return false;
    };
    let Some(var) = cast.parent().filter(|n| {
        n.kind() == "variable_declarator" && n.child_by_field_name("value") == Some(cast)
    }) else {
        return false;
    };
    let Some(id) = var
        .child_by_field_name("name")
        .filter(|n| n.kind() == "identifier")
    else {
        return false;
    };
    if var
        .parent()
        .is_none_or(|d| d.child(0).is_none_or(|k| k.kind() != "const"))
    {
        return false;
    }
    ctx.nodes.iter().all(|&n| {
        if n == id || n.kind() == "property_identifier" || ctx.source(n) != ctx.source(id) {
            return true;
        }
        let Some(use_site) = n.parent().filter(|p| {
            p.kind() == "member_expression" && p.child_by_field_name("object") == Some(n)
        }) else {
            return false;
        };
        use_site.parent().is_some_and(|p| {
            p.kind() == "call_expression" && p.child_by_field_name("function") == Some(use_site)
                || p.kind() == "unary_expression"
                    && p.child(0).is_some_and(|k| k.kind() == "typeof")
        })
    })
}

// A bare Web Crypto interface is useful as a syntactic reference only.
// It cannot establish a Node import, a runtime provider or a deployed version.
pub(super) fn direct_webcrypto_uses(ctx: &Context<'_, '_>) -> bool {
    let mut checked_alias = false;
    ctx.nodes.iter().all(|&n| {
        if !matches!(
            n.kind(),
            "identifier"
                | "property_identifier"
                | "shorthand_property_identifier_pattern"
                | "shorthand_property_identifier"
        ) || ctx.source(n) != "crypto"
        {
            return true;
        }
        let Some(member) = n.parent().filter(|v| {
            v.kind() == "member_expression" && v.child_by_field_name("object") == Some(n)
        }) else {
            return false;
        };
        let target = match ctx.source(member) {
            "crypto.subtle"
                if !checked_alias
                    && member.parent().is_some_and(|p| p.kind() == "as_expression") =>
            {
                checked_alias = true;
                return readonly_subtle_alias(ctx, member);
            }
            "crypto.subtle" => member.parent().filter(|v| {
                v.kind() == "member_expression" && v.child_by_field_name("object") == Some(member)
            }),
            "crypto.getRandomValues" | "crypto.randomUUID" => Some(member),
            _ => None,
        };
        target.is_some_and(|v| {
            v.parent().is_some_and(|p| {
                p.kind() == "call_expression" && p.child_by_field_name("function") == Some(v)
            })
        })
    })
}

impl Bindings<'_> {
    pub(super) fn crypto_call<'a>(
        &self,
        ctx: &Context<'a, '_>,
        call: Node<'a>,
        f: Node<'a>,
    ) -> Result<Option<Target>, Reason> {
        let text = ctx.source(f);
        let (method, import) =
            if text.starts_with("crypto.subtle.") || text == "crypto.getRandomValues" {
                let method = match text {
                    "crypto.getRandomValues" => "crypto.getRandomValues",
                    "crypto.subtle.sign" => "crypto.subtle.sign",
                    "crypto.subtle.verify" => "crypto.subtle.verify",
                    "crypto.subtle.digest" => "crypto.subtle.digest",
                    "crypto.subtle.encrypt" => "crypto.subtle.encrypt",
                    "crypto.subtle.decrypt" => "crypto.subtle.decrypt",
                    "crypto.subtle.generateKey" => "crypto.subtle.generateKey",
                    "crypto.subtle.deriveBits" => "crypto.subtle.deriveBits",
                    "crypto.subtle.deriveKey" => "crypto.subtle.deriveKey",
                    "crypto.subtle.importKey" => "crypto.subtle.importKey",
                    "crypto.subtle.exportKey" => "crypto.subtle.exportKey",
                    "crypto.subtle.wrapKey" => "crypto.subtle.wrapKey",
                    "crypto.subtle.unwrapKey" => "crypto.subtle.unwrapKey",
                    _ => return Ok(None),
                };
                if self.webcrypto_uncertain || ctx.lookup(f, "crypto").is_some() {
                    return Err(Reason::Ambiguous);
                }
                (method, self.pos.site(f, 0))
            } else {
                let (id, member) = match f.kind() {
                    "identifier" => (f, None),
                    "member_expression" => {
                        let Some(obj) = f
                            .child_by_field_name("object")
                            .filter(|o| o.kind() == "identifier")
                        else {
                            return Ok(None);
                        };
                        (
                            obj,
                            f.child_by_field_name("property").map(|v| ctx.source(v)),
                        )
                    }
                    _ => return Ok(None),
                };
                let Some(binding) = ctx.lookup(id, ctx.source(id)) else {
                    return Ok(None);
                };
                let assigned = self
                    .node_assignment
                    .as_ref()
                    .filter(|(id, _)| binding.id == *id);
                let commonjs = binding
                    .value
                    .filter(|v| {
                        v.end_byte() <= f.start_byte()
                            && !self.require_uncertain
                            && binding.projection.is_none()
                            && v.parent().is_some_and(|d| {
                                d.kind() == "variable_declarator"
                                    && d.child_by_field_name("name")
                                        .is_some_and(|n| n.kind() == "identifier")
                            })
                    })
                    .and_then(|v| node_loader(ctx, v));
                let name = match (binding.imported.as_deref(), member) {
                    (None, Some(name)) if commonjs.is_some() => name,
                    (None, Some(name)) if assigned.is_some() => name,
                    (Some("@crypto"), Some(name)) => name,
                    (Some(api), None) if api.starts_with("api:") => &api[4..],
                    _ => return Ok(None),
                };
                let method = match name {
                    "createCipheriv" => "crypto.createCipheriv",
                    "createDecipheriv" => "crypto.createDecipheriv",
                    "randomBytes" => "crypto.randomBytes",
                    "sign" => "crypto.sign",
                    "verify" => "crypto.verify",
                    "scrypt" => "crypto.scrypt",
                    "scryptSync" => "crypto.scryptSync",
                    "createHash" => "crypto.createHash",
                    "createHmac" => "crypto.createHmac",
                    "createSign" => "crypto.createSign",
                    "createVerify" => "crypto.createVerify",
                    "generateKeyPair" => "crypto.generateKeyPair",
                    "generateKeyPairSync" => "crypto.generateKeyPairSync",
                    "pbkdf2" => "crypto.pbkdf2",
                    "pbkdf2Sync" => "crypto.pbkdf2Sync",
                    _ => return Ok(None),
                };
                if self.escaped_node.contains(&binding.id)
                    || !ctx.unchanged(binding) && assigned.is_none()
                {
                    return Err(Reason::Ambiguous);
                }
                let import = commonjs
                    .map(|n| self.pos.site(n, 0))
                    .or_else(|| {
                        assigned
                            .map(|(_, s)| s)
                            .or_else(|| self.import_sites.get(&binding.id))
                            .cloned()
                    })
                    .ok_or(Reason::Unsupported)?;
                (method, import)
            };
        let scheme = match method {
            "crypto.subtle.exportKey" | "crypto.getRandomValues" | "crypto.randomBytes" => {
                Scheme::ContextOnly
            }
            "crypto.createCipheriv"
            | "crypto.createDecipheriv"
            | "crypto.sign"
            | "crypto.verify"
            | "crypto.scrypt"
            | "crypto.scryptSync" => Scheme::Unknown,
            "crypto.pbkdf2" | "crypto.pbkdf2Sync" => {
                Scheme::Literal(vec![("PBKDF2".into(), self.pos.site(f, 0))])
            }
            _ => {
                let index = match method {
                    "crypto.subtle.importKey" => 2,
                    "crypto.subtle.wrapKey" | "crypto.subtle.unwrapKey" => 3,
                    _ => 0,
                };
                let value = call.child_by_field_name("arguments").and_then(|args| {
                    let args = children(args);
                    if args.iter().any(|v| v.kind() == "spread_element") {
                        return None;
                    }
                    let arg = *args.get(index)?;
                    let value = if method.starts_with("crypto.subtle.") && arg.kind() == "object" {
                        option(ctx, arg, "name")??
                    } else {
                        arg
                    };
                    let label = literal(ctx.text, value)?;
                    let allowed = match method {
                        "crypto.generateKeyPair" | "crypto.generateKeyPairSync" => matches!(
                            label,
                            "rsa" | "rsa-pss" | "ed25519" | "ed448" | "ec" | "x25519" | "x448"
                        ),
                        "crypto.createHash"
                        | "crypto.createHmac"
                        | "crypto.createSign"
                        | "crypto.createVerify" => matches!(
                            label,
                            "md5"
                                | "sha1"
                                | "sha224"
                                | "SHA1"
                                | "SHA256"
                                | "SHA384"
                                | "SHA512"
                                | "SHA-1"
                                | "SHA-256"
                                | "SHA-384"
                                | "SHA-512"
                                | "sha256"
                                | "sha384"
                                | "sha512"
                                | "RSA-SHA256"
                                | "RSA-SHA384"
                                | "RSA-SHA512"
                        ),
                        _ => matches!(
                            label,
                            "SHA-1"
                                | "SHA-256"
                                | "SHA-384"
                                | "SHA-512"
                                | "sha256"
                                | "sha384"
                                | "sha512"
                                | "RSA-PSS"
                                | "RSA-OAEP"
                                | "RSASSA-PKCS1-v1_5"
                                | "ECDSA"
                                | "ECDH"
                                | "Ed25519"
                                | "AES-CBC"
                                | "AES-GCM"
                                | "AES-KW"
                                | "HKDF"
                                | "PBKDF2"
                                | "HMAC"
                        ),
                    };
                    allowed.then(|| (label.into(), self.pos.site(value, 1)))
                });
                value
                    .map(|v| Scheme::Literal(vec![v]))
                    .unwrap_or(Scheme::Unknown)
            }
        };
        Ok(Some(Target::Api {
            method,
            import,
            scheme,
        }))
    }
}
