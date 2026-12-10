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
    if key.starts_with("probe.identity:") || key.starts_with("provenance.") {
        if adapter != "lookup.v1"
            || language.is_some()
            || target_ref.is_some()
            || rule.is_some()
            || message_ref.is_some()
        {
            return Err(Error::InvalidData);
        }
        if let Some(key) = key.strip_prefix("probe.identity:") {
            let (namespace, name) = key.split_once(':').ok_or(Error::InvalidData)?;
            if channel != "protocol_identifier"
                || !matches!(namespace, "ssh.kex" | "ssh.host_signature")
                || name.is_empty()
                || name.len() > 128
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.@".contains(&b))
                || values.len() != 2
                || values.get("provenance").is_none_or(|v| {
                    !matches!(
                        v.as_str(),
                        "rfc_defined"
                            | "rfc_informational"
                            | "openssh_defined"
                            | "vendor_defined"
                            | "unknown"
                    )
                })
                || values.get("reference").is_none_or(|v| {
                    !v.starts_with("https://")
                        || v.len() > 2048
                        || v.chars().any(|c| c.is_control() || c.is_whitespace())
                })
            {
                return Err(Error::InvalidData);
            }
        } else {
            let id = key
                .strip_prefix("provenance.source:")
                .or_else(|| key.strip_prefix("provenance.legacy_source:"))
                .ok_or(Error::UnsupportedCapability)?;
            if matches!(id, "LOCAL026" | "F12" | "F13" | "F14") {
                return Err(Error::UnsupportedCapability);
            }
            if channel != "source_reference"
                || id.is_empty()
                || id.len() > 64
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
                || values.len() != 4
                || !["edition", "clause", "uri", "scope_limit"]
                    .into_iter()
                    .all(|k| {
                        values.get(k).is_some_and(|v| {
                            !v.trim().is_empty()
                                && v.len() <= 4096
                                && !v.chars().any(char::is_control)
                        })
                    })
                || values.get("uri").is_none_or(|u| !u.starts_with("https://"))
            {
                return Err(Error::InvalidData);
            }
        }
    }
    if key.starts_with("display.") {
        if adapter != "lookup.v1"
            || channel != "lexical"
            || language.is_some()
            || target_ref.is_some()
            || rule.is_some()
            || message_ref.is_some()
        {
            return Err(Error::InvalidData);
        }
        if let Some(token) = key.strip_prefix("display.token:") {
            let spelling = values.get("spelling").ok_or(Error::InvalidData)?;
            if token.is_empty()
                || token.len() > 128
                || values.len() != 1
                || !token
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b"-_.".contains(&b))
                || spelling.to_ascii_uppercase() != token
            {
                return Err(Error::InvalidData);
            }
        } else if key != "display.shape:tls_suite" || !values.is_empty() {
            return Err(Error::UnsupportedCapability);
        }
    }
    if adapter == "regex.v1"
        && values.contains_key("selector")
        && (values.get("selector").is_none_or(|v| v != "go_import")
            || rule.as_ref().is_none_or(|r| r.kind != "regex")
            || channel != "lexical"
            || language.is_some())
    {
        return Err(Error::UnsupportedCapability);
    }
    if key.starts_with("source.c.definition:")
        || key.starts_with("source.c.conditional:")
        || key.starts_with("inventory.identity:")
    {
        if adapter != "lookup.v1"
            || channel != "source_api"
            || language.is_some()
            || target_ref.is_none()
            || rule.is_some()
        {
            return Err(Error::InvalidData);
        }
        if let Some(name) = key
            .strip_prefix("source.c.definition:")
            .or_else(|| key.strip_prefix("source.c.conditional:"))
        {
            if name.is_empty()
                || name.len() > 256
                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                return Err(Error::InvalidData);
            }
        }
        if key.starts_with("source.c.definition:") {
            for (field, value) in values {
                let valid = match field.as_str() {
                    "top_level" | "binding" => value == "required",
                    "qualified_scope" => {
                        !value.is_empty()
                            && value.len() <= 128
                            && value
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    }
                    _ => false,
                };
                if !valid {
                    return Err(Error::InvalidData);
                }
            }
        } else if key.starts_with("source.c.conditional:") {
            if !values.is_empty() {
                return Err(Error::InvalidData);
            }
        } else if values.len() != 1
            || values
                .get("parameters")
                .is_none_or(|v| v != "uninterpreted")
        {
            return Err(Error::InvalidData);
        }
    }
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
    if adapter == "lookup.v1" && key.starts_with("advice.flag:") {
        let profile = values
            .get("field")
            .is_some_and(|v| v == "profile.dependency_name");
        if channel != "configuration"
            || language.is_some()
            || target_ref.is_some()
            || rule.is_some()
            || !values.get("field").is_some_and(|v| {
                [
                    "finding.rule_id",
                    "finding.location",
                    "finding.dep_name",
                    "finding.public_label",
                    "profile.dependency_name",
                ]
                .contains(&v.as_str())
            })
            || !values
                .get("operator")
                .is_some_and(|v| ["equal", "prefix", "contains"].contains(&v.as_str()))
            || !values
                .get("case")
                .is_some_and(|v| ["sensitive", "ascii_insensitive"].contains(&v.as_str()))
            || !values.get("value").is_some_and(|v| {
                !v.is_empty() && v.len() <= 256 && !v.chars().any(char::is_control)
            })
            || !values.get("fact").is_some_and(|v| {
                v.starts_with("reference.")
                    && v.len() <= 128
                    && v.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._".contains(&b))
            })
            || values.keys().any(|k| {
                ![
                    "field",
                    "operator",
                    "case",
                    "value",
                    "fact",
                    "exclude_ecosystem",
                ]
                .contains(&k.as_str())
            })
            || values.get("exclude_ecosystem").is_some_and(|v| {
                !profile
                    || v.is_empty()
                    || v.len() > 64
                    || !v
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
            })
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.c.include:") {
        let name = key.strip_prefix("source.c.include:").unwrap();
        let paired = (name.starts_with('<') && name.ends_with('>'))
            || (name.starts_with('"') && name.ends_with('"'));
        if !paired
            || name.len() < 3
            || name.len() > 256
            || !name[1..name.len() - 1]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_./-".contains(&b))
            || values.len() != 1
            || !values.get("label").is_some_and(|v| {
                !v.is_empty() && v.len() <= 256 && !v.chars().any(char::is_control)
            })
            || channel != "source_type"
            || rule.is_some()
            || target_ref.is_some()
            || language
                .as_deref()
                .is_some_and(|v| !["c", "cpp"].contains(&v))
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.c.call_effect:") {
        let name = key.strip_prefix("source.c.call_effect:").unwrap();
        if name.is_empty()
            || name.len() > 256
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_:".contains(&b))
            || values.len() != 1
            || values
                .get("effect")
                .is_none_or(|v| v != "preserve_bindings")
            || channel != "source_api"
            || rule.is_some()
            || target_ref.is_some()
            || language
                .as_deref()
                .is_some_and(|v| !["c", "cpp"].contains(&v))
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.library:") {
        let label = key.strip_prefix("source.library:").unwrap();
        if label.is_empty()
            || label.len() > 256
            || label.chars().any(char::is_control)
            || values.len() != 1
            || !values.get("marker").is_some_and(|v| {
                v.starts_with("library_ref_")
                    && v.len() <= 128
                    && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            })
            || channel != "source_type"
            || rule.is_some()
            || target_ref.is_some()
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1"
        && (key.starts_with("source.c.operation:")
            || key.starts_with("source.c.output:")
            || key.starts_with("source.c.transfer:")
            || key.starts_with("source.c.operation_target:"))
    {
        let index = |v: &str| ["0", "1", "2", "3", "4", "5"].contains(&v);
        let valid = if key.starts_with("source.c.operation:") {
            values.len() == 3
                && target_ref.is_none()
                && values
                    .get("role")
                    .is_some_and(|v| ["key", "context", "oqs_kem", "oqs_sig"].contains(&v.as_str()))
                && values.get("index").is_some_and(|v| index(v))
                && values
                    .get("unknown_rule")
                    .is_some_and(|v| ["api", "pqc"].contains(&v.as_str()))
        } else if key.starts_with("source.c.output:") {
            values.len() == 1
                && target_ref.is_none()
                && values.get("indices").is_some_and(|v| {
                    let parts: Vec<_> = v.split(',').collect();
                    !parts.is_empty()
                        && parts.len() <= 6
                        && parts.iter().all(|v| index(v))
                        && parts
                            .iter()
                            .collect::<std::collections::BTreeSet<_>>()
                            .len()
                            == parts.len()
                })
        } else if key.starts_with("source.c.transfer:") {
            values.len() == 3
                && target_ref.is_none()
                && values
                    .get("kind")
                    .is_some_and(|v| ["generated_key", "context_from_key"].contains(&v.as_str()))
                && values.get("input_index").is_some_and(|v| index(v))
                && values.get("output_index").is_some_and(|v| index(v))
        } else {
            target_ref.is_some() && values.is_empty()
        };
        if !valid
            || channel != "source_api"
            || rule.is_some()
            || key.len() > 512
            || language
                .as_deref()
                .is_some_and(|l| !["c", "cpp"].contains(&l))
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.c.constructor:") {
        let name = key.strip_prefix("source.c.constructor:").unwrap();
        let role = values.get("role").map(String::as_str);
        let valid = match values.get("input").map(String::as_str) {
            Some("fixed") => values.len() == 2 && role == Some("low_level") && target_ref.is_some(),
            Some("tracked") => {
                values.len() == 4
                    && role == Some("context")
                    && target_ref.is_none()
                    && values
                        .get("required_role")
                        .is_some_and(|v| ["context", "key"].contains(&v.as_str()))
            }
            Some("selector") => {
                values.len() == 4
                    && target_ref.is_none()
                    && matches!(
                        (role, values.get("selector_kind").map(String::as_str)),
                        (Some("context"), Some("evp_id" | "evp_name"))
                            | (Some("key"), Some("raw_evp_id" | "raw_evp_name"))
                            | (Some("oqs_kem" | "cpp_kem"), Some("oqs_kem"))
                            | (Some("oqs_sig" | "cpp_sig"), Some("oqs_sig"))
                    )
            }
            _ => false,
        };
        let index = values.get("input").is_some_and(|v| v == "fixed")
            || values
                .get("index")
                .is_some_and(|v| ["0", "1"].contains(&v.as_str()));
        if !valid
            || !index
            || name.is_empty()
            || name.len() > 256
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_:".contains(&b))
            || language
                .as_deref()
                .is_some_and(|l| !["c", "cpp"].contains(&l))
            || channel != "source_api"
            || rule.is_some()
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.c.selector:") {
        let parts: Vec<_> = key
            .strip_prefix("source.c.selector:")
            .unwrap()
            .split(':')
            .collect();
        if parts.len() != 3
            || ![
                "evp_id",
                "evp_name",
                "raw_evp_id",
                "raw_evp_name",
                "oqs_kem",
                "oqs_sig",
            ]
            .contains(&parts[0])
            || !["literal", "constant"].contains(&parts[1])
            || parts[2].is_empty()
            || parts[2].len() > 128
            || !parts[2]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
            || channel != "source_api"
            || target_ref.is_none()
            || rule.is_some()
            || !values.is_empty()
            || language
                .as_deref()
                .is_some_and(|l| !["c", "cpp"].contains(&l))
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.configuration:") {
        let rest = key.strip_prefix("source.configuration:").unwrap();
        let (kind, name) = rest.split_once(':').ok_or(Error::InvalidData)?;
        let public_value = |s: &str| {
            !s.is_empty()
                && s.len() <= 128
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.=".contains(&b))
        };
        if !["provider", "property", "tls_group"].contains(&kind)
            || channel != "configuration"
            || !public_value(name)
            || values.len() != 1
            || !values.get("name").is_some_and(|v| public_value(v))
            || target_ref.is_some()
            || rule.is_some()
            || language
                .as_deref()
                .is_some_and(|l| !["c", "cpp"].contains(&l))
        {
            return Err(Error::InvalidData);
        }
    }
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
    if adapter == "lookup.v1" && key.starts_with("source.display_api:") {
        let public_token = |v: &str| {
            !v.is_empty()
                && v.len() <= 128
                && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        };
        if channel != "source_api"
            || target_ref.is_some()
            || rule.is_some()
            || !public_token(key.strip_prefix("source.display_api:").unwrap())
            || values.len() != 1
            || !values.get("name").is_some_and(|name| public_token(name))
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.ruby.") {
        let identifier = |s: &str| {
            !s.is_empty()
                && s.len() <= 128
                && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        };
        let class = |s: &str| s.split("::").all(identifier);
        let valid = if let Some(name) = key.strip_prefix("source.ruby.namespace:") {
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
        };
        if !valid
            || language.as_deref() != Some("ruby")
            || channel != "source_api"
            || target_ref.is_some()
            || rule.is_some()
            || !values.is_empty()
            || key.len() > 512
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.jose.") {
        let valid_values =
            if key.starts_with("source.jose.module:") || key.starts_with("source.jose.method:") {
                target_ref.is_none() && values.is_empty()
            } else if let Some(name) = key.strip_prefix("source.jose.algorithm:") {
                !name.is_empty() && name.len() <= 64 && target_ref.is_some() && values.is_empty()
            } else if key == "source.jose.options" {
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
            } else {
                false
            };
        if language.is_some()
            || channel != "source_api"
            || key.len() > 512
            || rule.is_some()
            || !valid_values
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.php.") {
        let pair = || {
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
        };
        let label = |v: &str| !v.is_empty() && v.len() <= 256 && !v.chars().any(char::is_control);
        let identifier = |v: &str| {
            !v.is_empty()
                && v.len() <= 128
                && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        };
        let valid_values = if key.starts_with("source.php.class:") {
            let role = values.get("role").map(String::as_str);
            let algorithm_role = matches!(
                role,
                Some("factory" | "sign" | "verify" | "encap" | "decap")
            );
            let reference_role = role == Some("reference");
            let empty_role = matches!(role, Some("compat" | "xml_signature"));
            (algorithm_role || reference_role || empty_role)
                && (!algorithm_role || target_ref.is_some())
                && (!empty_role || target_ref.is_none())
                && values
                    .keys()
                    .all(|k| ["role", "rule", "label", "track_reference"].contains(&k.as_str()))
                && values.get("rule").is_some_and(|v| {
                    matches!(
                        v.as_str(),
                        "PHP_CRYPTO_API" | "PHP_PQC_API" | "PHP_CRYPTO_REFERENCE"
                    )
                })
                && values.get("label").is_some_and(|v| label(v))
                && values
                    .get("track_reference")
                    .is_none_or(|v| v == "true" && reference_role && target_ref.is_some())
        } else if key.starts_with("source.php.function:") {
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
                _ => return Err(Error::InvalidData),
            };
            (target_ref.is_some() == (role == Some("fixed")))
                && values.get("rule").is_some_and(|v| {
                    v == "PHP_CRYPTO_API" || v == "PHP_PQC_API" && role == Some("fixed")
                })
                && values.get("label").is_some_and(|v| label(v))
                && values.contains_key("output_index") == values.contains_key("output_label")
                && fields.iter().all(|field| values.contains_key(*field))
                && values.keys().all(|k| {
                    fields.contains(&k.as_str())
                        || ["role", "rule", "label", "output_index", "output_label"]
                            .contains(&k.as_str())
                })
                && values.iter().all(|(k, v)| {
                    if k.ends_with("_index") {
                        v.parse::<u8>().is_ok_and(|n| n <= 15)
                    } else if k.ends_with("_label") || k == "type_option" {
                        identifier(v)
                    } else {
                        true
                    }
                })
        } else if key.starts_with("source.php.static:") {
            target_ref.is_none()
                && match values.get("operation").map(String::as_str) {
                    Some("generate") => values.len() == 3 && pair(),
                    Some("import") => values.len() == 1,
                    _ => false,
                }
        } else if key.starts_with("source.php.compat:") {
            target_ref.is_some()
                && match values.get("operation").map(String::as_str) {
                    Some("keygen") => values.len() == 1 || (values.len() == 3 && pair()),
                    Some("sign" | "verify" | "encaps" | "decaps") => values.len() == 1,
                    _ => false,
                }
        } else if key.starts_with("source.php.member:") {
            target_ref.is_none()
                && values.len() == 1
                && values.get("role").is_some_and(|v| {
                    matches!(
                        v.as_str(),
                        "sign" | "verify" | "encapsulate" | "decapsulate"
                    )
                })
        } else if key.starts_with("source.php.key_type:")
            || key.starts_with("source.php.agreement_type:")
        {
            target_ref.is_some() && values.is_empty()
        } else if key.starts_with("source.php.xml_method:")
            || key.starts_with("source.php.guard_type:")
            || key.starts_with("source.php.opaque_static:")
        {
            target_ref.is_none() && values.is_empty()
        } else {
            false
        };
        if language.as_deref() != Some("php")
            || channel != "source_api"
            || key.len() > 512
            || rule.is_some()
            || !valid_values
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.csharp.") {
        let descriptor =
            key.starts_with("source.csharp.class:") || key.starts_with("source.csharp.prefix:");
        let valid_values = if descriptor {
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
                && values.get("label").is_none_or(|label| {
                    reference_role
                        && !label.is_empty()
                        && label.len() <= 256
                        && !label.chars().any(char::is_control)
                })
                && (algorithm_role || reference_role)
                && (algorithm_role == target_ref.is_some())
                && values.get("rule").is_some_and(|v| {
                    matches!(
                        v.as_str(),
                        "CSHARP_CRYPTO_API" | "CSHARP_PQC_API" | "CSHARP_CRYPTO_REFERENCE"
                    )
                })
        } else if key.starts_with("source.csharp.parameter:")
            || key.starts_with("source.csharp.parameter_family:")
            || key.starts_with("source.csharp.generation_parameters:")
            || key.starts_with("source.csharp.component:")
        {
            target_ref.is_some() && values.is_empty()
        } else if let Some(rest) = key.strip_prefix("source.csharp.factory:") {
            let parts: Vec<_> = rest.split(':').collect();
            parts.len() == 3
                && ["classical", "pqc", "construction"].contains(&parts[0])
                && !parts[1].is_empty()
                && (parts[0] != "pqc" || parts[1] != "*")
                && (!parts[2].is_empty() && (parts[2] != "*" || parts[0] == "construction"))
                && target_ref.is_none()
                && values.len() == 2
                && values
                    .get("selector")
                    .is_some_and(|v| v == "none" || (v == "argument0" && parts[0] == "pqc"))
                && values.get("selector_required").is_some_and(|v| {
                    v == "false"
                        || (v == "true" && values.get("selector").is_some_and(|s| s == "argument0"))
                })
        } else if let Some(rest) = key.strip_prefix("source.csharp.init:") {
            let parts: Vec<_> = rest.split(':').collect();
            parts.len() == 2
                && ["generator", "engine", "signer", "encap", "decap"].contains(&parts[0])
                && !parts[1].is_empty()
                && target_ref.is_none()
                && values.is_empty()
        } else if let Some(rest) = key.strip_prefix("source.csharp.constructor_selector:") {
            let parts: Vec<_> = rest.split(':').collect();
            parts.len() == 2
                && ["encap", "decap", "signer"].contains(&parts[0])
                && !parts[1].is_empty()
                && target_ref.is_none()
                && values.is_empty()
        } else if key.starts_with("source.csharp.operation:")
            || key.starts_with("source.csharp.crypto_operation:")
        {
            target_ref.is_none() && values.is_empty()
        } else {
            false
        };
        if language.as_deref() != Some("csharp")
            || key.len() > 512
            || rule.is_some()
            || channel != "source_api"
            || !valid_values
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1"
        && key.starts_with("source.node.")
        && !key.starts_with("source.node.webcrypto.")
    {
        let argument_index = |v: &str| ["0", "1", "2", "3", "4", "5"].contains(&v);
        let valid_values = if key.starts_with("source.node.api:") {
            match values.get("role").map(String::as_str) {
                Some("keypair") => {
                    values.len() == 3
                        && values
                            .get("selector_index")
                            .is_some_and(|v| argument_index(v))
                        && values
                            .get("returns_keypair")
                            .is_some_and(|v| matches!(v.as_str(), "true" | "false"))
                }
                Some("signer_factory") => {
                    values.len() == 3
                        && values
                            .get("selector_index")
                            .is_some_and(|v| argument_index(v))
                        && values
                            .get("operation")
                            .is_some_and(|v| matches!(v.as_str(), "sign" | "verify"))
                }
                Some("reference") => values.len() == 1,
                _ => false,
            }
        } else if key.starts_with("source.node.receiver:") {
            values.len() <= 2
                && values
                    .keys()
                    .all(|k| ["operation", "key_index"].contains(&k.as_str()))
                && values.get("key_index").is_none_or(|v| argument_index(v))
                && values
                    .get("operation")
                    .is_some_and(|v| matches!(v.as_str(), "sign" | "verify"))
        } else if key.starts_with("source.node.type:") {
            target_ref.is_some()
                && values.len() <= 1
                && values.iter().all(|(k, v)| {
                    ["tracked_rsa", "tracked_key"].contains(&k.as_str()) && v == "true"
                })
        } else if key.starts_with("source.node.module:")
            || key.starts_with("source.node.key_property:")
        {
            values.is_empty()
        } else if let Some(rest) = key
            .strip_prefix("source.node.factory_prefix:")
            .or_else(|| key.strip_prefix("source.node.factory_literal:"))
        {
            let (api, prefix) = rest.split_once(':').ok_or(Error::InvalidData)?;
            !api.is_empty()
                && api.len() <= 128
                && api
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_$".contains(&b))
                && !prefix.is_empty()
                && prefix.len()
                    <= if key.starts_with("source.node.factory_literal:") {
                        128
                    } else {
                        64
                    }
                && prefix
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_/.".contains(&b))
                && values.len() <= 2
                && values.iter().all(|(key, value)| {
                    (key == "legacy_tag" && value == "rsa_v1")
                        || (key == "reference_only" && value == "true")
                })
                && (target_ref.is_none()
                    == values.get("reference_only").is_some_and(|v| v == "true"))
        } else {
            false
        };
        if language.is_some()
            || key.len() > 512
            || rule.is_some()
            || channel != "source_api"
            || !valid_values
            || (!key.starts_with("source.node.type:")
                && !key.starts_with("source.node.factory_prefix:")
                && !key.starts_with("source.node.factory_literal:")
                && target_ref.is_some())
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.rust.") {
        let valid_values = if key.starts_with("source.rust.crate:") {
            target_ref.is_some()
                && values.len() == 1
                && values
                    .get("tuple_keypair")
                    .is_some_and(|v| matches!(v.as_str(), "true" | "false"))
        } else if key.starts_with("source.rust.type:") {
            target_ref.is_some() && values.is_empty()
        } else if key.starts_with("source.rust.receiver:") {
            target_ref.is_none()
                && values.len() == 1
                && values
                    .get("tuple_index")
                    .is_some_and(|v| matches!(v.as_str(), "0" | "1"))
        } else if key.starts_with("source.rust.generation:")
            || key.starts_with("source.rust.tls_type:")
            || key.starts_with("source.rust.tls_method:")
        {
            target_ref.is_none() && values.is_empty()
        } else {
            false
        };
        if language.as_deref() != Some("rust")
            || key.len() > 512
            || rule.is_some()
            || channel != "source_api"
            || !valid_values
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1" && key.starts_with("source.python.alias_module:") {
        let name = key.strip_prefix("source.python.alias_module:").unwrap();
        if language.as_deref() != Some("python")
            || channel != "source_type"
            || target_ref.is_some()
            || rule.is_some()
            || name.len() > 128
            || !name.split('.').all(|part| {
                !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            })
            || values.len() != 1
            || !values
                .get("descendants")
                .is_some_and(|v| matches!(v.as_str(), "true" | "false"))
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1"
        && (key.starts_with("source.python.module:") || key.starts_with("source.python.namespace:"))
    {
        let is_module = key.starts_with("source.python.module:");
        let valid_values = if is_module {
            values.len() == 1
                && values.get("canonical_prefix").is_some_and(|prefix| {
                    prefix.len() <= 256
                        && prefix
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"_.".contains(&b))
                })
        } else {
            values.is_empty()
        };
        if language.as_deref() != Some("python")
            || key.len() > 512
            || rule.is_some()
            || target_ref.is_some()
            || !valid_values
        {
            return Err(Error::InvalidData);
        }
    }
    if adapter == "lookup.v1"
        && key.starts_with("source.python.generation:")
        && (language.as_deref() != Some("python")
            || key.len() > 512
            || rule.is_some()
            || target_ref.is_none()
            || !values.is_empty())
    {
        return Err(Error::InvalidData);
    }
    Ok(())
}
