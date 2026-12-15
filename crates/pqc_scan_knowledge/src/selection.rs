//! Bounded, direct-reference recipe selection. No example text is executable.
use crate::{
    conditions, Applicability, Body, Condition, KnowledgeSnapshot, Premises, Record,
    SourceAuthority, Support,
};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuidanceApplicability {
    Matched,
    Conditional,
    Strategy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeSelection {
    pub applicability: GuidanceApplicability,
    pub unresolved_conditions: BTreeSet<String>,
    pub capability_refs: BTreeSet<String>,
}

/// Exact display/operation binding used by reviewed execution-receipt evidence.
/// Receipt admission is a maintenance review, never a scanner-side execution.
pub fn recipe_digest(message: &Record) -> Option<String> {
    let Body::Message {
        action_id, fields, ..
    } = &message.body
    else {
        return None;
    };
    let mut values = vec![action_id.as_str()];
    for key in [
        "remediation.kind",
        "example.language",
        "example.before",
        "example.after",
    ] {
        values.push(fields.get(key)?.as_str());
    }
    for (key, value) in fields
        .iter()
        .filter(|(k, _)| k.starts_with("remediation.capability."))
    {
        values.extend([key.as_str(), value.as_str()]);
    }
    for (key, value) in fields
        .iter()
        .filter(|(k, _)| k.starts_with(crate::migration::PREFIX))
    {
        values.extend([key.as_str(), value.as_str()]);
    }
    Some(crate::sha256(&serde_json::to_vec(&values).ok()?))
}

fn field(condition: &Condition) -> &str {
    match condition {
        Condition::Equal { field, .. }
        | Condition::NotEqual { field, .. }
        | Condition::IntegerRange { field, .. }
        | Condition::VersionRange { field, .. }
        | Condition::VersionBaseline { field, .. } => field,
    }
}
use crate::remediation::purpose;
impl KnowledgeSnapshot {
    /// Source routing and target deployment are evaluated independently. Global
    /// runtime hints are never target-environment evidence for a concrete recipe.
    pub fn select_recipe(
        &self,
        recommendation: &Record,
        message: &Record,
        facts: &Premises,
        date: &str,
    ) -> RecipeSelection {
        let mut result = RecipeSelection {
            applicability: GuidanceApplicability::Strategy,
            unresolved_conditions: BTreeSet::new(),
            capability_refs: crate::remediation::dependencies(message)
                .map(|(_, id)| id.to_owned())
                .collect(),
        };
        if self.verified_at(&recommendation.id, date) != Some(recommendation)
            || self.verified_at(&message.id, date) != Some(message)
            || crate::remediation::current_dependencies(
                message,
                |id| self.verified_at(id, date),
                date,
            )
            .is_none()
        {
            return result;
        }
        let Body::Recommendation {
            match_field,
            match_value,
            when,
            action_ref,
            ..
        } = &recommendation.body
        else {
            return result;
        };
        let Body::Message { fields, .. } = &message.body else {
            return result;
        };
        if action_ref.as_deref() != Some(message.id.as_str())
            || !matches!(
                fields.get("remediation.kind").map(String::as_str),
                Some("code" | "configuration")
            )
            || facts.len() > 64
            || facts.iter().any(|(k, v)| k.len() > 256 || v.len() > 512)
            || facts.iter().any(|(key, value)| {
                (key.starts_with("project.library.")
                    || key.starts_with("project.runtime.")
                    || key.starts_with("project.build.") && crate::migration::has_plan(message))
                    && key.ends_with(".kind")
                    && value == "conflict"
            })
            || facts.get(match_field) != Some(match_value)
            || conditions::applies_with_knowledge(recommendation, when, facts, date, Some(self))
                != Applicability::Applicable
        {
            return result;
        }
        let config = fields["remediation.kind"] == "configuration";
        let middleware =
            middleware_context(&self.manifest().required_capabilities, message, config);
        let required: &[&str] = if middleware {
            &[
                "finding.rule_id",
                "occurrence.binding",
                "occurrence.kind",
                "occurrence.library",
                "occurrence.format",
                "occurrence.directive",
                "occurrence.role",
                "occurrence.operation",
                "occurrence.purpose",
            ]
        } else if config {
            &[
                "occurrence.binding",
                "occurrence.kind",
                "occurrence.library",
                "occurrence.format",
                "occurrence.directive",
                "occurrence.role",
                "occurrence.operation",
                "occurrence.purpose",
                "occurrence.algorithm_ref",
            ]
        } else {
            &[
                "occurrence.binding",
                "occurrence.kind",
                "occurrence.language",
                "occurrence.library",
                "occurrence.api",
                "occurrence.operation",
                "occurrence.purpose",
                "occurrence.algorithm_ref",
            ]
        };
        // Positive equalities are required. A missing/negative predicate cannot
        // turn an arbitrary name or an unknown role into a source identity.
        if required.iter().any(|key| !when.iter().any(|c| matches!(c, Condition::Equal { field, value } if field == key && facts.get(*key) == Some(value))))
            || facts.get("occurrence.binding").map(String::as_str) != Some("known")
            || facts.get("occurrence.kind").map(String::as_str) != Some(if config {"configuration_directive"} else {"api_call_reference"})
            || ["occurrence.algorithm_state", "occurrence.binding"].iter().any(|k| facts.get(*k).is_some_and(|v| v == "conflict" || v == "unknown")) { return result; }
        let Some(digest) = recipe_digest(message) else {
            return result;
        };
        let scope = format!("remediation.execution.v1:{digest}");
        if !message.evidence.iter().any(|e| {
            e.scope == scope
                && self.verified_at(&e.source_ref, date).is_some_and(|r| {
                    matches!(&r.body, Body::Source { authority: SourceAuthority::ImplementationEvidence, document, .. } if document == "Remediation execution receipt v1")
                })
        }) {
            return result;
        }
        let migration = crate::migration_plan(message, facts);
        if migration
            .as_ref()
            .is_some_and(|p| p.declared_version == crate::DeclaredVersion::Conflict)
        {
            return result;
        }
        let source_purpose = facts.get("occurrence.purpose").map(String::as_str);
        let mut operational = false;
        if result.capability_refs.is_empty() {
            return result;
        }
        // At most eight references, each with at most 32 conditions, validated
        // on package load. Do not query the whole capability catalog here.
        for id in &result.capability_refs {
            let Some(cap) = self.verified_at(id, date) else {
                return result;
            };
            let Body::Capability {
                when,
                support,
                operation,
                ..
            } = &cap.body
            else {
                return result;
            };
            if *support != Support::Supported {
                return result;
            }
            if let Some(p) = purpose(operation) {
                operational = true;
                if Some(p) != source_purpose {
                    return result;
                }
            } else if !["generate_keypair", "export_public_key", "import_public_key"]
                .contains(&operation.as_str())
            {
                return result;
            }
            let target: Premises = facts
                .iter()
                .filter_map(|(k, v)| {
                    if migration.is_some() {
                        return k
                            .strip_prefix("target.")
                            .map(|name| (name.to_owned(), v.clone()));
                    }
                    (excluded_runtime_key(k) && !k.starts_with("target."))
                        .then(|| (k.clone(), v.clone()))
                })
                .collect();
            if when.iter().any(|c| {
                let name = field(c);
                let prefix = name
                    .strip_suffix(".declared_version")
                    .or_else(|| name.strip_suffix(".version"))
                    .unwrap_or(name);
                let state = format!("{prefix}.kind");
                target.get(name).is_some_and(|v| v == "conflict")
                    || target.get(&state).is_some_and(|v| v == "conflict")
            }) {
                return result;
            }
            match conditions::applies_with_knowledge(cap, when, &target, date, Some(self)) {
                Applicability::NotApplicable => return result,
                Applicability::Unknown => {
                    for c in when {
                        if conditions::applies_with_knowledge(
                            cap,
                            std::slice::from_ref(c),
                            &target,
                            date,
                            Some(self),
                        ) == Applicability::Unknown
                        {
                            result
                                .unresolved_conditions
                                .insert(format!("{id}:{}", field(c)));
                        }
                    }
                }
                Applicability::Applicable => {}
            }
        }
        if !operational {
            return result;
        }
        if migration.is_some() {
            // A prospective recipe never attests completion of an upgrade or
            // applicability to the current environment. Current false premises
            // are preserved, not relabeled as unknown target premises.
            result
                .unresolved_conditions
                .insert("migration.upgrade_or_configuration_not_attested".into());
        }
        // Project declarations constrain candidates but never attest an installed
        // provider/backend/runtime. Require a separate deployment check when all
        // available predicates describe project declarations only.
        let has_deployment_condition = result.capability_refs.iter().any(|id| {
            matches!(&self.verified_at(id, date).expect("checked capability").body, Body::Capability { when, .. } if when.iter().any(|c| !field(c).starts_with("project.") && !field(c).starts_with("occurrence.")))
        });
        if !has_deployment_condition {
            result
                .unresolved_conditions
                .insert("target.deployment".into());
        }
        result.applicability = resolved_applicability(&result);
        result
    }
}

fn middleware_context(capabilities: &[String], message: &Record, config: bool) -> bool {
    config
        && crate::migration::has_plan(message)
        && capabilities
            .iter()
            .any(|c| c == "middleware-reference-context.v1")
}

fn resolved_applicability(result: &RecipeSelection) -> GuidanceApplicability {
    if result.unresolved_conditions.is_empty() {
        GuidanceApplicability::Matched
    } else {
        GuidanceApplicability::Conditional
    }
}

fn excluded_runtime_key(k: &str) -> bool {
    !k.starts_with("runtime.")
        && !k.starts_with("source.")
        && !k.starts_with("finding.")
        && !k.starts_with("reference.")
}
