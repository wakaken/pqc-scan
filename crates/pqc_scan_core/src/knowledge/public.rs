//! Public descriptions are separate from private knowledge graph identifiers.
use crate::privacy::redact_text;
use pqc_scan_knowledge::{Body, Condition, KnowledgeSnapshot, Record, SourceAuthority};
use serde::Serialize;

/// A citation users can read without access to repository task/evidence paths.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PublicSource {
    pub title: String,
    pub edition: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locator: Option<String>,
    pub sha256: String,
    pub authority: SourceAuthority,
}

fn internal_text(text: &str) -> bool {
    static PATTERN: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    PATTERN
        .get_or_init(|| {
            regex::Regex::new(
                r"(?i)\btask\d{3}(?:\b|_)|\btasks/\d{3}/|\b(?:cap|src|guidance|action):[A-Za-z0-9_.:-]+",
            )
            .expect("fixed pattern")
        })
        .is_match(text)
}
fn text(value: &str, fallback: &str) -> String {
    if internal_text(value) {
        fallback.into()
    } else {
        redact_text(value)
    }
}
fn words(value: &str) -> String {
    value.replace(['_', '-'], " ")
}
fn subject(kb: &KnowledgeSnapshot, id: &str) -> String {
    if let Some(Record {
        body: Body::Algorithm { name, .. },
        ..
    }) = kb.record(id)
    {
        return text(name, "the selected algorithm");
    }
    text(
        &words(id.split_once(':').map_or(id, |(_, name)| name)),
        "the selected implementation",
    )
}

pub fn source(record: &Record) -> Option<PublicSource> {
    let Body::Source {
        authority,
        document,
        edition,
        uri,
        sha256,
        retrieved_at,
        ..
    } = &record.body
    else {
        return None;
    };
    let local = matches!(
        authority,
        SourceAuthority::ImplementationEvidence | SourceAuthority::SyntheticFixture
    );
    Some(PublicSource {
        title: match authority {
            SourceAuthority::ImplementationEvidence => {
                "Reference example execution evidence".into()
            }
            SourceAuthority::SyntheticFixture => "Synthetic test input".into(),
            _ => text(document, "Reference documentation"),
        },
        edition: if local {
            format!(
                "Reviewed {}",
                record.reviewed_at.as_deref().unwrap_or(retrieved_at)
            )
        } else {
            text(edition, "Documented edition")
        },
        url: (!local && !internal_text(uri)).then(|| redact_text(uri)),
        locator: None,
        sha256: sha256.clone(),
        authority: *authority,
    })
}

/// A description, never an ID fallback. Used only at output boundaries.
pub fn record_title(kb: &KnowledgeSnapshot, record: &Record) -> String {
    match &record.body {
        Body::Source { .. } => {
            let s = source(record).expect("source");
            format!("{} — {}", s.title, s.edition)
        }
        Body::Algorithm { name, .. } => text(name, "Algorithm knowledge"),
        Body::Capability {
            subject: s,
            operation,
            algorithm_ref,
            ..
        } => format!(
            "{}: {} ({})",
            subject(kb, s),
            text(&words(operation), "documented operation"),
            subject(kb, algorithm_ref)
        ),
        Body::Recommendation { action_ref, .. } => action_title(kb, action_ref),
        Body::Message {
            fields, language, ..
        } => format!(
            "{} ({language})",
            fields
                .get("title")
                .or_else(|| fields.get("description"))
                .map(|s| text(s, "Guidance text"))
                .unwrap_or_else(|| "Guidance text".into())
        ),
        Body::Migration {
            from_ref, use_case, ..
        } => format!(
            "{} migration: {}",
            subject(kb, from_ref),
            text(&words(use_case), "documented use case")
        ),
        Body::Assessment {
            subject_ref,
            property,
            ..
        } => format!(
            "{}: {}",
            subject(kb, subject_ref),
            text(&words(property), "documented property")
        ),
        Body::Detection {
            rule: Some(rule), ..
        } => format!("Detection rule: {}", redact_text(&rule.id)),
        Body::Detection {
            values, language, ..
        } => {
            let parts: Vec<_> = [
                values.get("library"),
                values.get("api"),
                values.get("directive"),
                values.get("role"),
                language.as_ref(),
            ]
            .into_iter()
            .flatten()
            .map(|v| text(&words(v), "source context"))
            .collect();
            source_title(parts)
        }
    }
}

fn action_title(kb: &KnowledgeSnapshot, action_ref: &Option<String>) -> String {
    action_ref
        .as_deref()
        .and_then(|id| kb.record(id))
        .map(|r| format!("Guidance: {}", record_title(kb, r)))
        .unwrap_or_else(|| "Guidance selection".into())
}

fn source_title(parts: Vec<String>) -> String {
    if parts.is_empty() {
        "Source reference interpretation".into()
    } else {
        format!("Source reference: {}", parts.join(" · "))
    }
}

const FIELD_LABELS: &[(&str, &str)] = &[
    (
        "authentication.chain_and_hostname",
        "certificate-chain and hostname verification",
    ),
    (
        "authentication.host_key_and_user",
        "SSH host-key and user authentication",
    ),
    ("backend", "cryptographic backend"),
    (
        "backend.algorithm_available",
        "required algorithm in the cryptographic implementation",
    ),
    ("backend.version", "cryptographic backend version"),
    ("build.fips", "FIPS mode"),
    (
        "build.hybrid_group_enabled",
        "hybrid TLS group support in the selected build",
    ),
    (
        "build.hybrid_kex_enabled",
        "hybrid SSH key-exchange support in the selected build",
    ),
    ("build.pqc", "post-quantum support in the selected build"),
    ("build.tls_enabled", "TLS support in the selected build"),
    ("configuration.role", "configuration role"),
    (
        "experimental.spki_acknowledged",
        "acknowledgement of the experimental public-key format",
    ),
    ("feature.aws_lc_rs", "aws-lc-rs provider feature"),
    ("feature.fips", "FIPS mode"),
    ("feature.std", "standard-library feature"),
    ("feature.tls12", "TLS 1.2 feature"),
    ("implementation", "runtime implementation"),
    ("implementation.runtime.name", "runtime implementation"),
    (
        "implementation.runtime.version",
        "runtime implementation version",
    ),
    ("library.version", "product or library version"),
    ("os", "operating system"),
    (
        "peer.hybrid_available",
        "peer support for hybrid key exchange",
    ),
    ("provider", "cryptographic provider"),
    (
        "provider.algorithm_available",
        "required algorithm in the cryptographic implementation",
    ),
    ("provider.loaded", "required cryptographic provider"),
    ("provider.version", "cryptographic provider version"),
    ("runtime.godebug.tlsmlkem", "Go TLS ML-KEM runtime setting"),
    (
        "runtime.parameter_supported",
        "required runtime parameter set",
    ),
    ("tls.fips_only", "FIPS-only TLS mode"),
    ("tls.version", "TLS version"),
    (
        "wrapper.group_getter_available",
        "negotiated-group inspection method in the language wrapper",
    ),
    (
        "wrapper.groups_setter_available",
        "group-configuration method in the language wrapper",
    ),
];
fn field_label(field: &str) -> Option<&'static str> {
    let i = FIELD_LABELS
        .binary_search_by_key(&field, |entry| entry.0)
        .ok()?;
    Some(FIELD_LABELS[i].1)
}
#[test]
fn field_labels_are_sorted_with_explicit_aliases() {
    assert!(FIELD_LABELS.windows(2).all(|w| w[0].0 < w[1].0));
    assert_eq!(
        field_label("implementation"),
        Some("runtime implementation")
    );
    assert_eq!(
        field_label("implementation.runtime.name"),
        field_label("implementation")
    );
    assert_eq!(field_label("unregistered"), None);
}

/// Explains an unresolved predicate without leaking its graph key or field path.
pub fn condition(condition: &Condition) -> String {
    let field = match condition {
        Condition::Equal { field, .. }
        | Condition::NotEqual { field, .. }
        | Condition::IntegerRange { field, .. }
        | Condition::VersionRange { field, .. }
        | Condition::VersionBaseline { field, .. } => field,
    };
    let Some(label) = field_label(field) else {
        return "Check the additional environment prerequisite in the referenced documentation."
            .into();
    };
    condition_text(condition, label)
}

fn condition_text(condition: &Condition, label: &str) -> String {
    match condition {
        Condition::Equal { value, .. } if value == "true" => {
            format!("Confirm that {label} is enabled.")
        }
        Condition::Equal { value, .. } if value == "false" => {
            format!("Confirm that {label} is disabled.")
        }
        Condition::Equal { value, .. } => format!(
            "Confirm the {label} is {}.",
            text(value, "the documented value")
        ),
        Condition::NotEqual { value, .. } => format!(
            "Confirm the {label} is not {}.",
            text(value, "the excluded value")
        ),
        Condition::IntegerRange { min, max, .. } => {
            format!("Check that the {label} is between {min} and {max}.")
        }
        Condition::VersionRange {
            min, max_exclusive, ..
        } => format!("Check that the {label} is at least {min} and below {max_exclusive}."),
        Condition::VersionBaseline { .. } => format!(
            "Check the {label} against the version boundary in the referenced documentation."
        ),
    }
}

pub fn condition_field(condition: &Condition) -> &str {
    match condition {
        Condition::Equal { field, .. }
        | Condition::NotEqual { field, .. }
        | Condition::IntegerRange { field, .. }
        | Condition::VersionRange { field, .. }
        | Condition::VersionBaseline { field, .. } => field,
    }
}

/// Primary-document locators are useful; local execution paths stay private.
pub fn citation(record: &Record, locator: &str) -> Option<PublicSource> {
    let mut source = source(record)?;
    if matches!(
        source.authority,
        SourceAuthority::Primary | SourceAuthority::LocalPolicy
    ) {
        source.locator = Some(text(locator, "See the referenced documentation"));
    }
    Some(source)
}

/// The version-source key itself is private, including externally supplied keys.
pub fn version_component(field: &str) -> String {
    let parts: Vec<_> = field.split('.').collect();
    match parts.as_slice() {
        ["project", "library", name] => text(&words(name), "selected product or library"),
        ["project", "runtime", name] => format!("{} runtime", text(&words(name), "selected")),
        ["project", "build", name] => format!("{} build target", text(&words(name), "selected")),
        _ => "Selected product or library".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conditions_explain_checks_and_expected_values_without_private_paths() {
        assert_eq!(
            condition(&Condition::Equal {
                field: "backend.version".into(),
                value: "3.5.4".into()
            }),
            "Confirm the cryptographic backend version is 3.5.4."
        );
        assert_eq!(
            condition(&Condition::Equal {
                field: "peer.hybrid_available".into(),
                value: "true".into()
            }),
            "Confirm that peer support for hybrid key exchange is enabled."
        );
        let unknown = condition(&Condition::Equal {
            field: "cap:task099:private_check".into(),
            value: "PRIVATE_UNPUBLISHED_VALUE".into(),
        });
        assert!(!unknown.contains("task099") && !unknown.contains("PRIVATE_UNPUBLISHED_VALUE"));
        assert!(unknown.contains("referenced documentation"));
    }
    #[test]
    fn unknown_component_keys_cannot_reintroduce_developer_names() {
        for field in [
            "project.runtime.task099",
            "project.build.task099",
            "project.library.task099",
            "project.library.cap:task099",
        ] {
            let public = version_component(field);
            assert!(!public.contains("task099") && !public.contains("cap:"));
            assert!(public.contains("selected"));
        }
        assert_eq!(version_component("project.library.nginx"), "nginx");
    }
    #[test]
    fn private_execution_and_synthetic_sources_are_not_fake_public_document_links() {
        let mut record = pqc_scan_knowledge::bundled()
            .record("src:task099-execution-nginx-tls")
            .unwrap()
            .clone();
        let public = source(&record).unwrap();
        assert!(public.url.is_none() && public.locator.is_none());
        assert_eq!(public.title, "Reference example execution evidence");
        assert!(!serde_json::to_string(&public).unwrap().contains("tasks/"));
        if let Body::Source { authority, .. } = &mut record.body {
            *authority = SourceAuthority::SyntheticFixture;
        }
        assert_eq!(source(&record).unwrap().title, "Synthetic test input");
        let mut primary = pqc_scan_knowledge::bundled()
            .record("src:task099-nginx-ssl-doc")
            .unwrap()
            .clone();
        if let Body::Source { document, .. } = &mut primary.body {
            *document = "password = 'PUBLIC_SOURCE_SECRET'".into();
        }
        let public = citation(&primary, "ssl_conf_command").unwrap();
        assert!(public.url.as_ref().unwrap().starts_with("https://"));
        assert_eq!(public.locator.as_deref(), Some("ssl_conf_command"));
        assert!(!serde_json::to_string(&public)
            .unwrap()
            .contains("PUBLIC_SOURCE_SECRET"));
    }
}
