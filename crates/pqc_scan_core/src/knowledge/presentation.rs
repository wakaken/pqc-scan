//! Admitted display records tied to captured rules or exact caller-owned copy.
use pqc_scan_knowledge::{Body, KnowledgeSnapshot, Record};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

#[derive(Debug, Clone)]
pub struct KnowledgePresentation {
    snapshot: Arc<KnowledgeSnapshot>,
    rule_actions: BTreeMap<String, String>,
    action_variants: BTreeMap<String, Option<String>>,
    migrations: BTreeMap<String, pqc_scan_knowledge::MigrationPlan>,
}

impl KnowledgePresentation {
    /// Direct current record lookup in the captured immutable snapshot.
    pub fn record(&self, id: &str) -> Option<&Record> {
        self.snapshot
            .verified_at(id, &self.snapshot.manifest().reference_date)
    }
    pub fn record_title(&self, id: &str) -> Option<String> {
        self.record(id)
            .map(|record| crate::knowledge::public::record_title(&self.snapshot, record))
    }

    /// Display-only bridge for callers holding a legacy result without matcher
    /// provenance. Translate only exact admitted copy; never grant analysis.
    pub fn from_result_with_knowledge(
        result: &crate::ScanResult,
        snapshot: Arc<KnowledgeSnapshot>,
    ) -> Self {
        let date = &snapshot.manifest().reference_date;
        let mut rule_actions: BTreeMap<String, Option<String>> = BTreeMap::new();
        let mut action_variants: BTreeMap<String, Option<String>> = BTreeMap::new();
        let mut by_rule: BTreeMap<&str, Vec<&crate::Finding>> = BTreeMap::new();
        for finding in &result.findings {
            by_rule.entry(&finding.rule_id).or_default().push(finding);
        }
        for record in snapshot
            .records()
            .filter(|r| snapshot.verified_at(&r.id, date).is_some())
        {
            if let Body::Detection {
                rule: Some(rule),
                message_ref: Some(message),
                ..
            } = &record.body
            {
                let Some(findings) = by_rule.get(rule.id.as_str()) else {
                    continue;
                };
                let Some((message, _)) = snapshot
                    .verified_at(message, date)
                    .and_then(|r| snapshot.render_message(r, date))
                else {
                    continue;
                };
                let Body::Message {
                    action_id,
                    language,
                    fields,
                    ..
                } = &message.body
                else {
                    continue;
                };
                if language != "en"
                    || !findings.iter().all(|finding| {
                        fields.get("description") == Some(&finding.description)
                            && fields.get("migration_hint") == Some(&finding.migration_hint)
                    })
                {
                    continue;
                }
                let selected = rule_actions
                    .entry(rule.id.clone())
                    .or_insert_with(|| Some(action_id.clone()));
                if selected.as_deref() != Some(action_id) {
                    *selected = None;
                }
            }
            let Body::Message {
                action_id,
                language,
                ..
            } = &record.body
            else {
                continue;
            };
            if language != "en" {
                continue;
            }
            let Some((message, _)) = snapshot.render_message(record, date) else {
                continue;
            };
            let Some(action) = action_from_message(&message) else {
                continue;
            };
            let key = serde_json::to_string(&action).expect("serializable public action");
            let selected = action_variants
                .entry(key)
                .or_insert_with(|| Some(action_id.clone()));
            if selected.as_deref() != Some(action_id) {
                *selected = None;
            }
        }
        Self {
            snapshot,
            migrations: BTreeMap::new(),
            rule_actions: resolved_rule_actions(rule_actions),
            action_variants,
        }
    }
    pub(crate) fn capture(
        rules: &pqc_scan_rules::RuleSet,
        findings: &[crate::Finding],
        trace: &mut BTreeSet<String>,
        action_variants: BTreeMap<String, Option<String>>,
    ) -> Option<Self> {
        let snapshot = rules.shared_knowledge()?;
        let date = &snapshot.manifest().reference_date;
        let mut rule_actions = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for finding in findings {
            collect_actions(trace, snapshot, date, finding);
            if !seen.insert(&finding.rule_id) {
                continue;
            }
            let Some(rule) = rules.get(&finding.rule_id) else {
                continue;
            };
            let Some(binding) = rules.detection_binding(rule) else {
                continue;
            };
            let Body::Detection {
                message_ref: Some(id),
                ..
            } = &binding.body
            else {
                continue;
            };
            let Some((message, used)) = snapshot
                .verified_at(id, date)
                .and_then(|r| snapshot.render_message(r, date))
            else {
                continue;
            };
            let Body::Message {
                action_id, fields, ..
            } = &message.body
            else {
                continue;
            };
            // Preserve an author's custom copy even when the matcher still
            // intentionally opts into the built-in source-analysis adapter.
            if fields.get("description").map(String::as_str)
                != Some(rule.description.as_deref().unwrap_or(""))
                || fields.get("migration_hint") != Some(&rule.migration_hint)
            {
                continue;
            }
            trace.insert(binding.id.clone());
            trace.extend(used);
            rule_actions.insert(finding.rule_id.clone(), action_id.clone());
            collect_translations(trace, snapshot, date, action_id);
        }
        Some(Self {
            snapshot: Arc::clone(snapshot),
            migrations: BTreeMap::new(),
            rule_actions,
            action_variants,
        })
    }

    pub(crate) fn bind_migrations(
        &mut self,
        guidance: &crate::recommendation::guidance::GuidanceMap,
    ) {
        for bound in guidance.values() {
            if let Some(plan) = &bound.migration {
                self.migrations.insert(bound.payload().into(), plan.clone());
            }
        }
    }
    pub fn rule_message(&self, rule_id: &str, language: &str) -> Option<Record> {
        self.message(self.rule_actions.get(rule_id)?, language)
    }

    pub fn message(&self, action_id: &str, language: &str) -> Option<Record> {
        self.snapshot
            .message_at(
                action_id,
                language,
                &self.snapshot.manifest().reference_date,
            )
            .and_then(|record| {
                self.snapshot
                    .render_message(record, &self.snapshot.manifest().reference_date)
                    .map(|(record, _)| record)
            })
    }

    pub fn action_message(
        &self,
        action: &crate::RecommendedAction,
        language: &str,
    ) -> Option<Record> {
        let key = serde_json::to_string(action).ok()?;
        let mut message = match self.action_variants.get(&key) {
            Some(Some(identity)) => self.message(identity, language),
            Some(None) => None,
            None => {
                let english = self.message(&action.action_id, "en")?;
                (action_from_message(&english)
                    .and_then(|value| serde_json::to_string(&value).ok())
                    .as_ref()
                    == Some(&key))
                .then(|| self.message(&action.action_id, language))
                .flatten()
            }
        }?;
        if let Some(plan) = self.migrations.get(&key) {
            plan.project(&mut message);
        }
        Some(if action.code_examples.is_empty() {
            without_examples(message)
        } else {
            message
        })
    }
}

fn collect_actions(
    trace: &mut BTreeSet<String>,
    snapshot: &Arc<KnowledgeSnapshot>,
    date: &str,
    finding: &crate::Finding,
) {
    for action in &finding.recommended_actions {
        for language in ["en", "ja"] {
            if let Some(record) = snapshot.message_at(&action.action_id, language, date) {
                trace.insert(record.id.clone());
            }
        }
    }
}

fn collect_translations(
    trace: &mut BTreeSet<String>,
    snapshot: &Arc<KnowledgeSnapshot>,
    date: &str,
    action_id: &str,
) {
    for language in ["en", "ja"] {
        if let Some(record) = snapshot.message_at(action_id, language, date) {
            if let Some((_, used)) = snapshot.render_message(record, date) {
                trace.extend(used);
            }
        }
    }
}

fn resolved_rule_actions(
    rule_actions: BTreeMap<String, Option<String>>,
) -> BTreeMap<String, String> {
    rule_actions
        .into_iter()
        .filter_map(|(id, action)| action.map(|a| (id, a)))
        .collect()
}
fn without_examples(mut message: Record) -> Record {
    if let Body::Message { fields, .. } = &mut message.body {
        fields.retain(|key, _| !key.starts_with("example."));
    }
    message
}

pub(crate) fn action_from_message(record: &Record) -> Option<crate::RecommendedAction> {
    let Body::Message {
        fields,
        steps,
        references,
        ..
    } = &record.body
    else {
        return None;
    };
    let mut action = crate::RecommendedAction {
        action_id: fields.get("output_id")?.clone(),
        title: fields.get("title")?.clone(),
        priority: fields.get("priority")?.clone(),
        rationale: fields.get("rationale")?.clone(),
        steps: steps.clone(),
        references: references.clone(),
        code_examples: vec![],
    };
    if let (Some(language), Some(before), Some(after)) = (
        fields.get("example.language"),
        fields.get("example.before"),
        fields.get("example.after"),
    ) {
        action.code_examples.push(crate::CodeExample {
            language: language.clone(),
            before: before.clone(),
            after: after.clone(),
        });
    }
    Some(action)
}
