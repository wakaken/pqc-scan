//! HTML-only condition groups. Exact private scope/predicate identities never leave memory.
use crate::{japanese::html as h, ReportLanguage};
use pqc_scan_core::{Finding, RecommendedAction, ScanDocument};
use pqc_scan_knowledge::{Body, Condition};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

pub(crate) struct Conditions {
    pub summary: String,
    pub compact: Option<crate::guidance_compact::Compact>,
    pub strategy: Option<Vec<String>>,
    pub details: String,
}

fn clean(value: &str, ordinal: usize) -> String {
    let value = pqc_scan_core::privacy::redact_text(value);
    value
        .split_inclusive(char::is_whitespace)
        .map(|token| {
            let private = ["cap:", "src:", "guidance:", "action:", "tasks/"]
                .iter()
                .filter_map(|p| token.find(p))
                .min();
            if let Some(start) = private {
                let suffix = token.trim_end().len();
                format!(
                    "{}[Private prerequisite {ordinal}]{}",
                    &token[..start],
                    &token[suffix..]
                )
            } else {
                token.to_string()
            }
        })
        .collect()
}
fn field_name(field: &str, ordinal: usize, ja: bool) -> String {
    if field.starts_with("project.") || field.starts_with("occurrence.") {
        return format!(
            "{} {ordinal}",
            if ja {
                "宣言の条件"
            } else {
                "Declaration condition"
            }
        );
    }
    if ja {
        let name = match field {
            "library.version" => "ライブラリの版",
            "backend" => "暗号バックエンド",
            "backend.version" => "バックエンドの版",
            "provider" => "プロバイダー",
            "provider.version" => "プロバイダーの版",
            "provider.loaded" => "プロバイダーの読み込み",
            "backend.algorithm_available" | "provider.algorithm_available" => "暗号方式の利用可否",
            "os" => "OS",
            "implementation" | "implementation.runtime.name" => "実行環境",
            "implementation.runtime.version" => "実行環境の版",
            "peer.hybrid_available" => "相手側のハイブリッド対応",
            "tls.version" => "TLSの版",
            "authentication.chain_and_hostname" => "証明書・ホスト名の検証",
            "authentication.host_key_and_user" => "ホスト鍵・ユーザー認証",
            "build.tls_enabled" => "ビルドのTLS対応",
            "build.hybrid_group_enabled" => "ビルドのハイブリッドグループ対応",
            "build.hybrid_kex_enabled" => "ビルドのハイブリッド鍵共有対応",
            "configuration.role" => "設定の役割",
            _ => return clean(field, ordinal),
        };
        name.into()
    } else {
        clean(field, ordinal).replace(['.', '_'], " ")
    }
}
fn predicate_text(predicate: &Condition, document: &ScanDocument, ordinal: usize) -> String {
    match predicate {
        Condition::Equal { value, .. } => format!("= {}", clean(value, ordinal)),
        Condition::NotEqual { value, .. } => format!("≠ {}", clean(value, ordinal)),
        Condition::IntegerRange { min, max, .. } => format!("[{min}, {max}]"),
        Condition::VersionRange {
            min, max_exclusive, ..
        } => format!(
            "[{}, {})",
            clean(min, ordinal),
            clean(max_exclusive, ordinal)
        ),
        Condition::VersionBaseline {
            comparison,
            capability_ref,
            ..
        } => format!(
            "{comparison:?}: {}",
            document
                .knowledge_presentation()
                .and_then(|kb| kb.record_title(capability_ref))
                .unwrap_or_else(|| format!("Version boundary {ordinal}"))
        ),
    }
}

pub(crate) fn conditions(
    document: Option<&ScanDocument>,
    finding: &Finding,
    action: &RecommendedAction,
    lang: ReportLanguage,
) -> Conditions {
    let mut out = condition_details(document, finding, action, lang);
    let Some(doc) = document else {
        return out;
    };
    let Some(g) = doc.remediation_guidance(&finding.finding_id, action) else {
        return out;
    };
    let Some(kb) = doc.knowledge_presentation() else {
        return out;
    };
    let ja = lang == ReportLanguage::Ja;
    // Group presentation by exact capability (hence subject, operation, purpose,
    // provider and private scope) and state. Retain every typed predicate inside.
    let mut groups: BTreeMap<String, (String, Vec<(String, String)>)> = BTreeMap::new();
    let mut raw = String::new();
    let mut citation_numbers = BTreeMap::new();
    let mut citations = Vec::new();
    for (index, key) in g.unresolved_conditions.iter().enumerate() {
        let mut resolved = false;
        for (scope, id) in g.capability_refs.iter().enumerate() {
            let Some(field) = key.strip_prefix(&format!("{id}:")) else {
                continue;
            };
            let Some(record) = kb.record(id) else {
                continue;
            };
            let Body::Capability { when, .. } = &record.body else {
                continue;
            };
            let title = source_title(kb, ja, id);
            let mut source_numbers = BTreeSet::new();
            collect_evidence(
                kb,
                &mut citation_numbers,
                &mut citations,
                record,
                &mut source_numbers,
            );
            let source_labels = source_numbers
                .iter()
                .map(|n| format!("[{}]", n))
                .collect::<Vec<_>>()
                .join(" ");
            for predicate in when
                .iter()
                .filter(|c| pqc_scan_core::knowledge::public::condition_field(c) == field)
            {
                let identity = format!("{id}|unconfirmed");
                let entry = groups.entry(identity).or_insert_with(|| {
                    (
                        format!(
                            "{} · {} {}",
                            title,
                            if ja { "適用範囲" } else { "Scope" },
                            scope + 1
                        ),
                        Vec::new(),
                    )
                });
                let typed = predicate_text(predicate, doc, index + 1);
                let display_field = field_name(field, index + 1, ja);
                entry
                    .1
                    .push((format!("{predicate:?}"), format!("{display_field} {typed}")));
                let original_field =
                    if field.starts_with("project.") || field.starts_with("occurrence.") {
                        format!(
                        "Private field {} (name withheld; exact identity retained for grouping)",
                        index + 1
                    )
                    } else {
                        clean(field, index + 1)
                    };
                write!(raw,"<tr><td>{} · {} {}</td><td><code>{}</code></td><td>{}</td><td><code>{} {}</code></td><td>{}</td><td>{}</td></tr>",h(&title),if ja {"適用範囲"} else {"Scope"},scope+1,h(&original_field),h(&pqc_scan_core::knowledge::public::condition(predicate)),h(&display_field),h(&typed),if ja {"未確認"} else {"Unconfirmed"},h(&source_labels)).unwrap();
                resolved = true;
            }
        }
        if !resolved {
            let text = condition_label(ja, index, key);
            groups.insert(format!("unknown:{index}:{key}"), (text.clone(), Vec::new()));
            write!(
                raw,
                "<tr><td>{}</td><td colspan=\"3\">{}</td><td>{}</td><td>—</td></tr>",
                index + 1,
                h(&text),
                if ja { "未確認" } else { "Unconfirmed" }
            )
            .unwrap();
        }
    }
    if !groups.is_empty() {
        write!(
            out.summary,
            "<details class=\"condition-summary\"><summary>{}: {} {} · {} {}</summary><ul>",
            if ja {
                "未確認の条件"
            } else {
                "Unconfirmed conditions"
            },
            g.unresolved_conditions.len(),
            if ja { "項目" } else { "items" },
            groups.len(),
            if ja { "適用範囲" } else { "scopes" }
        )
        .unwrap();
        for (text, predicates) in groups.values() {
            write!(
                out.summary,
                "<li>{} · {}<ul>",
                h(text),
                if ja { "未確認" } else { "Unconfirmed" }
            )
            .unwrap();
            for (_, description) in predicates {
                write!(out.summary, "<li>{}</li>", h(description)).unwrap();
            }
            out.summary.push_str("</ul></li>");
        }
        out.summary.push_str("</ul></details>");
        write!(out.details,"<h5>{}</h5><div class=\"evidence-table-wrap\"><table class=\"condition-evidence\"><thead><tr><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th></tr></thead><tbody>{raw}</tbody></table></div>",if ja {"適用条件の確認状況"}else{"Applicability evidence"},if ja {"適用範囲"}else{"Scope"},if ja {"条件フィールド"}else{"Field"},if ja {"確認する条件"}else{"Condition"},if ja {"条件の型・値"}else{"Type and value"},if ja {"確認状況"}else{"State"},if ja {"根拠資料"}else{"Sources"}).unwrap();
        if !citations.is_empty() {
            write!(
                out.details,
                "<h5>{}</h5><ul class=\"condition-sources\">{}</ul>",
                if ja {
                    "条件の根拠資料"
                } else {
                    "Condition sources"
                },
                citations
                    .iter()
                    .enumerate()
                    .map(|(i, c)| format!(
                        "<li class=\"condition-citation\"><strong>[{}]</strong> {c}</li>",
                        i + 1
                    ))
                    .collect::<Vec<_>>()
                    .join("")
            )
            .unwrap();
        }
    }
    out
}

fn collect_evidence(
    kb: &pqc_scan_core::knowledge::KnowledgePresentation,
    citation_numbers: &mut BTreeMap<String, usize>,
    citations: &mut Vec<String>,
    record: &pqc_scan_knowledge::Record,
    source_numbers: &mut BTreeSet<usize>,
) {
    for evidence in &record.evidence {
        if let Some(c) = kb
            .record(&evidence.source_ref)
            .and_then(|r| pqc_scan_core::knowledge::public::citation(r, &evidence.locator))
        {
            let mut citation = format!(
                "{} · {} · {} · {:?} · SHA256 <code>{}</code>",
                h(&c.title),
                h(&c.edition),
                h(c.locator.as_deref().unwrap_or("")),
                c.authority,
                h(&c.sha256)
            );
            if let Some(url) = c.url {
                if url.starts_with("https://") || url.starts_with("http://") {
                    write!(
                        citation,
                        " <a href=\"{}\" rel=\"noopener noreferrer\">{}</a>",
                        h(&url),
                        h(&url)
                    )
                    .unwrap();
                }
            }
            let number = *citation_numbers.entry(citation.clone()).or_insert_with(|| {
                citations.push(citation);
                citations.len()
            });
            source_numbers.insert(number);
        }
    }
}

fn condition_details(
    document: Option<&ScanDocument>,
    finding: &Finding,
    action: &RecommendedAction,
    lang: ReportLanguage,
) -> Conditions {
    Conditions {
        summary: String::new(),
        strategy: document
            .and_then(|doc| crate::guidance_compact::strategy_steps(doc, finding, action, lang)),
        compact: document
            .and_then(|doc| crate::guidance_compact::constraints(doc, finding, action, lang)),
        details: String::new(),
    }
}

fn condition_label(ja: bool, index: usize, key: &str) -> String {
    if key == "migration.upgrade_or_configuration_not_attested" {
        if ja {
            "必要な更新・設定変更の実施は未確認です。"
        } else {
            "Required upgrade or configuration completion is unconfirmed."
        }
        .into()
    } else if key == "target.deployment" {
        if ja {
            "実際の配備環境の対応状況は未確認です。"
        } else {
            "Actual deployment support is unconfirmed."
        }
        .into()
    } else {
        format!(
            "{}: {}",
            if ja {
                "追加条件の原文（未確認）"
            } else {
                "Additional original prerequisite (unconfirmed)"
            },
            clean(key, index + 1)
        )
    }
}

fn source_title(
    kb: &pqc_scan_core::knowledge::KnowledgePresentation,
    ja: bool,
    id: &str,
) -> String {
    kb.record_title(id)
        .unwrap_or_else(|| if ja { "適用範囲" } else { "Scope" }.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_fields_remain_distinct_and_private_values_stay_private() {
        assert_ne!(
            field_name("custom.one", 1, false),
            field_name("custom.two", 2, false)
        );
        assert_ne!(
            field_name("project.runtime.a", 1, false),
            field_name("project.runtime.b", 2, false)
        );
        assert_eq!(clean("cap:private", 1), "[Private prerequisite 1]");
        assert!(clean("Check cap:private and authenticated provisioning", 1)
            .ends_with("and authenticated provisioning"));
        assert!(!clean("password = 'CANARY103'", 1).contains("CANARY103"));
    }
}
