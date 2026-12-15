//! Selected-snapshot advice; no runtime support is inferred from a declaration.
use super::*;
use pqc_scan_knowledge::{Applicability, Body, KnowledgeSnapshot, Premises};
use std::collections::BTreeMap;

pub(crate) fn annotate(
    findings: &mut [Finding],
    profile: &RuntimeProfile,
    kb: &KnowledgeSnapshot,
    trace: &mut BTreeSet<String>,
    scoped: &BTreeMap<String, Premises>,
) -> (
    BTreeMap<String, Option<String>>,
    super::guidance::GuidanceMap,
) {
    let date = &kb.manifest().reference_date;
    let mut variants = BTreeMap::new();
    let mut guidance = super::guidance::GuidanceMap::new();
    let flags = kb.advice_flags(date);
    let mut dependency_facts = Premises::new();
    for record in &flags {
        let Body::Detection { values, .. } = &record.body else {
            unreachable!()
        };
        if values["field"] == "profile.dependency_name" {
            trace.insert(record.id.clone());
            let matched = match_dependency(profile, values);
            merge_flag(&mut dependency_facts, &values["fact"], matched);
        }
    }
    for finding in findings {
        finding.recommended_actions.clear();
        let mut facts = premises(finding, profile);
        if let Some(context) = scoped.get(&finding.finding_id) {
            facts.extend(context.clone());
        }
        facts.extend(dependency_facts.clone());
        for record in &flags {
            let Body::Detection { values, .. } = &record.body else {
                unreachable!()
            };
            let field = values["field"].as_str();
            if field == "profile.dependency_name" {
                continue;
            }
            trace.insert(record.id.clone());
            premise_value(finding, &mut facts, values, field);
        }
        for (record, applicability) in kb.recommendations(&facts, date) {
            trace.insert(record.id.clone());
            trace.extend(pqc_scan_knowledge::condition_dependencies(record).map(str::to_owned));
            if applicability != Applicability::Applicable {
                continue;
            }
            let Body::Recommendation {
                action_ref,
                terminal,
                ..
            } = &record.body
            else {
                unreachable!()
            };
            let mut applied = action_ref.is_none();
            if let Some((mut message, used)) = selected_action(kb, date, action_ref) {
                let Body::Message { action_id, .. } = &message.body else {
                    unreachable!()
                };
                let action_id = action_id.clone();
                trace.extend(used);
                collect_localized_messages(kb, trace, date, &action_id);
                let selection = kb.select_recipe(
                    record,
                    kb.verified_at(action_ref.as_deref().expect("message reference"), date)
                        .expect("current rendered message"),
                    &facts,
                    date,
                );
                let migration = pqc_scan_knowledge::migration_plan(&message, &facts);
                if let Some(plan) = &migration {
                    plan.project(&mut message);
                }
                let Some(mut action) = crate::knowledge::action_from_message(&message) else {
                    continue;
                };
                let concrete =
                    selection.applicability != pqc_scan_knowledge::GuidanceApplicability::Strategy;
                if !concrete {
                    if matches!(&message.body, Body::Message { fields, .. } if fields.get("remediation.kind").is_some_and(|k| k != "strategy"))
                    {
                        continue;
                    }
                    action.code_examples.clear();
                }
                // New advice terminates only for a newly retained matched recipe.
                // Existing code-free safety stops preserve legacy semantics.
                applied = selection.applicability
                    == pqc_scan_knowledge::GuidanceApplicability::Matched
                    || matches!(&message.body, Body::Message { fields, .. } if !fields.contains_key("remediation.kind") && !fields.contains_key("example.after"));
                if !finding
                    .recommended_actions
                    .iter()
                    .any(|a| a.action_id == action.action_id)
                {
                    // Identical English payloads with distinct locale identities
                    // cannot silently select one translation during grouping.
                    let key = serde_json::to_string(&action).expect("serializable public action");
                    let selected = variants
                        .entry(key)
                        .or_insert_with(|| Some(action_id.clone()));
                    if selected.as_deref() != Some(action_id.as_str()) {
                        *selected = None;
                    }
                    guidance.insert(
                        (finding.finding_id.clone(), action.action_id.clone()),
                        super::guidance::BoundGuidance::new(
                            &record.id, &message, selection, &action,
                        )
                        .with_migration(migration),
                    );
                    finding.recommended_actions.push(action);
                } else {
                    applied = false;
                }
            }
            if *terminal && applied {
                break;
            }
        }
        // Stable role groups keep the admitted primary route visible first.
        // Existing actions keep their relative order; v1 packages have no roles.
        // Collection/terminal semantics above are unchanged.
        finding.recommended_actions.sort_by_key(|action| {
            match guidance
                .get(&(finding.finding_id.clone(), action.action_id.clone()))
                .and_then(|bound| bound.role)
            {
                Some(pqc_scan_knowledge::MigrationRole::Primary) => 0,
                None => 1,
                Some(pqc_scan_knowledge::MigrationRole::Alternative) => 2,
            }
        });
    }
    (variants, guidance)
}

fn premise_value(
    finding: &mut Finding,
    facts: &mut BTreeMap<String, String>,
    values: &BTreeMap<String, String>,
    field: &str,
) {
    let value = if field == "finding.location" {
        Some(finding.location.file.as_str())
    } else {
        facts.get(field).map(String::as_str)
    };
    let matched = value.is_some_and(|v| matches_flag(values, v));
    merge_flag(facts, &values["fact"], matched);
}

fn selected_action(
    kb: &KnowledgeSnapshot,
    date: &str,
    action_ref: &Option<String>,
) -> Option<(pqc_scan_knowledge::Record, BTreeSet<String>)> {
    action_ref
        .as_deref()
        .and_then(|id| kb.verified_at(id, date))
        .and_then(|record| kb.render_message(record, date))
}

fn collect_localized_messages(
    kb: &KnowledgeSnapshot,
    trace: &mut BTreeSet<String>,
    date: &str,
    action_id: &str,
) {
    for locale in ["en", "ja"] {
        if let Some(message) = kb.message_at(action_id, locale, date) {
            if let Some((_, used)) = kb.render_message(message, date) {
                trace.extend(used);
            }
        }
    }
}

fn match_dependency(profile: &RuntimeProfile, values: &BTreeMap<String, String>) -> bool {
    profile
        .dependency_references
        .iter()
        .any(|(ecosystem, name)| {
            values.get("exclude_ecosystem") != Some(ecosystem) && matches_flag(values, name)
        })
}

fn merge_flag(facts: &mut Premises, fact: &str, matched: bool) {
    let previous = facts.get(fact).is_some_and(|v| v == "true");
    facts.insert(fact.into(), (previous || matched).to_string());
}

pub(super) fn matches_flag(values: &BTreeMap<String, String>, input: &str) -> bool {
    let (input, expected) = if values["case"] == "ascii_insensitive" {
        (
            std::borrow::Cow::Owned(input.to_ascii_lowercase()),
            std::borrow::Cow::Owned(values["value"].to_ascii_lowercase()),
        )
    } else {
        (
            std::borrow::Cow::Borrowed(input),
            std::borrow::Cow::Borrowed(values["value"].as_str()),
        )
    };
    match values["operator"].as_str() {
        "equal" => input == expected,
        "prefix" => input.starts_with(expected.as_ref()),
        "contains" => input.contains(expected.as_ref()),
        _ => false,
    }
}

fn premises(finding: &Finding, profile: &RuntimeProfile) -> Premises {
    let metadata = &finding.evidence.metadata;
    let mut facts = Premises::from([
        ("finding.rule_id".into(), finding.rule_id.clone()),
        (
            "finding.category".into(),
            finding.category.to_ascii_lowercase(),
        ),
        (
            "finding.evidence_type".into(),
            finding.evidence.r#type.clone(),
        ),
        ("finding.risk".into(), finding.risk.as_str().into()),
        (
            "finding.reference_kind".into(),
            metadata.get("reference_kind").cloned().unwrap_or_default(),
        ),
        (
            "finding.scope".into(),
            metadata.get("scope").cloned().unwrap_or_default(),
        ),
        (
            "source.language".into(),
            detect_language(finding).unwrap_or("unknown").into(),
        ),
        (
            "finding.dependency_reference".into(),
            matches!(
                finding.evidence.r#type.as_str(),
                "dependency" | "sbom_dependency"
            )
            .to_string(),
        ),
    ]);
    collect_premises(metadata, &mut facts);
    if finding.evidence.r#match.len() <= 256
        && !finding.evidence.r#match.chars().any(char::is_control)
    {
        facts.insert(
            "finding.public_label".into(),
            finding.evidence.r#match.clone(),
        );
    }
    for (language, hint) in [
        ("java", &profile.java_version),
        ("node", &profile.node_version),
        ("go", &profile.go_version),
        ("python", &profile.python_version),
        ("rust", &profile.rust_version),
        ("ruby", &profile.ruby_version),
    ] {
        let exact = exact_match(hint);
        facts.insert(
            format!("runtime.{language}.hint_kind"),
            if exact.is_some() {
                "exact_declaration"
            } else if hint.is_some() {
                "constraint_or_unresolved"
            } else {
                "missing"
            }
            .into(),
        );
        if let Some(exact) = exact {
            facts.insert(format!("runtime.{language}.declared_version"), exact.into());
        }
    }
    facts
}

fn collect_premises(metadata: &BTreeMap<String, String>, facts: &mut BTreeMap<String, String>) {
    for (field, metadata_key) in [
        ("finding.dep_name", "dep_name"),
        ("finding.dep_ecosystem", "dep_ecosystem"),
    ] {
        if let Some(value) = metadata
            .get(metadata_key)
            .filter(|s| s.len() <= 256 && !s.chars().any(char::is_control))
        {
            facts.insert(field.into(), value.clone());
        } else if !metadata.contains_key(metadata_key) {
            facts.insert(field.into(), String::new());
        }
    }
}

fn exact_match(hint: &Option<String>) -> Option<&str> {
    hint.as_deref().filter(|value| {
        value.len() <= 64
            && (1..=4).contains(&value.split('.').count())
            && value.split('.').all(|p| {
                !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u64>().is_ok()
            })
    })
}
