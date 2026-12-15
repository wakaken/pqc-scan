//! Occurrence-bound human copy and private grouping identity.
use pqc_scan_core::{knowledge::KnowledgePresentation, Finding, RecommendedAction, ScanDocument};
use pqc_scan_knowledge::{Body, GuidanceApplicability, MigrationRole, Record};

use crate::ReportLanguage;

pub(crate) fn identity(
    document: Option<&ScanDocument>,
    finding: &Finding,
    action: &RecommendedAction,
    knowledge: Option<&KnowledgePresentation>,
) -> String {
    let messages: Vec<_> = ["en", "ja"]
        .into_iter()
        .map(|lang| {
            message(document, &finding.finding_id, action, knowledge, lang).map(|record| {
                (
                    record.id,
                    serde_json::to_string(&record.body).expect("message body"),
                )
            })
        })
        .collect();
    let guidance = document.and_then(|doc| doc.remediation_guidance(&finding.finding_id, action));
    let migration = document.and_then(|doc| doc.migration_guidance(&finding.finding_id, action));
    let role = document.and_then(|doc| doc.migration_role(&finding.finding_id, action));
    // These keys never enter report bytes. Retain even condition identifiers
    // omitted by the public projection and both locales' selected identities.
    format!(
        "{}|{guidance:?}|{migration:?}|{role:?}|{messages:?}",
        crate::grouping::key(action)
    )
}

pub(crate) fn message(
    document: Option<&ScanDocument>,
    finding_id: &str,
    action: &RecommendedAction,
    knowledge: Option<&KnowledgePresentation>,
    language: &str,
) -> Option<Record> {
    if let Some(doc) = document {
        if doc.remediation_guidance(finding_id, action).is_some() {
            return doc.remediation_message(finding_id, action, language);
        }
    }
    knowledge?.action_message(action, language)
}

pub(crate) fn paragraphs(
    document: Option<&ScanDocument>,
    finding_id: &str,
    action: &RecommendedAction,
    knowledge: Option<&KnowledgePresentation>,
    lang: ReportLanguage,
) -> Vec<(&'static str, String)> {
    let ja = lang == ReportLanguage::Ja;
    let label = |en, jp| if ja { jp } else { en };
    let mut out = Vec::new();
    let guidance = document.and_then(|doc| doc.remediation_guidance(finding_id, action));
    if guidance.is_none() && action.code_examples.is_empty() {
        return out;
    }
    let state = match guidance.map(|g| g.applicability) {
        Some(GuidanceApplicability::Matched) => label(
            "Static applicability matched; verify actual deployment.",
            "静的な適用条件に一致しています。実際の配備環境は別途検証してください。",
        ),
        Some(GuidanceApplicability::Conditional) => label(
            "Conditional reference: environment prerequisites remain unconfirmed.",
            "条件付きの参考例です。環境の前提条件は未確認です。",
        ),
        Some(GuidanceApplicability::Strategy) => label(
            "Investigation and migration strategy.",
            "調査・移行の方針です。",
        ),
        None => label(
            "Applicability unconfirmed; supplied reference material.",
            "適用条件は未確認です。提供された参考資料として確認してください。",
        ),
    };
    out.push((label("Applicability", "適用条件"), state.into()));
    if let Some(role) = document.and_then(|doc| doc.migration_role(finding_id, action)) {
        out.push((
            label("Migration path", "移行経路"),
            match role {
                MigrationRole::Primary => label(
                    "Primary: retain the detected implementation family.",
                    "主な移行案：検出した実装の系統を維持します。",
                ),
                MigrationRole::Alternative => label(
                    "Alternative: assess the implementation change separately.",
                    "別の選択肢：実装の変更に伴う作業を別途評価してください。",
                ),
            }
            .into(),
        ));
    }
    if document
        .and_then(|doc| doc.migration_guidance(finding_id, action))
        .is_some()
    {
        out.push((label("Example target", "参考例の対象"), label("After the required upgrade or configuration change; not evidence of the current deployment.", "必要な更新・設定変更を行った後の環境です。現在の配備状況を確認したものではありません。").into()));
    }
    if let (Some(doc), Some(guidance)) = (document, guidance) {
        for condition in crate::remediation::unresolved(doc, guidance) {
            out.push((
                label("Unconfirmed prerequisite", "未確認の条件（原文）"),
                condition,
            ));
        }
    }
    let record = message(
        document,
        finding_id,
        action,
        knowledge,
        if ja { "ja" } else { "en" },
    );
    let (record, fallback) = selected_record(document, finding_id, action, knowledge, ja, record);
    if fallback {
        out.push((
            "案内の言語",
            "日本語の補足が未登録のため、原文を表示します。".into(),
        ));
    }
    if let Some(Record {
        body: Body::Message { fields, .. },
        ..
    }) = record
    {
        for (key, en, jp) in [
            ("remediation.prerequisites", "Prerequisites", "前提条件"),
            ("remediation.cautions", "Cautions", "注意点"),
            ("remediation.validation", "Validation", "変更後の検証"),
        ] {
            if let Some(value) = fields.get(key) {
                out.push((label(en, jp), pqc_scan_core::privacy::redact_text(value)));
            }
        }
    }
    out
}

fn selected_record(
    document: Option<&ScanDocument>,
    finding_id: &str,
    action: &RecommendedAction,
    knowledge: Option<&KnowledgePresentation>,
    ja: bool,
    record: Option<Record>,
) -> (Option<Record>, bool) {
    if record.is_some() {
        (record, false)
    } else {
        (message(document, finding_id, action, knowledge, "en"), ja)
    }
}
