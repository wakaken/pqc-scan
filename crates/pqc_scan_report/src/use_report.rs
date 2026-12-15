//! Read-only, script-free projection of the same decisions in both report formats.
use crate::ReportLanguage;
use pqc_scan_core::migration::{uses, Error, Result};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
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

type Label = fn(&'static str, &'static str) -> &'static str;
struct Document {
    label: Label,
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
        let title = escape(title);
        self.html.push_str("<h2>");
        self.html.push_str(&title);
        self.html.push_str("</h2>");
        self.md.push_str("## ");
        self.md.push_str(&title);
        self.md.push_str("\n\n");
    }
}

pub fn artifacts(report: &Value, lang: ReportLanguage) -> Result<[(&'static str, Vec<u8>); 3]> {
    let t: Label = label_for_language(lang);
    let title = t("暗号利用の移行評価", "Cryptographic use review");
    let mut d = Document {
        label: t,
        html: format!(
            r#"<!doctype html><html lang="{}"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{title}</title>
<style>body{{font:16px/1.65 system-ui,sans-serif;color:#142d39;background:#f5f8f8;max-width:64rem;margin:auto;padding:clamp(1rem,4vw,3rem);overflow-wrap:anywhere}}h1{{font-size:1.8rem}}h2{{font-size:1.15rem;border-top:1px solid #abc3c5;padding-top:1rem;margin-top:2rem}}details{{background:white;margin:.7rem 0;padding:1rem;border:1px solid #cadadb;border-radius:10px}}summary{{font-weight:650;cursor:pointer;color:#005d60}}b{{color:#315764;margin-right:.6rem}}p{{margin:.55rem 0}}summary:focus-visible{{outline:3px solid #af5b09}}@media print{{details{{break-inside:avoid}}}}</style><main><h1>{title}</h1>"#,
            t("ja", "en")
        ),
        md: format!("# {title}\n\n"),
    };
    d.line(t("評価日時", "As of"), &text(&report["basis"]["as_of"]))?;
    d.line(
        t("検査範囲", "Inspection"),
        &display(t, &report["coverage"]["status"]),
    )?;
    if !report["comparison"].is_null() {
        comparison(&mut d, report)?;
    }
    scopes(&mut d, report)?;
    coverage(&mut d, report)?;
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

fn coverage(d: &mut Document, report: &Value) -> Result<()> {
    let t = d.label;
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
    Ok(())
}

fn label_for_language(lang: ReportLanguage) -> fn(&'static str, &'static str) -> &'static str {
    match lang {
        ReportLanguage::Ja => |ja, _| ja,
        ReportLanguage::En => |_, en| en,
    }
}

type CopyTable = &'static [(&'static str, &'static str, &'static str)];
fn localized(t: Label, table: CopyTable, key: &str) -> Option<&'static str> {
    let i = table.binary_search_by_key(&key, |entry| entry.0).ok()?;
    let (_, ja, en) = table[i];
    Some(t(ja, en))
}
const STATUS_LABELS: CopyTable = &[
    (
        "before_deprecation",
        "一般計画での非推奨化前",
        "Before deprecation",
    ),
    ("caller_unknown", "呼び出し元不明", "Caller unknown"),
    ("check_permission", "許可条件を確認", "Check permission"),
    (
        "complete_within_scope",
        "対象範囲の検査完了",
        "Complete within scope",
    ),
    ("declared_link", "申告された対応関係", "Declared link"),
    ("deprecated", "非推奨", "Deprecated"),
    ("different", "前回と不一致", "Different"),
    ("disallowed", "使用不可", "Disallowed"),
    ("failed", "検査失敗", "Inspection failed"),
    ("margin", "余裕あり", "Time available"),
    ("matched", "前回と一致", "Matched"),
    ("no_link", "関連付けなし", "No link"),
    ("no_margin", "余裕なし", "No margin"),
    (
        "original_conditions_needed",
        "当時の条件をそろえて再実行してください",
        "Original conditions needed",
    ),
    ("outside_plan", "一般計画の対象外", "Outside plan"),
    ("partial", "一部のみ検査", "Partially inspected"),
    ("past_deadline", "期限超過", "Past deadline"),
    ("permitted", "変更要求なし", "Permitted"),
    ("required", "変更が必要", "Change required"),
    ("shortfall", "期間不足", "Shortfall"),
    ("unknown", "未確認", "Unknown"),
];
const ACTION_LABELS: CopyTable = &[
    (
        "ask_supplier",
        "次の方式への対応を供給元に確認",
        "Ask supplier about future support",
    ),
    (
        "check_policy_scope",
        "規程の適用範囲を確認",
        "Check policy scope",
    ),
    (
        "check_prerequisites",
        "前提条件を確認",
        "Check prerequisites",
    ),
    (
        "check_rollback_risk",
        "切り戻しのリスクを確認",
        "Check rollback risk",
    ),
    (
        "check_standard_scope",
        "標準の対象を確認",
        "Check standard scope",
    ),
    (
        "confirm_confidentiality",
        "機密保持期間を確認",
        "Confirm confidentiality lifetime",
    ),
    (
        "confirm_criterion",
        "定性評価の基準を確認",
        "Confirm classification criteria",
    ),
    ("confirm_deadline", "期限を確認", "Confirm deadline"),
    (
        "confirm_horizon",
        "脅威の想定時期を確認",
        "Confirm threat horizon",
    ),
    (
        "confirm_key_establishment",
        "鍵確立方式を確認",
        "Confirm key establishment",
    ),
    (
        "confirm_key_retirement",
        "旧鍵の廃止を確認",
        "Confirm key retirement",
    ),
    (
        "confirm_signing_stop",
        "旧方式での署名停止を確認",
        "Check cessation of old signing",
    ),
    ("confirm_usage", "担当者に利用状況を確認", "Confirm usage"),
    ("estimate_duration", "期間を見積もる", "Estimate duration"),
    (
        "investigate_failure",
        "試験失敗を調査",
        "Investigate failed test",
    ),
    (
        "resolve_operation_conflict",
        "運用状況の申告の相違を確認",
        "Resolve conflicting operational evidence",
    ),
    (
        "resolve_policy_conflict",
        "規程の申告の相違を確認",
        "Resolve conflicting policies",
    ),
    (
        "resolve_timing_conflict",
        "期間・前提の相違を確認",
        "Resolve conflicting timing assumptions",
    ),
    ("review_alternative", "代替案を検討", "Review alternatives"),
    (
        "review_archive_permission",
        "保存分の検証条件を確認",
        "Review archive permission",
    ),
    (
        "review_calendar_boundary",
        "月末条件を確認",
        "Review calendar boundary",
    ),
    ("test_interoperability", "接続試験", "Test interoperability"),
    ("test_load", "負荷試験", "Test load"),
    ("test_rollback", "切り戻し試験", "Test rollback"),
];
fn display(t: Label, v: &Value) -> String {
    v.as_str()
        .and_then(|key| localized(t, STATUS_LABELS, key))
        .map(str::to_owned)
        .unwrap_or_else(|| text(v))
}

fn comparison(d: &mut Document, report: &Value) -> Result<()> {
    let t = d.label;
    let cmp = &report["comparison"];
    let reason = cmp["reason"]
        .as_str()
        .and_then(|key| localized(t, REASONS, key))
        .unwrap_or_else(|| t("変更の原因は特定できません", "Cause undetermined"));
    d.line(t("前回との差", "Comparison"), reason)?;
    d.line(t("再現結果", "Replay"), &display(t, &cmp["replay"]))?;
    for (k, label) in [
        ("changes", t("変更項目", "Changes")),
        ("rules", t("ルール", "Rules")),
        ("added", t("増加した観測", "Added observations")),
        (
            "asset_changes",
            t(
                "確定した資産の差（対応不明を除く）",
                "Confirmed asset changes (unresolved excluded)",
            ),
        ),
    ] {
        if !cmp[k].is_null() && !text(&cmp[k]).is_empty() {
            d.line(label, &text(&cmp[k]))?;
        }
    }
    compared_uses(d, report)
}

const REASONS: CopyTable = &[
    (
        "new_detections_with_rule_change",
        "ルール変更と検出増を確認",
        "Rule change with additional detections",
    ),
    ("policy_changed", "規程のみ変更", "Policy alone changed"),
    (
        "previous_inventory_needed",
        "前回の棚卸しが必要です",
        "Previous inventory needed",
    ),
    (
        "same_conditions",
        "同じ条件で再評価",
        "Reassessed under the same conditions",
    ),
    (
        "scope_unmatched",
        "比較できない利用があります",
        "Unmatched uses or scope",
    ),
];

fn use_ids<'a>(source: &'a Value, key: &'static str) -> impl Iterator<Item = &'a str> {
    rows(source, "uses")
        .iter()
        .filter_map(move |row| row[key].as_str())
}

fn compared_uses(d: &mut Document, report: &Value) -> Result<()> {
    let t = d.label;
    let cmp = &report["comparison"];
    let mut current: BTreeSet<_> = use_ids(report, "id").collect();
    for id in use_ids(cmp, "current_use") {
        current.remove(id);
    }
    for id in rows(cmp, "unmatched").iter().filter_map(Value::as_str) {
        let label = if current.contains(id) {
            t(
                "今回の利用（対応要確認）",
                "Current use without confirmed match",
            )
        } else {
            t("前回の未対応の利用", "Unmatched previous use")
        };
        d.line(label, id)?;
    }
    for pair in rows(cmp, "uses") {
        if rows(pair, "changed").is_empty() {
            continue;
        }
        let before = text(&pair["previous_use"]);
        let after = text(&pair["current_use"]);
        let changes = text(&pair["changed"]);
        let (label, value) = if pair["before"] == pair["after"] {
            (
                t("変更のある利用", "Changed use"),
                format!("{before} → {after} · {changes}"),
            )
        } else {
            (
                t("余裕月数の変化", "Change in margin (months)"),
                format!(
                    "{before} → {after}   {} → {} · {changes}",
                    text(&pair["before"]),
                    text(&pair["after"])
                ),
            )
        };
        d.line(label, &value)?;
    }
    Ok(())
}

fn scopes(d: &mut Document, report: &Value) -> Result<()> {
    let t = d.label;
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
            d.render_use(UseView::project(t, u), &locations, &sources)?;
        }
    }
    Ok(())
}

// Old assessment documents may omit entire sections. Read the existing
// projection once and keep the original document for the JSON artifact.
struct UseView<'a> {
    id: &'a str,
    heading: String,
    urgency: &'static str,
    actions: String,
    inference: String,
    peer: String,
    links: &'a [Value],
    need: &'a Value,
    hndl: Option<&'a Value>,
    options: &'a [Value],
    operations: &'a Value,
}
fn actions(t: Label, u: &Value) -> String {
    rows(u, "next")
        .iter()
        .map(|a| {
            a.as_str()
                .and_then(|key| localized(t, ACTION_LABELS, key))
                .unwrap_or_else(|| t("競合する申告を確認", "Resolve conflicts"))
        })
        .collect::<Vec<_>>()
        .join(" · ")
}
impl<'a> UseView<'a> {
    fn project(t: Label, u: &'a Value) -> Self {
        let status = u["confirmation"]
            .as_str()
            .and_then(|key| localized(t, CONFIRMATIONS, key))
            .unwrap_or(t("未確認", "Unknown"));
        let heading = format!(
            "{} · {} · {} · {}",
            text(&u["operation"]),
            text(&u["role"]),
            status,
            text(&u["id"])
        );

        let actions = actions(t, u);
        let n = &u["need"];
        let urgency = match n["urgency"].as_str() {
            Some("past_deadline") => t("期限超過", "Overdue"),
            Some("shortfall") => t("期間不足", "Shortfall"),
            Some("no_margin") => t("余裕なし", "No margin"),
            Some("margin") => t("余裕あり", "Time available"),
            _ if n["requirement"] == "required" => t("対応が必要", "Action required"),
            _ => "",
        };
        Self {
            id: u["id"].as_str().unwrap_or_default(),
            heading,
            actions,
            urgency,
            inference: display(t, &u["inference"]),
            peer: text(&u["peer"]),
            links: rows(u, "links"),
            need: n,
            hndl: u.get("hndl").filter(|h| !h.is_null()),
            options: rows(u, "options"),
            operations: &u["operations"],
        }
    }
}
const CONFIRMATIONS: CopyTable = &[
    ("active", "利用確認済み", "Confirmed"),
    ("conflict", "要再確認", "Conflict"),
    ("unused", "利用なし", "Retired"),
];
impl Document {
    fn render_use(
        &mut self,
        view: UseView<'_>,
        locations: &BTreeMap<Option<&str>, String>,
        sources: &BTreeMap<&str, Vec<&Value>>,
    ) -> Result<()> {
        let heading = escape(&view.heading);
        let _ = writeln!(self.md, "### {heading}\n");
        let _ = write!(
            self.html,
            "<details><summary>{heading}　{}<br><small>{}</small></summary>",
            view.urgency,
            escape(&view.actions)
        );
        let _ = writeln!(
            self.md,
            "**{}** {}\n",
            (self.label)("次の確認", "Next checks"),
            view.actions
        );
        links(self, &view, locations)?;
        need(self, view.need)?;
        if let Some(h) = view.hndl {
            horizons(self, h)?;
        }
        for option in view.options {
            change_option(self, option)?;
        }
        operations(self, view.operations)?;
        assertions(self, view.id, sources)?;
        self.html.push_str("</details>");

        Ok(())
    }
}

fn links(
    d: &mut Document,
    u: &UseView<'_>,
    locations: &BTreeMap<Option<&str>, String>,
) -> Result<()> {
    let t = d.label;
    d.line(t("推定根拠", "Inference"), &u.inference)?;
    for l in u.links {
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
    d.line(t("相手", "Peer"), &u.peer)?;
    Ok(())
}

fn need(d: &mut Document, n: &Value) -> Result<()> {
    let t = d.label;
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
            display(t, &n[k])
        } else {
            text(&n[k])
        };
        d.line(title, &value)?;
    }
    Ok(())
}

fn horizons(d: &mut Document, h: &Value) -> Result<()> {
    let t = d.label;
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
        let margin = margin_label(t, scenario["margin_months"].as_i64());
        d.line(
            t("解読の想定（月）", "Threat horizon (months)"),
            &format!(
                "{} · {} → {margin}",
                text(&scenario["id"]),
                text(&scenario["months"])
            ),
        )?;
    }
    Ok(())
}

fn margin_label(t: Label, months: Option<i64>) -> String {
    match months {
        None => t("算出保留", "Pending").to_string(),
        Some(0) => t("余裕なし", "No margin").to_string(),
        Some(m) if m < 0 => {
            format!("{} {}", m.unsigned_abs(), t("か月不足", "months short"))
        }
        Some(m) => format!("{m} {}", t("か月の余裕", "months available")),
    }
}

fn change_option(d: &mut Document, o: &Value) -> Result<()> {
    let t = d.label;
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
        ("alternative", t("代替案", "Alternative")),
        ("peer_use", t("相手の利用", "Peer use")),
        ("next", t("次の試験・確認", "Next checks")),
    ] {
        if !o[key].is_null() && !text(&o[key]).is_empty() {
            d.line(label, &text(&o[key]))?;
        }
    }
    for dep in rows(o, "dependencies") {
        let label = if dep["name"] == "future_candidate" {
            t("将来の変更能力・照会先", "Future capability and contact")
        } else {
            t("相手側の条件", "Dependencies")
        };
        d.line(label, &text(dep))?;
    }
    trials(d, rows(o, "tests"))
}

fn trials(d: &mut Document, tests: &[Value]) -> Result<()> {
    let t = d.label;
    for test in tests {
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
    Ok(())
}

fn operations(d: &mut Document, u: &Value) -> Result<()> {
    let t = d.label;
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
        let v = &u[k];
        if !v.is_null() && v != "not_applicable" {
            d.line(
                label,
                match v.as_str() {
                    Some("conflict") => t("申告が不一致", "Conflicting evidence"),
                    Some("yes") => t("確認済み", "Yes"),
                    Some("no") => t("いいえ", "No"),
                    Some("unknown") => t("未確認", "Unknown"),
                    _ => v.as_str().unwrap_or("—"),
                },
            )?;
        }
    }
    Ok(())
}

fn assertions(d: &mut Document, id: &str, sources: &BTreeMap<&str, Vec<&Value>>) -> Result<()> {
    let t = d.label;
    for s in sources.get(id).into_iter().flatten() {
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
                match s["group"].as_str() {
                    Some("policies" | "timing") => {
                        let mut fields = s["assertion"].clone();
                        if let Some(map) = fields.as_object_mut() {
                            map.retain(|k, _| {
                                matches!(
                                    k.as_str(),
                                    "edition"
                                        | "clause"
                                        | "algorithm"
                                        | "parameters"
                                        | "standard"
                                        | "requirement"
                                        | "deadline"
                                        | "needs_exchange"
                                        | "preference"
                                        | "enterprise_months"
                                        | "confidentiality_months"
                                        | "exchange"
                                        | "criterion"
                                        | "classification"
                                        | "horizons"
                                )
                            });
                        }
                        text(&fields)
                    }
                    _ => text(&s["assertion"]["value"]),
                }
            ),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn use_report_distinguishes_conflicts_dependencies_and_unmatched_sides() {
        let report = json!({
            "scopes":[{"id":"prod"}],
            "uses":[{"id":"current","scope":"prod","next":["resolve_operation_conflict","resolve_policy_conflict","resolve_timing_conflict"],
                "operations":{"deployment":"conflict"},"options":[{"dependencies":[{"name":"future_candidate"}]}]}],
            "sources":[{"use":"current","group":"policies","assertion":{"deadline":"2030-01-01","edition":"<edition>"}},
                {"use":"current","group":"policies","assertion":{"deadline":"2031-02-03"}},
                {"use":"current","group":"timing","assertion":{"enterprise_months":38}}],
            "comparison":{"unmatched":["current","previous"],"asset_changes":0}
        });
        for (lang, labels) in [
            (
                ReportLanguage::Ja,
                [
                    "今回の利用（対応要確認）",
                    "前回の未対応の利用",
                    "将来の変更能力・照会先",
                    "申告が不一致",
                    "規程の申告の相違を確認",
                    "期間・前提の相違を確認",
                ],
            ),
            (
                ReportLanguage::En,
                [
                    "Current use without confirmed match",
                    "Unmatched previous use",
                    "Future capability and contact",
                    "Conflicting evidence",
                    "Resolve conflicting policies",
                    "Resolve conflicting timing assumptions",
                ],
            ),
        ] {
            for (_, bytes) in artifacts(&report, lang).unwrap().into_iter().skip(1) {
                let body = String::from_utf8(bytes).unwrap();
                for label in
                    labels
                        .into_iter()
                        .chain(["2030-01-01", "2031-02-03", "38", "&lt;edition&gt;"])
                {
                    assert!(body.contains(label), "{label}");
                }
                assert!(!body.contains("<edition>"));
            }
        }
    }

    #[test]
    fn report_renders_changed_pairs_without_reassessing_and_keeps_missing_margins() {
        let report = json!({"uses":[{"id":"a"},{"id":"b"}],
        "comparison":{"reason":"policy_changed","unmatched":["a","b"],"uses":[
            {"previous_use":"before","current_use":"a","before":null,"after":0,"changed":["need"]},
            {"previous_use":"prior","current_use":"c","before":0,"after":0,"changed":["operations"]},
            {"previous_use":"unchanged","current_use":"x","changed":[]}
        ]}});
        for (_, bytes) in artifacts(&report, ReportLanguage::En)
            .unwrap()
            .into_iter()
            .skip(1)
        {
            let body = String::from_utf8(bytes).unwrap();
            for expected in [
                "Policy alone changed",
                "before → a   — → 0 · need",
                "prior → c · operations",
                "Unmatched previous use",
                "Current use without confirmed match",
            ] {
                assert!(body.contains(expected), "{expected}");
            }
            assert!(
                body.contains("Unmatched previous use** a")
                    || body.contains("Unmatched previous use</b> a")
            );
            assert!(
                body.contains("Current use without confirmed match** b")
                    || body.contains("Current use without confirmed match</b> b")
            );
            assert!(!body.contains("unchanged"));
        }
    }
    #[test]
    fn projection_preserves_each_trial_and_margin_outcome() {
        let report = json!({"scopes":[{"id":"s"}],"uses":[{"id":"u","scope":"s",
            "hndl":{"horizons":[{"id":"x","months":9,"margin_months":-2},{"id":"y","months":13,"margin_months":2},{"id":"z","months":10,"margin_months":null}]},
            "options":[{"tests":[{"passed":false,"applicable":false},{"passed":true,"applicable":true},{"passed":true,"applicable":false}]}]}]});
        for (_, bytes) in artifacts(&report, ReportLanguage::En)
            .unwrap()
            .into_iter()
            .skip(1)
        {
            let body = String::from_utf8(bytes).unwrap();
            for label in [
                "x · 9 → 2 months short",
                "y · 13 → 2 months available",
                "z · 10 → Pending",
                "Failed",
                "Passed and applicable",
                "Passed, applicability unconfirmed",
            ] {
                assert!(body.contains(label), "{label}");
            }
        }
    }
    #[test]
    fn use_report_preserves_zero_and_omits_inapplicable_retention() {
        let report = json!({
            "scopes":[{"id":"s"}],
            "uses":[{"id":"a","scope":"s","operation":"<send>",
                "need":{"urgency":"no_margin","margin_months":0},
                "operations":{"retention":"not_applicable"}}]
        });
        let [(name, bytes), (_, md), (_, html)] = artifacts(&report, ReportLanguage::En).unwrap();
        assert_eq!(name, uses::JSON);
        assert_eq!(serde_json::from_slice::<Value>(&bytes).unwrap(), report);
        for (bytes, expected) in [
            (md, "**Margin in months** 0"),
            (html, "<b>Margin in months</b> 0"),
        ] {
            let body = String::from_utf8(bytes).unwrap();
            assert!(body.contains(expected));
            assert!(body.contains("No margin"));
            assert!(body.contains("&lt;send&gt;"));
            assert!(!body.contains("<send>"));
            assert!(!body.contains("Archive verification"));
            assert!(!body.contains("Confidentiality (months)"));
        }
    }
}

#[test]
fn localized_tables_preserve_fallbacks_and_order() {
    for table in [STATUS_LABELS, ACTION_LABELS, REASONS, CONFIRMATIONS] {
        assert!(table.windows(2).all(|w| w[0].0 < w[1].0));
        for &(key, ja, en) in table {
            assert_eq!(localized(|j, _| j, table, key), Some(ja));
            assert_eq!(localized(|_, e| e, table, key), Some(en));
        }
    }
    assert_eq!(display(|_, e| e, &serde_json::json!("custom")), "custom");
    assert_eq!(
        actions(|_, e| e, &serde_json::json!({"next":["custom"]})),
        "Resolve conflicts"
    );
}
