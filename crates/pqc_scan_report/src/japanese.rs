use std::path::Path;

use anyhow::Result;
use pqc_scan_core::{RecommendedAction, ScanResult};

pub(crate) fn severity(value: &str) -> &str {
    match value {
        "critical" => "緊急",
        "high" => "高",
        "medium" => "中",
        "low" => "低",
        "info" => "参考情報",
        _ => value,
    }
}

pub(crate) fn risk(value: &str) -> &str {
    match value {
        "quantum-safe" => "PQC方式の参照あり（対応完了の保証ではありません）",
        "quantum-uncertain" => "要確認（実装や設定の確認が必要）",
        "quantum-vulnerable" => "量子計算によるリスクあり",
        "non-quantum-risk" => "量子計算とは別のセキュリティ上の注意点",
        _ => value,
    }
}

pub(crate) fn localize_action(action: &mut RecommendedAction, _file: &str) {
    action.title = format!("日本語の案内が未登録です。原文：{}", action.title);
    action.priority = match action.priority.as_str() {
        "immediate" => "至急",
        "near-term" => "早めに対応",
        "planned" => "計画して対応",
        value => value,
    }
    .to_owned();
}

pub(crate) fn html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub(crate) fn md(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('[', "\\[")
        .replace(']', "\\]")
        .replace('|', "\\|")
        .replace('`', "\\`")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace(['\n', '\r'], " ")
}

pub(crate) fn write_html(
    result: &ScanResult,
    path: &Path,
) -> Result<Vec<pqc_scan_core::safe_output::OutputReceipt>> {
    crate::compact::html_report(result, path, crate::ReportLanguage::Ja)
}
pub(crate) fn write_markdown(
    result: &ScanResult,
    path: &Path,
) -> Result<pqc_scan_core::safe_output::OutputReceipt> {
    crate::compact::markdown_report(result, path, crate::ReportLanguage::Ja)
}

#[cfg(test)]
fn rule_text(id: &str) -> Option<(String, String)> {
    let kb = pqc_scan_knowledge::bundled();
    let record = kb.message_at(&format!("rule.{id}"), "ja", &kb.manifest().reference_date)?;
    let (record, _) = kb.render_message(record, &kb.manifest().reference_date)?;
    let pqc_scan_knowledge::Body::Message { fields, .. } = &record.body else {
        return None;
    };
    Some((
        fields.get("description")?.clone(),
        fields.get("migration_hint")?.clone(),
    ))
}
#[cfg(test)]
fn action_text(id: &str) -> Option<(String, String, Vec<String>)> {
    let kb = pqc_scan_knowledge::bundled();
    kb.records().find_map(|record| {
        let pqc_scan_knowledge::Body::Message {
            action_id,
            language,
            fields,
            ..
        } = &record.body
        else {
            return None;
        };
        if language != "ja" || fields.get("output_id").map(String::as_str) != Some(id) {
            return None;
        }
        let (record, _) = kb.render_message(
            kb.message_at(action_id, "ja", &kb.manifest().reference_date)?,
            &kb.manifest().reference_date,
        )?;
        let pqc_scan_knowledge::Body::Message { fields, steps, .. } = &record.body else {
            return None;
        };
        Some((
            fields.get("title")?.clone(),
            fields.get("rationale")?.clone(),
            steps.clone(),
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translated_titles_keep_algorithm_and_dependency_distinctions() {
        let ids = [
            ("JWT_RS256", "RS256"),
            ("JWT_PS256", "PS256"),
            ("DEP_PYCA_CRYPTOGRAPHY", "cryptography"),
            ("DEP_PYCRYPTODOME", "pycryptodome"),
            ("DEP_PARAMIKO", "paramiko"),
        ];
        for (id, name) in ids {
            assert!(
                rule_text(id).unwrap().0.contains(name),
                "missing {name} in {id}"
            );
        }
        assert_ne!(
            rule_text("TLS_RSA_KEY_EXCHANGE").unwrap().0,
            rule_text("TLS_RSA_CIPHER_SUITE").unwrap().0
        );
    }

    #[test]
    fn private_key_markers_require_confirmation_before_incident_actions() {
        for id in [
            "PRIVATE_KEY_RSA_HEADER",
            "PRIVATE_KEY_PKCS8_HEADER",
            "PRIVATE_KEY_OPENSSH_HEADER",
        ] {
            let (_, guidance) = rule_text(id).unwrap();
            assert!(guidance.contains("テスト用"));
            assert!(guidance.contains("運用中の鍵が露出していれば"));
        }
        let (_, rationale, steps) = action_text("incident.private-key-rotation").unwrap();
        assert!(rationale.contains("断定できません"));
        assert!(steps
            .iter()
            .any(|s| s.contains("運用中の鍵が露出していれば")));
        assert!(rule_text("CERT_PEM_CONTAINER")
            .unwrap()
            .1
            .contains("存在を断定できません"));
    }

    #[test]
    fn every_builtin_rule_and_action_has_japanese_copy() {
        let rules = pqc_scan_rules::RuleSet::load_from_dir(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules/default"),
        )
        .unwrap();
        for rule in rules.all() {
            assert!(rule_text(&rule.id).is_some(), "missing rule {}", rule.id);
        }
        let kb = pqc_scan_knowledge::bundled();
        for record in kb.records() {
            let pqc_scan_knowledge::Body::Message {
                action_id,
                language,
                fields,
                ..
            } = &record.body
            else {
                continue;
            };
            if language != "en" || !fields.contains_key("output_id") {
                continue;
            }
            assert!(
                kb.message_at(action_id, "ja", &kb.manifest().reference_date)
                    .and_then(|record| kb.render_message(record, &kb.manifest().reference_date))
                    .is_some(),
                "missing admitted Japanese action {action_id}"
            );
        }
    }
}
