//! Admitted display records captured with the rules that actually matched.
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
}

impl KnowledgePresentation {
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
            for action in &finding.recommended_actions {
                for language in ["en", "ja"] {
                    if let Some(record) = snapshot.message_at(&action.action_id, language, date) {
                        trace.insert(record.id.clone());
                    }
                }
            }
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
            for language in ["en", "ja"] {
                if let Some(record) = snapshot.message_at(action_id, language, date) {
                    if let Some((_, used)) = snapshot.render_message(record, date) {
                        trace.extend(used);
                    }
                }
            }
        }
        Some(Self {
            snapshot: Arc::clone(snapshot),
            rule_actions,
            action_variants,
        })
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
        match self.action_variants.get(&key) {
            Some(Some(identity)) => self.message(identity, language),
            Some(None) => None,
            None => self.message(&action.action_id, language),
        }
    }
}
