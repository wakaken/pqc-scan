use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    path::Path,
};

use anyhow::Result;
use pqc_scan_core::{Finding, RecommendedAction, ScanResult};

use crate::{japanese, ReportLanguage};

use crate::grouping::{group_findings as groups, rank, RuleGroup};
use crate::guidance_view;

fn inventory(finding: &Finding) -> bool {
    finding.severity.as_str() == "info" || finding.risk.as_str() == "quantum-safe"
}
fn label<'a>(lang: ReportLanguage, en: &'a str, ja: &'a str) -> &'a str {
    if lang == ReportLanguage::Ja {
        ja
    } else {
        en
    }
}
fn severity(lang: ReportLanguage, s: &str) -> &str {
    if lang == ReportLanguage::Ja {
        japanese::severity(s)
    } else {
        s
    }
}
fn risk(lang: ReportLanguage, s: &str) -> &str {
    if lang == ReportLanguage::Ja {
        japanese::risk(s)
    } else {
        s
    }
}
fn text(
    finding: &Finding,
    lang: ReportLanguage,
    knowledge: Option<&pqc_scan_core::knowledge::KnowledgePresentation>,
) -> Finding {
    let mut display = finding.clone();
    if let Some(record) =
        knowledge.and_then(|kb| kb.rule_message(&finding.rule_id, label(lang, "en", "ja")))
    {
        if let pqc_scan_knowledge::Body::Message { fields, .. } = &record.body {
            if let Some(value) = fields.get("description") {
                display.description.clone_from(value);
            }
            if let Some(value) = fields.get("migration_hint") {
                display.migration_hint.clone_from(value);
            }
        }
    } else if lang == ReportLanguage::Ja {
        display.description = format!("日本語の説明が未登録です。原文：{}", display.description);
        display.migration_hint =
            format!("ルール作成者の確認事項（原文）：{}", display.migration_hint);
    }
    display_reference(finding, &mut display, lang);
    display
}

fn display_reference(finding: &Finding, display: &mut Finding, lang: ReportLanguage) {
    if finding
        .evidence
        .metadata
        .get("reference_kind")
        .is_some_and(|s| s == "display_text")
    {
        display.description = label(
            lang,
            "An algorithm name appears in commentary, a declaration or recorded text.",
            "注釈・宣言・記録に暗号方式名が含まれています。",
        )
        .into();
        display.migration_hint = label(lang, "This text alone does not establish cryptographic use. Inspect the implementation and effective configuration separately.", "この文言だけでは暗号処理での利用は確認できません。実装と実際の設定を別途確認してください。").into();
    }
}

fn protocol_rule(id: &str) -> bool {
    matches!(
        id,
        "TLS_VERSION_1_0"
            | "TLS_VERSION_1_1"
            | "TS_TLS_LEGACY_VERSION_LITERAL"
            | "NODE_TLS_MIN_VERSION"
            | "K8S_INGRESS_SSL_PROTOCOLS_LEGACY"
            | "K8S_GATEWAYAPI_TLSV1"
            | "NGINX_SSL_PROTOCOLS_LEGACY"
            | "NGINX_PROXY_SSL_PROTOCOLS_LEGACY"
            | "HTTPD_SSLPROTOCOL_LEGACY"
            | "ENVOY_TLS_MIN_VERSION_LEGACY"
            | "ENVOY_TLS_MAX_VERSION_LEGACY"
            | "ISTIO_DESTINATIONRULE_TLSV1"
            | "ISTIO_GATEWAY_TLSV1"
            | "HAPROXY_BIND_TLSV1"
            | "TRAEFIK_TLS_OPTIONS_LEGACY"
    )
}
fn action(
    action: &RecommendedAction,
    file: &str,
    lang: ReportLanguage,
    knowledge: Option<&pqc_scan_core::knowledge::KnowledgePresentation>,
    document: Option<&pqc_scan_core::ScanDocument>,
    finding_id: &str,
) -> RecommendedAction {
    let mut action = action.clone();
    let Some(knowledge) = knowledge else {
        if lang == ReportLanguage::Ja {
            japanese::localize_action(&mut action, file);
        }
        return action;
    };
    let locale = label(lang, "en", "ja");
    let Some(record) =
        guidance_view::message(document, finding_id, &action, Some(knowledge), locale)
    else {
        if lang == ReportLanguage::Ja {
            action.title = format!("日本語の案内が未登録です。原文：{}", action.title);
        }
        return action;
    };
    if let pqc_scan_knowledge::Body::Message {
        fields,
        steps,
        references,
        ..
    } = &record.body
    {
        for (name, dest) in [
            ("title", &mut action.title),
            ("rationale", &mut action.rationale),
            ("priority_label", &mut action.priority),
        ] {
            if let Some(value) = fields.get(name) {
                dest.clone_from(value)
            }
        }
        action.steps.clone_from(steps);
        action.references.clone_from(references);
    }
    action
}
fn short(value: &str, max: usize) -> String {
    let mut chars = value.chars();
    let mut s: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        s.push_str("...");
    }
    s.replace(['\n', '\r'], " ")
}
fn concise_title(description: &str) -> String {
    let first = description.split("。").next().unwrap_or(description);
    let first = first
        .strip_suffix("への参照が見つかりました")
        .or_else(|| first.strip_suffix("が見つかりました"))
        .unwrap_or(first);
    short(first, 80)
}

fn h(s: &str) -> String {
    japanese::html(s)
}
fn m(s: &str) -> String {
    japanese::md(s)
}
// Normalize every Markdown line ending before indenting untrusted code. A
// continuation must not escape an indented block and become HTML or a link.
fn md_code(s: &str) -> String {
    s.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "\n    ")
}
fn location(f: &Finding, lang: ReportLanguage) -> String {
    if f.location.line == 0 {
        format!(
            "{} ({})",
            f.location.file,
            label(lang, "line unavailable", "行番号不明")
        )
    } else {
        format!(
            "{}:{}:{}",
            f.location.file, f.location.line, f.location.column
        )
    }
}
fn next(
    f: &Finding,
    group: &RuleGroup<'_>,
    lang: ReportLanguage,
    knowledge: Option<&pqc_scan_core::knowledge::KnowledgePresentation>,
    document: Option<&pqc_scan_core::ScanDocument>,
) -> String {
    let display = text(f, lang, knowledge);
    let prefer_hint = prefer_hint(f, lang, knowledge);
    if prefer_hint {
        if matches!(f.rule_id.as_str(), "TLS_VERSION_1_0" | "TLS_VERSION_1_1")
            && f.evidence
                .metadata
                .get("reference_kind")
                .is_none_or(|kind| kind != "display_text")
        {
            return format!(
                "{} {}",
                label(
                    lang,
                    "Check whether this reference enables a legacy protocol in the effective configuration. If enabled:",
                    "この記述が実際の設定で旧TLSを有効にするものか確認してください。有効な場合：",
                ),
                display.migration_hint,
            );
        }
        return display.migration_hint;
    }
    preferred_actions(f, group, lang, knowledge, document, display)
}

fn preferred_actions(
    f: &Finding,
    group: &RuleGroup<'_>,
    lang: ReportLanguage,
    knowledge: Option<&pqc_scan_core::knowledge::KnowledgePresentation>,
    document: Option<&pqc_scan_core::ScanDocument>,
    display: Finding,
) -> String {
    f.recommended_actions
        .iter()
        .filter(|a| {
            !group
                .shared_keys
                .contains(&guidance_view::identity(document, f, a, knowledge))
                && !a.action_id.ends_with("readiness-note")
        })
        .min_by_key(|a| match a.priority.as_str() {
            "immediate" => 0,
            "near-term" => 1,
            "planned" => 2,
            _ => 3,
        })
        .map(|a| {
            action(
                a,
                &f.location.file,
                lang,
                knowledge,
                document,
                &f.finding_id,
            )
            .title
        })
        .unwrap_or(display.migration_hint)
}

fn prefer_hint(
    f: &Finding,
    lang: ReportLanguage,
    knowledge: Option<&pqc_scan_core::knowledge::KnowledgePresentation>,
) -> bool {
    knowledge.map_or_else(
        || protocol_rule(&f.rule_id) || f.rule_id.starts_with("PQC_"),
        |knowledge| {
            knowledge
                .rule_message(&f.rule_id, label(lang, "en", "ja"))
                .is_some_and(|record| {
                    matches!(&record.body, pqc_scan_knowledge::Body::Message { fields, .. }
                if fields.get("next_step").is_some_and(|value| value == "hint"))
                })
        },
    )
}

pub(crate) fn html_report(
    result: &ScanResult,
    path: &Path,
    lang: ReportLanguage,
) -> Result<Vec<pqc_scan_core::safe_output::OutputReceipt>> {
    html_report_with_context(result, path, lang, None)
}

pub(crate) fn html_report_with_context(
    result: &ScanResult,
    path: &Path,
    lang: ReportLanguage,
    context: Option<&crate::inspection::HumanContext<'_>>,
) -> Result<Vec<pqc_scan_core::safe_output::OutputReceipt>> {
    let captured = context.and_then(|c| c.document.knowledge_presentation());
    let default_presentation = captured.is_none().then(|| {
        pqc_scan_core::knowledge::KnowledgePresentation::from_result_with_knowledge(
            result,
            pqc_scan_knowledge::bundled_shared(),
        )
    });
    let knowledge = captured.or(default_presentation.as_ref());
    let guide_path = path.with_extension("rules.html");
    let guide_url = crate::presentation::filename_url(&guide_path);
    let report_url = crate::presentation::filename_url(path);
    let document = context.map(|c| c.document);
    let view = crate::deduplicated::project_with_document(result, knowledge, document);
    let mut layout = html_view(result, &view, knowledge, document, &guide_url);
    layout.graph_edges = context
        .and_then(|c| c.graph)
        .map(|graph| graph.finding_edges());
    let en = layout.render(context)?;
    layout.lang = ReportLanguage::Ja;
    let ja = layout.render(context)?;
    let page = crate::presentation::page(&en, &ja, lang);
    let report = pqc_scan_core::safe_output::write_with_receipt(path, page)?;
    let guide = crate::presentation::page(
        &layout.rule_guide(ReportLanguage::En, Some(&report_url))?,
        &layout.rule_guide(ReportLanguage::Ja, Some(&report_url))?,
        lang,
    );
    let guide = pqc_scan_core::safe_output::write_with_receipt(&guide_path, guide)?;
    Ok(vec![guide, report])
}

const FILTER_ICON: &str = r#"<svg class="panel-icon" width="18" height="18" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M3 5h18M6 12h12M9 19h6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>"#;

struct ReportPlan<'a> {
    finding: &'a Finding,
    action: &'a RecommendedAction,
    locations: BTreeMap<usize, String>,
    aliases: BTreeSet<String>,
}

fn plan_copy_key(
    plan: &ReportPlan<'_>,
    knowledge: Option<&pqc_scan_core::knowledge::KnowledgePresentation>,
    document: Option<&pqc_scan_core::ScanDocument>,
) -> Option<String> {
    let f = plan.finding;
    let a = plan.action;
    let mut copies = Vec::new();
    for lang in [ReportLanguage::En, ReportLanguage::Ja] {
        if !crate::guidance_html::conditions(document, f, a, lang)
            .details
            .is_empty()
        {
            return None;
        }
        copies.push((
            action(
                a,
                &f.location.file,
                lang,
                knowledge,
                document,
                &f.finding_id,
            ),
            guidance_view::paragraphs(document, &f.finding_id, a, knowledge, lang),
        ));
    }
    // Share literal copy only. Every private identity remains a separate binding.
    Some(format!(
        "{}|{:?}|{:?}|{:?}|{}",
        a.priority,
        document
            .and_then(|d| d.remediation_guidance(&f.finding_id, a))
            .map(|g| g.applicability),
        document.and_then(|d| d.migration_role(&f.finding_id, a)),
        document.and_then(|d| d.migration_guidance(&f.finding_id, a)),
        serde_json::to_string(&copies).expect("serializable localized advice")
    ))
}

type PlanBindings<'a, 'data> = Vec<(usize, &'a ReportPlan<'data>)>;

fn plan_copy_groups<'a, 'data>(
    catalog: &'a BTreeMap<String, ReportPlan<'data>>,
    knowledge: Option<&pqc_scan_core::knowledge::KnowledgePresentation>,
    document: Option<&pqc_scan_core::ScanDocument>,
) -> Vec<PlanBindings<'a, 'data>> {
    let mut groups = Vec::new();
    let mut indices = BTreeMap::new();
    for (binding, plan) in catalog.values().enumerate() {
        let key = plan_copy_key(plan, knowledge, document)
            .unwrap_or_else(|| format!("private-binding:{binding}"));
        let group = *indices.entry(key).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[group].push((binding, plan));
    }
    groups
}

fn report_plan(action: &RecommendedAction) -> bool {
    action.code_examples.is_empty() && crate::grouping::general(action)
}

fn html_view<'a>(
    raw: &'a ScanResult,
    view: &'a crate::deduplicated::View<'a>,
    knowledge: Option<&'a pqc_scan_core::knowledge::KnowledgePresentation>,
    document: Option<&'a pqc_scan_core::ScanDocument>,
    guide_url: &'a str,
) -> CompactPage<'a> {
    let result = &view.result;
    let guide_groups = groups(raw);
    let groups = crate::grouping::group_findings_with_key(result, |f, a| {
        guidance_view::identity(document, f, a, knowledge)
    });

    let mut related: BTreeMap<(&str, usize, usize), BTreeSet<usize>> = BTreeMap::new();
    let mut files = BTreeSet::new();
    let mut report_groups = BTreeMap::new();
    let mut severity_counts = BTreeMap::new();
    for (group_id, group) in groups.iter().enumerate() {
        for f in &group.occurrences {
            files.insert(f.location.file.as_str());
            *severity_counts.entry(f.severity.as_str()).or_insert(0) += 1;
            for original in &view.originals[&f.finding_id] {
                report_groups
                    .entry(original.rule_id.as_str())
                    .or_insert(group_id);
            }
            related
                .entry((&f.location.file, f.location.line, f.location.column))
                .or_default()
                .insert(group_id);
        }
    }
    CompactPage {
        lang: ReportLanguage::En,
        knowledge,
        document,
        guide_url,
        graph_edges: None,
        view,
        groups,
        guide_groups,
        files,
        related,
        report_groups,
        severity_counts,
    }
}

// Shared display indexes are keyed by the rendered locations. The guide
// continues to use the original rule list, including coalesced findings.
struct CompactPage<'a> {
    lang: ReportLanguage,
    knowledge: Option<&'a pqc_scan_core::knowledge::KnowledgePresentation>,
    document: Option<&'a pqc_scan_core::ScanDocument>,
    guide_url: &'a str,
    graph_edges: Option<BTreeMap<&'a str, usize>>,
    view: &'a crate::deduplicated::View<'a>,
    groups: Vec<RuleGroup<'a>>,
    guide_groups: Vec<RuleGroup<'a>>,
    files: BTreeSet<&'a str>,
    report_groups: BTreeMap<&'a str, usize>,
    severity_counts: BTreeMap<&'a str, usize>,
    related: BTreeMap<(&'a str, usize, usize), BTreeSet<usize>>,
}

struct Occurrence<'a> {
    group: &'a RuleGroup<'a>,
    g: usize,
    index: usize,
    finding: &'a Finding,
}

type Plans<'a> = BTreeMap<String, ReportPlan<'a>>;

impl<'a> CompactPage<'a> {
    fn render(&self, context: Option<&crate::inspection::HumanContext<'_>>) -> Result<String> {
        let lang = self.lang;
        let mut out = String::new();
        self.summary(&mut out)?;
        if let Some(context) = context {
            writeln!(out, "{}", crate::inspection::html(context, lang)?)?;
        }
        self.filters(&mut out)?;
        self.findings(&mut out)?;
        writeln!(out, "<dialog class=\"rule-dialog\" data-rule-dialog aria-label=\"{}\"><header><h2>{}</h2><button type=\"button\" data-close-rule-dialog>{}</button></header><div data-rule-dialog-body></div></dialog><template data-rule-explanations>{}</template></main>", label(lang,"Rule explanations","ルールの説明"),label(lang,"Rule explanations","ルールの説明"),label(lang,"Close","閉じる"),self.rule_guide(lang,None)?)?;
        Ok(out)
    }

    fn summary(&self, out: &mut String) -> Result<()> {
        let result = &self.view.result;
        let lang = self.lang;
        let title = label(
            lang,
            "PQC Migration Scan Report",
            "耐量子暗号への移行調査レポート",
        );
        writeln!(out, "<main class=\"container\" data-report-view lang=\"{}\" data-compact-report><a class=\"skip-link\" href=\"#findings\">{}</a>", label(lang,"en","ja"),label(lang,"Skip to findings","検出結果へ移動"))?;
        let graph = if self.graph_edges.is_some() {
            format!(
                r#"<a class="graph-link" data-graph-link href="{}">{}</a>"#,
                crate::crypto_graph::HTML,
                label(lang, "PQC migration impact graph", "PQC移行影響グラフ")
            )
        } else {
            String::new()
        };
        writeln!(out, "<header class=\"top\"><div><p class=\"eyebrow\">pqc-scan <span> / </span> {}</p><h1>{title}</h1>{graph}</div><p class=\"meta\">{}<br><time data-local-time datetime=\"{}\" title=\"{}\">{}</time></p></header>", label(lang,"Static analysis","静的解析"),label(lang,"Generated","作成日時"), result.generated_at.to_rfc3339(),result.generated_at.to_rfc3339(),result.generated_at.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M:%S %Z (UTC%:z)"))?;
        let inv = result.findings.iter().filter(|f| inventory(f)).count();
        writeln!(out, "<section class=\"summary\">")?;
        let mut metrics = vec![
            (
                label(lang, "Findings to review", "確認が必要な指摘"),
                result.findings.len() - inv,
            ),
            (label(lang, "Informational findings", "参考情報"), inv),
        ];
        if self.document.is_none() {
            metrics.push((
                label(lang, "Files inspected", "検査対象ファイル数"),
                result.summary.scanned_files,
            ));
            metrics.push((
                label(lang, "Files skipped", "対象外ファイル数"),
                result.summary.skipped_files,
            ));
        }
        metrics.push((
            label(lang, "Files with findings", "検出のあったファイル数"),
            self.files.len(),
        ));
        for (index, (name, count)) in metrics.into_iter().enumerate() {
            let unit = display_unit(lang, index);
            writeln!(out,"<div class=\"metric\"><div class=\"metric-label\">{name}</div><div class=\"metric-value\">{count}{unit}</div></div>")?;
        }
        writeln!(out, "</section>")?;
        self.render_severity_distribution(out)
    }

    fn filters(&self, out: &mut String) -> Result<()> {
        let lang = self.lang;
        writeln!(
            out,
            "<div class=\"report-workspace\"><aside data-report-sidebar hidden>"
        )?;
        writeln!(out,"<details id=\"report-filters\" data-report-controls hidden open aria-label=\"{}\"><summary>{FILTER_ICON}{}</summary><div class=\"panel-body\"><label>{}<select data-mode><option value=\"candidate\">{}</option><option value=\"inventory\">{}</option><option value=\"all\">{}</option></select></label><label>{}<input data-search type=\"search\" placeholder=\"{}\"></label><label>{}<select data-severity><option value=\"\">{}</option>",label(lang,"Search conditions","検索条件"),label(lang,"Search conditions","検索条件"),label(lang,"View","表示対象"),label(lang,"Risk candidates","対応候補"),label(lang,"Inventory","参考情報"),label(lang,"All","すべて"),label(lang,"Search","検索"),label(lang,"Rule, title or file","ルール・説明・ファイル名"),label(lang,"Severity","重大度"),label(lang,"All severities","すべて"))?;
        for s in ["critical", "high", "medium", "low", "info"] {
            writeln!(out, "<option value=\"{s}\">{}</option>", severity(lang, s))?;
        }
        writeln!(
            out,
            "</select></label><label>{}<select data-risk><option value=\"\">{}</option>",
            label(lang, "Risk", "リスク"),
            label(lang, "All risks", "すべて")
        )?;
        for r in [
            "quantum-vulnerable",
            "quantum-uncertain",
            "quantum-safe",
            "non-quantum-risk",
        ] {
            writeln!(out, "<option value=\"{r}\">{}</option>", risk(lang, r))?;
        }
        self.location_filters(out)
    }

    fn location_filters(&self, out: &mut String) -> Result<()> {
        let (lang, knowledge, guide_url) = (self.lang, self.knowledge, self.guide_url);
        writeln!(
            out,
            "</select></label><label>{}<select data-rule-filter><option value=\"\">{}</option>",
            label(lang, "Rule", "ルール"),
            label(lang, "All rules", "すべてのルール")
        )?;
        for group in &self.guide_groups {
            writeln!(
                out,
                "<option value=\"{}\">{}</option>",
                h(group.id),
                h(&format!(
                    "{} — {}",
                    group.id,
                    short(&text(group.occurrences[0], lang, knowledge).description, 72)
                ))
            )?;
        }
        writeln!(
        out,
        "</select></label><a class=\"rule-guide-link\" data-rule-help=\"all\" href=\"{guide_url}?lang={}\">{}</a><label>{}<select data-file-filter><option value=\"\">{}</option>",
        label(lang, "en", "ja"),
        label(lang, "Rule explanations", "ルールの説明"),
        label(lang, "File", "ファイル"),
        label(lang, "All files", "すべてのファイル")
    )?;
        for file in &self.files {
            writeln!(out, "<option value=\"{}\">{}</option>", h(file), h(file))?;
        }
        writeln!(out, "</select></label><label class=\"test-results-option\"><input type=\"checkbox\" data-show-tests checked>{}</label><button type=\"button\" data-reset>{}</button></div></details>{}</aside><section class=\"results\" id=\"findings\" tabindex=\"-1\" aria-label=\"{}\"><div class=\"results-heading\"><h2>{}</h2><p data-report-status role=\"status\" aria-live=\"polite\" aria-atomic=\"true\"></p></div>", label(lang,"Show test code results","テストコードの結果を表示"),label(lang,"Clear all filters","条件をすべて解除"), crate::file_tree::render(&self.view.result, lang), label(lang,"Findings","検出結果"), label(lang,"Findings","検出結果"))?;
        writeln!(out,"<noscript><p>{}</p></noscript><p class=\"empty-state\" data-empty hidden>{}</p><p class=\"print-note\">{}</p><nav data-group-pager hidden aria-label=\"{}\"><button type=\"button\" data-prev>{}</button><span data-page></span><button type=\"button\" data-next>{}</button></nav>",label(lang,"JavaScript is unavailable. All findings are shown below; native details still work. Interactive filters and pagination are unavailable.","JavaScriptを使わない場合は、全件を表示します。折りたたみは開けますが、検索・絞り込み・ページ切替は使えません。"),label(lang,"No findings match these filters. Clear the filters to see the full report.","条件に一致する検出はありません。条件を解除すると全体の結果を確認できます。"),label(lang,"Print view includes all findings, regardless of screen filters or pagination.","印刷には、画面の絞り込みやページに関係なく、すべての検出結果を含みます。"),label(lang,"Rule pages","ルール一覧のページ"),label(lang,"Previous","前へ"),label(lang,"Next","次へ"))?;
        Ok(())
    }

    fn findings(&self, out: &mut String) -> Result<()> {
        let result = &self.view.result;
        let lang = self.lang;
        let mut plans = Plans::new();
        let mut index = 0;
        for (g, group) in self.groups.iter().enumerate() {
            self.rule_header(out, g, group)?;
            for finding in &group.occurrences {
                self.occurrence(
                    out,
                    &Occurrence {
                        g,
                        group,
                        index,
                        finding,
                    },
                    &mut plans,
                )?;
                index += 1;
            }
            out.push_str("</div>\n");
            add_shared_action_aliases(self.knowledge, self.document, &mut plans, g, group);
            out.push_str("</div></details>\n");
        }
        if result.findings.is_empty() {
            writeln!(
                out,
                "<p>{}</p>",
                label(
                    lang,
                    "No findings in the scanned files.",
                    "該当する検出はありませんでした。"
                )
            )?;
        }
        writeln!(out, "</section></div>")?;
        self.plan_aliases(out, &plans)
    }

    fn rule_header(&self, out: &mut String, g: usize, group: &RuleGroup<'_>) -> Result<()> {
        let (lang, knowledge, guide_url) = (self.lang, self.knowledge, self.guide_url);
        let representative = text(group.occurrences[0], lang, knowledge);
        let max_s = group
            .occurrences
            .iter()
            .max_by_key(|f| rank(f.severity.as_str()))
            .unwrap()
            .severity
            .as_str();
        let pqc_only = pqc_only_group(self.view, group);
        let group_label = group_label(lang, max_s, pqc_only);
        let guide_index = self
            .guide_groups
            .iter()
            .position(|r| r.id == group.id)
            .unwrap();
        let total = group.occurrences.len();
        let help_link = format!(
            "<a class=\"rule-guide-link rule-header-link\" data-rule-help=\"{guide_index}\" href=\"{guide_url}?lang={}#rule-{guide_index}\">{}</a>",
            label(lang, "en", "ja"),
            label(lang, "About this rule", "このルールの説明")
        );
        writeln!(out,"<details class=\"rule-card\" id=\"rule-{g}\" data-rule data-rule-id=\"{}\" data-page-size=\"20\"><summary><span class=\"rule-title\"><strong>{}</strong></span>{help_link}<span class=\"sev {max_s}\">{}</span><span class=\"count\">{} {}</span><span class=\"rule-meta\">{} {} <span data-match-count hidden title=\"{}\">{total} / {total}</span></span></summary><div class=\"rule-body\">",h(group.id),h(&concise_title(&representative.description)),group_label,group.occurrences.len(),label(lang,if total==1 {"hit"} else {"hits"},"件"),label(lang,"Files","ファイル"),group.occurrences.iter().map(|f|&f.location.file).collect::<BTreeSet<_>>().len(),label(lang,"matches","表示対象"))?;
        writeln!(out,"<h4>{}</h4><nav data-occ-pager hidden><button type=\"button\" data-occ-prev>{}</button><span data-occ-status aria-live=\"polite\"></span><button type=\"button\" data-occ-next>{}</button></nav><div data-occurrence-list>",label(lang,"Locations and next steps","検出箇所と対応"),label(lang,"Previous locations","前の箇所"),label(lang,"Next locations","次の箇所"))?;
        Ok(())
    }

    fn occurrence(
        &self,
        out: &mut String,
        card: &Occurrence<'a>,
        plans: &mut Plans<'a>,
    ) -> Result<()> {
        let (lang, knowledge, document) = (self.lang, self.knowledge, self.document);
        let Occurrence {
            finding: f,
            index,
            group,
            ..
        } = *card;
        let view = self.view;
        let check = next(f, group, lang, knowledge, document);
        let display = text(f, lang, knowledge);
        let originals = &view.originals[&f.finding_id];
        let rule_ids: Vec<_> = originals.iter().map(|o| o.rule_id.as_str()).collect();
        let search = format!(
            "{} {} {}",
            rule_ids.join(" "),
            originals
                .iter()
                .map(|o| text(o, lang, knowledge).description)
                .collect::<Vec<_>>()
                .join(" "),
            f.location.file
        );
        writeln!(out,"<details class=\"occurrence\" id=\"finding-{index}\" data-finding-id=\"{}\" data-rules=\"{}\" data-inventory=\"{}\" data-severity=\"{}\" data-risk=\"{}\" data-search=\"{}\" data-file=\"{}\" data-test=\"{}\"><summary><code>{}</code><span class=\"next-step\">{}: {}</span></summary>{}<section id=\"finding-{index}-overview\" data-occ-panel=\"overview\" tabindex=\"0\"><p class=\"finding-description\">{}</p>",h(&f.finding_id),h(&serde_json::to_string(&rule_ids)?),inventory(f),f.severity.as_str(),f.risk.as_str(),h(&search),h(&f.location.file),pqc_scan_core::file_selection::is_test_path(Path::new(&f.location.file)),h(&location(f,lang)),label(lang,"Next","対応"),h(&short(&check,150)),occurrence_tabs(index,lang),h(&display.description))?;
        let mut technical = String::new();
        writeln!(
            out,
            "<p><strong>{}</strong>: {}</p>",
            label(lang, "Severity", "重大度"),
            severity(lang, f.severity.as_str())
        )?;
        if let Some(edges) = &self.graph_edges {
            let mut targets = originals
                .iter()
                .filter_map(|f| edges.get(f.finding_id.as_str()));
            if let Some(edge) = targets
                .next()
                .filter(|first| targets.all(|other| other == *first))
            {
                writeln!(
                    out,
                    r#"<a data-graph-link href="{}#edge-{edge}-finding-{index}">{}</a>"#,
                    crate::crypto_graph::HTML,
                    label(lang, "View dependency path", "依存経路を見る")
                )?;
            }
        }
        self.matched_rules(&mut technical, card, originals)?;
        self.source(out, &mut technical, card)?;
        writeln!(out, "<p><strong>{}</strong>: {}</p></section><section id=\"finding-{index}-guidance\" data-occ-panel=\"guidance\" tabindex=\"0\">",label(lang,"Check","確認すること"),h(&check))?;
        self.actions(out, &mut technical, card, plans, &display)?;
        self.related_rules(out, card, &technical)
    }

    fn matched_rules(
        &self,
        technical: &mut String,
        card: &Occurrence<'_>,
        originals: &[&Finding],
    ) -> Result<()> {
        let (index, f) = (card.index, card.finding);
        let (lang, knowledge, view) = (self.lang, self.knowledge, self.view);
        writeln!(
            technical,
            "<section class=\"matched-rules\" id=\"matched-rules-{index}\"><h5>{} ({})</h5>",
            label(lang, "Matched rules", "一致したルール"),
            originals.len()
        )?;
        for original in originals {
            let copy = text(original, lang, knowledge);
            writeln!(
                    technical,
                    "<section id=\"scan-match-{}\" tabindex=\"-1\"><h4>{}</h4><p><code>{}</code> · {}</p><p>{}: {}</p><p>{}</p></section>",
                    h(&original.finding_id),
                    h(&copy.description),
                    h(&original.rule_id),
                    severity(lang, original.severity.as_str()),
                    label(lang, "Risk", "判断の目安"),
                    risk(lang, original.risk.as_str()),
                    h(&copy.migration_hint)
                )?;
        }
        writeln!(technical, "</section>")?;
        let overlaps = view.coincident_records(f);
        if overlaps > 1 {
            writeln!(technical,"<p class=\"coincident-records\">{}: {overlaps} · {}</p>",label(lang,"Detection records at this location","この位置の検出記録"),label(lang,"Review the distinct rules and evidence. These records are not necessarily independent cryptographic uses.","異なるルールと根拠を確認してください。記録の件数は、独立した暗号利用の数とは限りません。"))?;
        }
        Ok(())
    }

    fn source(
        &self,
        out: &mut String,
        technical: &mut String,
        card: &Occurrence<'_>,
    ) -> Result<()> {
        let (index, f, lang) = (card.index, card.finding, self.lang);
        if let Some(snippet) = &f.source_snippet {
            writeln!(technical,"<details id=\"finding-{index}-source\"><summary>{}</summary><pre tabindex=\"0\"><code>",label(lang,"Full captured source context (redacted)","取得済みの実ソース全文（保護処理済み）"))?;
            let mut known = false;
            for line in &snippet.lines {
                known |= f.location.line > 0 && line.line == f.location.line;
                writeln!(
                    technical,
                    "{}: {}",
                    if line.line == 0 {
                        "?".into()
                    } else {
                        line.line.to_string()
                    },
                    h(&line.text)
                )?;
            }
            writeln!(technical, "</code></pre></details>")?;
            self.source_window(out, &snippet.lines, f.location.line, known)?;
        } else {
            writeln!(
                out,
                "<p>{}</p>",
                label(
                    lang,
                    "Source context unavailable; inspect the original file.",
                    "周辺のコードは取得できませんでした。元のファイルを確認してください。"
                )
            )?;
        }
        Ok(())
    }
    fn source_window(
        &self,
        out: &mut String,
        lines: &[pqc_scan_core::model::SourceSnippetLine],
        at: usize,
        known: bool,
    ) -> Result<()> {
        let lang = self.lang;

        writeln!(
            out,
            "<h4>{}</h4><div class=\"snippet-wrap\"><div class=\"code-lines\">",
            label(
                lang,
                "Detected source (redacted)",
                "検出した実ソース（保護処理済み）"
            )
        )?;
        if !known {
            writeln!(
                out,
                "<p>{}</p>",
                label(
                    lang,
                    "Source position is unknown; showing the captured protected context.",
                    "ソース位置は不明です。取得済みの保護された範囲を表示します。"
                )
            )?;
        }
        let window = if known {
            at.saturating_sub(2)..=at.saturating_add(2)
        } else {
            0..=usize::MAX
        };
        for line in lines.iter().filter(|line| window.contains(&line.line)) {
            writeln!(out,"<span class=\"{}\"><span class=\"ln\">{}</span><span class=\"tx\">{}</span></span>",if line.highlighted{"line hl"}else{"line"},if line.line == 0 { "?".into() } else {line.line.to_string()},crate::reference_diff::highlight(&line.text))?;
        }
        out.push_str("</div></div>\n");
        Ok(())
    }

    fn actions(
        &self,
        out: &mut String,
        technical: &mut String,
        card: &Occurrence<'a>,
        plan_catalog: &mut Plans<'a>,
        display: &Finding,
    ) -> Result<()> {
        let (lang, knowledge, document) = (self.lang, self.knowledge, self.document);
        let Occurrence {
            finding: f, index, ..
        } = *card;
        let has_reference = f
            .recommended_actions
            .iter()
            .any(|a| !a.code_examples.is_empty());
        let mut related_target = None;
        let mut rendered_guidance = false;
        let mut seen = BTreeMap::new();
        for (action_index, a) in f.recommended_actions.iter().enumerate() {
            let k = guidance_view::identity(document, f, a, knowledge);
            if report_plan(a) {
                let entry = plan_catalog.entry(k).or_insert_with(|| ReportPlan {
                    finding: f,
                    action: a,
                    locations: BTreeMap::new(),
                    aliases: BTreeSet::new(),
                });
                entry.locations.insert(index, location(f, lang));
                entry
                    .aliases
                    .insert(format!("finding-{index}-action-{action_index}"));
                entry
                    .aliases
                    .insert(format!("finding-{index}-action-{action_index}-technical"));
                continue;
            }
            let std::collections::btree_map::Entry::Vacant(entry) = seen.entry(k) else {
                continue;
            };
            let id = format!("finding-{index}-action-{action_index}");
            if let Some(target) =
                self.render_guidance((out, technical), card, a, entry.key(), id, has_reference)?
            {
                related_target.get_or_insert(target);
            } else {
                rendered_guidance = true;
            }
            entry.insert(());
        }
        if !rendered_guidance {
            self.fallback(out, f, display, related_target.as_deref())?;
        }
        Ok(())
    }

    // Ancillary guidance moves to the technical panel. Return its target
    // so the location fallback can link to the first applicable disclosure.
    fn render_guidance(
        &self,
        (out, technical): (&mut String, &mut String),
        card: &Occurrence<'_>,
        a: &RecommendedAction,
        key: &str,
        id: String,
        has_reference: bool,
    ) -> Result<Option<String>> {
        let (lang, knowledge, document) = (self.lang, self.knowledge, self.document);
        let f = card.finding;
        let displayed = action(
            a,
            &f.location.file,
            lang,
            knowledge,
            document,
            &f.finding_id,
        );
        let paragraphs = guidance_view::paragraphs(document, &f.finding_id, a, knowledge, lang);
        let conditions = crate::guidance_html::conditions(document, f, a, lang);

        let ancillary = ancillary_context(lang, document, &f, has_reference, a, &conditions);
        self.shared_aliases(out, card, key, a, &id, ancillary)?;
        if ancillary {
            technical_aliases(technical, &id, &conditions, &paragraphs)?;
            render_action_evidence(
                technical,
                &displayed,
                &paragraphs,
                lang,
                &id,
                &conditions,
                &FactPlacement {
                    typed_conditions: !conditions.details.is_empty(),
                    ..Default::default()
                },
            )?;
            Ok(Some(format!("{id}-technical")))
        } else {
            render_html_action(
                out,
                &displayed,
                lang,
                &id,
                &paragraphs,
                &conditions,
                technical,
            )?;

            Ok(None)
        }
    }

    fn shared_aliases(
        &self,
        out: &mut String,
        card: &Occurrence<'_>,
        key: &str,
        a: &RecommendedAction,
        id: &str,
        ancillary: bool,
    ) -> Result<()> {
        let Occurrence {
            g,
            group,
            finding: f,
            ..
        } = *card;
        if !std::ptr::eq(f, group.occurrences[0]) {
            return Ok(());
        }
        for (shared_index, shared) in group.shared.iter().enumerate() {
            if guidance_view::identity(self.document, f, shared, self.knowledge) != key {
                continue;
            }
            shared_targets(out, g, shared_index, id, ancillary, a.code_examples.len())?;
        }
        Ok(())
    }

    fn fallback(
        &self,
        out: &mut String,
        f: &Finding,
        display: &Finding,
        related_target: Option<&str>,
    ) -> Result<()> {
        let lang = self.lang;
        let originals = &self.view.originals[&f.finding_id];
        let rule_target = originals
            .first()
            .map(|original| format!("scan-match-{}", original.finding_id));
        if !display.migration_hint.is_empty() {
            writeln!(
                out,
                "<p class=\"location-check\">{}</p>",
                h(&display.migration_hint)
            )?;
        }
        if !f.recommended_actions.is_empty() {
            writeln!(
                out,
                "<p class=\"no-reference\">{}</p>",
                label(
                    lang,
                    "No applicable reference example is available for this location.",
                    "この箇所に適用できる参考コードはありません。"
                )
            )?;
            if let Some(target) = related_target.or(rule_target.as_deref()) {
                writeln!(
                    out,
                    "<p><a href=\"#{}\">{}</a></p>",
                    h(target),
                    label(
                        lang,
                        "Conditions and related guidance",
                        "条件・関連する案内"
                    )
                )?;
            }
        }
        Ok(())
    }

    fn related_rules(
        &self,
        out: &mut String,
        card: &Occurrence<'_>,
        technical: &str,
    ) -> Result<()> {
        let Occurrence {
            g,
            index,
            finding: f,
            ..
        } = *card;
        let (related, groups, lang) = (&self.related, &self.groups, self.lang);
        writeln!(out,"</section><section id=\"finding-{index}-technical\" data-occ-panel=\"technical\" tabindex=\"0\">{technical}")?;
        let other = &related[&(f.location.file.as_str(), f.location.line, f.location.column)];
        if other.len() > 1 {
            writeln!(
                out,
                "<p>{}: ",
                label(
                    lang,
                    "Related rules at this location",
                    "同じ箇所の関連ルール"
                )
            )?;
            for r in other.iter().filter(|r| **r != g) {
                write!(out, "<a href=\"#rule-{r}\">{}</a> ", h(groups[*r].id))?;
            }
            writeln!(out, "</p>")?;
        }
        writeln!(out, "</section></details>")?;
        Ok(())
    }

    fn plan_aliases(&self, out: &mut String, plan_catalog: &Plans<'_>) -> Result<()> {
        let (knowledge, document) = (self.knowledge, self.document);
        // Keep historical deep links functional without displaying generic plans.
        // A former shared binding resolves to its first exact occurrence; an old
        // occurrence-specific alias retains its own location.
        if let Some(first) = plan_catalog.values().flat_map(|p| p.locations.keys()).min() {
            writeln!(out, "<span hidden id=\"migration-plan\" data-anchor-alias=\"finding-{first}-technical\"></span>")?;
        }
        for (n, bindings) in plan_copy_groups(plan_catalog, knowledge, document)
            .iter()
            .enumerate()
        {
            let first = bindings[0]
                .1
                .locations
                .keys()
                .next()
                .expect("plan location");
            writeln!(out, "<span hidden id=\"migration-plan-{n}\" data-anchor-alias=\"finding-{first}-technical\"></span>")?;
            for (binding, scoped) in bindings {
                scoped.write_aliases(out, *binding)?;
            }
        }
        Ok(())
    }
}
impl ReportPlan<'_> {
    fn write_aliases(&self, out: &mut String, binding: usize) -> Result<()> {
        let first = self.locations.keys().next().expect("plan location");
        writeln!(out, "<span hidden id=\"plan-binding-{binding}\" data-anchor-alias=\"finding-{first}-technical\"></span>")?;
        for id in &self.aliases {
            let index = id
                .strip_prefix("finding-")
                .and_then(|s| s.split('-').next())
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|i| self.locations.contains_key(i))
                .unwrap_or(*first);
            writeln!(
                out,
                "<span hidden id=\"{}\" data-anchor-alias=\"finding-{index}-technical\"></span>",
                h(id)
            )?;
        }
        Ok(())
    }
}

fn technical_aliases(
    technical: &mut String,
    id: &str,
    conditions: &crate::guidance_html::Conditions,
    paragraphs: &[(&str, String)],
) -> Result<()> {
    // Original links remain usable after this reviewed ancillary copy moves.
    let mut aliases = vec![id.to_owned(), format!("{id}-guidance-steps")];
    for n in 0..conditions.strategy.as_ref().unwrap().len() {
        aliases.push(format!("{id}-summary-{n}"));
    }
    add_validation_alias(paragraphs, id, &mut aliases);
    for alias in aliases {
        writeln!(
            technical,
            "<span id=\"{}\" tabindex=\"-1\" data-anchor-alias=\"{}-technical\"></span>",
            h(&alias),
            h(id)
        )?;
    }
    Ok(())
}

fn shared_targets(
    out: &mut String,
    g: usize,
    shared_index: usize,
    id: &str,
    ancillary: bool,
    examples: usize,
) -> Result<()> {
    let technical = format!("{id}-technical");
    let main = if ancillary { &technical } else { id };
    if shared_index == 0 {
        writeln!(
            out,
            "<span id=\"shared-group-{g}\" data-anchor-alias=\"{}\"></span>",
            h(main)
        )?;
    }
    for (old_suffix, target) in [
        ("", main),
        ("-references", main),
        ("-references-technical", technical.as_str()),
    ] {
        writeln!(
            out,
            "<span id=\"shared-{g}-{shared_index}{old_suffix}\" data-anchor-alias=\"{}\"></span>",
            h(target)
        )?;
    }
    for example_index in 0..examples {
        for side in ["before", "after"] {
            writeln!(out,"<span id=\"shared-{g}-{shared_index}-references-{side}-{example_index}\" data-anchor-alias=\"{id}-{side}-{example_index}\"></span>")?;
        }
    }
    Ok(())
}

fn ancillary_context(
    lang: ReportLanguage,
    document: Option<&pqc_scan_core::ScanDocument>,
    f: &&Finding,
    has_reference: bool,
    a: &RecommendedAction,
    conditions: &crate::guidance_html::Conditions,
) -> bool {
    conditions.strategy.is_some()
        && (has_reference
            || document
                .is_some_and(|doc| crate::guidance_compact::is_library_strategy(doc, f, a, lang)))
}

fn display_unit(lang: ReportLanguage, index: usize) -> String {
    if index < 2 {
        format!(
            " <small class=\"metric-unit\">{}</small>",
            label(lang, "items", "件")
        )
    } else {
        String::new()
    }
}

fn group_label(lang: ReportLanguage, max_s: &str, pqc_only: bool) -> &str {
    if pqc_only {
        label(lang, "PQC detected", "PQC方式を検出")
    } else {
        severity(lang, max_s)
    }
}

fn pqc_only_group(view: &crate::deduplicated::View<'_>, group: &RuleGroup<'_>) -> bool {
    group.occurrences.iter().all(|f| {
        view.originals[&f.finding_id].iter().all(|original| {
            original.category == "PQC"
                && original.severity.as_str() == "info"
                && original.risk.as_str() == "quantum-safe"
        })
    })
}

fn add_validation_alias(paragraphs: &[(&str, String)], id: &str, aliases: &mut Vec<String>) {
    if paragraphs
        .iter()
        .any(|(heading, _)| matches!(*heading, "Validation" | "変更後の検証"))
    {
        aliases.push(format!("{id}-validation"));
    }
}

fn add_shared_action_aliases(
    knowledge: Option<&pqc_scan_core::knowledge::KnowledgePresentation>,
    document: Option<&pqc_scan_core::ScanDocument>,
    plan_catalog: &mut BTreeMap<String, ReportPlan<'_>>,
    g: usize,
    group: &RuleGroup<'_>,
) {
    for (i, a) in group.shared.iter().enumerate() {
        let key = guidance_view::identity(document, group.occurrences[0], a, knowledge);
        if let Some(entry) = plan_catalog.get_mut(&key) {
            if i == 0 {
                entry.aliases.insert(format!("shared-group-{g}"));
            }
            entry.aliases.insert(format!("shared-{g}-{i}"));
            entry.aliases.insert(format!("shared-{g}-{i}-references"));
            entry
                .aliases
                .insert(format!("shared-{g}-{i}-references-technical"));
        }
    }
}

impl CompactPage<'_> {
    fn rule_guide(&self, lang: ReportLanguage, link: Option<&str>) -> Result<String> {
        let report_url = link.unwrap_or_default();
        let knowledge = self.knowledge;
        let mut out = String::new();
        writeln!(out, "<main class=\"container rule-guide\" data-report-view lang=\"{}\"><header class=\"top\"><div><p class=\"eyebrow\">pqc-scan / {}</p><h1>{}</h1></div><a href=\"{report_url}?lang={}\">{}</a></header><p>{}</p>",label(lang,"en","ja"),label(lang,"Reference","解説"),label(lang,"Rule explanations","ルールの説明"),label(lang,"en","ja"),label(lang,"Back to report","レポートに戻る"),label(lang,"Rules found in this report. Findings identify references to investigate, not confirmed vulnerabilities or runtime use.","このレポートで検出されたルールを説明します。所見は調査の手掛かりであり、脆弱性や稼働時の利用を確定するものではありません。"))?;
        writeln!(out,"<section class=\"rule-guide-intro\"><h2>{}</h2><p>{}</p><p>{}</p></section>",label(lang,"How to read the labels","表示の読み方"),label(lang,"Severity prioritizes investigation; it is not a count of confirmed vulnerabilities. Risk describes the matched cryptographic signal. Informational PQC references do not establish migration completion.","重大度は調査の優先順位です。確認済みの脆弱性の数ではありません。リスクは一致した暗号の手掛かりを分類します。PQC方式の参照も移行完了を保証しません。"),label(lang,"Review the file role (product, test, fixture or documentation), source context and actual deployment before applying the suggested action.","推奨対応を適用する前に、製品・テスト・fixture・文書のどこにある記述か、周辺コードと実際の稼働環境を確認してください。"))?;
        let groups = &self.guide_groups;
        if groups.is_empty() {
            writeln!(out,"<p>{}</p>",label(lang,"No rules produced findings in this scan. This does not establish absence of cryptography. Scope and inspection limits remain in the report.","このスキャンでは、所見を出したルールはありません。暗号利用の不存在を示すものではありません。検査範囲と制約はレポートで確認してください。"))?;
        }
        for (g, group) in groups.iter().enumerate() {
            let f = text(group.occurrences[0], lang, knowledge);
            let (severities, risks): (BTreeSet<_>, BTreeSet<_>) = group
                .occurrences
                .iter()
                .map(|f| {
                    (
                        severity(lang, f.severity.as_str()),
                        risk(lang, f.risk.as_str()),
                    )
                })
                .unzip();
            writeln!(out,"<section class=\"rule-explanation\" id=\"rule-{g}\" tabindex=\"-1\"><h2>{}</h2><code>{}</code><p>{}</p><dl><dt>{}</dt><dd>{}</dd><dt>{}</dt><dd>{}</dd><dt>{}</dt><dd>{}</dd><dt>{}</dt><dd>{}</dd></dl>",h(&f.description),h(group.id),h(&f.migration_hint),label(lang,"Category","分類"),h(&f.category),label(lang,"Observed severities","今回の重大度"),h(&severities.into_iter().collect::<Vec<_>>().join(", ")),label(lang,"Observed risks","今回のリスク"),h(&risks.into_iter().collect::<Vec<_>>().join(", ")),label(lang,"Occurrences","検出箇所"),group.occurrences.len())?;
            if link.is_some() {
                let report_group = self.report_groups[group.id];
                writeln!(
                out,
                "<h3>{}</h3><p>{}</p><a href=\"{report_url}?lang={}#rule-{report_group}\">{}</a>",
                label(
                    lang,
                    "Example follow-up; confirm the advice at each location",
                    "確認事項の例（各検出箇所の案内も確認してください）"
                ),
                h(&next(group.occurrences[0], group, lang, knowledge, None)),
                label(lang, "en", "ja"),
                label(lang, "View locations and evidence", "検出箇所と根拠を見る")
            )?;
            }
            out.push_str("</section>\n");
        }
        out.push_str("</main>\n");
        Ok(out)
    }

    fn render_severity_distribution(&self, out: &mut String) -> Result<()> {
        let result = &self.view.result;
        let lang = self.lang;
        let mut counts: Vec<_> = self
            .severity_counts
            .iter()
            .map(|(&s, &count)| (s, count))
            .collect();
        counts.sort_by_key(|(s, _)| std::cmp::Reverse(rank(s)));
        writeln!(out, "<figure class=\"severity-distribution\"><figcaption>{}</figcaption><div class=\"severity-bar\" aria-hidden=\"true\">", label(lang,"Severity distribution · all findings","重大度の分布 · 全検出"))?;
        for (s, count) in &counts {
            let width = *count as f64 / result.findings.len() as f64 * 100.0;
            writeln!(
                out,
                "<span class=\"severity-segment {}\" style=\"width:{width:.4}%\"></span>",
                h(s)
            )?;
        }
        out.push_str("</div><ul class=\"severity-legend\">\n");
        for (s, count) in counts {
            writeln!(out, "<li><span class=\"severity-dot {}\" aria-hidden=\"true\"></span>{} <strong>{count}</strong></li>", h(s), h(severity(lang,s)))?;
        }
        if result.findings.is_empty() {
            writeln!(out, "<li>{}</li>", label(lang, "No findings", "検出なし"))?;
        }
        out.push_str("</ul></figure>\n");
        Ok(())
    }
}

fn occurrence_tabs(index: usize, lang: ReportLanguage) -> String {
    let mut out = String::from("<nav class=\"occurrence-tabs\" data-occ-tabs hidden>");
    for (key, en, ja) in [
        ("overview", "Overview", "概要"),
        ("guidance", "Guidance", "対応ガイド"),
        ("technical", "Technical details", "技術詳細"),
    ] {
        write!(out,"<button type=\"button\" id=\"finding-{index}-tab-{key}\" data-occ-tab=\"{key}\" aria-controls=\"finding-{index}-{key}\">{}</button>",label(lang,en,ja)).unwrap();
    }
    out.push_str("</nav>");
    out
}

fn guidance_field_id(heading: &str) -> &str {
    match heading {
        "Prerequisites" | "前提条件" => "prerequisites",
        "Cautions" | "注意点" => "cautions",
        _ => "language",
    }
}

#[derive(Default)]
struct FactPlacement<'a> {
    typed_conditions: bool,
    guidance_fields: BTreeSet<&'a str>,
    guidance_steps: bool,
    guidance_validation: bool,
}

fn render_action_facts(
    out: &mut String,
    a: &RecommendedAction,
    paragraphs: &[(&str, String)],
    lang: ReportLanguage,
    id: &str,
    placement: &FactPlacement<'_>,
) -> Result<()> {
    writeln!(out, "<dl class=\"guidance-facts\">")?;
    if !a.rationale.is_empty() {
        writeln!(
            out,
            "<dt>{}</dt><dd id=\"{}-reason\" tabindex=\"-1\">{}</dd>",
            label(lang, "Reason", "対応を検討する理由"),
            h(id),
            h(&a.rationale)
        )?;
    }
    // Identical prose can carry several meanings. Keep all semantic labels and
    // refer to the original ordered step rather than printing its text again.
    let mut facts: Vec<(&str, Vec<&str>)> = Vec::new();
    for (heading, text) in paragraphs {
        if placement.typed_conditions
            && matches!(
                *heading,
                "Unconfirmed prerequisite" | "未確認の条件（原文）"
            )
        {
            continue;
        }
        if let Some((_, labels)) = facts.iter_mut().find(|(value, _)| *value == text) {
            if !labels.contains(heading) {
                labels.push(heading);
            }
        } else {
            facts.push((text, vec![heading]));
        }
    }
    for (text, labels) in facts {
        writeln!(out, "<dt>{}</dt><dd>", h(&labels.join(" / ")))?;
        if let Some(heading) = labels
            .iter()
            .find(|label| placement.guidance_fields.contains(**label))
        {
            let field = guidance_field_id(heading);
            writeln!(
                out,
                "<a href=\"#{}-condition-{field}\">{}</a></dd>",
                h(id),
                label(lang, "See guidance", "対応ガイドの記載")
            )?;
            continue;
        }
        if placement.guidance_validation
            && labels
                .iter()
                .any(|l| matches!(*l, "Validation" | "変更後の検証"))
        {
            writeln!(
                out,
                "<a href=\"#{}-validation\">{}</a></dd>",
                h(id),
                label(lang, "See validation in guidance", "対応ガイドの検証方法")
            )?;
            continue;
        }
        render_rationale(out, a, lang, id, text)?;
    }
    if placement.guidance_steps {
        writeln!(
            out,
            "<dt>{}</dt><dd><a href=\"#{}-guidance-steps\">{}</a></dd>",
            label(lang, "Original steps", "確認・作業の手順"),
            h(id),
            label(lang, "See steps in guidance", "対応ガイドの手順")
        )?;
    } else if !a.steps.is_empty() {
        writeln!(
            out,
            "<dt>{}</dt><dd><ol>",
            label(lang, "Original steps", "確認・作業の手順")
        )?;
        for (index, step) in a.steps.iter().enumerate() {
            write!(out, "<li id=\"{}-step-{index}\" tabindex=\"-1\">", h(id))?;
            if let Some((heading, _)) = paragraphs.iter().find(|(heading, text)| {
                text == step && placement.guidance_fields.contains(*heading)
            }) {
                writeln!(
                    out,
                    "<a href=\"#{}-condition-{}\">{}: {}</a>",
                    h(id),
                    guidance_field_id(heading),
                    h(heading),
                    label(lang, "see guidance", "対応ガイドの記載")
                )?;
            } else if placement.guidance_validation
                && paragraphs.iter().any(|(heading, text)| {
                    text == step && matches!(*heading, "Validation" | "変更後の検証")
                })
            {
                writeln!(
                    out,
                    "<a href=\"#{}-validation\">{}</a>",
                    h(id),
                    label(lang, "See validation in guidance", "対応ガイドの検証方法")
                )?;
            } else {
                write!(out, "{}", h(step))?;
            }
            writeln!(out, "</li>")?;
        }
        writeln!(out, "</ol></dd>")?;
    }
    writeln!(out, "</dl>")?;
    Ok(())
}

fn render_rationale(
    out: &mut String,
    a: &RecommendedAction,
    lang: ReportLanguage,
    id: &str,
    text: &str,
) -> std::result::Result<(), anyhow::Error> {
    if text == a.rationale {
        writeln!(
            out,
            "<a href=\"{}\">{}</a>",
            format_args!("#{}-reason", h(id)),
            label(lang, "See reason above", "上の理由の説明")
        )?;
    } else if let Some(index) = a.steps.iter().position(|step| step == text) {
        writeln!(
            out,
            "<a href=\"{}\">{} {}</a>",
            format_args!("#{}-step-{index}", h(id)),
            label(lang, "Step", "手順"),
            index + 1
        )?;
    } else {
        writeln!(out, "{}", h(text))?;
    }
    writeln!(out, "</dd>")?;
    Ok(())
}

fn render_references(out: &mut String, references: &[String], lang: ReportLanguage) -> Result<()> {
    if references.is_empty() {
        return Ok(());
    }
    writeln!(
        out,
        "<div class=\"guidance-references\"><h5>{}</h5><ul>",
        label(lang, "Sources and references", "出典・参考資料")
    )?;
    let mut seen = BTreeSet::new();
    for url in references {
        if seen.insert(url) {
            if url.starts_with("https://") || url.starts_with("http://") {
                writeln!(
                    out,
                    "<li><a href=\"{}\" rel=\"noopener noreferrer\">{}</a></li>",
                    h(url),
                    h(url)
                )?;
            } else {
                writeln!(out, "<li>{}</li>", h(url))?;
            }
        }
    }
    writeln!(out, "</ul></div>")?;
    Ok(())
}

fn render_action_evidence(
    out: &mut String,
    a: &RecommendedAction,
    paragraphs: &[(&str, String)],
    lang: ReportLanguage,
    id: &str,
    conditions: &crate::guidance_html::Conditions,
    placement: &FactPlacement<'_>,
) -> Result<()> {
    writeln!(
        out,
        "<section class=\"action-evidence\" id=\"{}-technical\" tabindex=\"-1\"><h5>{}</h5>",
        h(id),
        h(&a.title)
    )?;
    render_action_facts(out, a, paragraphs, lang, id, placement)?;
    writeln!(out, "{}", conditions.details)?;
    render_references(out, &a.references, lang)?;
    writeln!(out, "</section>")?;
    Ok(())
}

fn render_html_action(
    out: &mut String,
    a: &RecommendedAction,
    lang: ReportLanguage,
    disclosure_id: &str,
    paragraphs: &[(&str, String)],
    conditions: &crate::guidance_html::Conditions,
    technical: &mut String,
) -> Result<()> {
    writeln!(out,"<section class=\"action\" id=\"{}\" tabindex=\"-1\"><h4>{} <span class=\"badge\">{}</span></h4>",h(disclosure_id),h(&a.title),h(&a.priority))?;
    let has_code = !a.code_examples.is_empty();
    let strategy = conditions.strategy.as_ref();
    let mut guidance_fields = BTreeSet::new();
    // Concrete prerequisites stay beside the example. Assessment metadata and
    // original evidence have one owner in Technical details.
    if has_code {
        writeln!(
            out,
            "<p class=\"reference-status\">{}</p>",
            label(
                lang,
                "Reference example; check your deployment before applying it.",
                "参考例です。適用前に実行環境を確認してください。"
            )
        )?;
        if let Some(compact) = &conditions.compact {
            writeln!(
                out,
                "<div class=\"material-constraints\"><strong>{}</strong><ul>",
                label(lang, "Before applying", "適用前に確認")
            )?;
            for item in compact.constraints.lines() {
                writeln!(out, "<li>{}</li>", h(item))?;
            }
            writeln!(out, "</ul></div>")?;
        }
    }
    for (heading, text) in paragraphs.iter().filter(|(heading, _)| {
        matches!(
            *heading,
            "Prerequisites" | "前提条件" | "Cautions" | "注意点" | "案内の言語"
        ) && conditions.compact.is_none()
            && strategy.is_none()
    }) {
        guidance_fields.insert(*heading);
        let field = guidance_field_id(heading);
        writeln!(out,"<p class=\"guidance-condition\" id=\"{}-condition-{field}\" tabindex=\"-1\"><strong>{}</strong>: {}</p>",h(disclosure_id),h(heading),h(text))?;
    }
    if !has_code {
        let steps: Vec<&str> = strategy
            .map(|s| s.iter().map(String::as_str).collect())
            .unwrap_or_else(|| a.steps.iter().map(String::as_str).collect());
        if steps.is_empty() {
            writeln!(out, "<p>{}</p>", h(&a.rationale))?;
        } else {
            writeln!(
                out,
                "<ol id=\"{}-guidance-steps\" tabindex=\"-1\">",
                h(disclosure_id)
            )?;
            for (index, step) in steps.iter().enumerate() {
                // Preserve original step anchors when these are the original steps.
                let anchor = if strategy.is_none() {
                    format!("{disclosure_id}-step-{index}")
                } else {
                    format!("{disclosure_id}-summary-{index}")
                };
                writeln!(
                    out,
                    "<li id=\"{}\" tabindex=\"-1\">{}</li>",
                    h(&anchor),
                    h(step)
                )?;
            }
            writeln!(out, "</ol>")?;
        }
    }
    render_action_evidence(
        technical,
        a,
        paragraphs,
        lang,
        disclosure_id,
        conditions,
        &FactPlacement {
            typed_conditions: !conditions.details.is_empty(),
            guidance_fields,
            guidance_steps: !has_code && strategy.is_none() && !a.steps.is_empty(),
            guidance_validation: true,
        },
    )?;
    for (i, example) in a.code_examples.iter().enumerate() {
        let id = format!("{disclosure_id}-after-{i}");
        let before_id = format!("{disclosure_id}-before-{i}");
        writeln!(out,"<div class=\"reference-example\" data-reference-action=\"{}\"><p>{}</p><h5>{} ({})</h5>{}<details class=\"full-reference\"><summary>{}</summary><div class=\"example-comparison\"><section><h5 id=\"{before_id}-label\">{}</h5><pre tabindex=\"0\" id=\"{before_id}\" data-reference-before aria-labelledby=\"{before_id}-label\"><code>{}</code></pre><button type=\"button\" data-copy-before=\"{before_id}\" aria-describedby=\"{before_id}-status\">{}</button><p id=\"{before_id}-status\" data-copy-status role=\"status\" aria-live=\"polite\"></p></section><section><h5 id=\"{id}-label\">{}</h5><pre tabindex=\"0\" id=\"{id}\" data-reference-after aria-labelledby=\"{id}-label\"><code>{}</code></pre><button type=\"button\" data-copy-after=\"{id}\" aria-describedby=\"{id}-status\">{}</button><p id=\"{id}-status\" data-copy-status role=\"status\" aria-live=\"polite\" aria-atomic=\"true\"></p><noscript><p>{}</p></noscript></section></div></details></div>",
            h(&a.action_id),label(lang,"Reference comparison, not a patch for your source.","参考例の比較です。実ソースのパッチではありません。"),
            label(lang,"Reference changes","参考例の変更箇所"),h(&example.language),
            crate::reference_diff::html(&example.before,&example.after,lang),
            label(lang,"Full reference before and after / Copy","変更前後の参考例全文・コピー"),
            label(lang,"Reference before","参考例：変更前"),h(&example.before).replace('\r', "&#13;"),label(lang,"Copy before example only","変更前の参考例だけをコピー"),
            label(lang,"Reference after","参考例：変更後"),h(&example.after).replace('\r', "&#13;"),label(lang,"Copy after example only","変更後の参考例だけをコピー"),
            label(lang,"Select the complete reference and copy it manually.","参考例の全文を選択して、手動でコピーしてください。"))?;
    }
    for (heading, text) in paragraphs
        .iter()
        .filter(|(heading, _)| matches!(*heading, "Validation" | "変更後の検証"))
    {
        writeln!(
            out,
            "<p class=\"guidance-validation\" id=\"{}-validation\" tabindex=\"-1\"><strong>{}</strong>: {}</p>",
            h(disclosure_id),
            h(heading),
            h(text)
        )?;
    }
    writeln!(
        out,
        "<p class=\"action-evidence-link\"><a href=\"#{}-technical\">{}</a></p>",
        h(disclosure_id),
        label(lang, "Conditions and sources", "条件・根拠")
    )?;
    writeln!(out, "</section>")?;
    Ok(())
}

pub(crate) fn markdown_report(
    result: &ScanResult,
    path: &Path,
    lang: ReportLanguage,
) -> Result<pqc_scan_core::safe_output::OutputReceipt> {
    markdown_report_with_context(result, path, lang, None)
}

pub(crate) fn markdown_report_with_context(
    result: &ScanResult,
    path: &Path,
    lang: ReportLanguage,
    context: Option<&crate::inspection::HumanContext<'_>>,
) -> Result<pqc_scan_core::safe_output::OutputReceipt> {
    let captured = context.and_then(|c| c.document.knowledge_presentation());
    let default_presentation = captured.is_none().then(|| {
        pqc_scan_core::knowledge::KnowledgePresentation::from_result_with_knowledge(
            result,
            pqc_scan_knowledge::bundled_shared(),
        )
    });
    let knowledge = captured.or(default_presentation.as_ref());
    let document = context.map(|c| c.document);
    let view = crate::deduplicated::project_with_document(result, knowledge, document);
    let result = &view.result;
    let groups = crate::grouping::group_findings_with_key(result, |f, a| {
        guidance_view::identity(document, f, a, knowledge)
    });
    let mut out = String::new();
    let inv = result.findings.iter().filter(|f| inventory(f)).count();
    writeln!(
        out,
        "# {}\n\n{}: {}\n\n{}: {} / {}: {} / {}: {}\n",
        label(
            lang,
            "PQC Migration Scan Report",
            "耐量子暗号への移行調査レポート"
        ),
        label(lang, "Generated", "作成日時"),
        result
            .generated_at
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M:%S %Z (UTC%:z)"),
        label(lang, "Findings to review (items)", "確認が必要な指摘（件）"),
        result.findings.len() - inv,
        label(lang, "Informational findings (items)", "参考情報（件）"),
        inv,
        label(lang, "Files inspected", "検査対象ファイル数"),
        result.summary.scanned_files
    )?;
    writeln!(
        out,
        "|{}|{}|\n|---|---:|",
        label(lang, "Severity", "重大度"),
        label(lang, "Count (all findings)", "件数（全検出）")
    )?;
    for (s, count) in &result.summary.by_severity {
        writeln!(out, "|{}|{}|", severity(lang, s), count)?;
    }
    for (is_inventory, title) in [
        (false, label(lang, "Risk candidate index", "対応候補の索引")),
        (
            true,
            label(lang, "Informational inventory index", "参考情報の索引"),
        ),
    ] {
        writeln!(
            out,
            "\n## {title}\n\n|{}|{}|{}|{}|{}|\n|---|---|---|---:|---:|",
            label(lang, "Rule / description", "ルール・説明"),
            label(lang, "Severity", "重大度"),
            label(lang, "Risk", "判断の目安"),
            label(lang, "Hits", "件数"),
            label(lang, "Files", "ファイル数")
        )?;
        for (g, group) in groups.iter().enumerate() {
            let count = group
                .occurrences
                .iter()
                .filter(|f| inventory(f) == is_inventory)
                .count();
            if count == 0 {
                continue;
            }
            let f = text(group.occurrences[0], lang, knowledge);
            let s = group
                .occurrences
                .iter()
                .filter(|f| inventory(f) == is_inventory)
                .max_by_key(|f| rank(f.severity.as_str()))
                .unwrap()
                .severity
                .as_str();
            writeln!(
                out,
                "|[{}](#rule-{g}) {}|{}|{}|{}|{}|",
                m(group.id),
                m(&short(&f.description, 100)),
                severity(lang, s),
                group
                    .occurrences
                    .iter()
                    .filter(|f| inventory(f) == is_inventory)
                    .map(|f| risk(lang, f.risk.as_str()))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>()
                    .join(", "),
                count,
                group
                    .occurrences
                    .iter()
                    .filter(|f| inventory(f) == is_inventory)
                    .map(|f| &f.location.file)
                    .collect::<BTreeSet<_>>()
                    .len()
            )?;
        }
    }
    // The catalog deduplicates payloads across the document, not just rule groups.
    let mut catalog: Vec<(&RecommendedAction, &Finding)> = Vec::new();
    let mut action_ids = BTreeMap::new();
    for group in &groups {
        for f in &group.occurrences {
            for a in &f.recommended_actions {
                let k = guidance_view::identity(document, f, a, knowledge);
                if let std::collections::btree_map::Entry::Vacant(entry) = action_ids.entry(k) {
                    entry.insert(catalog.len());
                    catalog.push((a, f));
                }
            }
        }
    }
    let mut index = 0;
    for (g, group) in groups.iter().enumerate() {
        let representative = text(group.occurrences[0], lang, knowledge);
        writeln!(
            out,
            "\n<a id=\"rule-{g}\"></a>\n\n## {}\n\n{}\n\n{}: {}\n\n|{}|{}|{}|\n|---|---|---|",
            m(group.id),
            m(&representative.description),
            label(lang, "Check", "確認すること"),
            m(&representative.migration_hint),
            label(lang, "Location", "検出箇所"),
            label(lang, "Evidence", "検出した記述"),
            label(lang, "Next action / details", "対応・詳細")
        )?;
        let start = index;
        for f in &group.occurrences {
            write!(
                out,
                "|<a id=\"finding-{index}\"></a>[{}](#finding-{index})|{}|{}",
                m(&location(f, lang)),
                m(&short(&f.evidence.r#match, 90)),
                m(&next(f, group, lang, knowledge, document))
            )?;
            let mut seen = BTreeSet::new();
            for a in &f.recommended_actions {
                let k = guidance_view::identity(document, f, a, knowledge);
                if !seen.insert(k.clone()) {
                    continue;
                }
                write!(
                    out,
                    " / [{}](#action-{})",
                    m(&action(
                        a,
                        &f.location.file,
                        lang,
                        knowledge,
                        document,
                        &f.finding_id
                    )
                    .title),
                    action_ids[&k]
                )?;
            }
            if f.source_snippet.is_some() {
                write!(
                    out,
                    " / [{}](#source-{index})",
                    label(lang, "Source", "周辺コード")
                )?;
            } else {
                write!(
                    out,
                    " / {}",
                    label(lang, "Source unavailable", "周辺コードなし")
                )?;
            }
            writeln!(out, "|")?;
            index += 1;
        }
        if !group.shared.is_empty() {
            writeln!(
                out,
                "\n{}:\n",
                label(
                    lang,
                    "Shared checks for these locations (not verified facts about each line)",
                    "このルールの全箇所に共通する確認・計画（各行で確認済みの事実ではありません）"
                )
            )?;
            for a in &group.shared {
                writeln!(
                    out,
                    "- [{}](#action-{})",
                    m(&action(
                        a,
                        &group.occurrences[0].location.file,
                        lang,
                        knowledge,
                        document,
                        &group.occurrences[0].finding_id
                    )
                    .title),
                    action_ids
                        [&guidance_view::identity(document, group.occurrences[0], a, knowledge)]
                )?;
            }
        }
        for (offset, f) in group.occurrences.iter().enumerate() {
            let overlaps = view.coincident_records(f);
            if overlaps > 1 {
                writeln!(out,"\n{}: {overlaps} · {}\n",label(lang,"Detection records at this location","この位置の検出記録"),label(lang,"Review the distinct rules and evidence. These records are not necessarily independent cryptographic uses.","異なるルールと根拠を確認してください。記録の件数は、独立した暗号利用の数とは限りません。"))?;
            }
            writeln!(
                out,
                "\n### {} — {}\n",
                m(&location(f, lang)),
                label(lang, "Matched rules", "一致したルール")
            )?;
            for original in &view.originals[&f.finding_id] {
                let copy = text(original, lang, knowledge);
                writeln!(
                    out,
                    "- `{}` ({}): {} — {}",
                    m(&original.rule_id),
                    severity(lang, original.severity.as_str()),
                    m(&copy.description),
                    m(&copy.migration_hint)
                )?;
            }
            if let Some(snippet) = &f.source_snippet {
                writeln!(
                    out,
                    "\n<a id=\"source-{}\"></a>\n\n### {}\n",
                    start + offset,
                    format_args!(
                        "{} · {}",
                        label(
                            lang,
                            "Detected source (redacted)",
                            "検出した実ソース（保護処理済み）"
                        ),
                        m(&location(f, lang))
                    )
                )?;
                for line in &snippet.lines {
                    writeln!(
                        out,
                        "    {} {} {}",
                        if line.highlighted { ">" } else { " " },
                        line.line,
                        md_code(&line.text)
                    )?;
                }
            }
            let display = text(f, lang, knowledge);
            if display.migration_hint != representative.migration_hint {
                writeln!(
                    out,
                    "\n{}: {}\n",
                    m(&location(f, lang)),
                    m(&display.migration_hint)
                )?;
            }
        }
    }
    writeln!(out,"\n## {}\n\n{}\n",label(lang,"Action details","対応案の詳細"),label(lang,"Each location links only to its applicable action. Identical payloads are printed once.","各検出箇所から、その箇所に該当する対応案だけを参照します。同じ内容は一度だけ掲載します。"))?;
    for (i, (a, f)) in catalog.iter().enumerate() {
        writeln!(out, "<a id=\"action-{i}\"></a>\n")?;
        render_md_action(
            &mut out,
            &action(
                a,
                &f.location.file,
                lang,
                knowledge,
                document,
                &f.finding_id,
            ),
            lang,
            &guidance_view::paragraphs(document, &f.finding_id, a, knowledge, lang),
        )?;
    }
    writeln!(
        out,
        "\n## {}\n\n- [CBOM](cbom.json): {}\n- [Dependency SBOM](dependency-sbom.json): {}\n",
        label(lang, "Inventory exports", "棚卸しデータ"),
        result.cbom.len(),
        result.dependency_sbom.len()
    )?;
    if let Some(context) = context {
        out.push_str(&crate::inspection::markdown(context, lang)?);
    }
    Ok(pqc_scan_core::safe_output::write_with_receipt(path, out)?)
}

fn render_md_action(
    out: &mut String,
    a: &RecommendedAction,
    lang: ReportLanguage,
    paragraphs: &[(&str, String)],
) -> Result<()> {
    writeln!(
        out,
        "\n#### {} ({})\n\n{}\n",
        m(&a.title),
        m(&a.priority),
        m(&a.rationale)
    )?;
    for (i, step) in a.steps.iter().enumerate() {
        writeln!(out, "{}. {}", i + 1, m(step))?;
    }
    for (heading, text) in paragraphs {
        writeln!(out, "\n**{}**: {}\n", m(heading), m(text))?;
    }
    if !a.references.is_empty() {
        writeln!(out, "\n{}:\n", label(lang, "References", "参考資料"))?;
        for url in &a.references {
            writeln!(out, "- {}", m(url))?;
        }
    }
    if !a.code_examples.is_empty() {
        writeln!(out, "\n{}\n", label(lang, "Reference examples, not the detected source or an automatic patch. Review the prerequisites and adapt to your environment.", "参考例です。検出した実ソースや自動修正パッチではありません。前提条件を確認し、利用環境に合わせて検討してください。"))?;
    }
    for e in &a.code_examples {
        writeln!(
            out,
            "\n{} ({})\n\n    {}\n\n{}\n\n    {}\n",
            label(lang, "Reference before", "参考例：変更前"),
            m(&e.language),
            md_code(&e.before),
            label(lang, "Reference after", "参考例：変更後"),
            md_code(&e.after)
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod followup_facts_tests {
    use super::*;
    #[test]
    fn repeated_text_retains_semantic_labels_and_ordered_step_multiplicity() {
        let a = RecommendedAction {
            action_id: "custom".into(),
            title: "Custom".into(),
            priority: "planned".into(),
            rationale: "reason".into(),
            steps: vec!["prepare".into(), "verify".into(), "prepare".into()],
            references: vec![],
            code_examples: vec![],
        };
        let mut out = String::new();
        render_action_facts(
            &mut out,
            &a,
            &[
                ("Prerequisites", "prepare".into()),
                ("Cautions", "prepare".into()),
                ("Validation", "verify".into()),
            ],
            ReportLanguage::En,
            "facts",
            &FactPlacement::default(),
        )
        .unwrap();
        assert!(out.contains("Prerequisites / Cautions"));
        assert!(out.contains("Validation"));
        assert_eq!(out.matches(">prepare</li>").count(), 2);
        assert!(
            out.find("id=\"facts-step-0\"").unwrap() < out.find("id=\"facts-step-1\"").unwrap()
        );
        assert!(
            out.find("id=\"facts-step-1\"").unwrap() < out.find("id=\"facts-step-2\"").unwrap()
        );
        assert!(out.contains("href=\"#facts-step-0\""));
        assert!(!out.contains("<dd>prepare</dd>"));
    }
}

#[cfg(test)]
mod plan_copy_tests {
    use super::*;
    #[test]
    fn literal_copy_sharing_retains_seven_private_bindings_and_separates_priority_or_copy() {
        let f:Finding=serde_json::from_value(serde_json::json!({"finding_id":"fixture","rule_id":"TEST","category":"crypto","risk":"quantum-uncertain","severity":"medium","confidence":0.5,"description":"desc","migration_hint":"check","location":{"file":"fixture.txt","line":1,"column":1},"evidence":{"type":"regex_match","match":"redacted","snippet_preview":"redacted","metadata":{}},"recommended_actions":[],"source_snippet":null})).unwrap();
        let a = RecommendedAction {
            action_id: "cryptoapi.abstraction-layer".into(),
            title: "Same copy".into(),
            priority: "planned".into(),
            rationale: "same reason".into(),
            steps: vec!["prepare".into()],
            references: vec![],
            code_examples: vec![],
        };
        let mut variants = vec![a; 9];
        variants[7].priority = "immediate".into();
        variants[8].steps = vec!["a different original step".into()];
        let catalog: BTreeMap<_, _> = variants
            .iter()
            .enumerate()
            .map(|(i, a)| {
                (
                    format!("distinct-private-binding-{i}"),
                    ReportPlan {
                        finding: &f,
                        action: a,
                        locations: BTreeMap::from([(i, format!("fixture:{i}"))]),
                        aliases: BTreeSet::from([format!("shared-{i}-0")]),
                    },
                )
            })
            .collect();
        let groups = plan_copy_groups(&catalog, None, None);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].len(), 7);
        assert_eq!(
            groups[0]
                .iter()
                .map(|(binding, _)| *binding)
                .collect::<Vec<_>>(),
            (0..7).collect::<Vec<_>>()
        );
        for (i, plan) in &groups[0] {
            assert_eq!(plan.locations.len(), 1);
            assert!(plan.locations.contains_key(i));
            assert!(plan.aliases.contains(&format!("shared-{i}-0")));
        }
        assert_eq!(groups[1][0].0, 7);
        assert_eq!(groups[2][0].0, 8);
    }
}

#[cfg(test)]
mod typed_plan_copy_guard_tests {
    use super::*;
    #[test]
    fn real_typed_conditions_prevent_literal_copy_sharing() {
        let root = std::env::temp_dir().join(format!("pqc-plan-condition-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("app.py"),include_str!("../../../.agents/skills/verify-pqc-scan/fixtures/remediation/positive/python-dotnet/py-exact/app.py")).unwrap();
        std::fs::write(root.join("requirements.txt"), "cryptography==48.0.0\n").unwrap();
        let rules = pqc_scan_rules::RuleSet::load_matchers_from_dir(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"),
        )
        .unwrap()
        .with_knowledge(pqc_scan_knowledge::bundled_shared());
        let doc = pqc_scan_core::scan_repository_native(
            &pqc_scan_core::ScanConfig {
                root: root.clone(),
                threads: 1,
                ..Default::default()
            },
            &rules,
            &pqc_scan_detectors::default_detectors(),
            &pqc_scan_core::NativeOptions::new(Some("guidance/static")).unwrap(),
        )
        .unwrap();
        let (f, a) = doc
            .legacy()
            .findings
            .iter()
            .find_map(|f| {
                f.recommended_actions
                    .iter()
                    .find(|a| a.action_id == "reference.pyca-mldsa")
                    .map(|a| (f, a))
            })
            .unwrap();
        let plan = ReportPlan {
            finding: f,
            action: a,
            locations: BTreeMap::new(),
            aliases: BTreeSet::new(),
        };
        for lang in [ReportLanguage::En, ReportLanguage::Ja] {
            assert!(!crate::guidance_html::conditions(Some(&doc), f, a, lang)
                .details
                .is_empty());
        }
        assert!(plan_copy_key(&plan,doc.knowledge_presentation(),Some(&doc)).is_none(),"the copy-sharing boundary itself rejects real typed conditions, independent of generic-plan admission");
        std::fs::remove_dir_all(root).unwrap();
    }
}
