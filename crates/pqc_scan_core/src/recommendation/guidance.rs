//! Guidance is bound to the selected action payload, outside legacy inventory.
use crate::RecommendedAction;
pub use pqc_scan_knowledge::GuidanceApplicability;
use pqc_scan_knowledge::{Body, RecipeSelection, Record};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemediationGuidance {
    pub recipe_id: String,
    pub applicability: GuidanceApplicability,
    pub prerequisites: Option<String>,
    pub cautions: Option<String>,
    pub validation: Option<String>,
    pub unresolved_conditions: BTreeSet<String>,
    pub capability_refs: BTreeSet<String>,
}
#[derive(Debug, Clone)]
pub(crate) struct BoundGuidance {
    payload: String,
    pub message_identity: String,
    pub guidance: RemediationGuidance,
    pub migration: Option<pqc_scan_knowledge::MigrationPlan>,
    pub role: Option<pqc_scan_knowledge::MigrationRole>,
}
pub(crate) type GuidanceMap = BTreeMap<(String, String), BoundGuidance>;
impl BoundGuidance {
    pub fn new(
        recipe: &str,
        message: &Record,
        selection: RecipeSelection,
        action: &RecommendedAction,
    ) -> Self {
        let Body::Message { fields, .. } = &message.body else {
            unreachable!()
        };
        let text = |key| fields.get(key).map(|s| crate::privacy::redact_text(s));
        Self {
            payload: payload(action),
            message_identity: match &message.body {
                Body::Message { action_id, .. } => action_id.clone(),
                _ => unreachable!(),
            },
            migration: None,
            role: pqc_scan_knowledge::migration_role(message),
            guidance: RemediationGuidance {
                recipe_id: recipe.into(),
                applicability: selection.applicability,
                prerequisites: text("remediation.prerequisites"),
                cautions: text("remediation.cautions"),
                validation: text("remediation.validation"),
                unresolved_conditions: selection.unresolved_conditions,
                capability_refs: selection.capability_refs,
            },
        }
    }
    pub fn matches(&self, action: &RecommendedAction) -> bool {
        self.payload == payload(action)
    }
    pub(crate) fn with_migration(
        mut self,
        plan: Option<pqc_scan_knowledge::MigrationPlan>,
    ) -> Self {
        self.migration = plan;
        self
    }
    pub(crate) fn payload(&self) -> &str {
        &self.payload
    }
}
fn payload(action: &RecommendedAction) -> String {
    let mut action = action.clone();
    action.title = crate::privacy::redact_text(&action.title);
    action.rationale = crate::privacy::redact_text(&action.rationale);
    for value in action.steps.iter_mut().chain(&mut action.references) {
        *value = crate::privacy::redact_text(value);
    }
    for example in &mut action.code_examples {
        example.before = crate::privacy::redact_reference_text(&example.before);
        example.after = crate::privacy::redact_reference_text(&example.after);
    }
    serde_json::to_string(&action).expect("serializable action")
}
