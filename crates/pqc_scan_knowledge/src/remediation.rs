//! Data-only remediation contract. Admission of working fixtures is a reviewed
//! maintenance operation; loading never compiles or executes message contents.
use crate::{conditions, Body, Error, Manifest, Record, Result, Support, Verification};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const CAPABILITY: &str = "remediation-guidance.v1";
pub fn source_context_dependencies(record: &Record) -> impl Iterator<Item = &str> {
    match &record.body {
        Body::Detection { key, values, .. } if key.starts_with("source.remediation.") => {
            values.get("binding_ref").map(String::as_str)
        }
        _ => None,
    }
    .into_iter()
}
const TEXT: &[&str] = &[
    "remediation.prerequisites",
    "remediation.cautions",
    "remediation.validation",
];
const EXAMPLE: &[&str] = &["example.language", "example.before", "example.after"];

pub(crate) fn dependencies(record: &Record) -> impl Iterator<Item = (&str, &str)> {
    let fields = match &record.body {
        Body::Message { fields, .. } => Some(fields),
        _ => None,
    };
    fields.into_iter().flatten().filter_map(|(key, value)| {
        key.strip_prefix("remediation.capability.")
            .map(|operation| (operation, value.as_str()))
    })
}

pub(crate) fn is_text(key: &str) -> bool {
    TEXT.contains(&key)
}

pub(crate) fn validate_source_context(
    record: &Record,
    manifest: &Manifest,
    records: &BTreeMap<String, Record>,
) -> Result<()> {
    let Body::Detection {
        adapter,
        key,
        values,
        target_ref,
        rule,
        ..
    } = &record.body
    else {
        return Ok(());
    };
    if !key.starts_with("source.remediation.") {
        return Err(Error::UnsupportedCapability);
    }
    if !manifest
        .required_capabilities
        .iter()
        .any(|s| s == CAPABILITY)
    {
        return Err(Error::UnsupportedCapability);
    }
    let source_key = key
        .strip_prefix("source.remediation.")
        .ok_or(Error::InvalidData)?;
    let native_tls = native_tls_context(source_key);
    if native_tls
        && !manifest
            .required_capabilities
            .iter()
            .any(|s| s == "native-tls-reference-context.v1")
    {
        return Err(Error::UnsupportedCapability);
    }
    let signature_context = source_key == "rule:TS_PY_RSA_USAGE:rsa.generate_private_key"
        || source_key == "source.csharp.class:System.Security.Cryptography.RSA:api_call_reference:System.Security.Cryptography.RSA.SignData";
    if signature_context
        && !manifest
            .required_capabilities
            .iter()
            .any(|s| s == "signature-reference-context.v1")
    {
        return Err(Error::UnsupportedCapability);
    }

    if ![
        "rule:",
        "source.node.api:",
        "source.node.receiver:",
        "source.python.generation:",
        "source.c.api:",
        "source.rust.tls_method:",
        "source.ruby.constructor:",
        "source.rust.generation:",
        "source.rust.receiver:",
        "source.jose.method:",
        "source.php.function:",
        "source.php.class:",
        "source.csharp.class:",
        "source.csharp.prefix:",
    ]
    .iter()
    .any(|prefix| source_key.starts_with(prefix))
        && values.get("kind").map(String::as_str) != Some("configuration_directive")
    {
        return Err(Error::UnsupportedCapability);
    }
    if adapter != "lookup.v1"
        || source_key.is_empty()
        || source_key.len() > 512
        || target_ref.is_some()
        || rule.is_some()
        || values.keys().any(|s| {
            ![
                "binding_ref",
                "kind",
                "package",
                "api_type",
                "library",
                "api",
                "operation",
                "purpose",
                "format",
                "directive",
                "role",
            ]
            .contains(&s.as_str())
        })
        || values.values().any(|s| {
            s.is_empty()
                || s.len() > 256
                || !s
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.:/+-".contains(&b))
        })
    {
        return Err(Error::InvalidData);
    }
    let kind = values.get("kind").ok_or(Error::InvalidData)?;
    if ![
        "api_call_reference",
        "configuration_directive",
        "symbol_reference",
    ]
    .contains(&kind.as_str())
    {
        return Err(Error::InvalidData);
    }
    let binding = values
        .get("binding_ref")
        .and_then(|id| records.get(id))
        .ok_or(Error::InvalidReference)?;
    if !matches!(&binding.body, Body::Detection { key, .. } if key == source_key || kind == "configuration_directive" && values.get("role").is_some_and(|role| source_key == format!("{key}:{role}")) || source_key == format!("{key}:{kind}") || values.get("api").is_some_and(|api| source_key == format!("rule:{key}:{api}") || key == "source.csharp.class:System.Security.Cryptography.RSA" && api == "System.Security.Cryptography.RSA.SignData" && source_key == format!("{key}:{kind}:{api}")))
        || binding.id == record.id
    {
        return Err(Error::InvalidReference);
    }
    if source_key.starts_with("rule:") {
        if kind != "api_call_reference"
            || !matches!(&binding.body, Body::Detection { adapter, rule: Some(rule), .. } if adapter == "regex.v1" && (rule.kind == "tree_sitter" || native_tls && rule.id == "PQC_RUBY_CLASSICAL_GROUPS"))
            || !matches!(&record.body, Body::Detection { language, .. } if language.as_deref() == Some("ruby") && native_tls
                    || language.as_deref() == Some("java")
                    || matches!((language.as_deref(), values.get("api").map(String::as_str)),
                        (Some("python"), Some("rsa.generate_private_key")))
                        && matches!(&binding.body, Body::Detection { key, .. } if key == "TS_PY_RSA_USAGE")
                    || matches!((language.as_deref(), values.get("api").map(String::as_str)),
                        (Some("go"), Some("tls.Config.CurvePreferences")) | (Some("rust"), Some("rustls.aws_lc_rs.kx_groups")))
                        && matches!(&binding.body, Body::Detection { key, .. } if key == "TS_TLS_RSA_CIPHER_LITERAL")
                    || language.as_deref() == Some("rust") && native_tls
                        && values.get("api").map(String::as_str) == Some("rustls.aws_lc_rs.kx_groups")
                        && matches!(&binding.body, Body::Detection { key, .. } if key == "TS_RUSTLS_CLASSICAL_GROUP_REFERENCE")
                    || language.as_deref() == Some("go") && native_tls
                        && values.get("api").map(String::as_str) == Some("tls.CurveID")
                        && matches!(&binding.body, Body::Detection { key, .. } if key == "TS_GO_CLASSICAL_GROUP_REFERENCE")
                    || language.is_none() && manifest.required_capabilities.iter().any(|c| c == crate::migration::CAPABILITY) && values.get("api").map(String::as_str) == Some("webcrypto.subtle.generateKey"))
        {
            return Err(Error::UnsupportedCapability);
        }
    } else if kind == "configuration_directive" {
        let extended = values
            .get("format")
            .is_some_and(|s| ["apache", "haproxy", "envoy"].contains(&s.as_str()));
        if extended
            && !manifest
                .required_capabilities
                .iter()
                .any(|s| s == "middleware-reference-context.v1")
        {
            return Err(Error::UnsupportedCapability);
        }
        if extended
            && !matches!(
                (
                    values.get("format").map(String::as_str),
                    values.get("role").map(String::as_str)
                ),
                (Some("apache"), Some("tls_server"))
                    | (Some("haproxy"), Some("frontend" | "backend"))
                    | (Some("envoy"), Some("downstream" | "upstream"))
            )
        {
            return Err(Error::InvalidData);
        }
        if !matches!(&binding.body, Body::Detection { rule: Some(_), adapter, .. } if adapter == "regex.v1")
            || !values.get("format").is_some_and(|s| {
                ["nginx", "openssh", "apache", "haproxy", "envoy"].contains(&s.as_str())
            })
            || !values.get("role").is_some_and(|s| {
                [
                    "client",
                    "server",
                    "tls_server",
                    "frontend",
                    "backend",
                    "downstream",
                    "upstream",
                ]
                .contains(&s.as_str())
            })
        {
            return Err(Error::UnsupportedCapability);
        }
    } else if ![
        "rule:",
        "source.node.api:",
        "source.node.receiver:",
        "source.python.generation:",
        "source.c.api:",
        "source.rust.tls_method:",
        "source.ruby.constructor:",
        "source.rust.generation:",
        "source.rust.receiver:",
        "source.jose.method:",
        "source.php.function:",
        "source.php.class:",
        "source.csharp.class:",
        "source.csharp.prefix:",
    ]
    .iter()
    .any(|prefix| source_key.starts_with(prefix))
    {
        return Err(Error::UnsupportedCapability);
    }
    let effective_date = record
        .valid_from
        .as_deref()
        .filter(|date| *date > manifest.reference_date.as_str())
        .or_else(|| {
            record
                .valid_until
                .as_deref()
                .filter(|date| *date < manifest.reference_date.as_str())
        })
        .unwrap_or(&manifest.reference_date);
    if record.verification == Verification::Verified
        && (!is_current(binding, effective_date)
            || !record.evidence.iter().any(|e| {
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
            }))
    {
        return Err(Error::InvalidReference);
    }
    let Body::Detection {
        adapter: source_adapter,
        language: source_language,
        ..
    } = &binding.body
    else {
        return Err(Error::InvalidReference);
    };
    let Body::Detection {
        language,
        message_ref,
        ..
    } = &record.body
    else {
        unreachable!()
    };
    if message_ref.is_some()
        || source_language
            .as_ref()
            .is_some_and(|s| language.as_ref() != Some(s))
        || kind != "configuration_directive"
            && !source_key.starts_with("rule:")
            && source_adapter != "lookup.v1"
        || kind != "configuration_directive"
            && ["format", "directive", "role"]
                .iter()
                .any(|key| values.contains_key(*key))
        || kind == "configuration_directive"
            && ["api", "api_type", "package"]
                .iter()
                .any(|key| values.contains_key(*key))
        || kind == "symbol_reference"
            && ["operation", "purpose"]
                .iter()
                .any(|key| values.contains_key(*key))
        || values.get("purpose").is_some_and(|s| {
            ![
                "signature",
                "kem",
                "encryption",
                "key_agreement",
                "tls_key_agreement",
                "tls_authentication",
                "ssh_key_agreement",
                "certificate_signature",
                "jose_signature",
            ]
            .contains(&s.as_str())
        })
    {
        return Err(Error::InvalidData);
    }
    if record.verification == Verification::Verified
        && record.evidence.iter().chain(&binding.evidence).any(|e| {
            records
                .get(&e.source_ref)
                .is_none_or(|source| !is_current(source, effective_date))
        })
    {
        return Err(Error::InvalidReference);
    }
    let required: &[&str] = match kind.as_str() {
        "api_call_reference" => &["library"],
        "configuration_directive" => &["library", "format", "directive", "role"],
        _ => &["library"],
    };
    if required.iter().any(|s| !values.contains_key(*s)) {
        return Err(Error::InvalidData);
    }
    if values.get("operation").is_some_and(|s| {
        ![
            "generate_keypair",
            "sign",
            "verify",
            "encrypt",
            "decrypt",
            "key_agreement",
            "encapsulate",
            "decapsulate",
            "prepare_signature",
            "construct_cipher",
            "configure_groups",
            "group_preferences",
            "configure_ssh_kex",
            "configure_protocols",
            "configure_ciphers",
        ]
        .contains(&s.as_str())
    }) {
        return Err(Error::InvalidData);
    }
    if values
        .get("operation")
        .and_then(|s| purpose(s))
        .zip(values.get("purpose"))
        .is_some_and(|(expected, actual)| expected != actual)
    {
        return Err(Error::InvalidData);
    }
    Ok(())
}

fn native_tls_context(source_key: &str) -> bool {
    source_key == "rule:PQC_RUBY_CLASSICAL_GROUPS:OpenSSL::SSL::SSLContext.groups"
        || source_key == "rule:TS_RUSTLS_CLASSICAL_GROUP_REFERENCE:rustls.aws_lc_rs.kx_groups"
        || source_key == "rule:TS_GO_CLASSICAL_GROUP_REFERENCE:tls.CurveID"
        || source_key == "source.c.api:SSL_CTX_set1_groups_list:api_call_reference"
}

fn is_current(record: &Record, date: &str) -> bool {
    record.verification == Verification::Verified
        && conditions::applies(record, &[], &crate::Premises::new(), date)
            == crate::Applicability::Applicable
}

/// Direct dependency closure for rendering and receipts, including primary
/// sources. Capability deployment conditions are deliberately not asserted here.
pub(crate) fn current_dependencies<'a>(
    record: &Record,
    resolve: impl Fn(&str) -> Option<&'a Record>,
    date: &str,
) -> Option<BTreeSet<&'a str>> {
    let mut used = BTreeSet::new();
    if !matches!(&record.body, Body::Message { fields, .. } if fields.contains_key("remediation.kind"))
    {
        return Some(used);
    }
    for evidence in &record.evidence {
        let source = resolve(&evidence.source_ref).filter(|r| is_current(r, date))?;
        used.insert(source.id.as_str());
    }
    for id in crate::message_dependencies(record).ok()? {
        let target = resolve(id).filter(|r| is_current(r, date))?;
        let Body::Capability { algorithm_ref, .. } = &target.body else {
            return None;
        };
        let algorithm = resolve(algorithm_ref).filter(|r| is_current(r, date))?;
        let mut primary = false;
        for dependency in [target, algorithm] {
            used.insert(dependency.id.as_str());
            for evidence in &dependency.evidence {
                let source = resolve(&evidence.source_ref).filter(|r| is_current(r, date))?;
                if !matches!(source.body, Body::Source { .. }) {
                    return None;
                }
                if dependency.id == target.id {
                    primary |= matches!(
                        source.body,
                        Body::Source {
                            authority: crate::SourceAuthority::Primary
                                | crate::SourceAuthority::SyntheticFixture,
                            ..
                        }
                    );
                }
                used.insert(source.id.as_str());
            }
        }
        if !primary {
            return None;
        }
    }
    Some(used)
}

pub(crate) fn purpose(operation: &str) -> Option<&str> {
    // These are operation classes, not a library/API support catalog. Unknown
    // operations do not derive a purpose; their scope needs factual admission.
    match operation {
        "generate_keypair" | "export_public_key" | "import_public_key" => None,
        "sign" | "verify" | "signature" => Some("signature"),
        "tls_signature" | "configure_signature_algorithms" => Some("tls_authentication"),
        "x509_signature" => Some("certificate_signature"),
        "encapsulate" | "decapsulate" | "key_encapsulation" => Some("kem"),
        "encrypt" | "decrypt" => Some("encryption"),
        "key_agreement" => Some("key_agreement"),
        "configure_ssh_kex" => Some("ssh_key_agreement"),
        "configure_groups"
        | "group_preferences"
        | "default_offer"
        | "tls_offer"
        | "preferred_tls_offer"
        | "inspect_negotiated_group" => Some("tls_key_agreement"),
        _ => None,
    }
}

fn validate_message(
    record: &Record,
    records: &BTreeMap<String, Record>,
    date: &str,
    purposes: &BTreeMap<&str, Vec<&Record>>,
    remaining: &mut usize,
) -> Result<()> {
    let Body::Message {
        fields, references, ..
    } = &record.body
    else {
        return Ok(());
    };
    if !fields.keys().any(|k| k.starts_with("remediation.")) {
        return Ok(());
    }
    let kind = fields.get("remediation.kind").ok_or(Error::InvalidData)?;
    if !["code", "configuration", "strategy"].contains(&kind.as_str()) {
        return Err(Error::InvalidData);
    }
    if references.iter().any(|r| r.contains("{{kb:")) {
        return Err(Error::InvalidData);
    }
    for (key, value) in fields {
        if key.starts_with("remediation.")
            && (value.trim().is_empty()
                || !(key == "remediation.kind"
                    || is_text(key)
                    || key.starts_with(crate::migration::PREFIX)
                    || key
                        .strip_prefix("remediation.capability.")
                        .is_some_and(|op| {
                            !op.is_empty()
                                && op.len() <= 64
                                && op.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                        })))
        {
            return Err(Error::InvalidData);
        }
        if is_text(key)
            && serde_json::from_str::<serde_json::Value>(value)
                .is_ok_and(|v| v.is_array() || v.is_object())
        {
            return Err(Error::InvalidData);
        }
        if key.starts_with("example.") && !EXAMPLE.contains(&key.as_str()) {
            return Err(Error::InvalidData);
        }
        // Examples and all identity/reference values are literal bytes. Only
        // the three explanatory paragraphs extend the old substitution surface.
        if (key.starts_with("example.") || key.starts_with("remediation.") && !is_text(key))
            && value.contains("{{kb:")
        {
            return Err(Error::InvalidData);
        }
    }
    let concrete = kind != "strategy";
    crate::migration::validate(record)?;
    if concrete {
        if ["remediation.prerequisites", "remediation.validation"]
            .iter()
            .chain(EXAMPLE)
            .any(|k| fields.get(*k).is_none_or(|v| v.trim().is_empty()))
        {
            return Err(Error::InvalidData);
        }
    } else if EXAMPLE.iter().any(|k| fields.contains_key(*k)) {
        return Err(Error::InvalidData);
    }
    let refs: Vec<_> = dependencies(record).collect();
    if refs.len() > 8 {
        return Err(Error::ResourceLimit);
    }
    if concrete && refs.is_empty() {
        return Err(Error::InvalidReference);
    }
    let mut algorithm = None;
    let mut subject = None;
    let mut operation_purpose = None;
    let mut migration_minimum: Option<[u64; 4]> = None;
    for (index, (operation, id)) in refs.iter().copied().enumerate() {
        let target = records.get(id).ok_or(Error::InvalidReference)?;
        let Body::Capability {
            operation: actual,
            algorithm_ref,
            subject: library,
            support,
            when,
            ..
        } = &target.body
        else {
            return Err(Error::InvalidReference);
        };
        if actual != operation || *support != Support::Supported {
            return Err(Error::InvalidReference);
        }
        if concrete && crate::migration::has_plan(record) {
            let version_conditions: Vec<_> = when.iter().filter(|c| matches!(c,
                crate::Condition::Equal { field, .. } | crate::Condition::VersionRange { field, .. } if field == "library.version"
            )).cloned().collect();
            // Portable OpenSSH is an exact edition, not a dotted range. An
            // absent/non-positive constraint must not become None == None.
            if conditions::version(&fields["remediation.migration.minimum_version"]).is_none()
                && !matches!(version_conditions.as_slice(),[crate::Condition::Equal{value,..}] if value==&fields["remediation.migration.tested_version"])
            {
                return Err(Error::InvalidData);
            }
            for c in &version_conditions {
                let minimum = minimum_fields(c);
                migration_minimum = migration_minimum.max(minimum);
            }
            let target = crate::Premises::from([(
                "library.version".into(),
                fields["remediation.migration.tested_version"].clone(),
            )]);
            // Check only the declared tested edition here; provider/backend
            // premises remain selection-time checks, never invented by load.
            if conditions::applies(
                records.get(id).ok_or(Error::InvalidReference)?,
                &version_conditions,
                &target,
                date,
            ) != crate::Applicability::Applicable
            {
                return Err(Error::InvalidData);
            }
        }
        for (_, other) in &refs[..index] {
            let previous = records.get(*other).ok_or(Error::InvalidReference)?;
            let Body::Capability {
                when: previous_when,
                ..
            } = &previous.body
            else {
                return Err(Error::InvalidReference);
            };
            if crate::validation::disjoint(target, previous, when, previous_when) {
                return Err(Error::Conflict);
            }
        }
        if algorithm
            .replace(algorithm_ref)
            .is_some_and(|old| old != algorithm_ref)
        {
            return Err(Error::Conflict);
        }
        if subject.replace(library).is_some_and(|old| old != library) {
            return Err(Error::Conflict);
        }
        if let Some(purpose) = purpose(operation) {
            if operation_purpose
                .replace(purpose)
                .is_some_and(|old| old != purpose)
            {
                return Err(Error::Conflict);
            }
            for claim in purposes.get(algorithm_ref.as_str()).into_iter().flatten() {
                *remaining = remaining.checked_sub(1).ok_or(Error::ResourceLimit)?;
                let Body::Assessment {
                    value: crate::FactValue::Text(value),
                    when,
                    ..
                } = &claim.body
                else {
                    unreachable!()
                };
                if is_current(claim, date)
                    && when.is_empty()
                    && value != "unknown"
                    && value
                        != match purpose {
                            "kem" | "key_agreement" | "tls_key_agreement" | "ssh_key_agreement" => {
                                "key_establishment"
                            }
                            "tls_authentication" | "certificate_signature" => "signature",
                            other => other,
                        }
                {
                    return Err(Error::Conflict);
                }
            }
        }
    }
    if concrete
        && crate::migration::has_plan(record)
        && migration_minimum
            != conditions::version(&fields["remediation.migration.minimum_version"])
    {
        return Err(Error::Conflict);
    }
    current_dependencies(record, |id| records.get(id), date).ok_or(Error::InvalidReference)?;
    Ok(())
}

fn minimum_fields(c: &crate::Condition) -> Option<[u64; 4]> {
    match c {
        crate::Condition::Equal { value, .. } => conditions::version(value),
        crate::Condition::VersionRange { min, .. } => conditions::version(min),
        _ => None,
    }
}

pub(crate) fn validate(manifest: &Manifest, records: &BTreeMap<String, Record>) -> Result<()> {
    let mut purposes: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
    for record in records.values() {
        if let Body::Assessment {
            subject_ref,
            property,
            value: crate::FactValue::Text(_),
            ..
        } = &record.body
        {
            if property == "purpose" {
                purposes.entry(subject_ref).or_default().push(record);
            }
        }
    }
    let mut remaining = 1_000_000;
    let mut pairs = BTreeMap::new();
    let mut recipe_outputs = BTreeSet::new();
    let mut output_identities: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for record in records.values() {
        let Body::Message {
            action_id,
            language,
            fields,
            ..
        } = &record.body
        else {
            continue;
        };
        if let Some(output) = fields.get("output_id") {
            output_identities
                .entry(output)
                .or_default()
                .insert(action_id);
            if fields
                .get("remediation.kind")
                .is_some_and(|k| k != "strategy")
            {
                recipe_outputs.insert(output.as_str());
            }
        }
        // Include both locales, so adding reserved semantics to only one side
        // cannot fall back to a legacy message with a different meaning.
        pairs.insert(
            (
                action_id,
                &record.valid_from,
                &record.valid_until,
                language.as_str(),
            ),
            record,
        );
        if fields.keys().any(|k| k.starts_with("remediation.")) {
            validate_migration_capability(manifest, records, &purposes, &mut remaining, record)?;
        }
    }
    if recipe_outputs.iter().any(|id| {
        output_identities
            .get(id)
            .is_some_and(|identities| identities.len() > 1)
    }) {
        return Err(Error::Conflict);
    }
    for record in records.values() {
        let Body::Message {
            action_id,
            language,
            fields,
            ..
        } = &record.body
        else {
            continue;
        };
        if !fields.keys().any(|k| k.starts_with("remediation.")) {
            continue;
        }
        let other = if language == "en" { "ja" } else { "en" };
        let pair = pairs
            .get(&(action_id, &record.valid_from, &record.valid_until, other))
            .ok_or(Error::InvalidReference)?;
        let Body::Message {
            fields: translated, ..
        } = &pair.body
        else {
            unreachable!()
        };
        if record.verification != pair.verification
            || crate::messages::substitution_dependencies(record)?
                != crate::messages::substitution_dependencies(pair)?
            || fields
                .keys()
                .filter(|k| k.starts_with("remediation."))
                .ne(translated.keys().filter(|k| k.starts_with("remediation.")))
            || fields.iter().any(|(key, value)| {
                (key == "remediation.kind"
                    || key.starts_with(crate::migration::PREFIX)
                    || key.starts_with("remediation.capability.")
                    || EXAMPLE.contains(&key.as_str())
                    || key == "output_id"
                    || key == "priority")
                    && translated.get(key) != Some(value)
            })
        {
            return Err(Error::Conflict);
        }
    }
    Ok(())
}

fn validate_migration_capability(
    manifest: &Manifest,
    records: &BTreeMap<String, Record>,
    purposes: &BTreeMap<&str, Vec<&Record>>,
    remaining: &mut usize,
    record: &Record,
) -> std::result::Result<(), Error> {
    if crate::migration::has_plan(record)
        && !manifest
            .required_capabilities
            .iter()
            .any(|c| c == crate::migration::CAPABILITY)
    {
        return Err(Error::UnsupportedCapability);
    }
    if !manifest
        .required_capabilities
        .iter()
        .any(|c| c == CAPABILITY)
    {
        return Err(Error::UnsupportedCapability);
    }
    let date = record
        .valid_from
        .as_deref()
        .filter(|d| *d > manifest.reference_date.as_str())
        .or_else(|| {
            record
                .valid_until
                .as_deref()
                .filter(|d| *d < manifest.reference_date.as_str())
        })
        .unwrap_or(&manifest.reference_date);
    validate_message(record, records, date, purposes, remaining)?;
    Ok(())
}
