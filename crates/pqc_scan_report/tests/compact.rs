use chrono::Utc;
use pqc_scan_core::{Evidence, Finding, Location, RecommendedAction, ScanResult, ScanSummary};
use pqc_scan_report::{write_reports_with_language, ReportFormat, ReportLanguage};
use pqc_scan_rules::{Risk, Severity};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

fn result(count: usize) -> ScanResult {
    let findings: Vec<_> = (0..count)
        .map(|i| Finding {
            finding_id: format!("occurrence-{i}"),
            rule_id: "JWT_RS256".into(),
            category: "JWT".into(),
            risk: Risk::QuantumVulnerable,
            severity: Severity::High,
            confidence: 0.8,
            description: "RSA JWT signature".into(),
            migration_hint: "Verify issuer and verifier compatibility".into(),
            location: Location {
                file: if i % 2 == 0 { "app.java" } else { "app.py" }.into(),
                line: i,
                column: 1,
            },
            evidence: Evidence {
                r#type: "regex_match".into(),
                r#match: "RS256".into(),
                snippet_preview: "RS256".into(),
                metadata: Default::default(),
            },
            source_snippet: None,
            recommended_actions: vec![
                RecommendedAction {
                    action_id: "plan.hybrid-migration".into(),
                    title: "Shared planning".into(),
                    priority: "planned".into(),
                    rationale: "shared-rationale".into(),
                    steps: vec!["shared-step".into()],
                    references: vec![],
                    code_examples: vec![],
                },
                RecommendedAction {
                    action_id: "same-id-different-payload".into(),
                    title: if i % 2 == 0 {
                        "Java only"
                    } else {
                        "Python only"
                    }
                    .into(),
                    priority: "near-term".into(),
                    rationale: "local".into(),
                    steps: vec![format!("local-step-{i}")],
                    references: vec![],
                    code_examples: vec![],
                },
            ],
        })
        .collect();
    ScanResult {
        generated_at: Utc::now(),
        findings,
        cbom: vec![],
        dependency_sbom: vec![],
        summary: ScanSummary {
            total_findings: count,
            by_severity: [("high".into(), count)].into(),
            by_risk: [("quantum-vulnerable".into(), count)].into(),
            scanned_files: 2,
            skipped_files: 0,
        },
    }
}

#[test]
fn literal_tls_references_require_configuration_confirmation_before_remediation() {
    let root = std::env::temp_dir().join(format!("pqc-tls-reference-{}", std::process::id()));
    let mut scan = result(4);
    for (finding, rule) in scan.findings.iter_mut().zip([
        "TLS_VERSION_1_0",
        "TLS_VERSION_1_1",
        "NGINX_SSL_PROTOCOLS_LEGACY",
        "TLS_VERSION_1_0",
    ]) {
        finding.rule_id = rule.into();
        finding.migration_hint = "Disable enabled legacy protocols".into();
    }
    for index in [0, 1, 3] {
        scan.findings[index].description = format!(
            "TLS 1.{} name referenced; effective configuration and runtime use are not established.",
            usize::from(index == 1)
        );
        scan.findings[index].migration_hint = "Prefer TLS 1.3; restrict to TLS 1.3 when all peers support it. Retain securely configured TLS 1.2 only for a documented interoperability need. Disable TLS 1.0 and 1.1.".into();
    }
    scan.findings[3]
        .evidence
        .metadata
        .insert("reference_kind".into(), "display_text".into());
    for (name, language, check, commentary) in [
        (
            "en",
            ReportLanguage::En,
            "Check whether this reference enables a legacy protocol in the effective configuration. If enabled:",
            "This text alone does not establish cryptographic use.",
        ),
        (
            "ja",
            ReportLanguage::Ja,
            "この記述が実際の設定で旧TLSを有効にするものか確認してください。有効な場合：",
            "この文言だけでは暗号処理での利用は確認できません。",
        ),
    ] {
        let output = root.join(name);
        write_reports_with_language(&scan, &output, ReportFormat::All, language).unwrap();
        let html = fs::read_to_string(output.join("report.html")).unwrap();
        for index in 0..4 {
            let overview = html
                .split(&format!("data-finding-id=\"occurrence-{index}\""))
                .nth(1)
                .unwrap()
                .split("data-occ-panel=\"overview\"")
                .nth(1)
                .unwrap()
                .split("</section>")
                .next()
                .unwrap();
            assert_eq!(overview.contains(check), index < 2, "index {index}: {overview}");
            if index == 3 {
                assert!(overview.contains(commentary));
                assert!(!overview.contains("Disable enabled legacy protocols"));
            } else if index == 2 {
                assert!(overview.contains("Java only"));
            } else {
                assert!(overview.contains("TLS 1.3"));
            }
        }
        let machine: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("report.json")).unwrap()).unwrap();
        let expected: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&scan.findings).unwrap()).unwrap();
        assert_eq!(machine["findings"], expected);
        assert!(fs::read_to_string(output.join("report.md")).unwrap().contains(check));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn overlapping_non_equivalent_records_are_explained_without_merging_machine_evidence() {
    let root = std::env::temp_dir().join(format!("pqc-overlap-{}", std::process::id()));
    let mut raw = result(2);
    raw.findings[1].location = raw.findings[0].location.clone();
    raw.findings[0].location.line = 1;
    raw.findings[1].location.line = 1;
    raw.findings[1].rule_id = "OTHER_REFERENCE".into();
    raw.findings[1].description = "Distinct source evidence".into();
    raw.findings[1].risk = Risk::QuantumUncertain;
    for (name, language, phrase) in [
        ("ja", ReportLanguage::Ja, "この位置の検出記録"),
        (
            "en",
            ReportLanguage::En,
            "Detection records at this location",
        ),
    ] {
        write_reports_with_language(&raw, &root.join(name), ReportFormat::All, language).unwrap();
        let html = fs::read_to_string(root.join(name).join("report.html")).unwrap();
        let md = fs::read_to_string(root.join(name).join("report.md")).unwrap();
        assert!(html.contains(phrase));
        assert!(md.contains(phrase));
        assert!(html.contains("Distinct source evidence"));
        let machine: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join(name).join("report.json")).unwrap())
                .unwrap();
        assert_eq!(machine["findings"].as_array().unwrap().len(), 2);
        assert_eq!(machine["findings"][1]["risk"], "quantum-uncertain");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn compact_reports_keep_all_locations_and_only_share_identical_actions() {
    let root = std::env::temp_dir().join(format!(
        "pqc-compact-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    for (name, lang) in [("en", ReportLanguage::En), ("ja", ReportLanguage::Ja)] {
        write_reports_with_language(&result(25), &root.join(name), ReportFormat::All, lang)
            .unwrap();
        let html = fs::read_to_string(root.join(name).join("report.html")).unwrap();
        assert!(html.contains("data-report-controls"));
        assert!(html.contains("data-occurrence-list"));
        let heading = html
            .split("class=\"rule-title\"")
            .nth(1)
            .unwrap()
            .split("</summary>")
            .next()
            .unwrap();
        assert!(
            !heading.contains("JWT_RS256"),
            "rule IDs must not appear in result headings"
        );
        let matched = html.split("class=\"matched-rules\"").nth(1).unwrap();
        let section = matched
            .split("<section id=\"scan-match-occurrence-")
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap();
        let (anchor, section) = section.split_once('>').unwrap();
        assert!(anchor.contains("tabindex=\"-1\""));
        assert!(section.starts_with("<h4>"));
        assert!(!section.split("</h4>").next().unwrap().contains("JWT_RS256"));
        assert!(
            section.contains("<p><code>JWT_RS256</code>"),
            "matched rule detail retains its ID"
        );
        assert!(html.contains("data-page-size=\"20\""));
        assert_eq!(
            html.split("<template")
                .next()
                .unwrap()
                .matches("data-finding-id=")
                .count(),
            25
        );
        assert!(html.contains("data-match-count hidden title="));
        assert!(html.contains(">25 / 25</span>"));
        assert_eq!(
            html.split("<template")
                .next()
                .unwrap()
                .matches("shared-rationale")
                .count(),
            0
        );
        for i in 0..25 {
            assert!(html.contains(&format!("local-step-{i}")));
        }
        let md = fs::read_to_string(root.join(name).join("report.md")).unwrap();
        assert!(md.contains("#finding-0"));
        assert_eq!(md.matches("shared-rationale").count(), 1);
        for i in 0..25 {
            assert!(md.contains(&format!("local-step-{i}")));
        }
    }
    let many = result(1000);
    write_reports_with_language(
        &many,
        &root.join("many"),
        ReportFormat::Html,
        ReportLanguage::En,
    )
    .unwrap();
    let html = fs::read_to_string(root.join("many/report.html")).unwrap();
    assert_eq!(
        html.split("<template")
            .next()
            .unwrap()
            .matches("data-finding-id=")
            .count(),
        1000
    );
    assert!(html.contains("occurrence-999"));
    let mut tls = result(1);
    tls.findings[0].rule_id = "ENVOY_TLS_MIN_VERSION_LEGACY".into();
    tls.findings[0].migration_hint = "Use TLS 1.2 or later".into();
    tls.findings[0].recommended_actions[0].action_id = "tls.signature-readiness-note".into();
    tls.findings[0].recommended_actions[0].title = "Signature readiness note".into();
    for (name, lang, expected) in [
        ("tls-en", ReportLanguage::En, "Signature readiness note"),
        ("tls-ja", ReportLanguage::Ja, "Signature readiness note"),
    ] {
        write_reports_with_language(&tls, &root.join(name), ReportFormat::All, lang).unwrap();
        for filename in ["report.html", "report.md"] {
            let report = fs::read_to_string(root.join(name).join(filename)).unwrap();
            assert!(report.contains(expected));
            assert!(report.contains("Use TLS 1.2 or later"));
            assert!(!report.contains("Prefer TLS 1.3"));
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn dashboard_keeps_exact_counts_escaped_filters_and_machine_outputs() {
    let root = std::env::temp_dir().join(format!(
        "pqc-dashboard-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut scan = result(5);
    for (finding, severity) in scan.findings.iter_mut().zip([
        Severity::Critical,
        Severity::High,
        Severity::Medium,
        Severity::Low,
        Severity::Info,
    ]) {
        finding.severity = severity;
    }
    scan.findings[4].risk = Risk::QuantumSafe;
    scan.findings[4].rule_id = "PQC_STANDARD_REFERENCE".into();
    scan.findings[0].location.file = "src/<name>\"&.py".into();
    // The chart must describe actual records, even if a library caller supplies
    // stale summary counters. Rendering must not rewrite the machine report.
    scan.summary.by_severity.clear();
    scan.findings[0].description = format!(
        "{} <full explanation>",
        "Long finding description ".repeat(8)
    );
    for (name, lang) in [("en", ReportLanguage::En), ("ja", ReportLanguage::Ja)] {
        write_reports_with_language(&scan, &root.join(name), ReportFormat::All, lang).unwrap();
        let html = fs::read_to_string(root.join(name).join("report.html")).unwrap();
        assert_eq!(
            html.split("<template")
                .next()
                .unwrap()
                .matches("data-finding-id=")
                .count(),
            5
        );
        assert_eq!(
            html.split("<template")
                .next()
                .unwrap()
                .matches("style=\"width:20.0000%\"")
                .count(),
            5
        );
        assert!(html.contains("data-file=\"src/&lt;name&gt;&quot;&amp;.py\""));
        assert!(html.contains("<option value=\"src/&lt;name&gt;&quot;&amp;.py\">"));
        assert!(html.contains("data-rule-filter"));
        if lang == ReportLanguage::En {
            assert!(html.contains(&format!(
                "<p class=\"finding-description\">{} &lt;full explanation&gt;</p>",
                "Long finding description ".repeat(8)
            )));
        }
        assert!(html.contains("data-file-filter"));
        assert!(html.contains("href=\"#findings\""));
        assert!(html.contains("aria-atomic=\"true\""));
        assert!(html.contains("data-report-controls hidden"));
        assert!(!html.contains("<script src="));
        let json: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(root.join(name).join("report.json")).unwrap())
                .unwrap();
        let expected: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&scan).unwrap()).unwrap();
        assert_eq!(json, expected);
    }
    for file in [
        "report.json",
        "report.sarif",
        "cbom.json",
        "dependency-sbom.json",
    ] {
        assert_eq!(
            fs::read(root.join("en").join(file)).unwrap(),
            fs::read(root.join("ja").join(file)).unwrap()
        );
    }
    write_reports_with_language(
        &result(0),
        &root.join("empty"),
        ReportFormat::Html,
        ReportLanguage::En,
    )
    .unwrap();
    let empty = fs::read_to_string(root.join("empty/report.html")).unwrap();
    assert!(empty.contains("No findings in the scanned files."));
    assert!(!empty.contains("width:NaN"));
    assert!(!empty.contains("width:inf"));
    assert_eq!(empty.matches("data-finding-id=").count(), 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn bilingual_report_and_companion_explain_rules_without_changing_machine_data() {
    let root = std::env::temp_dir().join(format!(
        "pqc-presentation-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut scan = result(1);
    scan.findings[0].rule_id = "CUSTOM_<rule>\"".into();
    scan.findings[0].description = "Explanation <untrusted> & detail".into();
    let paths =
        write_reports_with_language(&scan, &root, ReportFormat::All, ReportLanguage::Ja).unwrap();
    assert_eq!(paths.len(), 7);
    let html = fs::read_to_string(root.join("report.html")).unwrap();
    let guide = fs::read_to_string(root.join("report.rules.html")).unwrap();
    let (active, alternate) = html
        .split_once("<template data-report-translation")
        .unwrap();
    assert!(active.contains("data-report-view lang=\"ja\""));
    assert!(alternate.contains("data-report-view lang=\"en\""));
    assert_eq!(active.matches("data-finding-id=").count(), 1);
    assert_eq!(alternate.matches("data-finding-id=").count(), 1);
    for disclosure in html.split("<details").skip(1) {
        assert!(disclosure.split('>').next().unwrap().contains("id=\""));
    }
    assert!(html.contains("data-language"));
    assert!(html.contains("data-theme-select"));
    assert!(html.contains("datetime=\""));
    assert!(html.contains("2026-"));
    assert!(html.contains("report.rules.html?lang=ja#rule-0"));
    assert!(!html.contains("コードや設定の手掛かりをまとめた調査結果です。"));
    assert!(!html.contains("<untrusted>"));
    assert!(guide.contains("Explanation &lt;untrusted&gt; &amp; detail"));
    assert!(guide.contains("CUSTOM_&lt;rule&gt;&quot;"));
    assert!(guide.contains("report.html?lang=en#rule-0"));
    assert!(guide.contains("data-report-translation"));
    assert!(!guide.contains("<script src="));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tree_uses_all_occurrences_escapes_paths_and_preserves_custom_certificate_copy() {
    let root = std::env::temp_dir().join(format!(
        "pqc-tree-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut scan = result(3);
    scan.findings[0].location.file = "src/a.py".into();
    scan.findings[1].location.file = "src/a.py".into();
    scan.findings[2].location.file = "tests/<example>&.pem".into();
    scan.findings[2].rule_id = "CERT_EXPIRY_2026_OR_BEFORE".into();
    scan.findings[2].description = "Original fixed-cutoff machine description".into();
    scan.findings[2].migration_hint = "Original machine hint".into();
    write_reports_with_language(&scan, &root, ReportFormat::All, ReportLanguage::Ja).unwrap();
    let html = fs::read_to_string(root.join("report.html")).unwrap();
    let active = html.split("<template").next().unwrap();
    assert!(active.contains("src/a.py、全検出2件"));
    assert!(active.contains("data-tree-file=\"tests/&lt;example&gt;&amp;.pem\""));
    assert!(!active.contains("data-toggle-filters"));
    assert!(active.contains("<details id=\"report-filters\""));
    assert!(!active.contains("data-toggle-tree"));
    assert!(active.contains("<details id=\"report-file-tree\""));
    assert!(!html.contains("従来の固定基準"));
    assert!(html.contains("Original fixed-cutoff machine description"));
    assert!(html.contains("Original machine hint"));
    assert!(!html.contains("解析した証明書の有効期限が2026年以前です。"));
    let machine: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("report.json")).unwrap()).unwrap();
    assert_eq!(
        machine["findings"][2]["description"],
        "Original fixed-cutoff machine description"
    );
    assert_eq!(
        machine["findings"][2]["migration_hint"],
        "Original machine hint"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn deep_tree_hover_paths_are_complete_and_escape_attribute_text() {
    let root = std::env::temp_dir().join(format!(
        "pqc-deep-hover-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut scan = result(1);
    scan.findings[0].location.file="test-framework/oauth/src/main/java/org/keycloak/testframework/oauth/<unsafe>\"&/OAuthIdentityProvider.java".into();
    write_reports_with_language(&scan, &root, ReportFormat::All, ReportLanguage::Ja).unwrap();
    let html = fs::read_to_string(root.join("report.html")).unwrap();
    assert!(html.contains("<summary title=\"test-framework/oauth/src/main/java/org/keycloak/testframework/oauth/&lt;unsafe&gt;&quot;&amp;\">"));
    assert!(html.contains("title=\"test-framework/oauth/src/main/java/org/keycloak/testframework/oauth/&lt;unsafe&gt;&quot;&amp;/OAuthIdentityProvider.java\""));
    assert!(html.contains("data-tree-file=\"test-framework/oauth/src/main/java/org/keycloak/testframework/oauth/&lt;unsafe&gt;&quot;&amp;/OAuthIdentityProvider.java\""));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn coincident_records_preserve_source_available_and_unavailable_states() {
    let root = std::env::temp_dir().join(format!("pqc-source-state-{}", std::process::id()));
    let mut raw = result(2);
    raw.findings[0].location.line = 1;
    raw.findings[1] = raw.findings[0].clone();
    raw.findings[1].finding_id = "different-source-state".into();
    raw.findings[1].source_snippet=Some(serde_json::from_value(serde_json::json!({"start_line":1,"end_line":1,"lines":[{"line":1,"text":"PUBLIC_SOURCE_CONTEXT","highlighted":true}]})).unwrap());
    let mut different = raw.findings[1].clone();
    different.finding_id = "different-source-content".into();
    different.source_snippet.as_mut().unwrap().lines[0].text = "DIFFERENT_PUBLIC_CONTEXT".into();
    raw.findings.push(different);
    write_reports_with_language(&raw, &root, ReportFormat::All, ReportLanguage::En).unwrap();
    let html = fs::read_to_string(root.join("report.html")).unwrap();
    let active = html
        .split("<template data-report-translation")
        .next()
        .unwrap();
    assert_eq!(active.matches("class=\"occurrence\"").count(), 3);
    assert!(active.contains("Source context unavailable"));
    assert!(active.contains("PUBLIC_SOURCE_CONTEXT"));
    assert!(active.contains("DIFFERENT_PUBLIC_CONTEXT"));
    let md = fs::read_to_string(root.join("report.md")).unwrap();
    assert!(md.contains("Source unavailable"));
    assert!(md.contains("PUBLIC_SOURCE_CONTEXT"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn generic_plans_are_not_displayed_but_legacy_targets_and_local_checks_survive() {
    let root = std::env::temp_dir().join(format!("pqc-plan-followup-{}", std::process::id()));
    let mut raw = result(3);
    for f in &mut raw.findings {
        f.recommended_actions[0].action_id = "plan.hybrid-migration".into();
        f.recommended_actions[0].title = "Scope-specific plan".into();
    }
    raw.findings[1].rule_id = "OTHER".into();
    raw.findings[2].rule_id = "OTHER".into();
    raw.findings[2].recommended_actions[0].priority = "immediate".into();
    write_reports_with_language(&raw, &root, ReportFormat::Html, ReportLanguage::En).unwrap();
    let html = fs::read_to_string(root.join("report.html")).unwrap();
    let active = html
        .split("<template data-report-translation")
        .next()
        .unwrap();
    assert!(!active.contains("<h3>Scope-specific plan</h3>"));
    assert!(!active.contains("class=\"plan-navigation\""));
    assert!(!active.contains("class=\"migration-plan\""));
    assert!(!active.contains("Project migration planning"));
    assert!(active.contains("id=\"finding-2-action-0\" data-anchor-alias=\"finding-2-technical\""));
    for location in active.split("class=\"occurrence\"").skip(1) {
        let card = location.split("</details>\n</div>").next().unwrap();
        let guidance = card
            .split("data-occ-panel=\"guidance\"")
            .nth(1)
            .unwrap()
            .split("data-occ-panel=\"technical\"")
            .next()
            .unwrap();
        assert!(!guidance.contains("Scope-specific plan"));
        assert!(!guidance.contains("Shared checks and planning"));
    }
    assert!(active.contains("id=\"shared-group-0\""));
    assert!(active.contains("id=\"plan-binding-0\" data-anchor-alias=\"finding-"));
    assert!(
        active.contains("local-step-0")
            && active.contains("local-step-1")
            && active.contains("local-step-2")
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn shared_source_specific_code_free_check_stays_at_each_location() {
    let root = std::env::temp_dir().join(format!("pqc-local-followup-{}", std::process::id()));
    let mut raw = result(2);
    for f in &mut raw.findings {
        f.recommended_actions[0].action_id = "tls.signature-readiness-note".into();
        f.recommended_actions[0].title = "Check this endpoint signature policy".into();
        f.recommended_actions[0].steps = vec!["Inspect the endpoint certificate algorithm".into()];
    }
    write_reports_with_language(&raw, &root, ReportFormat::Html, ReportLanguage::En).unwrap();
    let html = fs::read_to_string(root.join("report.html")).unwrap();
    let active = html
        .split("<template data-report-translation")
        .next()
        .unwrap();
    assert!(!active.contains("class=\"plan-item\""));
    assert!(!active.contains("class=\"plan-navigation\""));
    let rule_intro = active
        .split("class=\"rule-body\"")
        .nth(1)
        .unwrap()
        .split("class=\"occurrence\"")
        .next()
        .unwrap();
    assert!(
        !rule_intro.contains("Verify issuer and verifier compatibility"),
        "a group header must not repeat the occurrence check"
    );

    for index in 0..2 {
        let panel = active
            .split(&format!("id=\"finding-{index}-guidance\""))
            .nth(1)
            .unwrap()
            .split("data-occ-panel=\"technical\"")
            .next()
            .unwrap();
        assert!(panel.contains("Check this endpoint signature policy"));
        assert!(panel.contains("Inspect the endpoint certificate algorithm"));
    }
    assert!(active.contains("id=\"shared-group-0\" data-anchor-alias=\"finding-0-action-0\""));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn all_generic_locations_keep_explicit_no_reference_state_and_specific_hint() {
    let root =
        std::env::temp_dir().join(format!("pqc-no-reference-followup-{}", std::process::id()));
    let mut raw = result(2);
    for finding in &mut raw.findings {
        finding.recommended_actions.truncate(1);
    }
    for (language, phrase) in [
        (
            ReportLanguage::En,
            "No applicable reference example is available for this location.",
        ),
        (
            ReportLanguage::Ja,
            "この箇所に適用できる参考コードはありません。",
        ),
    ] {
        write_reports_with_language(&raw, &root, ReportFormat::Html, language).unwrap();
        let html = fs::read_to_string(root.join("report.html")).unwrap();
        let active = html
            .split("<template data-report-translation")
            .next()
            .unwrap();
        let mut cards = 0;
        for card in active.split("class=\"occurrence\"").skip(1) {
            let guidance = card
                .split("data-occ-panel=\"guidance\"")
                .nth(1)
                .unwrap()
                .split("data-occ-panel=\"technical\"")
                .next()
                .unwrap();
            assert!(guidance.contains("class=\"location-check\""));
            assert!(guidance.contains("Verify issuer and verifier compatibility"));
            assert_eq!(guidance.matches(phrase).count(), 1);
            assert!(!guidance.contains("shared-step"));
            cards += 1;
        }
        assert_eq!(cards, 2);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn evidence_digest_is_absent_from_summary_and_overview_in_both_locales() {
    let root = std::env::temp_dir().join(format!("pqc-no-digest-{}", std::process::id()));
    let mut raw = result(1);
    raw.findings[0].evidence.r#match = "ONLY_DIGEST_VALUE".into();
    for language in [ReportLanguage::En, ReportLanguage::Ja] {
        write_reports_with_language(&raw, &root, ReportFormat::Html, language).unwrap();
        let html = fs::read_to_string(root.join("report.html")).unwrap();
        let active = html
            .split("<template data-report-translation")
            .next()
            .unwrap();
        let header = active
            .split("class=\"rule-card\"")
            .nth(1)
            .unwrap()
            .split("</summary>")
            .next()
            .unwrap();
        assert!(header.find("rule-header-link").unwrap() < header.find("class=\"sev ").unwrap());
        assert_eq!(active.matches("data-rule-help=\"0\"").count(), 1);
        let card = active.split("class=\"occurrence\"").nth(1).unwrap();
        let summary = card
            .split("<summary>")
            .nth(1)
            .unwrap()
            .split("</summary>")
            .next()
            .unwrap();
        let overview = card
            .split("data-occ-panel=\"overview\"")
            .nth(1)
            .unwrap()
            .split("data-occ-panel=\"guidance\"")
            .next()
            .unwrap();
        assert!(!summary.contains("ONLY_DIGEST_VALUE") && !summary.contains("occ-match"));
        assert!(!overview.contains("ONLY_DIGEST_VALUE"));
        assert!(!overview.contains("検出した記述") && !overview.contains("Evidence"));
        assert!(!overview.contains("判断の目安") && !overview.contains("Risk:"));
        let technical = card.split("data-occ-panel=\"technical\"").nth(1).unwrap();
        assert!(technical.contains(if language == ReportLanguage::Ja {
            "判断の目安: 量子計算によるリスクあり"
        } else {
            "Risk: quantum-vulnerable"
        }));
        assert!(active.contains("data-risk=\"quantum-vulnerable\""));
        assert!(
            overview.contains("source")
                || overview.contains("Source")
                || overview.contains("コード")
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn dialog_explanations_omit_followup_but_standalone_navigation_survives() {
    let root = std::env::temp_dir().join(format!("pqc-dialog-copy-{}", std::process::id()));
    for language in [ReportLanguage::En, ReportLanguage::Ja] {
        write_reports_with_language(&result(1), &root, ReportFormat::Html, language).unwrap();
        let page = fs::read_to_string(root.join("report.html")).unwrap();
        let active = page
            .split("<template data-report-translation")
            .next()
            .unwrap();
        let embedded = active
            .split("<template data-rule-explanations>")
            .nth(1)
            .unwrap();
        let standalone = fs::read_to_string(root.join("report.rules.html")).unwrap();
        for text in [
            "Example follow-up",
            "確認事項の例",
            "View locations and evidence",
            "検出箇所と根拠を見る",
        ] {
            assert!(!embedded.contains(text));
        }
        assert!(embedded.contains("class=\"rule-explanation\""));
        assert!(embedded.contains(if language == ReportLanguage::En {
            "Observed risks"
        } else {
            "今回のリスク"
        }));
        assert!(standalone.contains(if language == ReportLanguage::En {
            "View locations and evidence"
        } else {
            "検出箇所と根拠を見る"
        }));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn plan_aliases_use_each_location_even_when_actions_are_reordered() {
    let root = std::env::temp_dir().join(format!("pqc-compact-aliases-{}", std::process::id()));
    let mut raw = result(2);
    raw.findings[1].recommended_actions.reverse();
    write_reports_with_language(&raw, &root, ReportFormat::Html, ReportLanguage::Ja).unwrap();
    let html = fs::read_to_string(root.join("report.html")).unwrap();
    let guide = fs::read_to_string(root.join("report.rules.html")).unwrap();
    for (_, active, _) in localized(&html, &guide) {
        for (index, action) in [(0, 0), (1, 1)] {
            let expected = format!("id=\"finding-{index}-action-{action}\" data-anchor-alias=\"finding-{index}-technical\"");
            assert_eq!(active.matches(&expected).count(), 1, "{expected}");
            assert_eq!(
                active
                    .matches(&format!("id=\"finding-{index}-technical\""))
                    .count(),
                1
            );
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn both_languages_keep_first_group_and_all_originals() {
    let root = std::env::temp_dir().join(format!("pqc-guide-first-{}", std::process::id()));
    let mut scan = result(3);
    for (i, f) in scan.findings.iter_mut().enumerate() {
        f.rule_id = if i == 0 { "CUSTOM_A" } else { "CUSTOM_Z" }.into();
        f.location.file = "example.java".into();
        f.location.line = if i < 2 { 1 } else { 2 };
        f.recommended_actions.clear();
    }
    write_reports_with_language(&scan, &root, ReportFormat::Html, ReportLanguage::Ja).unwrap();
    let page = fs::read_to_string(root.join("report.html")).unwrap();
    let guide = fs::read_to_string(root.join("report.rules.html")).unwrap();
    for (lang, view, rules) in localized(&page, &guide) {
        assert_eq!(view.matches("class=\"occurrence\"").count(), 2);
        for i in 0..3 {
            assert_eq!(
                view.matches(&format!("id=\"scan-match-occurrence-{i}\""))
                    .count(),
                1
            );
        }
        let z = rules
            .split_once("<code>CUSTOM_Z</code>")
            .unwrap()
            .1
            .split("</section>")
            .next()
            .unwrap();
        assert!(
            z.contains(&format!("href=\"report.html?lang={lang}#rule-0\"")),
            "{lang}"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

fn localized<'a>(page: &'a str, guide: &'a str) -> [(&'static str, &'a str, &'a str); 2] {
    let (ja, en) = page
        .split_once("<template data-report-translation")
        .unwrap();
    let (ja_guide, en_guide) = guide
        .split_once("<template data-report-translation")
        .unwrap();
    [("ja", ja, ja_guide), ("en", en, en_guide)]
}
