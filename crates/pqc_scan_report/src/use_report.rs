//! Read-only, script-free projection of the same decisions in both report formats.
use crate::ReportLanguage;
use pqc_scan_core::migration::{uses, Error, Result};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write;

fn text(v: &Value) -> String {
    match v {
        Value::Null => "—".into(),
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(text).collect::<Vec<_>>().join(" · "),
        Value::Object(fields) => fields
            .iter()
            .filter(|(_, v)| !v.is_null())
            .map(|(k, v)| format!("{k} = {}", text(v)))
            .collect::<Vec<_>>()
            .join(" · "),
        _ => v.to_string(),
    }
}
fn rows<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v[key].as_array().map_or(&[], Vec::as_slice)
}
fn grouped<'a>(report: &'a Value, group: &str, key: &str) -> BTreeMap<&'a str, Vec<&'a Value>> {
    let mut by_id = BTreeMap::<_, Vec<_>>::new();
    for row in rows(report, group) {
        if let Some(id) = row[key].as_str() {
            by_id.entry(id).or_default().push(row);
        }
    }
    by_id
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

struct Document {
    html: String,
    md: String,
}
impl Document {
    fn line(&mut self, label: &str, value: &str) -> Result<()> {
        let s = escape(value);
        let _ = write!(self.html, "<p><b>{label}</b> {s}</p>");
        let _ = writeln!(
            self.md,
            "**{label}** {}\n",
            s.replace('\\', "\\\\")
                .replace(['\r', '\n'], " ")
                .replace('[', "\\[")
                .replace('*', "\\*")
                .replace('_', "\\_")
        );
        if self.html.len() > uses::RESULT_LIMIT || self.md.len() > uses::RESULT_LIMIT {
            return Err(Error::ResourceLimit);
        }
        Ok(())
    }
    fn section(&mut self, title: &str) {
        let _ = write!(self.html, "<h2>{}</h2>", escape(title));
        let _ = writeln!(self.md, "## {}\n", escape(title));
    }
}

pub fn artifacts(report: &Value, lang: ReportLanguage) -> Result<[(&'static str, Vec<u8>); 3]> {
    let ja = lang == ReportLanguage::Ja;
    let t = |a: &'static str, b: &'static str| if ja { a } else { b };
    let title = t("暗号利用の移行評価", "Cryptographic use review");
    let mut d = Document {
        html: format!(
            r#"<!doctype html><html lang="{}"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{title}</title>
<style>body{{font:16px/1.65 system-ui,sans-serif;color:#142d39;background:#f5f8f8;max-width:64rem;margin:auto;padding:clamp(1rem,4vw,3rem);overflow-wrap:anywhere}}h1{{font-size:1.8rem}}h2{{font-size:1.15rem;border-top:1px solid #abc3c5;padding-top:1rem;margin-top:2rem}}details{{background:white;margin:.7rem 0;padding:1rem;border:1px solid #cadadb;border-radius:10px}}summary{{font-weight:650;cursor:pointer;color:#005d60}}b{{color:#315764;margin-right:.6rem}}p{{margin:.55rem 0}}summary:focus-visible{{outline:3px solid #af5b09}}@media print{{details{{break-inside:avoid}}}}</style><main><h1>{title}</h1>"#,
            t("ja", "en")
        ),
        md: format!("# {title}\n\n"),
    };
    let display = |v: &Value| match v.as_str() {
        Some("complete_within_scope") => t("対象範囲の検査完了", "Complete within scope").into(),
        Some("partial") => t("一部のみ検査", "Partially inspected").into(),
        Some("failed") => t("検査失敗", "Inspection failed").into(),
        Some("unknown") => t("未確認", "Unknown").into(),
        Some("original_conditions_needed") => t(
            "当時の条件をそろえて再実行してください",
            "Original conditions needed",
        )
        .into(),
        Some("matched") => t("前回と一致", "Matched").into(),
        Some("different") => t("前回と不一致", "Different").into(),
        Some("declared_link") => t("申告された対応関係", "Declared link").into(),
        Some("no_link") => t("関連付けなし", "No link").into(),
        Some("caller_unknown") => t("呼び出し元不明", "Caller unknown").into(),
        Some("before_deprecation") => t("一般計画での非推奨化前", "Before deprecation").into(),
        Some("deprecated") => t("非推奨", "Deprecated").into(),
        Some("disallowed") => t("使用不可", "Disallowed").into(),
        Some("check_permission") => t("許可条件を確認", "Check permission").into(),
        Some("outside_plan") => t("一般計画の対象外", "Outside plan").into(),
        Some("required") => t("変更が必要", "Change required").into(),
        Some("permitted") => t("変更要求なし", "Permitted").into(),
        Some("shortfall") => t("期間不足", "Shortfall").into(),
        Some("margin") => t("余裕あり", "Time available").into(),
        Some("no_margin") => t("余裕なし", "No margin").into(),
        Some("past_deadline") => t("期限超過", "Past deadline").into(),
        _ => text(v),
    };
    d.line(t("評価日時", "As of"), &text(&report["basis"]["as_of"]))?;
    d.line(
        t("検査範囲", "Inspection"),
        &display(&report["coverage"]["status"]),
    )?;
    if !report["comparison"].is_null() {
        let cmp = &report["comparison"];
        let reason = match cmp["reason"].as_str() {
            Some("policy_changed") => t("規程のみ変更", "Policy alone changed"),
            Some("same_conditions") => {
                t("同じ条件で再評価", "Reassessed under the same conditions")
            }
            Some("scope_unmatched") => t("比較できない利用があります", "Unmatched uses or scope"),
            Some("previous_inventory_needed") => {
                t("前回の棚卸しが必要です", "Previous inventory needed")
            }
            Some("new_detections_with_rule_change") => t(
                "ルール変更と検出増を確認",
                "Rule change with additional detections",
            ),
            _ => t("変更の原因は特定できません", "Cause undetermined"),
        };
        d.line(t("前回との差", "Comparison"), reason)?;
        d.line(t("再現結果", "Replay"), &display(&cmp["replay"]))?;
        for (k, label) in [
            ("changes", t("変更項目", "Changes")),
            ("rules", t("ルール", "Rules")),
            ("added", t("増加した観測", "Added observations")),
            ("asset_changes", t("資産の差", "Asset changes")),
            ("unmatched", t("未対応の利用", "Unmatched uses")),
        ] {
            if !cmp[k].is_null() && !text(&cmp[k]).is_empty() {
                d.line(label, &text(&cmp[k]))?;
            }
        }
        for pair in rows(cmp, "uses")
            .iter()
            .filter(|p| !rows(p, "changed").is_empty())
        {
            if pair["before"] == pair["after"] {
                d.line(
                    t("変更のある利用", "Changed use"),
                    &format!(
                        "{} → {} · {}",
                        text(&pair["previous_use"]),
                        text(&pair["current_use"]),
                        text(&pair["changed"])
                    ),
                )?;
                continue;
            }
            d.line(
                t("余裕月数の変化", "Change in margin (months)"),
                &format!(
                    "{} → {}   {} → {} · {}",
                    text(&pair["previous_use"]),
                    text(&pair["current_use"]),
                    text(&pair["before"]),
                    text(&pair["after"]),
                    text(&pair["changed"])
                ),
            )?;
        }
    }
    let locations: BTreeMap<_, _> = rows(report, "locations")
        .iter()
        .map(|l| {
            (
                l["id"].as_str(),
                format!("{}:{}", text(&l["path"]), l["line"]),
            )
        })
        .collect();
    let by_scope = grouped(report, "uses", "scope");
    let sources = grouped(report, "sources", "use");
    for scope in rows(report, "scopes") {
        d.section(&format!(
            "{} · {} / {} · {}",
            text(&scope["system"]),
            text(&scope["environment"]),
            text(&scope["configuration"]),
            text(&scope["party"])
        ));
        let mut totals = vec![];
        for (key, label) in [
            ("registered", t("登録", "Registered")),
            ("confirmed", t("利用確認済み", "Confirmed")),
            ("retired", t("利用なし", "Retired")),
            ("unknown", t("未確認", "Unknown")),
            ("conflict", t("要再確認", "Conflict")),
            ("sites", t("修正箇所", "Change sites")),
            ("findings", t("検出", "Findings")),
        ] {
            totals.push(format!("{label} {}", text(&scope[key])));
        }
        d.line(t("内訳", "Summary"), &totals.join("　"))?;
        for u in by_scope
            .get(scope["id"].as_str().unwrap_or_default())
            .into_iter()
            .flatten()
        {
            let status = match u["confirmation"].as_str() {
                Some("active") => t("利用確認済み", "Confirmed"),
                Some("unused") => t("利用なし", "Retired"),
                Some("conflict") => t("要再確認", "Conflict"),
                _ => t("未確認", "Unknown"),
            };
            let heading = format!(
                "{} · {} · {} · {}",
                text(&u["operation"]),
                text(&u["role"]),
                status,
                text(&u["id"])
            );

            let _ = writeln!(d.md, "### {}\n", escape(&heading));
            let actions = rows(u, "next")
                .iter()
                .map(|a| match a.as_str().unwrap_or_default() {
                    "confirm_usage" => t("担当者に利用状況を確認", "Confirm usage"),
                    "check_standard_scope" => t("標準の対象を確認", "Check standard scope"),
                    "check_policy_scope" => t("規程の適用範囲を確認", "Check policy scope"),
                    "test_load" => t("負荷試験", "Test load"),
                    "test_interoperability" => t("接続試験", "Test interoperability"),
                    "test_rollback" => t("切り戻し試験", "Test rollback"),
                    "ask_supplier" => t(
                        "次の方式への対応を供給元に確認",
                        "Ask supplier about future support",
                    ),
                    "confirm_deadline" => t("期限を確認", "Confirm deadline"),
                    "confirm_horizon" => t("脅威の想定時期を確認", "Confirm threat horizon"),
                    "confirm_criterion" => {
                        t("定性評価の基準を確認", "Confirm classification criteria")
                    }
                    "confirm_signing_stop" => {
                        t("旧方式での署名停止を確認", "Check cessation of old signing")
                    }
                    "estimate_duration" => t("期間を見積もる", "Estimate duration"),
                    "confirm_key_establishment" => {
                        t("鍵確立方式を確認", "Confirm key establishment")
                    }
                    "confirm_confidentiality" => {
                        t("機密保持期間を確認", "Confirm confidentiality lifetime")
                    }
                    "review_alternative" => t("代替案を検討", "Review alternatives"),
                    "check_prerequisites" => t("前提条件を確認", "Check prerequisites"),
                    "confirm_key_retirement" => t("旧鍵の廃止を確認", "Confirm key retirement"),
                    "check_rollback_risk" => t("切り戻しのリスクを確認", "Check rollback risk"),
                    "review_archive_permission" => {
                        t("保存分の検証条件を確認", "Review archive permission")
                    }
                    "investigate_failure" => t("試験失敗を調査", "Investigate failed test"),
                    "review_calendar_boundary" => t("月末条件を確認", "Review calendar boundary"),
                    _ => t("競合する申告を確認", "Resolve conflicts"),
                })
                .collect::<Vec<_>>()
                .join(" · ");
            let n = &u["need"];
            let urgency = match n["urgency"].as_str() {
                Some("past_deadline") => t("期限超過", "Overdue"),
                Some("shortfall") => t("期間不足", "Shortfall"),
                Some("no_margin") => t("余裕なし", "No margin"),
                Some("margin") => t("余裕あり", "Time available"),
                _ if n["requirement"] == "required" => t("対応が必要", "Action required"),
                _ => "",
            };
            let _ = write!(
                d.html,
                "<details><summary>{}　{}<br><small>{}</small></summary>",
                escape(&heading),
                urgency,
                escape(&actions)
            );
            let _ = writeln!(d.md, "**{}** {}\n", t("次の確認", "Next checks"), actions);
            d.line(t("推定根拠", "Inference"), &display(&u["inference"]))?;
            for l in rows(u, "links") {
                let location = |k: &str| locations.get(&l[k].as_str()).map_or("—", String::as_str);
                d.line(
                    t("呼び出し元 → 修正箇所", "Caller → change site"),
                    &format!(
                        "{} → {} · {}",
                        location("caller"),
                        location("site"),
                        text(&l["evidence"])
                    ),
                )?;
            }
            d.line(t("相手", "Peer"), &text(&u["peer"]))?;
            for (k, title) in [
                ("standard", t("標準", "Standard")),
                ("requirement", t("社内規程", "Internal policy")),
                ("policy", t("規程ID", "Policy ID")),
                ("clause", t("根拠条項", "Clause")),
                ("algorithm", t("方式", "Algorithm")),
                ("parameters", t("パラメーター", "Parameters")),
                ("edition", t("規程版", "Edition")),
                ("deadline", t("適用期限", "Deadline")),
                ("preference", t("希望月", "Preference")),
                (
                    "enterprise_months",
                    t("企業見積（月）", "Enterprise months"),
                ),
                ("margin_months", t("余裕（月）", "Margin in months")),
                ("latest_start", t("最遅着手", "Latest start")),
                ("urgency", t("期限の状況", "Deadline status")),
            ] {
                let value = if matches!(k, "standard" | "requirement" | "urgency") {
                    display(&n[k])
                } else {
                    text(&n[k])
                };
                d.line(title, &value)?;
            }
            if !u["hndl"].is_null() {
                let h = &u["hndl"];
                for (k, label) in [
                    (
                        "months",
                        t("機密保持期間（月）", "Confidentiality (months)"),
                    ),
                    ("criterion", t("定性基準", "Criterion")),
                    ("classification", t("定性評価", "Classification")),
                    ("missing", t("不足する情報", "Missing inputs")),
                ] {
                    if k != "missing" || !rows(h, k).is_empty() {
                        d.line(label, &text(&h[k]))?;
                    }
                }
                for scenario in rows(h, "horizons") {
                    let margin = match scenario["margin_months"].as_i64() {
                        None => t("算出保留", "Pending").to_string(),
                        Some(0) => t("余裕なし", "No margin").to_string(),
                        Some(m) if m < 0 => {
                            format!("{} {}", m.unsigned_abs(), t("か月不足", "months short"))
                        }
                        Some(m) => format!("{m} {}", t("か月の余裕", "months available")),
                    };
                    d.line(
                        t("解読の想定（月）", "Threat horizon (months)"),
                        &format!(
                            "{} · {} → {margin}",
                            text(&scenario["id"]),
                            text(&scenario["months"])
                        ),
                    )?;
                }
            }
            for o in rows(u, "options") {
                d.line(
                    t("変更案", "Option"),
                    &format!(
                        "{} · {} / {} · {}",
                        text(&o["id"]),
                        text(&o["candidate"]),
                        text(&o["method"]),
                        text(&o["state"])
                    ),
                )?;
                for (key, label) in [
                    ("blockers", t("障害・照会先", "Blockers and contacts")),
                    ("missing", t("未確認の条件", "Open questions")),
                    ("supported", t("成立した条件", "Supported conditions")),
                    ("dependencies", t("相手側の条件", "Dependencies")),
                    ("alternative", t("代替案", "Alternative")),
                    ("peer_use", t("相手の利用", "Peer use")),
                    ("next", t("次の試験・確認", "Next checks")),
                ] {
                    if !o[key].is_null() && !text(&o[key]).is_empty() {
                        d.line(label, &text(&o[key]))?;
                    }
                }
                for test in rows(o, "tests") {
                    let status = if test["passed"] == false {
                        t("失敗", "Failed")
                    } else if test["applicable"] == true {
                        t("成功・適用可", "Passed and applicable")
                    } else {
                        t("成功・適用未確認", "Passed, applicability unconfirmed")
                    };
                    d.line(
                        t("試験", "Trial"),
                        &format!(
                            "{} / {} · {} · {} · {} · {}",
                            text(&test["id"]),
                            text(&test["scope"]),
                            text(&test["condition"]),
                            status,
                            text(&test["performed_at"]),
                            text(&test["review"])
                        ),
                    )?;
                }
            }
            for (k, label) in [
                ("deployment", t("本番配備", "Deployment")),
                ("new_use", t("新方式の実利用", "New use")),
                ("interoperability", t("相互運用", "Interoperability")),
                (
                    "old_signing_stopped",
                    t("旧署名の新規生成停止", "Old signing stopped"),
                ),
                ("key_retired", t("旧鍵の廃止", "Key retired")),
                (
                    "rollback_prevented",
                    t("切り戻し防止", "Rollback prevented"),
                ),
                ("retention", t("保存分の検証", "Archive verification")),
                ("reason", t("保存理由", "Retention reason")),
            ] {
                let v = &u["operations"][k];
                if !v.is_null() && v != "not_applicable" {
                    d.line(
                        label,
                        match v.as_str() {
                            Some("yes") => t("確認済み", "Yes"),
                            Some("no") => t("いいえ", "No"),
                            Some("unknown") => t("未確認", "Unknown"),
                            _ => v.as_str().unwrap_or("—"),
                        },
                    )?;
                }
            }
            for s in sources
                .get(u["id"].as_str().unwrap_or_default())
                .into_iter()
                .flatten()
            {
                d.line(
                    t("申告・根拠", "Assertion"),
                    &format!(
                        "{} / {} · {} · {} · {} / {} · {} · {} → {} · {}",
                        text(&s["group"]),
                        text(&s["assertion"]["kind"]),
                        text(&s["id"]),
                        text(&s["status"]),
                        text(&s["actor"]),
                        text(&s["source"]),
                        text(&s["reference"]),
                        text(&s["asserted_at"]),
                        text(&s["valid_until"]),
                        text(&s["assertion"]["value"])
                    ),
                )?;
            }
            d.html.push_str("</details>");
        }
    }
    d.section(t("検査範囲と根拠", "Coverage and evidence"));
    d.line(t("検査状態", "Inspection"), &text(&report["coverage"]))?;
    for (k, label) in [
        ("diagnostics", t("検査の制約", "Diagnostic")),
        (
            "certificates_by_key",
            t("公開鍵と証明書", "Key and certificates"),
        ),
        ("unattributed", t("未帰属", "Unattributed")),
        ("evidence", t("検出の内訳", "Evidence")),
    ] {
        for r in rows(report, k) {
            d.line(label, &text(r))?;
        }
    }
    d.html.push_str("</main></html>");
    if d.html.len() > uses::RESULT_LIMIT || d.md.len() > uses::RESULT_LIMIT {
        return Err(Error::ResourceLimit);
    }
    Ok([
        (uses::JSON, uses::encode(report)?),
        (uses::MARKDOWN, d.md.into_bytes()),
        (uses::HTML, d.html.into_bytes()),
    ])
}
