mod source;

use crate::{conditions, Body, Condition, Error, FileRole, Manifest, Record, Result, Verification};
use std::collections::{BTreeMap, BTreeSet};

const CAPABILITIES: &[&str] = &[
    "probe-identity.v1",
    "source-provenance.v1",
    "source-definitions.v1",
    "display-text.v1",
    "inventory-identity.v1",
    "report-equivalence.v1",
    "hybrid-monitor.v1",
    "go-import.v1",
    "identity.v1",
    "lookup.v1",
    "message-capability.v1",
    "php-reference-only-keygen.v1",
    "regex.v1",
    "remediation-guidance.v1",
    "remediation-transition.v1",
    "signature-reference-context.v1",
    "native-tls-reference-context.v1",
    "middleware-reference-context.v1",
    "source-facts.v1",
    "integer-range.v1",
    "version-dotted.v1",
    "version-baseline.v1",
    "public-der.v1",
    "saved-protocol.v1",
];

pub(crate) fn path(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 512
        || value.contains(['\\', '\0', ':', '*', '?', '"', '<', '>', '|'])
        || value.chars().any(char::is_control)
        || value.split('/').any(|p| {
            p.is_empty()
                || p == "."
                || p == ".."
                || p.ends_with(['.', ' '])
                || reserved_component(p)
        })
    {
        return Err(Error::InvalidData);
    }
    Ok(())
}

fn reserved_component(component: &str) -> bool {
    let stem = component
        .split('.')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$", "CLOCK$"].contains(&stem.as_str())
        || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|suffix| {
                matches!(
                    suffix,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        })
}
fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b":._/-".contains(&b))
}

pub(crate) fn manifest(m: &Manifest) -> Result<()> {
    if m.schema_version != 1
        || conditions::date(&m.reference_date).is_none()
        || !conditions::edition(&m.data_version)
        || !conditions::edition(&m.assessment_catalog_version)
        || m.files.len() > 4096
        || !digest(&m.generated_rules)
        || m.upstream.commit.len() != 40
        || !m.upstream.commit.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(Error::InvalidData);
    }
    if m.required_capabilities
        .iter()
        .any(|c| !CAPABILITIES.contains(&c.as_str()))
    {
        return Err(Error::UnsupportedCapability);
    }
    if !m.required_capabilities.windows(2).all(|w| w[0] < w[1])
        || !m.files.windows(2).all(|w| w[0].path < w[1].path)
    {
        return Err(Error::InvalidData);
    }
    for file in &m.files {
        path(&file.path)?;
        if file.path == "manifest.json" || !digest(&file.sha256) {
            return Err(Error::InvalidData);
        }
    }
    for (role, name) in [
        (FileRole::UpstreamData, &m.upstream.data_path),
        (FileRole::UpstreamSchema, &m.upstream.schema_path),
    ] {
        if m.files.iter().filter(|f| f.role == role).count() != 1
            || !m.files.iter().any(|f| f.path == *name && f.role == role)
        {
            return Err(Error::InvalidReference);
        }
    }
    if m.files
        .iter()
        .filter(|f| f.role == FileRole::Schema)
        .count()
        != 1
        || !m.files.iter().any(|f| f.role == FileRole::Curated)
        || !m.files.iter().any(|f| f.role == FileRole::License)
    {
        return Err(Error::InvalidData);
    }
    Ok(())
}

pub(crate) fn local_schema(value: &serde_json::Value) -> Result<()> {
    match value {
        serde_json::Value::Object(map) => {
            for (key, value) in map {
                if matches!(key.as_str(), "$ref" | "$dynamicRef" | "$recursiveRef")
                    && !value.as_str().is_some_and(|v| v.starts_with('#'))
                {
                    return Err(Error::InvalidReference);
                }
                local_schema(value)?;
            }
        }
        serde_json::Value::Array(values) => {
            for v in values {
                local_schema(v)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Ignore non-validating documentation only, without evaluating supplied refs,
/// patterns or combinators. Property names and data-valued keywords stay exact.
pub(crate) fn compatible_schema(
    proposed: &serde_json::Value,
    supported: &serde_json::Value,
) -> bool {
    use serde_json::Value;
    if proposed == supported {
        return true;
    }
    match (proposed, supported) {
        (Value::Object(a), Value::Object(b)) => {
            let annotation = |key: &str| {
                [
                    "title",
                    "description",
                    "$comment",
                    "examples",
                    "default",
                    "deprecated",
                    "readOnly",
                    "writeOnly",
                ]
                .contains(&key)
            };
            if !a
                .keys()
                .filter(|k| !annotation(k))
                .eq(b.keys().filter(|k| !annotation(k)))
            {
                return false;
            }
            a.iter()
                .filter(|(key, _)| !annotation(key))
                .all(|(key, a)| {
                    let b = &b[key];
                    match key.as_str() {
                        "properties" | "patternProperties" | "$defs" | "definitions"
                        | "dependentSchemas" => match (a.as_object(), b.as_object()) {
                            (Some(a), Some(b)) => {
                                a.keys().eq(b.keys())
                                    && a.iter().all(|(key, a)| compatible_schema(a, &b[key]))
                            }
                            _ => false,
                        },
                        "items"
                        | "additionalProperties"
                        | "unevaluatedProperties"
                        | "additionalItems"
                        | "unevaluatedItems"
                        | "contains"
                        | "propertyNames"
                        | "not"
                        | "if"
                        | "then"
                        | "else"
                        | "allOf"
                        | "anyOf"
                        | "oneOf"
                        | "prefixItems" => compatible_schema(a, b),
                        _ => a == b,
                    }
                })
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| compatible_schema(a, b))
        }
        _ => false,
    }
}

fn identity_kind(record: &Record) -> bool {
    matches!(record.body, Body::Algorithm { .. })
}
fn source_kind(record: &Record) -> bool {
    matches!(record.body, Body::Source { .. })
}
fn message_kind(record: &Record) -> bool {
    matches!(record.body, Body::Message { .. })
}

fn reference<'a>(
    records: &'a BTreeMap<String, Record>,
    id: &str,
    owner: &Record,
    expected: fn(&Record) -> bool,
) -> Result<&'a Record> {
    let target = records
        .get(id)
        .filter(|r| expected(r))
        .ok_or(Error::InvalidReference)?;
    if owner.verification == Verification::Verified && target.verification != Verification::Verified
    {
        return Err(Error::InvalidReference);
    }
    Ok(target)
}

pub(crate) fn records(
    m: &Manifest,
    records: &BTreeMap<String, Record>,
    upstream: &serde_json::Value,
) -> Result<()> {
    for prefix in [
        "probe.identity:",
        "provenance.source:",
        "provenance.legacy_source:",
    ] {
        if records
            .values()
            .filter(|r| matches!(&r.body, Body::Detection { key, .. } if key.starts_with(prefix)))
            .count()
            > 128
        {
            return Err(Error::ResourceLimit);
        }
    }
    if records
        .values()
        .filter(|record| {
            matches!(&record.body,
                Body::Detection { adapter, rule: Some(_), .. } if adapter == "source-facts.v1"
            )
        })
        .count()
        > 128
    {
        return Err(Error::ResourceLimit);
    }
    let data_hash = &m
        .files
        .iter()
        .find(|f| f.path == m.upstream.data_path)
        .ok_or(Error::InvalidReference)?
        .sha256;
    let mut claims: BTreeMap<(&str, &str), Vec<&Record>> = BTreeMap::new();
    let mut capabilities: BTreeMap<(&str, &str, &str), Vec<&Record>> = BTreeMap::new();
    if records
        .values()
        .filter(|r| matches!(&r.body, Body::Detection { key, .. } if key.starts_with("display.")))
        .count()
        > 128
    {
        return Err(Error::ResourceLimit);
    }
    for record in records.values() {
        if !token(&record.id)
            || !record.id.contains(':')
            || record.evidence.len() > 64
            || record
                .valid_from
                .as_deref()
                .is_some_and(|d| conditions::date(d).is_none())
            || record
                .valid_until
                .as_deref()
                .is_some_and(|d| conditions::date(d).is_none())
            || record
                .valid_from
                .as_ref()
                .zip(record.valid_until.as_ref())
                .is_some_and(|(a, b)| a > b)
        {
            return Err(Error::InvalidData);
        }
        if record.verification == Verification::Verified
            && (record
                .reviewed_by
                .as_deref()
                .is_none_or(|v| v.trim().is_empty())
                || record
                    .reviewed_at
                    .as_deref()
                    .and_then(conditions::date)
                    .is_none()
                || (!source_kind(record) && record.evidence.is_empty()))
        {
            return Err(Error::InvalidData);
        }
        let mut authoritative = false;
        for citation in &record.evidence {
            let source = reference(records, &citation.source_ref, record, source_kind)?;
            authoritative |= !matches!(
                source.body,
                Body::Source {
                    authority: crate::SourceAuthority::ImplementationEvidence,
                    ..
                }
            );
            if citation.locator.trim().is_empty() || citation.scope.trim().is_empty() {
                return Err(Error::InvalidData);
            }
        }
        if record.verification == Verification::Verified
            && !authoritative
            && matches!(
                record.body,
                Body::Algorithm { .. }
                    | Body::Assessment { .. }
                    | Body::Capability { .. }
                    | Body::Migration { .. }
                    | Body::Recommendation { .. }
                    | Body::Detection {
                        target_ref: Some(_),
                        ..
                    }
            )
        {
            return Err(Error::InvalidReference);
        }
        for id in &record.supersedes {
            let old = records.get(id).ok_or(Error::InvalidReference)?;
            if old.id == record.id
                || std::mem::discriminant(&old.body) != std::mem::discriminant(&record.body)
            {
                return Err(Error::InvalidReference);
            }
        }
        crate::migration::validate_gate(record, m)?;
        let when = match &record.body {
            Body::Algorithm {
                name,
                family_ref,
                upstream: link,
                unmapped_reason,
                legacy,
                components,
            } => {
                if name.is_empty()
                    || legacy.identifier.is_empty()
                    || legacy.identifier.len() > 256
                    || legacy.identifier.chars().any(char::is_control)
                    || !token(&legacy.purpose)
                    || legacy.parameters.len() > 32
                    || legacy
                        .parameters
                        .iter()
                        .any(|(k, v)| !token(k) || v.len() > 512 || v.chars().any(char::is_control))
                    || !matches!(
                        legacy.namespace.as_str(),
                        "named" | "oid" | "draft" | "family" | "curve" | "construction"
                    )
                    || !["alg:", "family:", "curve:", "construction:"]
                        .iter()
                        .any(|p| record.id.starts_with(p))
                {
                    return Err(Error::InvalidData);
                }
                if let Some(family) = family_ref {
                    reference(records, family, record, identity_kind)?;
                }
                if let Some(link) = link {
                    if link.snapshot_sha256 != *data_hash {
                        return Err(Error::InvalidReference);
                    }
                    let found = if let Some(curve) = &link.curve {
                        upstream["ellipticCurves"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .any(|f| {
                                f["name"] == link.family
                                    && f["curves"]
                                        .as_array()
                                        .into_iter()
                                        .flatten()
                                        .any(|c| c["name"] == *curve)
                            })
                    } else {
                        upstream["algorithms"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .any(|f| {
                                f["family"] == link.family
                                    && link.pattern.as_ref().is_none_or(|pattern| {
                                        f["variant"]
                                            .as_array()
                                            .into_iter()
                                            .flatten()
                                            .any(|v| v["pattern"] == *pattern)
                                    })
                            })
                    };
                    if !found {
                        return Err(Error::InvalidReference);
                    }
                } else if unmapped_reason
                    .as_deref()
                    .is_none_or(|v| v.trim().is_empty())
                {
                    return Err(Error::InvalidData);
                }
                if components.len() > 16 {
                    return Err(Error::ResourceLimit);
                }
                let mut roles = BTreeSet::new();
                for component in components {
                    reference(records, &component.algorithm_ref, record, identity_kind)?;
                    if !token(&component.role)
                        || !roles.insert(&component.role)
                        || component.parameters.len() > 32
                        || component.parameters.iter().any(|(k, v)| {
                            !token(k) || v.len() > 512 || v.chars().any(char::is_control)
                        })
                    {
                        return Err(Error::InvalidData);
                    }
                }
                &[][..]
            }
            Body::Detection {
                adapter,
                key,
                channel,
                target_ref,
                values,
                rule,
                message_ref,
                language,
            } => {
                if !record.id.starts_with("det:")
                    || !matches!(
                        adapter.as_str(),
                        "identity.v1"
                            | "lookup.v1"
                            | "regex.v1"
                            | "source-facts.v1"
                            | "public-der.v1"
                            | "saved-protocol.v1"
                    )
                    || !m.required_capabilities.contains(adapter)
                {
                    return Err(Error::UnsupportedCapability);
                }
                if key.is_empty()
                    || key.len() > 4096
                    || values.len() > 64
                    || ![
                        "lexical",
                        "source_api",
                        "source_type",
                        "configuration",
                        "dependency",
                        "public_identifier",
                        "protocol_identifier",
                        "source_reference",
                    ]
                    .contains(&channel.as_str())
                {
                    return Err(Error::InvalidData);
                }
                if channel == "source_reference"
                    && (adapter != "lookup.v1" || !key.starts_with("provenance."))
                {
                    return Err(Error::InvalidData);
                }
                if language.as_deref().is_some_and(|language| {
                    ![
                        "c",
                        "cpp",
                        "csharp",
                        "php",
                        "ruby",
                        "python",
                        "java",
                        "rust",
                        "go",
                        "javascript",
                        "typescript",
                    ]
                    .contains(&language)
                }) {
                    return Err(Error::UnsupportedCapability);
                }
                // Matcher scope owns handler language selection; canonical
                // identity aliases are independent of a source language.
                if (adapter == "source-facts.v1" || adapter == "identity.v1") && language.is_some()
                {
                    return Err(Error::InvalidData);
                }
                if adapter == "source-facts.v1" {
                    let handler = values.get("handler").ok_or(Error::InvalidData)?;
                    serde_json::from_value::<crate::SourceHandler>(serde_json::Value::String(
                        handler.clone(),
                    ))
                    .map_err(|_| Error::UnsupportedCapability)?;
                    if rule.is_none() {
                        return Err(Error::InvalidData);
                    }
                }
                source::binding(&record.body)?;
                // This namespace is reserved for occurrence-context descriptors.
                // A future adapter must implement its closed semantics before
                // accepting it, even when the package declares the guard.
                if key.starts_with("remediation.")
                    || key.starts_with("source.remediation.")
                    || key.starts_with("source.remediation:")
                {
                    crate::remediation::validate_source_context(record, m, records)?;
                }
                let required = if key.starts_with("probe.identity:") {
                    Some("probe-identity.v1")
                } else if key.starts_with("provenance.") {
                    Some("source-provenance.v1")
                } else if key.starts_with("source.c.definition:")
                    || key.starts_with("source.c.conditional:")
                {
                    Some("source-definitions.v1")
                } else if key.starts_with("display.") {
                    Some("display-text.v1")
                } else if key.starts_with("inventory.identity:") {
                    Some("inventory-identity.v1")
                } else {
                    None
                };
                if required.is_some_and(|cap| !m.required_capabilities.iter().any(|v| v == cap)) {
                    return Err(Error::UnsupportedCapability);
                }
                if record.verification == Verification::Verified
                    && (key.starts_with("probe.identity:") || key.starts_with("provenance.source:"))
                    && !record.evidence.iter().any(|e| {
                        records.get(&e.source_ref).is_some_and(|r| {
                            matches!(
                                &r.body,
                                Body::Source {
                                    authority: crate::SourceAuthority::Primary
                                        | crate::SourceAuthority::SyntheticFixture,
                                    ..
                                }
                            )
                        })
                    })
                {
                    return Err(Error::InvalidReference);
                }

                if key.starts_with("source.php.compat:")
                    && values.get("operation").is_some_and(|v| v == "keygen")
                    && values.len() == 1
                    && !m
                        .required_capabilities
                        .iter()
                        .any(|c| c == "php-reference-only-keygen.v1")
                {
                    return Err(Error::UnsupportedCapability);
                }
                if adapter == "regex.v1"
                    && values.get("selector").is_some_and(|v| v == "go_import")
                    && !m.required_capabilities.iter().any(|c| c == "go-import.v1")
                {
                    return Err(Error::UnsupportedCapability);
                }
                if adapter == "saved-protocol.v1" {
                    let (namespace, identifier) = key.split_once(':').ok_or(Error::InvalidData)?;
                    if channel != "protocol_identifier"
                        || language.is_some()
                        || rule.is_some()
                        || message_ref.is_some()
                        || identifier.is_empty()
                        || identifier.len() > 128
                        || !identifier
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"-_.@".contains(&b))
                    {
                        return Err(Error::InvalidData);
                    }
                    let numeric =
                        ["tls.version", "tls.cipher_suite", "tls.group"].contains(&namespace);
                    if numeric
                        && (!identifier.bytes().all(|b| b.is_ascii_digit())
                            || identifier.parse::<u16>().is_err())
                    {
                        return Err(Error::InvalidData);
                    }
                    if ![
                        "tls.version",
                        "tls.cipher_suite",
                        "tls.group",
                        "ssh.kex",
                        "ssh.host_signature",
                        "ssh.marker",
                    ]
                    .contains(&namespace)
                    {
                        return Err(Error::UnsupportedCapability);
                    }
                    let needs_target =
                        ["tls.group", "ssh.kex", "ssh.host_signature"].contains(&namespace);
                    if needs_target != target_ref.is_some()
                        || (namespace == "ssh.marker" && !values.is_empty())
                    {
                        return Err(Error::InvalidReference);
                    }
                    if numeric
                        && values
                            .get("registry_name")
                            .is_none_or(|name| name.is_empty())
                    {
                        return Err(Error::InvalidData);
                    }
                    for (key, value) in values {
                        let valid = match key.as_str() {
                            "registry_name" => {
                                value.len() <= 128
                                    && !value.is_empty()
                                    && value
                                        .bytes()
                                        .all(|b| b.is_ascii_alphanumeric() || b"-_.@".contains(&b))
                            }
                            "classification" => {
                                namespace == "tls.group"
                                    && ["classical", "hybrid", "unknown"].contains(&value.as_str())
                            }
                            "allow_legacy_unknown" => namespace == "tls.group" && value == "true",
                            "param.key_bits" => {
                                needs_target
                                    && value.bytes().all(|b| b.is_ascii_digit())
                                    && value.parse::<u32>().is_ok_and(|n| n > 0 && n <= 32768)
                            }
                            "param.named_curve_oid" => {
                                needs_target
                                    && value.len() <= 64
                                    && value.split('.').count() >= 2
                                    && value.split('.').all(|p| {
                                        !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())
                                    })
                            }
                            _ => false,
                        };
                        if !valid {
                            return Err(Error::UnsupportedCapability);
                        }
                    }
                    if namespace == "tls.group" && !values.contains_key("classification") {
                        return Err(Error::InvalidData);
                    }
                }
                if adapter == "public-der.v1" {
                    let (role, oid) = key.split_once(':').ok_or(Error::InvalidData)?;
                    if channel != "public_identifier"
                        || language.is_some()
                        || rule.is_some()
                        || message_ref.is_some()
                        || oid.len() > 64
                        || oid.split('.').count() < 2
                        || !oid
                            .split('.')
                            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
                    {
                        return Err(Error::InvalidData);
                    }
                    let encoding = values.get("encoding").map(String::as_str);
                    let parameters = values.get("parameters").map(String::as_str);
                    let valid = match role {
                        "der.public_key" => matches!(
                            (encoding, parameters),
                            (
                                Some("rsa_integers"),
                                Some("absent_or_null" | "absent_or_sequence")
                            ) | (Some("ec_point"), Some("oid"))
                                | (Some("dsa_integers"), Some("dsa_sequence"))
                                | (Some("raw_fixed"), Some("absent"))
                        ),
                        "der.signature" => matches!(
                            (encoding, parameters),
                            (Some("raw_fixed"), Some("absent"))
                                | (
                                    Some("opaque"),
                                    Some(
                                        "opaque"
                                            | "absent"
                                            | "absent_or_null"
                                            | "absent_or_sequence"
                                    )
                                )
                        ),
                        "der.curve" => {
                            values.is_empty()
                                && target_ref
                                    .as_deref()
                                    .is_some_and(|id| id.starts_with("curve:"))
                        }
                        _ => false,
                    };
                    if !valid
                        || (role != "der.curve"
                            && (values.len() < 2
                                || values.keys().any(|key| {
                                    key != "encoding"
                                        && key != "parameters"
                                        && key != "display_name"
                                        && key != "legacy_scope"
                                })))
                        || values.get("display_name").is_some_and(|name| {
                            name.is_empty()
                                || name.len() > 256
                                || name.chars().any(char::is_control)
                        })
                        || values
                            .get("legacy_scope")
                            .is_some_and(|value| role != "der.signature" || value != "oid")
                    {
                        return Err(Error::UnsupportedCapability);
                    }
                }
                if let Some(target) = target_ref {
                    let target = reference(records, target, record, identity_kind)?;
                    if key.starts_with("inventory.identity:")
                        && !matches!(&target.body, Body::Algorithm { legacy, .. } if key == &format!("inventory.identity:{}:{}", legacy.namespace, legacy.identifier))
                    {
                        return Err(Error::Conflict);
                    }
                    if adapter == "lookup.v1"
                        && key.starts_with("source.c.rule:")
                        && !matches!(&target.body, Body::Algorithm { legacy, .. } if key.strip_prefix("source.c.rule:") == Some(legacy.identifier.as_str()))
                    {
                        return Err(Error::Conflict);
                    }
                    if adapter == "public-der.v1" && key.starts_with("der.curve:") {
                        if let Body::Algorithm {
                            upstream: Some(link),
                            ..
                        } = &target.body
                        {
                            if let Some(curve_name) = &link.curve {
                                let curve = upstream["ellipticCurves"]
                                    .as_array()
                                    .into_iter()
                                    .flatten()
                                    .find(|family| family["name"] == link.family)
                                    .and_then(|family| family["curves"].as_array())
                                    .and_then(|curves| {
                                        curves.iter().find(|curve| curve["name"] == *curve_name)
                                    })
                                    .ok_or(Error::InvalidReference)?;
                                if curve["oid"]
                                    .as_str()
                                    .is_some_and(|oid| key.strip_prefix("der.curve:") != Some(oid))
                                {
                                    return Err(Error::Conflict);
                                }
                                if curve["form"]
                                    .as_str()
                                    .is_some_and(|form| form != "Weierstrass")
                                {
                                    return Err(Error::UnsupportedCapability);
                                }
                            }
                        }
                    }
                    if adapter == "lookup.v1"
                        && (key.starts_with("source.recognized:")
                            || key.starts_with("source.source_api:"))
                    {
                        if channel != "source_api" {
                            return Err(Error::InvalidData);
                        }
                        let Body::Algorithm { legacy, .. } = &target.body else {
                            unreachable!();
                        };
                        if ["namespace", "identifier", "purpose"]
                            .iter()
                            .any(|field| values.contains_key(*field))
                        {
                            return Err(Error::InvalidReference);
                        }
                        let source_api_binding = key.starts_with("source.source_api:");
                        for (key, value) in values {
                            let valid = match key.as_str() {
                                "param.key_bits" => {
                                    !value.is_empty()
                                        && value.bytes().all(|b| b.is_ascii_digit())
                                        && value.parse::<u32>().is_ok_and(|n| n > 0 && n <= 32768)
                                }
                                "param.named_curve_oid" => {
                                    value.len() <= 64
                                        && value.split('.').count() >= 2
                                        && value.split('.').all(|p| {
                                            !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())
                                        })
                                }
                                "param.mode" => value.len() <= 64 && token(value),
                                "selector.ruby_cipher" => value == "true" && !source_api_binding,
                                "allow.key_bits" | "allow.named_curve_oid" => {
                                    value == "true" && source_api_binding
                                }
                                _ => false,
                            };
                            if !valid {
                                return Err(Error::InvalidData);
                            }
                            if key
                                .strip_prefix("param.")
                                .and_then(|field| legacy.parameters.get(field))
                                .is_some_and(|expected| expected != value)
                            {
                                return Err(Error::Conflict);
                            }
                        }
                    }
                } else if adapter == "identity.v1"
                    || adapter == "public-der.v1"
                    || (adapter == "lookup.v1"
                        && (key.starts_with("source.recognized:")
                            || key.starts_with("source.source_api:")))
                {
                    return Err(Error::InvalidReference);
                }
                if let Some(message) = message_ref {
                    reference(records, message, record, message_kind)?;
                    if rule.is_none()
                        || [
                            "category",
                            "severity",
                            "risk",
                            "confidence",
                            "migration_hint",
                            "description",
                        ]
                        .iter()
                        .any(|k| values.contains_key(*k))
                    {
                        return Err(Error::Conflict);
                    }
                }
                if let Some(rule) = rule {
                    if rule.id.trim().is_empty()
                        || key != &rule.id
                        || !["regex", "tree_sitter", "dependency", "certificate", "key"]
                            .contains(&rule.kind.as_str())
                    {
                        return Err(Error::InvalidData);
                    }
                    regex::RegexBuilder::new(&rule.pattern)
                        .size_limit(1 << 20)
                        .build()
                        .map_err(|_| Error::InvalidData)?;
                }
                &[][..]
            }
            Body::Assessment {
                subject_ref,
                property,
                value,
                when,
                ..
            } => {
                reference(records, subject_ref, record, identity_kind)?;
                if !record.id.starts_with("claim:") || !token(property) {
                    return Err(Error::InvalidData);
                }
                fact(property, value)?;
                if property == "negotiated_hybrid_monitor"
                    && !m
                        .required_capabilities
                        .iter()
                        .any(|c| c == "hybrid-monitor.v1")
                {
                    return Err(Error::UnsupportedCapability);
                }
                if record.verification == Verification::Verified {
                    claims
                        .entry((subject_ref, property))
                        .or_default()
                        .push(record);
                }
                when.as_slice()
            }
            Body::Capability {
                subject,
                operation,
                algorithm_ref,
                when,
                requirements,
                ..
            } => {
                reference(records, algorithm_ref, record, identity_kind)?;
                if !record.id.starts_with("cap:")
                    || !token(subject)
                    || !token(operation)
                    || requirements.len() > 64
                {
                    return Err(Error::InvalidData);
                }
                if record.verification == Verification::Verified {
                    capabilities
                        .entry((subject, operation, algorithm_ref))
                        .or_default()
                        .push(record);
                }
                when.as_slice()
            }
            Body::Migration {
                from_ref,
                candidate_refs,
                action_ref,
                use_case,
                requirements,
                constraints,
                when,
                ..
            } => {
                reference(records, from_ref, record, identity_kind)?;
                reference(records, action_ref, record, message_kind)?;
                if !record.id.starts_with("migration:")
                    || !token(use_case)
                    || candidate_refs.len() > 32
                    || requirements.len() > 32
                    || requirements.iter().any(|v| !token(v) || v.len() > 128)
                    || constraints.len() > 32
                    || constraints.iter().any(|v| !token(v) || v.len() > 128)
                {
                    return Err(Error::InvalidData);
                }
                for id in candidate_refs {
                    reference(records, id, record, identity_kind)?;
                }
                when.as_slice()
            }
            Body::Recommendation {
                match_field,
                match_value,
                when,
                order,
                terminal,
                action_ref,
            } => {
                if !record.id.starts_with("guidance:")
                    || ![
                        "finding.rule_id",
                        "finding.category",
                        "finding.evidence_type",
                        "finding.risk",
                        "finding.reference_kind",
                        "source.language",
                        "finding.scope",
                        "finding.dep_ecosystem",
                        "finding.dep_name",
                        "finding.public_label",
                    ]
                    .contains(&match_field.as_str())
                    || match_value.is_empty()
                    || match_value.len() > 256
                    || *order > 4096
                    || (action_ref.is_none() && !terminal)
                {
                    return Err(Error::InvalidData);
                }
                if let Some(action) = action_ref {
                    let message = reference(records, action, record, message_kind)?;
                    let Body::Message {
                        language, fields, ..
                    } = &message.body
                    else {
                        unreachable!()
                    };
                    if language != "en"
                        || ["title", "rationale", "priority", "output_id"]
                            .iter()
                            .any(|key| fields.get(*key).is_none_or(|v| v.trim().is_empty()))
                        || !fields.get("priority").is_some_and(|v| {
                            ["immediate", "near-term", "planned", "advisory"].contains(&v.as_str())
                        })
                        || !fields.get("output_id").is_some_and(|v| token(v))
                    {
                        return Err(Error::InvalidData);
                    }
                    let examples = ["example.language", "example.before", "example.after"];
                    let example_fields = examples
                        .iter()
                        .filter(|key| fields.contains_key(**key))
                        .count();
                    if example_fields != 0 && example_fields != examples.len() {
                        return Err(Error::InvalidData);
                    }
                }
                when.as_slice()
            }
            Body::Source {
                publisher,
                document,
                edition,
                uri,
                retrieved_at,
                sha256,
                license,
                ..
            } => {
                if !record.id.starts_with("src:")
                    || publisher.trim().is_empty()
                    || document.trim().is_empty()
                    || edition.trim().is_empty()
                    || !uri.starts_with("https://")
                    || !digest(sha256)
                    || license.trim().is_empty()
                    || conditions::date(retrieved_at).is_none()
                {
                    return Err(Error::InvalidData);
                }
                &[][..]
            }
            Body::Message {
                action_id,
                language,
                fields,
                steps,
                references,
                ..
            } => {
                crate::messages::validate_references(record, records)?;
                if let Some(group) = fields.get("equivalence_group") {
                    if !m
                        .required_capabilities
                        .iter()
                        .any(|c| c == "report-equivalence.v1")
                    {
                        return Err(Error::UnsupportedCapability);
                    }
                    if language != "en"
                        || !action_id.starts_with("rule.")
                        || !token(group)
                        || group.len() > 128
                    {
                        return Err(Error::InvalidData);
                    }
                }
                if fields
                    .values()
                    .chain(steps)
                    .any(|text| text.contains("{{kb:"))
                    && !m
                        .required_capabilities
                        .iter()
                        .any(|c| c == "message-capability.v1")
                {
                    return Err(Error::UnsupportedCapability);
                }
                if !record.id.starts_with("action:")
                    || !token(action_id)
                    || !["en", "ja"].contains(&language.as_str())
                    || fields.len() > 32
                    || steps.len() > 64
                    || references.len() > 64
                    || steps
                        .iter()
                        .any(|step| step.is_empty() || step.len() > 4096)
                    || fields
                        .iter()
                        .any(|(key, value)| !token(key) || value.len() > 4096)
                    || references.iter().any(|reference| {
                        reference.len() > 1024 || !reference.starts_with("https://")
                    })
                {
                    return Err(Error::InvalidData);
                }
                &[][..]
            }
        };
        if when.len() > 32 {
            return Err(Error::ResourceLimit);
        }
        for c in when {
            match c {
                Condition::Equal { field, value } | Condition::NotEqual { field, value }
                    if token(field) && value.len() <= 4096 => {}
                Condition::IntegerRange { field, min, max } if token(field) && min <= max => {}
                Condition::VersionRange {
                    field,
                    min,
                    max_exclusive,
                } if token(field)
                    && conditions::version(min)
                        .zip(conditions::version(max_exclusive))
                        .is_some_and(|(a, b)| a < b) => {}
                Condition::VersionBaseline {
                    field,
                    capability_ref,
                    ..
                } => {
                    if !token(field) || !matches!(record.body, Body::Recommendation { .. }) {
                        return Err(Error::InvalidData);
                    }
                    if !m
                        .required_capabilities
                        .iter()
                        .any(|c| c == "version-baseline.v1")
                    {
                        return Err(Error::UnsupportedCapability);
                    }
                    let target = reference(records, capability_ref, record, |r| {
                        matches!(r.body, Body::Capability { .. })
                    })?;
                    if crate::messages::version_value(target, "version_min").is_none() {
                        return Err(Error::InvalidReference);
                    }
                }
                _ => return Err(Error::InvalidData),
            }
        }
    }
    crate::remediation::validate(m, records)?;
    let mut remaining = 1_000_000usize;
    let mut advice_orders: BTreeMap<u16, Vec<&Record>> = BTreeMap::new();
    for record in records
        .values()
        .filter(|r| r.verification == Verification::Verified)
    {
        if let Body::Recommendation { order, .. } = &record.body {
            advice_orders.entry(*order).or_default().push(record);
        }
    }
    for group in advice_orders.values() {
        for (i, a) in group.iter().enumerate() {
            for b in &group[i + 1..] {
                remaining = remaining.checked_sub(1).ok_or(Error::ResourceLimit)?;
                let conditions = |r: &Record| {
                    let Body::Recommendation {
                        match_field,
                        match_value,
                        when,
                        terminal,
                        ..
                    } = &r.body
                    else {
                        unreachable!()
                    };
                    let mut conditions = when.clone();
                    conditions.push(Condition::Equal {
                        field: match_field.clone(),
                        value: match_value.clone(),
                    });
                    (*terminal, conditions)
                };
                let (at, ac) = conditions(a);
                let (bt, bc) = conditions(b);
                if (at || bt) && !disjoint(a, b, &ac, &bc) {
                    return Err(Error::Conflict);
                }
            }
        }
    }
    for group in claims.values() {
        for (i, a) in group.iter().enumerate() {
            for b in &group[i + 1..] {
                remaining = remaining.checked_sub(1).ok_or(Error::ResourceLimit)?;
                let (
                    Body::Assessment {
                        value: av,
                        when: aw,
                        ..
                    },
                    Body::Assessment {
                        value: bv,
                        when: bw,
                        ..
                    },
                ) = (&a.body, &b.body)
                else {
                    unreachable!()
                };
                if av != bv && !disjoint(a, b, aw, bw) {
                    return Err(Error::Conflict);
                }
            }
        }
    }
    for group in capabilities.values() {
        for (i, a) in group.iter().enumerate() {
            for b in &group[i + 1..] {
                remaining = remaining.checked_sub(1).ok_or(Error::ResourceLimit)?;
                let (
                    Body::Capability {
                        support: av,
                        when: aw,
                        ..
                    },
                    Body::Capability {
                        support: bv,
                        when: bw,
                        ..
                    },
                ) = (&a.body, &b.body)
                else {
                    unreachable!()
                };
                if av != bv && !disjoint(a, b, aw, bw) {
                    return Err(Error::Conflict);
                }
            }
        }
    }
    for record in records.values().filter(|r| identity_kind(r)) {
        walk_identity(record, records, &mut BTreeSet::new(), 0, &mut remaining)?;
    }
    Ok(())
}

fn fact(property: &str, value: &crate::FactValue) -> Result<()> {
    use crate::FactValue;
    let concern_token = |v: &str| {
        token(v) && !v.starts_with("standards_restriction:") && !v.starts_with("knowledge_unknown:")
    };
    let valid = match (property, value) {
        ("purpose", FactValue::Text(v)) => [
            "key_establishment",
            "signature",
            "encryption",
            "hash",
            "unknown",
        ]
        .contains(&v.as_str()),
        ("quantum", FactValue::Text(v)) => [
            "vulnerable",
            "designed_resistant",
            "generic_search",
            "unknown",
        ]
        .contains(&v.as_str()),
        ("construction" | "standardization" | "combiner_assessment", FactValue::Text(v)) => {
            token(v)
        }
        ("parameters_known" | "negotiated_hybrid_monitor", FactValue::Boolean(_)) => true,
        ("classical_concerns" | "standards_restrictions", FactValue::Texts(v)) => {
            v.len() <= 16 && v.iter().all(|v| concern_token(v))
        }
        ("field_bits", FactValue::Integer(v)) => *v > 0 && *v <= 32768,
        ("public_key_bytes" | "signature_bytes", FactValue::Integer(v)) => {
            *v > 0 && *v <= 1_048_576
        }
        ("parameter_rule", FactValue::Fields(fields)) => {
            fields.iter().all(|(k, v)| match k.as_str() {
                "max_key_bits" | "min_key_bits" | "expected_key_bits" => {
                    v.parse::<u64>().is_ok_and(|v| v > 0 && v <= 65536)
                }
                "interpret_key_bits" | "interpret_named_curve" => v == "true" || v == "false",
                "parameters_kind" => v == "absent",
                "below_minimum_concern" => concern_token(v),
                _ => false,
            })
        }
        (property, FactValue::Fields(fields)) if property.starts_with("attack_model.") => {
            fields.len() == 4
                && fields.get("attack").is_some_and(|v| token(v))
                && fields
                    .get("assumption")
                    .is_some_and(|v| !v.is_empty() && v.len() <= 4096)
                && ["exponent_numerator", "exponent_denominator"]
                    .iter()
                    .all(|k| {
                        fields
                            .get(*k)
                            .is_some_and(|v| v.parse::<u32>().is_ok_and(|n| n > 0))
                    })
        }
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(Error::InvalidData)
    }
}

fn walk_identity<'a>(
    r: &'a Record,
    records: &'a BTreeMap<String, Record>,
    seen: &mut BTreeSet<&'a str>,
    depth: usize,
    remaining: &mut usize,
) -> Result<()> {
    *remaining = remaining.checked_sub(1).ok_or(Error::ResourceLimit)?;
    if depth > 8 || !seen.insert(&r.id) {
        return Err(Error::InvalidReference);
    }
    if let Body::Algorithm {
        family_ref,
        components,
        ..
    } = &r.body
    {
        for id in family_ref
            .iter()
            .chain(components.iter().map(|c| &c.algorithm_ref))
        {
            walk_identity(
                records.get(id).ok_or(Error::InvalidReference)?,
                records,
                seen,
                depth + 1,
                remaining,
            )?;
        }
    }
    seen.remove(r.id.as_str());
    Ok(())
}

pub(crate) fn disjoint(a: &Record, b: &Record, aw: &[Condition], bw: &[Condition]) -> bool {
    if a.valid_until
        .as_ref()
        .zip(b.valid_from.as_ref())
        .is_some_and(|(x, y)| x < y)
        || b.valid_until
            .as_ref()
            .zip(a.valid_from.as_ref())
            .is_some_and(|(x, y)| x < y)
    {
        return true;
    }
    aw.iter().any(|a| {
        bw.iter().any(|b| match (a, b) {
            (Condition::Equal { field: a, value: x }, Condition::Equal { field: b, value: y }) => {
                a == b && x != y
            }
            (
                Condition::Equal { field: a, value: x },
                Condition::NotEqual { field: b, value: y },
            )
            | (
                Condition::NotEqual { field: b, value: y },
                Condition::Equal { field: a, value: x },
            ) => a == b && x == y,
            (
                Condition::IntegerRange {
                    field: a,
                    min: am,
                    max: ax,
                },
                Condition::IntegerRange {
                    field: b,
                    min: bm,
                    max: bx,
                },
            ) => a == b && (ax < bm || bx < am),
            (
                Condition::VersionBaseline {
                    field: a,
                    capability_ref: ar,
                    comparison: ac,
                },
                Condition::VersionBaseline {
                    field: b,
                    capability_ref: br,
                    comparison: bc,
                },
            ) => a == b && ar == br && ac != bc,
            (
                Condition::VersionRange {
                    field: a,
                    min: am,
                    max_exclusive: ax,
                },
                Condition::VersionRange {
                    field: b,
                    min: bm,
                    max_exclusive: bx,
                },
            ) => {
                a == b
                    && (conditions::version(ax) <= conditions::version(bm)
                        || conditions::version(bx) <= conditions::version(am))
            }
            _ => false,
        })
    })
}
