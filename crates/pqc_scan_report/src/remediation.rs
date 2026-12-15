//! Canonical, sanitized machine projection; reference examples are never patches.
use pqc_scan_core::{RecommendedAction, ScanDocument};
use pqc_scan_knowledge::{Body, DeclaredVersion, GuidanceApplicability, MigrationRole};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Action<'a> {
    #[serde(flatten)]
    pub action: &'a RecommendedAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remediation: Option<Remediation>,
}

#[derive(Serialize)]
pub(crate) struct Remediation {
    schema_version: u8,
    language: &'static str,
    kind: String,
    applicability: &'static str,
    reference_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    prerequisites: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cautions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    validation: Option<String>,
    unresolved_conditions: Vec<String>,
    capabilities: Vec<String>,
    sources: Vec<pqc_scan_core::knowledge::public::PublicSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    migration: Option<Migration>,
}

#[derive(Serialize)]
struct Migration {
    stage: &'static str,
    component: String,
    minimum_version: String,
    tested_version: String,
    declared_version: Declaration,
    #[serde(skip_serializing_if = "Option::is_none")]
    build_target: Option<String>,
}

#[derive(Serialize)]
struct Declaration {
    state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
}

fn role(role: MigrationRole) -> &'static str {
    match role {
        MigrationRole::Primary => "primary",
        MigrationRole::Alternative => "alternative",
    }
}

pub(crate) fn project<'a>(
    document: Option<&ScanDocument>,
    finding_id: &str,
    action: &'a RecommendedAction,
) -> Action<'a> {
    Action {
        action,
        remediation: document.and_then(|doc| supplement(doc, finding_id, action)),
    }
}

fn supplement(
    document: &ScanDocument,
    finding_id: &str,
    action: &RecommendedAction,
) -> Option<Remediation> {
    let guidance = document.remediation_guidance(finding_id, action)?;
    let message = document.remediation_message(finding_id, action, "en")?;
    let Body::Message {
        fields,
        action_id: _,
        language,
        ..
    } = &message.body
    else {
        return None;
    };
    let kind = fields.get("remediation.kind")?;
    if language != "en" || !matches!(kind.as_str(), "code" | "configuration" | "strategy") {
        return None;
    }
    let clean = pqc_scan_core::privacy::redact_text;
    let text = |value: &Option<String>| value.as_deref().map(clean);
    let migration = migration_details(document, finding_id, action, clean, text);
    Some(Remediation {
        schema_version: 2,
        language: "en",
        kind: kind.clone(),
        applicability: guidance_applicability(guidance),
        reference_only: true,
        prerequisites: text(&guidance.prerequisites),
        cautions: text(&guidance.cautions),
        validation: text(&guidance.validation),
        unresolved_conditions: unresolved(document, guidance),
        capabilities: guidance_capabilities(document, guidance),
        sources: message_sources(document, message),
        role: document.migration_role(finding_id, action).map(role),
        migration,
    })
}

fn guidance_applicability(
    guidance: &pqc_scan_core::recommendation::guidance::RemediationGuidance,
) -> &'static str {
    match guidance.applicability {
        GuidanceApplicability::Matched => "matched",
        GuidanceApplicability::Conditional => "conditional",
        GuidanceApplicability::Strategy => "strategy",
    }
}

fn guidance_capabilities(
    document: &ScanDocument,
    guidance: &pqc_scan_core::recommendation::guidance::RemediationGuidance,
) -> Vec<String> {
    guidance
        .capability_refs
        .iter()
        .filter_map(|id| document.knowledge_presentation()?.record_title(id))
        .collect()
}

fn message_sources(
    document: &ScanDocument,
    message: pqc_scan_knowledge::Record,
) -> Vec<pqc_scan_core::knowledge::public::PublicSource> {
    message
        .evidence
        .iter()
        .filter_map(|e| {
            document
                .knowledge_presentation()?
                .record(&e.source_ref)
                .and_then(|record| pqc_scan_core::knowledge::public::citation(record, &e.locator))
        })
        .fold(Vec::new(), |mut sources, source| {
            if !sources.contains(&source) {
                sources.push(source);
            }
            sources
        })
}

fn migration_details(
    document: &ScanDocument,
    finding_id: &str,
    action: &RecommendedAction,
    clean: fn(&str) -> String,
    text: impl Fn(&Option<String>) -> Option<String>,
) -> Option<Migration> {
    document.migration_guidance(finding_id, action).map(|plan| {
        let (state, value) = match &plan.declared_version {
            DeclaredVersion::Below(v) => ("below", Some(clean(v))),
            DeclaredVersion::AtOrAbove(v) => ("at_or_above", Some(clean(v))),
            DeclaredVersion::Missing => ("missing", None),
            DeclaredVersion::Unresolved => ("unresolved", None),
            DeclaredVersion::Conflict => ("conflict", None),
        };
        Migration {
            stage: "after_upgrade",
            component: pqc_scan_core::knowledge::public::version_component(&plan.version_field),
            minimum_version: clean(&plan.minimum_version),
            tested_version: clean(&plan.tested_version),
            declared_version: Declaration { state, value },
            build_target: text(&plan.build_target),
        }
    })
}

pub(crate) fn unresolved(
    document: &ScanDocument,
    guidance: &pqc_scan_core::recommendation::guidance::RemediationGuidance,
) -> Vec<String> {
    use pqc_scan_core::knowledge::public::{condition, condition_field};
    guidance.unresolved_conditions.iter().enumerate().map(|(index,key)| {
        let explain = || {
            if key=="migration.upgrade_or_configuration_not_attested" {
                return "Confirm that the required upgrade or configuration changes have been completed.".to_string();
            }
            if key=="target.deployment" {
                return "Verify support in the deployed environment; project declarations alone are insufficient.".to_string();
            }
            for id in &guidance.capability_refs {
                let Some(field)=key.strip_prefix(&format!("{id}:")) else {continue;};
                let Some(presentation)=document.knowledge_presentation() else {break;};
                let Some(record)=presentation.record(id) else {break;};
                let Body::Capability{when,..}=&record.body else {break;};
                let title=presentation.record_title(id).unwrap_or_else(||"Selected capability".into());
                let checks:Vec<_>=when.iter().filter(|c|condition_field(c)==field).map(condition).collect();
                if !checks.is_empty(){return if guidance.capability_refs.len()==1 { checks.join(" ") } else {format!("{title}: {}",checks.join(" "))};}
            }
            "Check the additional deployment prerequisite in the referenced documentation.".to_string()
        };
        format!("{}. {}",index+1,explain())
    }).collect()
}

/// Private comparison retains information that the readable projection can omit.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct CommonIdentity {
    pub(crate) guidance: pqc_scan_core::recommendation::guidance::RemediationGuidance,
    pub(crate) message_id: String,
    pub(crate) migration: Option<pqc_scan_knowledge::MigrationPlan>,
    pub(crate) role: Option<MigrationRole>,
}
pub(crate) fn common_identity(
    document: &ScanDocument,
    finding_id: &str,
    action: &RecommendedAction,
) -> Option<CommonIdentity> {
    let guidance = document.remediation_guidance(finding_id, action)?;
    let message = document.remediation_message(finding_id, action, "en")?;
    Some(CommonIdentity {
        guidance: guidance.clone(),
        message_id: message.id,
        migration: document.migration_guidance(finding_id, action).cloned(),
        role: document.migration_role(finding_id, action),
    })
}
