use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;

use pqc_scan_core::{Finding, ScanDocument, ScanResult};

#[derive(Debug, Serialize)]
struct SarifReport {
    version: String,
    #[serde(rename = "$schema")]
    schema: String,
    runs: Vec<SarifRun>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifRun {
    column_kind: &'static str,
    tool: SarifTool,
    results: Vec<SarifResult>,
}

#[derive(Debug, Serialize)]
struct SarifTool {
    driver: SarifDriver,
}

#[derive(Debug, Serialize)]
struct SarifDriver {
    name: String,
    rules: Vec<SarifRule>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifRule {
    id: String,
    short_description: SarifMessage,
    full_description: SarifMessage,
    default_configuration: SarifDefaultConfiguration,
    #[serde(skip_serializing_if = "Option::is_none")]
    help: Option<SarifMessage>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifDefaultConfiguration {
    level: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifResult {
    rule_id: String,
    level: String,
    message: SarifMessage,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    locations: Vec<SarifLocation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    properties: Option<SarifResultProperties>,
}

#[derive(Debug, Serialize)]
struct SarifMessage {
    text: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifLocation {
    physical_location: SarifPhysicalLocation,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifPhysicalLocation {
    artifact_location: SarifArtifactLocation,
    #[serde(skip_serializing_if = "Option::is_none")]
    region: Option<SarifRegion>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifArtifactLocation {
    uri: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifRegion {
    start_line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    start_column: Option<usize>,
}

#[derive(Debug, Serialize)]
struct SarifResultProperties {
    migration_hint: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    recommended_actions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    guidance: Option<Vec<serde_json::Value>>,
}

pub fn write_sarif_report(
    result: &ScanResult,
    path: &Path,
) -> Result<pqc_scan_core::safe_output::OutputReceipt> {
    write_sarif_report_with_document(result, None, path)
}

pub fn write_sarif_report_with_document(
    result: &ScanResult,
    document: Option<&ScanDocument>,
    path: &Path,
) -> Result<pqc_scan_core::safe_output::OutputReceipt> {
    let mut rules = collect_rules(&result.findings);
    let mut results = Vec::new();
    for finding in &result.findings {
        let mut projected = to_result(finding);
        if let Some(document) = document {
            projected
                .properties
                .as_mut()
                .expect("result properties")
                .guidance = Some(actions(finding, document)?);
        }
        results.push(projected);
    }
    if let Some(document) = document {
        let mut by_rule: BTreeMap<&str, Vec<Vec<CommonAction<'_>>>> = BTreeMap::new();
        for (projected, finding) in results.iter().zip(&result.findings) {
            let public = projected
                .properties
                .as_ref()
                .expect("result properties")
                .guidance
                .as_deref()
                .expect("document guidance");
            let own = public
                .iter()
                .zip(&finding.recommended_actions)
                .map(|(value, action)| {
                    (
                        value,
                        crate::remediation::common_identity(document, &finding.finding_id, action),
                    )
                })
                .collect();
            by_rule.entry(&projected.rule_id).or_default().push(own);
        }
        for rule in &mut rules {
            rule.help = Some(common_help(&by_rule[rule.id.as_str()])?);
        }
    }
    let sarif = SarifReport {
        version: "2.1.0".to_string(),
        schema: "https://json.schemastore.org/sarif-2.1.0.json".to_string(),
        runs: vec![SarifRun {
            column_kind: "unicodeCodePoints",
            tool: SarifTool {
                driver: SarifDriver {
                    name: "pqc-scan".to_string(),
                    rules,
                },
            },
            results,
        }],
    };

    let json = serde_json::to_string_pretty(&sarif)?;
    pqc_scan_core::safe_output::write_with_receipt(path, json)
        .with_context(|| format!("failed to write {}", path.display()))
}

fn actions(finding: &Finding, document: &ScanDocument) -> Result<Vec<serde_json::Value>> {
    finding
        .recommended_actions
        .iter()
        .map(|action| {
            Ok(serde_json::to_value(crate::remediation::project(
                Some(document),
                &finding.finding_id,
                action,
            ))?)
        })
        .collect()
}

type CommonAction<'a> = (
    &'a serde_json::Value,
    Option<crate::remediation::CommonIdentity>,
);
fn common_help(occurrences: &[Vec<CommonAction<'_>>]) -> Result<SarifMessage> {
    let mut occurrences = occurrences.iter();
    let mut common = occurrences.next().cloned().unwrap_or_default();
    for own in occurrences {
        common.retain(|action| own.contains(action));
    }
    let mut text = String::from("Migration guidance. Before/after code is advisory reference material, never an automatic patch. Applicability describes static premises, not successful deployment; conditional examples require checking the unresolved target conditions. Missing remediation metadata means applicability is unconfirmed. See each result's properties.guidance for its complete occurrence-specific actions, prerequisites, cautions, verification and references.");
    if !common.is_empty() {
        text.push_str("\n\nGuidance shared by every occurrence of this rule (including reference examples):\n");
        text.push_str(&serde_json::to_string_pretty(
            &common.iter().map(|(public, _)| public).collect::<Vec<_>>(),
        )?);
    }
    Ok(SarifMessage { text })
}

fn collect_rules(findings: &[Finding]) -> Vec<SarifRule> {
    let mut uniq = BTreeMap::new();
    for finding in findings {
        uniq.entry(finding.rule_id.clone())
            .or_insert_with(|| SarifRule {
                id: finding.rule_id.clone(),
                short_description: SarifMessage {
                    text: finding.category.clone(),
                },
                full_description: SarifMessage {
                    text: finding.description.clone(),
                },
                default_configuration: SarifDefaultConfiguration {
                    level: severity_to_level(&finding.severity.to_string()).to_string(),
                },
                help: None,
            });
    }
    uniq.into_values().collect()
}

fn to_result(finding: &Finding) -> SarifResult {
    let action_titles: Vec<String> = finding
        .recommended_actions
        .iter()
        .take(4)
        .map(|action| format!("{} ({})", action.title, action.priority))
        .collect();
    let next_actions = if action_titles.is_empty() {
        String::new()
    } else {
        format!(" | next_actions={}", action_titles.join("; "))
    };

    SarifResult {
        rule_id: finding.rule_id.clone(),
        level: severity_to_level(&finding.severity.to_string()).to_string(),
        message: SarifMessage {
            text: format!(
                "{} | migration_hint={}{}",
                finding.description, finding.migration_hint, next_actions
            ),
        },
        locations: if finding.location.file.is_empty() {
            Vec::new()
        } else {
            vec![SarifLocation {
                physical_location: SarifPhysicalLocation {
                    artifact_location: SarifArtifactLocation {
                        uri: path_to_uri(&finding.location.file),
                    },
                    region: (finding.location.line > 0).then(|| SarifRegion {
                        start_line: finding.location.line,
                        start_column: sarif_column(finding),
                    }),
                },
            }]
        },
        properties: Some(SarifResultProperties {
            migration_hint: finding.migration_hint.clone(),
            recommended_actions: action_titles,
            guidance: None,
        }),
    }
}

fn severity_to_level(severity: &str) -> &'static str {
    match severity {
        "critical" | "high" => "error",
        "medium" => "warning",
        _ => "note",
    }
}

// Native AST columns mix a byte-based node start with a code-point match offset.
// Only an unmasked ASCII prefix can prove that the legacy value is also a
// code-point column. Never reread files or guess from a clipped/masked preview.
fn sarif_column(finding: &Finding) -> Option<usize> {
    let column = finding.location.column;
    if column == 0 {
        return None;
    }
    if finding.evidence.r#type == "tree_sitter_match" {
        let line = finding
            .source_snippet
            .as_ref()?
            .lines
            .iter()
            .find(|line| line.line == finding.location.line)?;
        if line.text.contains("[masked-") {
            return None;
        }
        let text = line.text.strip_suffix("...").unwrap_or(&line.text);
        if !text.get(..column - 1).is_some_and(str::is_ascii) {
            return None;
        }
    }
    Some(column)
}

// Locations contain filesystem paths, never already-encoded URIs. Encode UTF-8
// bytes once, including '%' and URI delimiters. Unix backslashes are filenames.
fn path_to_uri(path: &str) -> String {
    #[cfg(windows)]
    let normalized = path.replace('\\', "/");
    #[cfg(windows)]
    let path = normalized.as_str();

    let mut encoded = String::new();
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            use std::fmt::Write;
            write!(encoded, "%{byte:02X}").expect("writing to String cannot fail");
        }
    }
    #[cfg(windows)]
    {
        if path.starts_with("//") {
            return format!("file:{encoded}");
        }
        if path.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && path.as_bytes().get(1..3) == Some(b":/")
        {
            return format!("file:///{}:{}", &encoded[..1], &encoded[4..]);
        }
    }
    if path.starts_with('/') {
        format!("file://{encoded}")
    } else {
        encoded
    }
}

#[cfg(test)]
mod common_identity_tests {
    use super::*;
    fn identity(
        recipe: &str,
        message: &str,
        condition: &str,
    ) -> crate::remediation::CommonIdentity {
        crate::remediation::CommonIdentity {
            guidance: pqc_scan_core::recommendation::guidance::RemediationGuidance {
                recipe_id: recipe.into(),
                applicability: pqc_scan_knowledge::GuidanceApplicability::Conditional,
                prerequisites: None,
                cautions: None,
                validation: None,
                unresolved_conditions: std::collections::BTreeSet::from([condition.into()]),
                capability_refs: Default::default(),
            },
            message_id: message.into(),
            migration: None,
            role: None,
        }
    }
    #[test]
    fn identical_public_copy_never_merges_different_private_recipe_locale_or_conditions() {
        let public = serde_json::json!({"action_id":"reference.example","title":"Shared English copy","remediation":{"unresolved_conditions":["Check the additional prerequisite."]}});
        let key = identity(
            "recipe one",
            "English message one",
            "private capability:unknown.field.a",
        );
        let one = vec![(&public, Some(key.clone()))];
        for other in [
            identity(
                "recipe two",
                "English message one",
                "private capability:unknown.field.a",
            ),
            identity(
                "recipe one",
                "English message two",
                "private capability:unknown.field.a",
            ),
            identity(
                "recipe one",
                "English message one",
                "private capability:unknown.field.b",
            ),
        ] {
            let help = common_help(&[one.clone(), vec![(&public, Some(other))]]).unwrap();
            assert!(!help.text.contains("Shared English copy"));
            assert!(!help.text.contains("private capability"));
        }
        let help = common_help(&[one.clone(), one]).unwrap();
        assert!(help.text.contains("Shared English copy"));
        assert!(!help.text.contains("private capability"));
    }
}
