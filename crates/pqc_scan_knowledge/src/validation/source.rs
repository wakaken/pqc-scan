//! Finite source-adapter descriptors; syntax and state execution remain in Rust.
use crate::{Body, Error, Result};

pub(super) fn binding(body: &Body) -> Result<()> {
    let Body::Detection {
        adapter,
        channel,
        language,
        key,
        values,
        target_ref,
        rule,
        message_ref,
        ..
    } = body
    else {
        return Ok(());
    };
    let binding = Binding {
        adapter,
        channel,
        language,
        key,
        values,
        target_ref,
        rule,
        message_ref,
    };
    validate_metadata(binding)?;
    validate_c_bindings(binding)?;
    binding.validate_language()
}

#[derive(Clone, Copy)]
struct Binding<'a> {
    adapter: &'a str,
    channel: &'a str,
    language: &'a Option<String>,
    key: &'a str,
    values: &'a std::collections::BTreeMap<String, String>,
    target_ref: &'a Option<String>,
    rule: &'a Option<crate::RuleBinding>,
    message_ref: &'a Option<String>,
}

fn identifier(s: &str) -> bool {
    symbol(s, 128, b"_")
}

fn label(v: &str) -> bool {
    !v.is_empty() && v.len() <= 256 && !v.chars().any(char::is_control)
}

fn argument_index(v: &str) -> bool {
    ["0", "1", "2", "3", "4", "5"].contains(&v)
}

fn validate_metadata(binding: Binding<'_>) -> Result<()> {
    identity_reference(binding)?;
    display(binding)?;
    regex_adapter(binding)?;
    source_identity(binding)?;
    c_rule(binding)?;
    advice_flag(binding)?;
    Ok(())
}

fn validate_c_bindings(binding: Binding<'_>) -> Result<()> {
    if binding.adapter != "lookup.v1" {
        return Ok(());
    }
    let Some((kind, name)) = binding.key.split_once(':') else {
        return Ok(());
    };
    let valid = match kind {
        "source.c.include" => binding.c_header("source_type") && binding.include(name),
        "source.library" => binding.library(name),
        "source.configuration" => binding.configuration(name),
        "source.c.api" => return c_api(binding),
        "source.display_api" => return display_api(binding),
        _ => return binding.operation(kind, name),
    };
    if valid {
        Ok(())
    } else {
        Err(Error::InvalidData)
    }
}

impl Binding<'_> {
    fn unbound(&self) -> bool {
        self.adapter == "lookup.v1"
            && self.language.is_none()
            && self.target_ref.is_none()
            && self.rule.is_none()
    }

    fn protocol_identity(&self, key: &str) -> bool {
        let Some((namespace, name)) = key.split_once(':') else {
            return false;
        };
        matches!(
            (self.channel, namespace),
            ("protocol_identifier", "ssh.kex" | "ssh.host_signature")
        ) && symbol(name, 128, b"-_.@")
            && self.values.len() == 2
            && matches!(
                self.values.get("provenance").map(String::as_str),
                Some(
                    "rfc_defined"
                        | "rfc_informational"
                        | "openssh_defined"
                        | "vendor_defined"
                        | "unknown"
                )
            )
            && self.values.get("reference").is_some_and(|v| {
                v.starts_with("https://")
                    && v.len() <= 2048
                    && v.chars().all(|c| !c.is_control() && !c.is_whitespace())
            })
    }

    fn source_reference(&self, id: &str) -> bool {
        self.channel == "source_reference"
            && symbol(id, 64, b"-_")
            && self.values.len() == 4
            && ["edition", "clause", "uri", "scope_limit"].iter().all(|k| {
                self.values.get(*k).is_some_and(|v| {
                    !v.trim().is_empty() && v.len() <= 4096 && !v.chars().any(char::is_control)
                })
            })
            && self
                .values
                .get("uri")
                .is_some_and(|v| v.starts_with("https://"))
    }
}

fn identity_reference(binding: Binding<'_>) -> Result<()> {
    let key = binding.key;
    if !key.starts_with("probe.identity:") && !key.starts_with("provenance.") {
        return Ok(());
    }
    if !binding.unbound() || binding.message_ref.is_some() {
        return Err(Error::InvalidData);
    }
    let valid = if let Some(name) = key.strip_prefix("probe.identity:") {
        binding.protocol_identity(name)
    } else {
        let id = key
            .strip_prefix("provenance.source:")
            .or_else(|| key.strip_prefix("provenance.legacy_source:"))
            .ok_or(Error::UnsupportedCapability)?;
        if matches!(id, "LOCAL026" | "F12" | "F13" | "F14") {
            return Err(Error::UnsupportedCapability);
        }
        binding.source_reference(id)
    };
    if valid {
        Ok(())
    } else {
        Err(Error::InvalidData)
    }
}

fn display(binding: Binding<'_>) -> Result<()> {
    if !binding.key.starts_with("display.") {
        return Ok(());
    }
    if (
        binding.unbound(),
        binding.channel,
        binding.message_ref.as_deref(),
    ) != (true, "lexical", None)
    {
        return Err(Error::InvalidData);
    }
    if let Some(token) = binding.key.strip_prefix("display.token:") {
        let spelling = binding.values.get("spelling").ok_or(Error::InvalidData)?;
        if binding.values.len() != 1
            || !symbol(token, 128, b"-_.")
            || spelling.to_ascii_uppercase() != token
        {
            return Err(Error::InvalidData);
        }
    } else if binding.key != "display.shape:tls_suite" || !binding.values.is_empty() {
        return Err(Error::UnsupportedCapability);
    }
    Ok(())
}

fn regex_adapter(binding: Binding<'_>) -> Result<()> {
    let Binding {
        adapter,
        channel,
        language,
        values,
        rule,
        ..
    } = binding;
    if adapter == "regex.v1"
        && values.contains_key("selector")
        && (values.get("selector").is_none_or(|v| v != "go_import")
            || rule.as_ref().is_none_or(|r| r.kind != "regex")
            || channel != "lexical"
            || language.is_some())
    {
        return Err(Error::UnsupportedCapability);
    }
    Ok(())
}

fn definition_field((field, value): (&String, &String)) -> bool {
    match field.as_str() {
        "top_level" | "binding" => value == "required",
        "qualified_scope" => identifier(value),
        _ => false,
    }
}

fn source_identity(binding: Binding<'_>) -> Result<()> {
    let Some((kind, name)) = binding.key.split_once(':') else {
        return Ok(());
    };
    let valid = match kind {
        "source.c.definition" => {
            symbol(name, 256, b"_") && binding.values.iter().all(definition_field)
        }
        "source.c.conditional" => symbol(name, 256, b"_") && binding.values.is_empty(),
        "inventory.identity" => {
            binding.values.len() == 1
                && binding.values.get("parameters").map(String::as_str) == Some("uninterpreted")
        }
        _ => return Ok(()),
    };
    let header = (
        binding.adapter,
        binding.channel,
        binding.language.as_deref(),
        binding.target_ref.is_some(),
        binding.rule.is_none(),
    );
    if valid && header == ("lookup.v1", "source_api", None, true, true) {
        Ok(())
    } else {
        Err(Error::InvalidData)
    }
}

fn c_rule(binding: Binding<'_>) -> Result<()> {
    let Binding {
        adapter,
        channel,
        language,
        key,
        values,
        target_ref,
        rule,
        ..
    } = binding;
    if adapter == "lookup.v1"
        && key.starts_with("source.c.rule:")
        && (channel != "source_api"
            || language.is_some()
            || target_ref.is_none()
            || rule.is_some()
            || values.len() != 1
            || !values
                .get("rule")
                .is_some_and(|v| matches!(v.as_str(), "C_FAMILY_CRYPTO_API" | "C_FAMILY_PQC_API")))
    {
        return Err(Error::InvalidData);
    }
    Ok(())
}

fn advice_flag(binding: Binding<'_>) -> Result<()> {
    if binding.adapter != "lookup.v1" || !binding.key.starts_with("advice.flag:") {
        return Ok(());
    }
    if (binding.unbound(), binding.channel) != (true, "configuration")
        || !binding.advice_predicate()
    {
        return Err(Error::InvalidData);
    }
    let v = binding.values;
    let field = v.get("field").map(String::as_str);
    let exclusion = v.get("exclude_ecosystem");
    let valid = match (field, exclusion) {
        (Some("profile.dependency_name"), Some(name)) => symbol(name, 64, b"_-"),
        (
            Some(
                "finding.rule_id"
                | "finding.location"
                | "finding.dep_name"
                | "finding.public_label"
                | "profile.dependency_name",
            ),
            None,
        ) => true,
        _ => false,
    };
    if valid && v.len() == 5 + usize::from(exclusion.is_some()) {
        Ok(())
    } else {
        Err(Error::InvalidData)
    }
}

impl Binding<'_> {
    fn advice_predicate(&self) -> bool {
        let v = self.values;
        matches!(
            v.get("operator").map(String::as_str),
            Some("equal" | "prefix" | "contains")
        ) && matches!(
            v.get("case").map(String::as_str),
            Some("sensitive" | "ascii_insensitive")
        ) && v.get("value").is_some_and(|s| label(s))
            && v.get("fact")
                .is_some_and(|s| s.starts_with("reference.") && symbol(s, 128, b"._"))
    }
}

fn symbol(value: &str, max: usize, punctuation: &[u8]) -> bool {
    (1..=max).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || punctuation.contains(&b))
}

impl Binding<'_> {
    fn c_header(&self, channel: &str) -> bool {
        self.channel == channel
            && self.rule.is_none()
            && matches!(self.language.as_deref(), None | Some("c" | "cpp"))
    }

    fn include(&self, name: &str) -> bool {
        let path = name
            .strip_prefix('<')
            .and_then(|s| s.strip_suffix('>'))
            .or_else(|| name.strip_prefix('"').and_then(|s| s.strip_suffix('"')));
        self.target_ref.is_none()
            && path.is_some_and(|p| symbol(p, 254, b"_./-"))
            && self.values.len() == 1
            && self.values.get("label").is_some_and(|v| label(v))
    }

    fn library(&self, name: &str) -> bool {
        self.channel == "source_type"
            && self.rule.is_none()
            && self.target_ref.is_none()
            && label(name)
            && self.values.len() == 1
            && self
                .values
                .get("marker")
                .is_some_and(|v| v.starts_with("library_ref_") && identifier(v))
    }

    fn operation(self, kind: &str, name: &str) -> Result<()> {
        let valid = match kind {
            "source.c.call_effect" => {
                (
                    self.target_ref.as_deref(),
                    self.values.len(),
                    self.values.get("effect").map(String::as_str),
                ) == (None, 1, Some("preserve_bindings"))
                    && symbol(name, 256, b"_:")
            }
            "source.c.constructor" => symbol(name, 256, b"_:") && self.constructor(),
            "source.c.selector" => self.selector(name),
            _ => return self.argument_binding(kind),
        };
        (valid && self.c_header("source_api"))
            .then_some(())
            .ok_or(Error::InvalidData)
    }

    fn argument_binding(self, kind: &str) -> Result<()> {
        let valid = match kind {
            "source.c.operation" => operation_role(self),
            "source.c.output" => output_indices(self),
            "source.c.transfer" => key_transfer(self),
            "source.c.operation_target" => self.target_ref.is_some() && self.values.is_empty(),
            _ => return Ok(()),
        };
        (self.key.len() <= 512 && self.c_header("source_api") && valid)
            .then_some(())
            .ok_or(Error::InvalidData)
    }

    fn selector(&self, name: &str) -> bool {
        let mut parts = name.split(':');
        self.target_ref.is_some()
            && self.values.is_empty()
            && matches!(
                parts.next(),
                Some("evp_id" | "evp_name" | "raw_evp_id" | "raw_evp_name" | "oqs_kem" | "oqs_sig")
            )
            && matches!(parts.next(), Some("literal" | "constant"))
            && parts.next().is_some_and(|s| symbol(s, 128, b"-_"))
            && parts.next().is_none()
    }

    fn configuration(&self, descriptor: &str) -> bool {
        let Some((kind, name)) = descriptor.split_once(':') else {
            return false;
        };
        self.c_header("configuration")
            && self.target_ref.is_none()
            && self.values.len() == 1
            && matches!(kind, "provider" | "property" | "tls_group")
            && symbol(name, 128, b"-_.=")
            && self
                .values
                .get("name")
                .is_some_and(|v| symbol(v, 128, b"-_.="))
    }

    fn constructor(&self) -> bool {
        let field = |name: &str| self.values.get(name).map(String::as_str);
        let role = field("role");
        match (
            field("input"),
            self.values.len(),
            self.target_ref.is_some(),
            field("index"),
        ) {
            (Some("fixed"), 2, true, None) => role == Some("low_level"),
            (Some("tracked"), 4, false, Some("0" | "1")) => {
                role == Some("context") && matches!(field("required_role"), Some("context" | "key"))
            }
            (Some("selector"), 4, false, Some("0" | "1")) => matches!(
                (role, field("selector_kind")),
                (Some("context"), Some("evp_id" | "evp_name"))
                    | (Some("key"), Some("raw_evp_id" | "raw_evp_name"))
                    | (Some("oqs_kem" | "cpp_kem"), Some("oqs_kem"))
                    | (Some("oqs_sig" | "cpp_sig"), Some("oqs_sig"))
            ),
            _ => false,
        }
    }
}

fn operation_role(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    values.len() == 3
        && target_ref.is_none()
        && values
            .get("role")
            .is_some_and(|v| ["key", "context", "oqs_kem", "oqs_sig"].contains(&v.as_str()))
        && values.get("index").is_some_and(|v| argument_index(v))
        && values
            .get("unknown_rule")
            .is_some_and(|v| ["api", "pqc"].contains(&v.as_str()))
}

fn output_indices(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    values.len() == 1
        && target_ref.is_none()
        && values.get("indices").is_some_and(|v| {
            let parts: Vec<_> = v.split(',').collect();
            !parts.is_empty()
                && parts.len() <= 6
                && parts.iter().all(|v| argument_index(v))
                && parts
                    .iter()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
                    == parts.len()
        })
}

fn key_transfer(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    values.len() == 3
        && target_ref.is_none()
        && values
            .get("kind")
            .is_some_and(|v| ["generated_key", "context_from_key"].contains(&v.as_str()))
        && values.get("input_index").is_some_and(|v| argument_index(v))
        && values
            .get("output_index")
            .is_some_and(|v| argument_index(v))
}

fn c_api(binding: Binding<'_>) -> Result<()> {
    let Binding {
        adapter,
        key,
        values,
        ..
    } = binding;
    if adapter == "lookup.v1"
        && key.starts_with("source.c.api:")
        && values.get("role").is_some_and(|v| v == "configuration")
        && (values.len() != 2
            || !values
                .get("configuration_kind")
                .is_some_and(|v| ["provider", "property", "tls_group"].contains(&v.as_str())))
    {
        return Err(Error::InvalidData);
    }
    Ok(())
}

fn display_api(binding: Binding<'_>) -> Result<()> {
    let Binding {
        adapter,
        channel,
        key,
        values,
        target_ref,
        rule,
        ..
    } = binding;
    if adapter == "lookup.v1"
        && key.starts_with("source.display_api:")
        && (channel != "source_api"
            || target_ref.is_some()
            || rule.is_some()
            || !identifier(key.strip_prefix("source.display_api:").unwrap())
            || values.len() != 1
            || !values.get("name").is_some_and(|name| identifier(name)))
    {
        return Err(Error::InvalidData);
    }
    Ok(())
}

fn ruby_key(binding: Binding<'_>) -> bool {
    let key = binding.key;
    {
        let class = |s: &str| s.split("::").all(identifier);
        if let Some(name) = key.strip_prefix("source.ruby.namespace:") {
            identifier(name)
        } else if let Some(name) = key.strip_prefix("source.ruby.class:") {
            class(name)
        } else if let Some(name) = key.strip_prefix("source.ruby.constructor:") {
            name.rsplit_once(':')
                .is_some_and(|(c, m)| class(c) && identifier(m))
        } else if let Some(name) = key.strip_prefix("source.ruby.pqc_call:") {
            name.rsplit_once('.')
                .is_some_and(|(c, m)| class(c) && identifier(m))
        } else {
            false
        }
    }
}

fn jose_options(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    target_ref.is_none()
        && values.len() == 3
        && ["algorithm", "header", "header_algorithm"]
            .iter()
            .all(|field| {
                values.get(*field).is_some_and(|v| {
                    !v.is_empty()
                        && v.len() <= 64
                        && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                })
            })
}

fn jose_values(binding: Binding<'_>) -> bool {
    let key = binding.key;
    let values = binding.values;
    let target_ref = binding.target_ref;
    if key.starts_with("source.jose.module:") || key.starts_with("source.jose.method:") {
        target_ref.is_none() && values.is_empty()
    } else if let Some(name) = key.strip_prefix("source.jose.algorithm:") {
        !name.is_empty() && name.len() <= 64 && target_ref.is_some() && values.is_empty()
    } else if key == "source.jose.options" {
        jose_options(binding)
    } else {
        false
    }
}

fn php_pair(binding: Binding<'_>) -> bool {
    let values = binding.values;
    matches!(
        (
            values.get("first_role").map(String::as_str),
            values.get("second_role").map(String::as_str)
        ),
        (Some("sign"), Some("verify"))
            | (Some("verify"), Some("sign"))
            | (Some("decap"), Some("encap"))
            | (Some("encap"), Some("decap"))
    )
}

fn php_class(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    let role = values.get("role").map(String::as_str);
    let tracking = values.get("track_reference").map(String::as_str);
    let valid = matches!(
        (role, target_ref.is_some(), tracking),
        (
            Some("factory" | "sign" | "verify" | "encap" | "decap"),
            true,
            None
        ) | (Some("compat" | "xml_signature"), false, None)
            | (Some("reference"), _, None)
            | (Some("reference"), true, Some("true"))
    );
    valid
        && values.len() == 3 + usize::from(tracking.is_some())
        && matches!(
            values.get("rule").map(String::as_str),
            Some("PHP_CRYPTO_API" | "PHP_PQC_API" | "PHP_CRYPTO_REFERENCE")
        )
        && values.get("label").is_some_and(|v| label(v))
}

fn php_function(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    let role = values.get("role").map(String::as_str);
    let fields: &[&str] = match role {
        Some("fixed") => &[],
        Some("key_generation") => &["options_index", "options_label", "type_option"],
        Some("signature") => &["key_index", "key_label"],
        Some("agreement") => &[
            "public_key_index",
            "public_key_label",
            "private_key_index",
            "private_key_label",
        ],
        _ => return false,
    };
    let rule = values.get("rule").map(String::as_str);
    let valid = matches!(
        (role == Some("fixed"), target_ref.is_some(), rule),
        (true, true, Some("PHP_CRYPTO_API" | "PHP_PQC_API"))
            | (false, false, Some("PHP_CRYPTO_API"))
    );
    valid && values.get("label").is_some_and(|v| label(v)) && php_arguments(values, fields)
}

fn php_arguments(values: &std::collections::BTreeMap<String, String>, fields: &[&str]) -> bool {
    let output = values.contains_key("output_index");
    if output != values.contains_key("output_label")
        || values.len() != 3 + fields.len() + 2 * usize::from(output)
    {
        return false;
    }
    let output_fields = if output {
        &["output_index", "output_label"][..]
    } else {
        &[]
    };
    fields.iter().chain(output_fields).all(|&field| {
        values.get(field).is_some_and(|v| {
            if field.ends_with("_index") {
                v.parse::<u8>().is_ok_and(|n| n <= 15)
            } else {
                identifier(v)
            }
        })
    })
}

fn php_static(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    target_ref.is_none()
        && match values.get("operation").map(String::as_str) {
            Some("generate") => values.len() == 3 && php_pair(binding),
            Some("import") => values.len() == 1,
            _ => false,
        }
}

fn php_compat(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    target_ref.is_some()
        && match values.get("operation").map(String::as_str) {
            Some("keygen") => values.len() == 1 || (values.len() == 3 && php_pair(binding)),
            Some("sign" | "verify" | "encaps" | "decaps") => values.len() == 1,
            _ => false,
        }
}

fn php_member(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    target_ref.is_none()
        && values.len() == 1
        && values.get("role").is_some_and(|v| {
            matches!(
                v.as_str(),
                "sign" | "verify" | "encapsulate" | "decapsulate"
            )
        })
}

fn csharp_descriptor(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    let role = values.get("role").map(String::as_str);
    let algorithm_role = matches!(
        role,
        Some(
            "classical"
                | "pqc"
                | "construction"
                | "generator"
                | "engine"
                | "signer"
                | "encap"
                | "decap"
                | "rsa_formatter"
                | "rsa_deformatter"
        )
    );
    let reference_role = matches!(
        role,
        Some(
            "official_wrapper"
                | "community_wrapper"
                | "bc_tls"
                | "certificate_chain"
                | "xml_signature"
        )
    );
    values.len() == 2 + usize::from(values.contains_key("label"))
        && values
            .get("label")
            .is_none_or(|v| reference_role && label(v))
        && (algorithm_role || reference_role)
        && (algorithm_role == target_ref.is_some())
        && values.get("rule").is_some_and(|v| {
            matches!(
                v.as_str(),
                "CSHARP_CRYPTO_API" | "CSHARP_PQC_API" | "CSHARP_CRYPTO_REFERENCE"
            )
        })
}

fn csharp_factory(binding: Binding<'_>, rest: &str) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    let mut parts = rest.split(':');
    let (Some(kind), Some(owner), Some(member), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    if owner.is_empty() || member.is_empty() || target_ref.is_some() || values.len() != 2 {
        return false;
    }
    let selector = values.get("selector").map(String::as_str);
    let required = values.get("selector_required").map(String::as_str);
    match (kind, owner, member, selector, required) {
        ("pqc", "*", _, _, _) | ("pqc" | "classical", _, "*", _, _) => false,
        ("classical" | "construction" | "pqc", _, _, Some("none"), Some("false")) => true,
        ("pqc", _, _, Some("argument0"), Some("true" | "false")) => true,
        _ => false,
    }
}

fn node_api(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let valid_role = match values.get("role").map(String::as_str) {
        Some("keypair") => matches!(
            values.get("returns_keypair").map(String::as_str),
            Some("true" | "false")
        ),
        Some("signer_factory") => matches!(
            values.get("operation").map(String::as_str),
            Some("sign" | "verify")
        ),
        Some("reference") => return values.len() == 1,
        _ => return false,
    };
    valid_role
        && values.len() == 3
        && values
            .get("selector_index")
            .is_some_and(|v| argument_index(v))
}

fn node_receiver(binding: Binding<'_>) -> bool {
    let values = binding.values;

    values.len() <= 2
        && values
            .keys()
            .all(|k| ["operation", "key_index"].contains(&k.as_str()))
        && values.get("key_index").is_none_or(|v| argument_index(v))
        && values
            .get("operation")
            .is_some_and(|v| matches!(v.as_str(), "sign" | "verify"))
}

fn node_type(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    target_ref.is_some()
        && values.len() <= 1
        && values
            .iter()
            .all(|(k, v)| ["tracked_rsa", "tracked_key"].contains(&k.as_str()) && v == "true")
}

fn node_factory(binding: Binding<'_>, rest: &str) -> bool {
    let key = binding.key;
    let values = binding.values;
    let target_ref = binding.target_ref;

    let Some((api, prefix)) = rest.split_once(':') else {
        return false;
    };
    let max = if key.starts_with("source.node.factory_literal:") {
        128
    } else {
        64
    };
    symbol(api, 128, b"_$")
        && symbol(prefix, max, b"-_/.")
        && values.iter().all(|(key, value)| {
            matches!(
                (key.as_str(), value.as_str()),
                ("legacy_tag", "rsa_v1") | ("reference_only", "true")
            )
        })
        && target_ref.is_none() == values.contains_key("reference_only")
}

fn rust_crate(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    target_ref.is_some()
        && values.len() == 1
        && values
            .get("tuple_keypair")
            .is_some_and(|v| matches!(v.as_str(), "true" | "false"))
}

fn rust_receiver(binding: Binding<'_>) -> bool {
    let values = binding.values;
    let target_ref = binding.target_ref;

    target_ref.is_none()
        && values.len() == 1
        && values
            .get("tuple_index")
            .is_some_and(|v| matches!(v.as_str(), "0" | "1"))
}

fn rust_values(binding: Binding<'_>) -> bool {
    let key = binding.key;
    let values = binding.values;
    let target_ref = binding.target_ref;
    if key.starts_with("source.rust.crate:") {
        rust_crate(binding)
    } else if key.starts_with("source.rust.type:") {
        target_ref.is_some() && values.is_empty()
    } else if key.starts_with("source.rust.receiver:") {
        rust_receiver(binding)
    } else if key.starts_with("source.rust.generation:")
        || key.starts_with("source.rust.tls_type:")
        || key.starts_with("source.rust.tls_method:")
    {
        target_ref.is_none() && values.is_empty()
    } else {
        false
    }
}
impl Binding<'_> {
    // Each source adapter owns one namespace. Unrelated lookup keys are
    // validated by their own schema, including WebCrypto.
    fn validate_language(self) -> Result<()> {
        let ("lookup.v1", Some((language, descriptor))) = (
            self.adapter,
            self.key
                .strip_prefix("source.")
                .and_then(|s| s.split_once('.')),
        ) else {
            return Ok(());
        };
        let expected = match language {
            "python" => return self.python(descriptor),
            "node" if descriptor.starts_with("webcrypto.") => return Ok(()),
            "node" | "jose" => None,
            "ruby" | "php" | "rust" | "csharp" => Some(language),
            _ => return Ok(()),
        };
        let header = (self.channel, self.language.as_deref(), self.rule.is_none());
        if header != ("source_api", expected, true) || self.key.len() > 512 {
            return Err(Error::InvalidData);
        }
        self.validate_descriptor(language, descriptor)
    }

    fn validate_descriptor(self, language: &str, descriptor: &str) -> Result<()> {
        let parts = descriptor.split_once(':');
        let valid = match language {
            "ruby" => self.target_ref.is_none() && self.values.is_empty() && ruby_key(self),
            "jose" => jose_values(self),
            "php" => self.php_values(parts),
            "csharp" => self.csharp_values(parts),
            "node" => self.node_values(parts),
            "rust" => rust_values(self),
            _ => false,
        };
        valid.then_some(()).ok_or(Error::InvalidData)
    }

    fn python(self, descriptor: &str) -> Result<()> {
        let Some((kind @ ("alias_module" | "module" | "namespace" | "generation"), name)) =
            descriptor.split_once(':')
        else {
            return Ok(());
        };
        if self.language.as_deref() != Some("python")
            || (kind == "alias_module" && self.channel != "source_type")
            || self.key.len() > 512
            || self.rule.is_some()
            || self.target_ref.is_some() != (kind == "generation")
        {
            return Err(Error::InvalidData);
        }
        if self.python_values(kind, name) {
            Ok(())
        } else {
            Err(Error::InvalidData)
        }
    }

    fn python_values(self, kind: &str, name: &str) -> bool {
        let values = self.values;
        match (kind, values.len()) {
            ("alias_module", 1) => {
                name.len() <= 128
                    && name.split('.').all(identifier)
                    && matches!(
                        values.get("descendants").map(String::as_str),
                        Some("true" | "false")
                    )
            }
            ("module", 1) => values
                .get("canonical_prefix")
                .is_some_and(|prefix| prefix.is_empty() || symbol(prefix, 256, b"_.")),
            ("namespace" | "generation", 0) => true,
            _ => false,
        }
    }

    fn php_values(self, parts: Option<(&str, &str)>) -> bool {
        match parts.map(|(kind, _)| kind) {
            Some("class") => php_class(self),
            Some("function") => php_function(self),
            Some("static") => php_static(self),
            Some("compat") => php_compat(self),
            Some("member") => php_member(self),
            Some(
                kind @ ("key_type" | "agreement_type" | "xml_method" | "guard_type"
                | "opaque_static"),
            ) => {
                let needs_target = matches!(kind, "key_type" | "agreement_type");
                self.values.is_empty() && self.target_ref.is_some() == needs_target
            }
            _ => false,
        }
    }

    fn csharp_values(self, parts: Option<(&str, &str)>) -> bool {
        match parts {
            Some(("class" | "prefix", _)) => csharp_descriptor(self),
            Some(("parameter" | "parameter_family" | "generation_parameters" | "component", _)) => {
                self.target_ref.is_some() && self.values.is_empty()
            }
            Some(("factory", rest)) => csharp_factory(self, rest),
            Some(("init", rest)) => {
                self.csharp_selector(rest, &["generator", "engine", "signer", "encap", "decap"])
            }
            Some(("constructor_selector", rest)) => {
                self.csharp_selector(rest, &["encap", "decap", "signer"])
            }
            Some(("operation" | "crypto_operation", _)) => {
                self.target_ref.is_none() && self.values.is_empty()
            }
            _ => false,
        }
    }

    fn csharp_selector(self, rest: &str, kinds: &[&str]) -> bool {
        let Some((kind, name)) = rest.split_once(':') else {
            return false;
        };
        kinds.contains(&kind)
            && !name.is_empty()
            && !name.contains(':')
            && self.target_ref.is_none()
            && self.values.is_empty()
    }

    fn node_values(self, parts: Option<(&str, &str)>) -> bool {
        match parts {
            Some(("api", _)) => self.target_ref.is_none() && node_api(self),
            Some(("receiver", _)) => self.target_ref.is_none() && node_receiver(self),
            Some(("type", _)) => node_type(self),
            Some(("module" | "key_property", _)) => {
                self.target_ref.is_none() && self.values.is_empty()
            }
            Some(("factory_prefix" | "factory_literal", rest)) => node_factory(self, rest),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor_limits_and_metadata_rejections_are_distinct() {
        let empty = Default::default();
        let base = Binding {
            adapter: "lookup.v1",
            channel: "source_reference",
            language: &None,
            key: "provenance.source:F14",
            values: &empty,
            target_ref: &None,
            rule: &None,
            message_ref: &None,
        };
        assert!(matches!(
            identity_reference(base),
            Err(Error::UnsupportedCapability)
        ));
        assert!(matches!(
            identity_reference(Binding {
                target_ref: &Some("other".into()),
                ..base
            }),
            Err(Error::InvalidData)
        ));
        assert!(matches!(
            identity_reference(Binding {
                key: "provenance.source:other",
                ..base
            }),
            Err(Error::InvalidData)
        ));
        let mut predicate = std::collections::BTreeMap::from([
            ("field".into(), "profile.dependency_name".into()),
            ("operator".into(), "equal".into()),
            ("case".into(), "sensitive".into()),
            ("value".into(), "lib".into()),
            ("fact".into(), "reference.library".into()),
            ("exclude_ecosystem".into(), "example".into()),
        ]);
        let flag = |values: &std::collections::BTreeMap<String, String>| {
            advice_flag(Binding {
                channel: "configuration",
                key: "advice.flag:test",
                values,
                ..base
            })
        };
        assert!(flag(&predicate).is_ok());
        predicate.insert("field".into(), "finding.dep_name".into());
        assert!(flag(&predicate).is_err());
        predicate.remove("exclude_ecosystem");
        assert!(flag(&predicate).is_ok());
        predicate.insert("extra".into(), "no".into());
        assert!(flag(&predicate).is_err());
        for (kind, max) in [("factory_prefix", 64), ("factory_literal", 128)] {
            for n in [max, max + 1] {
                let key = format!("source.node.{kind}:create:{}", "x".repeat(n));
                let node = Binding {
                    channel: "source_api",
                    key: &key,
                    target_ref: &Some("alg".into()),
                    ..base
                };
                assert_eq!(node.validate_language().is_ok(), n == max);
                assert!(Binding {
                    target_ref: &None,
                    ..node
                }
                .validate_language()
                .is_err());
            }
        }
        let values = [("canonical_prefix".into(), String::new())].into();
        let module = Binding {
            channel: "source_api",
            key: "source.python.module:x",
            language: &Some("python".into()),
            values: &values,
            ..base
        };
        assert!(module.validate_language().is_ok());
    }
    #[test]
    fn c_descriptors_preserve_cross_references_and_length_limits() {
        let empty = Default::default();
        let label = [("label".to_owned(), "public".to_owned())].into();
        let binding = Binding {
            adapter: "lookup.v1",
            channel: "source_type",
            language: &None,
            key: "source.c.include:<a>",
            values: &label,
            target_ref: &None,
            rule: &None,
            message_ref: &None,
        };
        for (name, valid) in [
            ("<a>", true),
            ("\"a\"", true),
            ("<>", false),
            ("<a\"", false),
            ("<é>", false),
        ] {
            assert_eq!(
                validate_c_bindings(Binding {
                    key: &format!("source.c.include:{name}"),
                    ..binding
                })
                .is_ok(),
                valid
            );
        }
        let selector = Binding {
            key: "source.c.selector:oqs_sig:literal:SIG",
            channel: "source_api",
            values: &empty,
            target_ref: &Some("alg".into()),
            ..binding
        };
        assert!(validate_c_bindings(selector).is_ok());
        assert!(validate_c_bindings(Binding {
            target_ref: &None,
            ..selector
        })
        .is_err());
        assert!(validate_c_bindings(Binding {
            language: &Some("rust".into()),
            ..selector
        })
        .is_err());
        let input = [
            ("input".into(), "fixed".into()),
            ("role".into(), "low_level".into()),
        ]
        .into();
        for n in [256, 257] {
            let key = format!("source.c.constructor:{}", "a".repeat(n));
            let fixed = Binding {
                key: &key,
                values: &input,
                ..selector
            };
            assert_eq!(validate_c_bindings(fixed).is_ok(), n == 256);
            assert!(validate_c_bindings(Binding {
                target_ref: &None,
                ..fixed
            })
            .is_err());
        }
        let effect = [("effect".into(), "preserve_bindings".into())].into();
        let call = Binding {
            key: "source.c.call_effect:lib::call",
            channel: "source_api",
            values: &effect,
            ..binding
        };
        assert!(validate_c_bindings(call).is_ok());
        assert!(validate_c_bindings(Binding {
            target_ref: selector.target_ref,
            ..call
        })
        .is_err());
        assert!(validate_c_bindings(Binding {
            key: "source.c.call_effect:",
            ..call
        })
        .is_err());
        assert!(validate_c_bindings(Binding {
            key: "source.c.call_effect:",
            adapter: "identity.v1",
            ..call
        })
        .is_ok());
    }
    #[test]
    fn descriptor_dispatch_preserves_channels_roles_and_namespaces() {
        let empty = Default::default();
        let py = Some("python".into());
        let flags = [("descendants".into(), "false".into())].into();
        let alias = Binding {
            adapter: "lookup.v1",
            channel: "source_type",
            language: &py,
            key: "source.python.alias_module:a.b",
            values: &flags,
            target_ref: &None,
            rule: &None,
            message_ref: &None,
        };
        assert!(alias.validate_language().is_ok());
        assert!(Binding {
            channel: "source_api",
            ..alias
        }
        .validate_language()
        .is_err());
        assert!(Binding {
            key: "source.python.alias_module:a..b",
            ..alias
        }
        .validate_language()
        .is_err());
        let node = Binding {
            channel: "source_api",
            language: &None,
            key: "source.node.module:crypto",
            values: &empty,
            ..alias
        };
        assert!(node.validate_language().is_ok());
        assert!(Binding {
            target_ref: &Some("test".into()),
            ..node
        }
        .validate_language()
        .is_err());
        assert!(Binding {
            key: "source.node.module",
            ..node
        }
        .validate_language()
        .is_err());
        assert!(Binding {
            key: "source.node.webcrypto.module:test",
            ..alias
        }
        .validate_language()
        .is_ok());
        let cs = Some("csharp".into());
        let init = Binding {
            language: &cs,
            key: "source.csharp.init:generator:Init",
            ..node
        };
        assert!(init.validate_language().is_ok());
        assert!(Binding {
            key: "source.csharp.constructor_selector:generator:Init",
            ..init
        }
        .validate_language()
        .is_err());
        assert!(Binding {
            key: "source.csharp.init:generator:Init:extra",
            ..init
        }
        .validate_language()
        .is_err());
    }
}
