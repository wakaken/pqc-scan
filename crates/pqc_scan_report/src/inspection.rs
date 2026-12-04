//! Human-only views of existing facts; this module never evaluates policy.
use crate::{japanese, ReportLanguage};
use anyhow::{ensure, Result};
use pqc_scan_core::{
    policy::{AssessmentReport, Decision},
    DiagnosticCode, InspectionStatus, ScanDocument,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

pub(crate) struct HumanContext<'a> {
    pub document: &'a ScanDocument,
    pub assessment: Option<&'a AssessmentReport>,
    pub diagnostics: bool,
}
impl HumanContext<'_> {
    pub fn validate(&self) -> Result<()> {
        if let Some(report) = self.assessment {
            ensure!(
                self.document
                    .native()
                    .is_some_and(|n| n.run_id() == report.inventory_run_id()),
                "assessment belongs to another inventory"
            );
            report.validate_for_inventory(
                self.document.native().expect("checked native inventory"),
            )?;
        }
        Ok(())
    }
}
fn text<'a>(lang: ReportLanguage, en: &'a str, ja: &'a str) -> &'a str {
    if lang == ReportLanguage::Ja {
        ja
    } else {
        en
    }
}
fn decision(value: Decision, lang: ReportLanguage) -> String {
    let (code, en, ja) = match value {
        Decision::Pass => ("pass", "Within local policy", "ローカル方針の条件を満たす"),
        Decision::Fail => ("fail", "Local policy concern", "ローカル方針で要確認"),
        Decision::Indeterminate => ("indeterminate", "Indeterminate", "判定保留"),
        Decision::NotApplicable => ("not_applicable", "Not applicable", "評価対象外"),
    };
    format!("{} ({code})", text(lang, en, ja))
}
fn state(value: &str, lang: ReportLanguage) -> String {
    let translated = match value {
        "lexical" => text(lang, "Lexical match", "文字列の一致"),
        "syntactic" => text(lang, "Syntactic pattern", "構文パターンの一致"),
        "parsed" => text(lang, "Parsed public data", "公開情報を解析済み"),
        "referenced" => text(lang, "Referenced", "参照あり"),
        "configured" => text(lang, "Configured", "設定あり"),
        "unknown" => text(lang, "Unknown", "不明"),
        _ => return value.to_owned(),
    };
    format!("{translated} ({value})")
}
fn detail(message: &str, lang: ReportLanguage) -> String {
    if lang == ReportLanguage::En {
        return message.into();
    }
    if message.starts_with("Source inspection incomplete. ") {
        return message
            .replace("Source inspection incomplete. ", "ソースの検査が未完了です。")
            .replace("Parser recovery or missing syntax tokens: parsed regions were inspected; unresolved syntax remains unknown. ", "構文回復または構文要素の欠落があります。解析できた範囲は検査しましたが、解釈できない構文は未確認です。")
            .replace("Conditional source: active branches and build definitions remain unknown. ", "条件付きソースがあります。有効な分岐とビルド時の定義は未確認です。")
            .replace("Unresolved supported crypto binding: the receiver or selected algorithm remains unknown. ", "対応する暗号操作の参照先を解決できません。操作対象または選択された方式は未確認です。")
            .replace("Opaque macro syntax: source references were retained; macro expansion and build semantics remain unknown. ", "マクロの構文を展開せずに扱っています。ソース上の参照は保持しましたが、展開結果とビルド時の意味は未確認です。")
            .replace("Other source uncertainty: some supported source facts could not be resolved. ", "その他の未確定なソース情報があります。対応範囲の参照を一部解決できませんでした。")
            .replace("Review the affected source and build configuration separately.", "該当ソースとビルド設定を別途確認してください。");
    }
    if message.starts_with("Ambiguous C/C++ header: candidate source identities disagree;") {
        return "CとC++のヘッダー候補でソース上の参照先が食い違います。一致した参照と、言語を明示したルールの参照だけを保持しています。ビルドで使う言語は未確認です。".into();
    }
    if message
        .starts_with("Ambiguous C/C++ header: one or both candidate inspections are incomplete;")
    {
        return "CとC++のヘッダー候補の一方または両方で検査が未完了です。保持したソース上の参照先に食い違いはありません。ビルドで使う言語は未確認です。".into();
    }
    if message.starts_with("Ambiguous C/C++ header: shared inspection budget exhausted;") {
        return "CとC++のヘッダー候補で共通の検査上限に達しました。省略した参照や食い違う参照は未確認です。".into();
    }
    if let Some(rest) = message.strip_prefix("Inspection limit: ") {
        let counters = rest.split('.').next().unwrap_or(rest);
        let translated = counters
            .replace("source_ast_nodes", "構文ノード数")
            .replace("same_name_bindings", "同じ名前の宣言数")
            .replace("lexical_scope_lookup_depth", "変数の参照先を探す階層数")
            .replace("source_alias_depth", "別名の追跡段数")
            .replace("source_match_bytes", "参照文字列のバイト数")
            .replace("relative_export_cache", "公開値の検証記録数")
            .replace("relative_module_parses", "import先の解析回数")
            .replace("relative_module_depth", "相対importの追跡階層数")
            .replace("relative_module_reads", "暗号解析対象のモジュール数")
            .replace("relative_discovery_probes", "import候補パスの探索回数")
            .replace("relative_discovery_files", "import先の探索ファイル数")
            .replace("relative_discovery_bytes", "import先の探索バイト数")
            .replace("relative_module_bytes", "import先1ファイルのバイト数")
            .replace("relative_total_bytes", "import先の合計バイト数")
            .replace("relative_module_nodes", "import先の構文ノード数")
            .replace("lexical_match_candidates", "文字列一致の検査候補数")
            .replace("lexical_rule_hits", "1ルールの検出数")
            .replace("literal_array_items", "定数配列の要素数")
            .replace("ruby_value_candidates", "Rubyの値の検査候補数")
            .replace("ruby_algorithm_values", "Rubyの方式候補数")
            .replace("limit=", "上限=")
            .replace("processed=", "処理済み=");
        return format!("静的な参照追跡の上限に達しました（{translated}）。取得済みの検出結果は残しています。未処理部分の検出件数は不明です。該当ファイルの残りを別途確認してください。");
    }
    if let Some(rest) = message.strip_prefix("File size limit: ") {
        return format!("ファイルサイズの上限を超えたため検査していません（{}）。必要に応じてサイズ上限を変更するか、このファイルを別途確認してください。", rest.split('.').next().unwrap_or(rest).replace("limit=", "上限バイト数=").replace("file_bytes=", "ファイルのバイト数="));
    }
    let (prefix, ja) = if message.starts_with("Symbolic link not followed") {
        ("Symbolic link", "シンボリックリンクを追跡しない設定により、このパスのリンク先は検査していません。必要な場合は、実体のフォルダを指定してスキャンしてください。")
    } else if message.starts_with("Non-regular filesystem") {
        ("Non-regular", "通常のファイルではないため読み込んでいません。実体のファイルを指定するか、別途確認してください。")
    } else if message.starts_with("Conditional or dynamic declarations") {
        ("Conditional", "条件分岐や実行時に決まる依存宣言があります。静的に読める候補は検査済みです。コードは実行していません。配備時のロックファイルやインストール済みの依存一覧で実際の値を確認してください。")
    } else if message.starts_with("Unrendered template") {
        ("Unrendered", "未展開のテンプレートです。元の記述は検査していますが、生成後の値や分岐は未確認です。ビルド後の生成ファイルもスキャンしてください。")
    } else if message.starts_with("AST inspection limit")
        || message.starts_with("Lexical inspection limit")
    {
        ("limit", "構文・文字列の検査または参照追跡の上限に達しました。取得済みの検出結果は残しています。この診断から上限の種類や未処理件数までは確定できません。該当ファイルを別途確認してください。")
    } else if message.starts_with("PKCS#12 encrypted") {
        ("encrypted", "PKCS#12の暗号化された内容は復号・検査していません。公開証明書だけを別ファイルに出力してスキャンしてください。秘密鍵やパスワードの入力は不要です。")
    } else if message.starts_with("PKCS#12 contains unsupported") {
        ("container", "PKCS#12に未対応の格納形式が含まれています。読み取れた公開証明書は保持しています。残りの公開証明書を別ファイルに出力して確認してください。")
    } else if message.starts_with("PKCS#12 structural") {
        ("container", "PKCS#12の構造解析で作業上限に達しました。読み取れた公開証明書は保持しています。未処理の検出件数は不明です。公開証明書を分けてスキャンしてください。")
    } else if message.starts_with("Certificate/container structure")
        || message.starts_with("Certificate structure")
    {
        ("container", "証明書・コンテナの構造を完全に解釈できませんでした。読み取れた公開情報は保持しています。形式を確認し、公開証明書を分けてスキャンしてください。復号や信頼性の検証は実施していません。")
    } else if message.starts_with("DSA algorithm identified") {
        ("dsa", "DSA方式は確認できましたが、公開鍵パラメーターが含まれていないため鍵の属性を確定できません。パラメーターを含む公開証明書・公開鍵を別途確認してください。")
    } else if message.starts_with("Source syntax") {
        ("syntax", "ソースの構文またはルールを完全に解釈できませんでした。解析できた範囲の検出結果は残しています。言語のバージョン、生成コード、ソース構文を確認してください。")
    } else {
        ("", "")
    };
    if !prefix.is_empty() {
        ja.into()
    } else {
        message.into()
    }
}

fn reason_title(code: DiagnosticCode, message: &str, lang: ReportLanguage) -> String {
    if message.starts_with("Symbolic link not followed") {
        return text(lang, "Symbolic link not followed", "リンクを追跡しない設定").into();
    }
    if message.starts_with("Non-regular filesystem") {
        return text(
            lang,
            "Non-regular filesystem entry",
            "通常のファイルではない項目",
        )
        .into();
    }
    if message.starts_with("Conditional or dynamic declarations") {
        return text(
            lang,
            "Conditional or dynamic dependency declarations",
            "条件分岐・実行時に決まる依存宣言",
        )
        .into();
    }
    if message.starts_with("Inspection limit: same_name_bindings") {
        return text(
            lang,
            "Same-name declaration limit",
            "同じ名前の宣言数の上限",
        )
        .into();
    }
    diagnostic_text(code, lang).into()
}
fn diagnostic_text(code: DiagnosticCode, lang: ReportLanguage) -> &'static str {
    use DiagnosticCode::*;
    let (en, ja) = match code {
        ReadFailed => ("File could not be read", "ファイルを読み込めませんでした"),
        DetectorFailed => ("Detector failed", "検出器の処理に失敗しました"),
        DetectorNotReported => (
            "Detector does not report completeness",
            "検出器が検査の完全性を報告しません",
        ),
        DetectorUnsupported => ("Inspection unsupported", "対応していない検査です"),
        DetectorPartial => (
            "Only part of inspection completed",
            "検査の一部だけが完了しました",
        ),
        DetectorTruncated => ("Inspection limit reached", "検査の上限に達しました"),
        NoDetectors => ("No detectors supplied", "検出器が指定されていません"),
        ExcludedPath => ("Excluded by default policy", "既定の設定で対象外です"),
        FileTooLarge => (
            "File exceeds size limit",
            "ファイルサイズが上限を超えています",
        ),
        MetadataFailed => (
            "Metadata could not be read",
            "ファイル情報を読み取れませんでした",
        ),
        EnumerationFailed => (
            "Repository entry could not be enumerated",
            "リポジトリ内の項目を列挙できませんでした",
        ),
    };
    text(lang, en, ja)
}
fn diagnostic(code: DiagnosticCode, lang: ReportLanguage) -> Result<String> {
    let encoded = serde_json::to_value(code)?;
    Ok(format!(
        "{} ({})",
        diagnostic_text(code, lang),
        encoded.as_str().unwrap_or("unknown")
    ))
}
struct Section {
    heading: String,
    intro: String,
    rows: Vec<(String, String)>,
}
fn sections(context: &HumanContext<'_>, lang: ReportLanguage) -> Result<Vec<Section>> {
    let c = context.document.coverage();
    let status = match c.status() {
        InspectionStatus::CompleteWithinScope => text(
            lang,
            "Inspection complete within declared scope",
            "宣言した範囲内で検査完了",
        ),
        InspectionStatus::Partial => text(
            lang,
            "Some inspection could not complete",
            "一部を検査できませんでした",
        ),
        InspectionStatus::Failed => text(lang, "Inspection failed", "検査に失敗しました"),
        InspectionStatus::Unknown => text(
            lang,
            "Inspection completeness is unknown",
            "検査の完了を確認できません",
        ),
    };
    let mut rows = vec![(
        text(lang, "Status", "検査状態").into(),
        format!("{status} ({})", c.status().as_str()),
    )];
    for (en, ja, count) in [
        ("Selected files", "選択したファイル", c.selected_files()),
        ("Read successfully", "読み込み成功", c.read_ok_files()),
        ("Read failed", "読み込み失敗", c.read_failed_files()),
        ("Analyzed", "解析完了ファイル数", c.analyzed_files()),
        ("Partial", "部分成功", c.partial_files()),
        ("Analysis failed", "解析失敗", c.analysis_failed_files()),
        ("Unsupported", "未対応", c.unsupported_files()),
        ("Not applicable", "検出器の対象外", c.not_applicable_files()),
        ("Unknown", "不明", c.unknown_files()),
        (
            "Enumerated exclusions",
            "列挙できた除外",
            c.excluded_enumerated_files(),
        ),
        (
            "Enumeration failures",
            "列挙失敗",
            c.enumeration_failed_entries(),
        ),
    ] {
        rows.push((text(lang, en, ja).into(), count.to_string()));
    }
    rows.push((
        text(lang, "Unenumerated population", "列挙されなかった範囲").into(),
        if c.not_enumerated_population() {
            text(lang, "Unknown", "不明")
        } else {
            text(lang, "Recorded", "記録済み")
        }
        .into(),
    ));
    if context
        .document
        .scope()
        .default_excludes()
        .contains(&"test directories and test filename conventions (explicit opt-out)")
    {
        rows.push((
            text(lang, "Test code selection", "テストコードの選択").into(),
            text(
                lang,
                if context
                    .document
                    .scope()
                    .default_excludes()
                    .contains(&"syntax-proven Rust inline test findings (explicit opt-out)")
                {
                    "Conventional test paths and syntax-proven Rust test-only findings excluded"
                } else {
                    "Conventional test paths excluded; inline tests remain"
                },
                if context
                    .document
                    .scope()
                    .default_excludes()
                    .contains(&"syntax-proven Rust inline test findings (explicit opt-out)")
                {
                    "テスト用のパスを除外し、Rustのテスト専用と確認できた検出も除外"
                } else {
                    "テスト用のパスを除外（同一ファイル内のテストは対象）"
                },
            )
            .into(),
        ));
    }
    let mut result = vec![Section {
        heading: text(lang, "Inspection coverage", "検査範囲と完了状況").into(),
        intro: text(lang, "Completeness covers supported inspection within the declared scope, after ignore settings, exclusions and size limits. It does not prove runtime use, certificate trust or security. Unenumerated files remain unknown.", "完了は、ignore設定・除外・サイズ制限を適用した範囲内で、対応する検査を終えたという意味です。実際の稼働、証明書の信頼性、安全性を保証しません。列挙されなかったファイルは不明です。").into(), rows,
    }];
    if context.diagnostics {
        let mut grouped: BTreeMap<(DiagnosticCode, &str), Vec<_>> = BTreeMap::new();
        for record in context.document.diagnostics() {
            grouped
                .entry((record.code(), record.message()))
                .or_default()
                .push(record);
        }
        let rows = grouped
            .into_iter()
            .map(|((code, message), records)| {
                let files: BTreeSet<_> = records.iter().filter_map(|d| d.file()).collect();
                let examples = files.iter().take(3).copied().collect::<Vec<_>>().join("; ");
                Ok((
                    format!("{}: {}", diagnostic(code, lang)?, detail(message, lang)),
                    format!(
                        "{}{}; {}",
                        records.len(),
                        text(lang, " records", "件"),
                        examples
                    ),
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        result.push(Section { heading: text(lang, "Inspection diagnostics", "検査の診断情報").into(), intro: text(lang, "Counts and up to three example paths per reason; full records remain in diagnostics JSON.", "理由ごとの件数と最大3件のファイル例を示します。全件の記録は診断JSONに残ります。").into(), rows });
    }
    if let Some(native) = context.document.native() {
        let rows = native
            .observations()
            .iter()
            .map(|o| {
                (
                    o.id().to_string(),
                    format!(
                        "{}: {}; {}: {}",
                        text(lang, "Assurance", "確認根拠"),
                        state(o.assurance(), lang),
                        text(lang, "Usage", "利用状態"),
                        state(o.usage(), lang)
                    ),
                )
            })
            .collect();
        result.push(Section { heading: text(lang, "Observation assurance and usage", "観測の確認根拠と利用状態").into(), intro: text(lang, "Assurance describes how evidence was collected; usage describes what was observed. Static references and parsed certificates do not prove runtime use or verified trust.", "確認根拠は情報を集めた方法、利用状態は観測した内容を示します。静的な参照や証明書の解析だけでは、稼働や信頼性を確認したことにはなりません。").into(), rows });
    }
    if let Some(report) = context.assessment {
        let mut rows = vec![
            (
                text(lang, "Profile", "評価方針").into(),
                report.profile_id().into(),
            ),
            (
                text(lang, "Overall decision", "全体の判定").into(),
                decision(report.decision(), lang),
            ),
            (
                text(lang, "Reason codes", "理由コード").into(),
                report.evaluation().reasons.join(", "),
            ),
        ];
        for p in report.asset_policies() {
            rows.push((
                p.asset_id.clone(),
                format!("{}; {}", decision(p.decision, lang), p.reasons.join(", ")),
            ));
        }
        result.push(Section { heading: text(lang, "Local advisory assessment", "ローカルの参考評価").into(), intro: text(lang, "This versioned local policy uses collected facts and unverified operator context. It does not guarantee runtime operation or migration completion. A pass applies only to the stated policy conditions.", "収集した事実と、利用者が申告した未検証の条件に基づくローカル方針の評価です。稼働確認や移行完了を保証しません。条件を満たす判定も、その評価方針の範囲に限ります。").into(), rows });
    }
    Ok(result)
}
/// HTML is an investigation summary, not a second inventory dump. The exact
/// per-ID ledger remains in Markdown/inventory/assessment exports.
pub(crate) fn html(context: &HumanContext<'_>, lang: ReportLanguage) -> Result<String> {
    let mut out = String::new();
    let c = context.document.coverage();
    let scope = context.document.scope();
    let h = japanese::html;
    let heading = text(
        lang,
        "Inspection scope and completion",
        "検査範囲と完了状況",
    );
    let (status, advice) = match c.status() {
        InspectionStatus::CompleteWithinScope => (
            text(lang, "Supported inspection completed within the selected scope", "対象範囲の検査は完了しました"),
            text(lang, "Review the findings below. Completion does not mean the project is safe.", "下の所見を確認してください。検査完了は、安全性や移行完了を意味しません。")),
        InspectionStatus::Partial => (
            text(lang, "Some files or inspection steps could not be checked fully", "一部のファイル・検査を確認できていません"),
            text(lang, "Check the reasons below before relying on an absence of findings.", "下の理由を確認してください。未確認の範囲に問題がないとは判断できません。")),
        InspectionStatus::Failed => (
            text(lang, "Inspection failed", "検査に失敗しました"),
            text(lang, "Resolve the read/inspection failures below, then scan again.", "下の読み込み・検査失敗の原因を解消して、再検査してください。")),
        InspectionStatus::Unknown => (
            text(lang, "Inspection completion could not be established", "検査を終えたか確認できません"),
            text(lang, "Some inspection methods do not report completion. Retain their findings, but check the original files.", "完了状況を報告しない検査があります。所見を残したうえで、元のファイルも確認してください。")),
    };
    writeln!(out, "<section class=\"inspection-overview inspection-context\" data-inspection-status=\"{}\"><h2>{heading}</h2><p class=\"inspection-status\">{}</p><p>{}</p><div class=\"inspection-metrics\">", c.status().as_str(), h(status), h(advice))?;
    let needs_check = c.read_failed_files()
        + c.partial_files()
        + c.analysis_failed_files()
        + c.unsupported_files()
        + c.unknown_files();
    for (label, count) in [
        (
            text(lang, "Files selected", "検査対象ファイル数"),
            c.selected_files(),
        ),
        (
            text(lang, "Files analyzed", "解析完了ファイル数"),
            c.analyzed_files(),
        ),
        (
            text(
                lang,
                "Files needing follow-up",
                "追加確認が必要なファイル数",
            ),
            needs_check,
        ),
    ] {
        writeln!(
            out,
            "<div><span>{label}</span><strong>{count}</strong></div>"
        )?;
    }
    writeln!(out, "</div><details class=\"inspection-scope-details\" id=\"inspection-scope\"><summary>{}</summary><p>{}</p><ul class=\"inspection-scope\">", text(lang,"Scope and exclusions","検査範囲と除外条件"), text(lang, "This is a local inspection of supported files, not a live connection test. File counts are not a cryptographic coverage percentage.", "対応する形式のローカルファイルを調べた結果です。実通信や実際の利用は確認していません。ファイル件数は、暗号利用の網羅率ではありません。"))?;
    writeln!(
        out,
        "<li>{}: <code>{}</code></li>",
        text(lang, "Exclusions", "除外条件"),
        h(&scope
            .default_excludes()
            .iter()
            .copied()
            .map(
                |s| if s == "known non-scannable media, archives and binary data" {
                    text(lang, s, "画像・アーカイブ・検査できないバイナリ")
                } else if s
                    == "known secret-key files and keystores (always excluded before reading)"
                {
                    text(
                        lang,
                        s,
                        "既知の秘密鍵ファイル・鍵ストア（常に読み込み前に除外）",
                    )
                } else if s == "test directories and test filename conventions (explicit opt-out)" {
                    text(
                        lang,
                        s,
                        "テスト用ディレクトリ・ファイル名（指定により除外）",
                    )
                } else if s == "root .pqcignore patterns (explicit opt-out)" {
                    text(lang, s, ".pqcignore で指定したパス")
                } else if s == "syntax-proven Rust inline test findings (explicit opt-out)" {
                    text(
                        lang,
                        s,
                        "Rustのテスト専用と確認できた範囲の検出（指定により除外）",
                    )
                } else {
                    s
                }
            )
            .collect::<Vec<_>>()
            .join(", "))
    )?;
    writeln!(
        out,
        "<li>{}: {} bytes{}</li>",
        text(lang, "File size limit", "1ファイルの上限"),
        scope.max_file_size_bytes(),
        if scope.max_file_size_bytes() == 2 * 1024 * 1024 {
            " (2 MiB)"
        } else {
            ""
        }
    )?;
    if scope.git_ignore() && scope.git_global() && scope.git_exclude() {
        writeln!(
            out,
            "<li>{}</li>",
            text(
                lang,
                "Git exclusion settings, including .gitignore, are applied.",
                ".gitignoreなどGitの除外設定を適用しています。"
            )
        )?;
    } else {
        writeln!(
            out,
            "<li>.gitignore: {}; global Git ignore: {}; .git/info/exclude: {}</li>",
            scope.git_ignore(),
            scope.git_global(),
            scope.git_exclude()
        )?;
    }
    if scope.markdown_excluded() {
        writeln!(
            out,
            "<li>{}</li>",
            text(
                lang,
                "Markdown files are excluded.",
                "Markdownファイルは対象外です。"
            )
        )?;
    }
    writeln!(
        out,
        "<li>{}: {}{}</li>",
        text(
            lang,
            "Recorded excluded files",
            "今回記録できた対象外ファイル"
        ),
        c.excluded_enumerated_files(),
        if c.not_enumerated_population() {
            text(
                lang,
                "; files omitted by ignore rules cannot be counted completely.",
                "件。ignore設定などで列挙されなかったファイルは数え切れていません。",
            )
        } else {
            text(
                lang,
                "; unenumerated population is recorded.",
                "件。列挙範囲は記録済みです。",
            )
        }
    )?;
    writeln!(
        out,
        "</ul></details><div class=\"inspection-reasons\"><h3>{}</h3>",
        text(
            lang,
            "Unfinished checks and reasons",
            "未完了・対象外の内訳"
        )
    )?;
    let mut any = false;
    for (label, count) in [
        (
            text(lang, "Unreadable files", "読み込めないファイル"),
            c.read_failed_files(),
        ),
        (
            text(
                lang,
                "Partially inspected files",
                "一部だけ検査したファイル",
            ),
            c.partial_files(),
        ),
        (
            text(lang, "Inspection failures", "解析に失敗したファイル"),
            c.analysis_failed_files(),
        ),
        (
            text(
                lang,
                "Files with unsupported inspection",
                "未対応の検査があるファイル",
            ),
            c.unsupported_files(),
        ),
        (
            text(
                lang,
                "Files with unknown completion",
                "完了を確認できないファイル",
            ),
            c.unknown_files(),
        ),
        (
            text(
                lang,
                "No applicable inspection",
                "適用する検査がないファイル",
            ),
            c.not_applicable_files(),
        ),
        (
            text(
                lang,
                "Entries that could not be enumerated",
                "列挙できない項目",
            ),
            c.enumeration_failed_entries(),
        ),
    ] {
        if count > 0 {
            any = true;
            writeln!(out, "<p>{label}: {count}</p>")?;
        }
    }
    if !any {
        writeln!(
            out,
            "<p>{}</p>",
            text(
                lang,
                "No unfinished inspection was recorded among selected files.",
                "検査対象に選んだファイルに、未完了の記録はありません。"
            )
        )?;
    }
    if context.diagnostics {
        let mut grouped: BTreeMap<(DiagnosticCode, &str), Vec<_>> = BTreeMap::new();
        for d in context.document.diagnostics() {
            grouped.entry((d.code(), d.message())).or_default().push(d);
        }
        if !grouped.is_empty() {
            writeln!(
                out,
                "<details class=\"inspection-diagnostics\" id=\"inspection-diagnostics\"><summary>{}</summary>",
                text(lang, "Reasons and example files", "理由とファイルの例")
            )?;
            for ((code, message), records) in grouped {
                let files: BTreeSet<_> = records.iter().filter_map(|d| d.file()).collect();
                writeln!(
                    out,
                    "<div class=\"inspection-reason\"><p><strong>{}</strong> — {}{}</p><ul>",
                    h(&reason_title(code, message, lang)),
                    records.len(),
                    text(lang, " records", "件")
                )?;
                writeln!(
                    out,
                    "<li>{}</li><li>{}: {} / {}: {}</li>",
                    h(&detail(message, lang)),
                    text(lang, "Diagnostic records", "診断記録数"),
                    records.len(),
                    text(lang, "Files", "ファイル数"),
                    files.len()
                )?;
                for file in files.iter().take(3) {
                    writeln!(out, "<li><code>{}</code></li>", h(file))?;
                }
                if files.len() > 3 {
                    writeln!(
                        out,
                        "<li>{}{}{}</li>",
                        text(lang, "Plus ", "ほか"),
                        files.len() - 3,
                        text(lang, " other files", "件")
                    )?;
                }
                writeln!(out, "</ul></div>")?;
            }
            writeln!(out,"<p>{}</p></details>",text(lang,"Only up to three example paths per reason are shown. Full diagnostic records remain in the optional diagnostics JSON.","理由ごとに最大3件のファイル例を示します。全件の記録は診断JSONで確認できます。"))?;
        }
    }
    writeln!(out, "</div></section>")?;
    Ok(out)
}
pub(crate) fn markdown(context: &HumanContext<'_>, lang: ReportLanguage) -> Result<String> {
    let mut out = String::new();
    let escape = |value: &str| japanese::md(&value.replace('&', "&amp;")).replace('\r', " ");
    for section in sections(context, lang)? {
        writeln!(
            out,
            "\n## {}\n\n{}\n\n|{}|{}|\n|---|---|",
            escape(&section.heading),
            escape(&section.intro),
            text(lang, "Item", "項目"),
            text(lang, "Value", "内容")
        )?;
        for (label, value) in section.rows {
            writeln!(out, "|{}|{}|", escape(&label), escape(&value))?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod partial_diagnostic_tests {
    use super::*;
    #[test]
    fn unknown_and_legacy_diagnostics_keep_their_fallback() {
        let unknown = "An unrecognized diagnostic remains unchanged.";
        assert_eq!(detail(unknown, ReportLanguage::Ja), unknown);
        let unknown_cause = "Source inspection incomplete. Future reason remains unknown.";
        assert!(
            detail(unknown_cause, ReportLanguage::Ja).contains("Future reason remains unknown.")
        );
        assert!(detail(
            "Source syntax could not be fully interpreted.",
            ReportLanguage::Ja
        )
        .contains("ソースの構文またはルール"));
    }
}
