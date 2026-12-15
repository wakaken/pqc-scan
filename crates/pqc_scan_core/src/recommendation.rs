use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value as JsonValue;

#[cfg(test)]
use crate::model::RecommendedAction;
use crate::model::{DependencySbomEntry, Finding};
pub mod context;
pub mod guidance;
pub(crate) mod knowledge;
pub mod project;

#[derive(Debug, Clone, Default)]
pub struct RuntimeProfile {
    pub java_version: Option<String>,
    pub node_version: Option<String>,
    pub go_version: Option<String>,
    pub python_version: Option<String>,
    pub rust_version: Option<String>,
    pub ruby_version: Option<String>,
    pub middleware_targets: BTreeSet<String>,
    dependency_signals: BTreeSet<String>,
    dependency_references: BTreeSet<(String, String)>,
}

impl RuntimeProfile {
    pub fn from_repository(
        root: &Path,
        files: &[PathBuf],
        dependency_sbom: &[DependencySbomEntry],
    ) -> Self {
        Self::from_repository_limited(root, files, dependency_sbom, usize::MAX)
    }

    pub(crate) fn from_repository_limited(
        root: &Path,
        files: &[PathBuf],
        dependency_sbom: &[DependencySbomEntry],
        max_bytes: usize,
    ) -> Self {
        Self::from_repository_with_knowledge_limited(
            root,
            files,
            dependency_sbom,
            max_bytes,
            pqc_scan_knowledge::bundled(),
        )
    }

    pub(crate) fn from_repository_with_knowledge_limited(
        root: &Path,
        files: &[PathBuf],
        dependency_sbom: &[DependencySbomEntry],
        max_bytes: usize,
        kb: &pqc_scan_knowledge::KnowledgeSnapshot,
    ) -> Self {
        let mut profile = Self::default();
        let flags = kb.advice_flags(&kb.manifest().reference_date);

        for path in files {
            let file_name = path
                .file_name()
                .and_then(|v| v.to_str())
                .unwrap_or_default();
            let rel = path
                .strip_prefix(root)
                .unwrap_or(path)
                .to_string_lossy()
                .to_ascii_lowercase();

            for record in &flags {
                let pqc_scan_knowledge::Body::Detection { values, .. } = &record.body else {
                    continue;
                };
                if values["field"] == "finding.location" && knowledge::matches_flag(values, &rel) {
                    if let Some(target) = values["fact"].strip_prefix("reference.middleware.") {
                        profile.middleware_targets.insert(target.to_owned());
                    }
                }
            }

            match file_name {
                "pom.xml" if profile.java_version.is_none() => {
                    if let Some(text) = read_text_limited(root, path, max_bytes.min(256 * 1024)) {
                        profile.java_version = parse_java_version_from_pom(&text);
                    }
                }
                "build.gradle" | "build.gradle.kts" if profile.java_version.is_none() => {
                    if let Some(text) = read_text_limited(root, path, max_bytes.min(256 * 1024)) {
                        profile.java_version = parse_java_version_from_gradle(&text);
                    }
                }
                "package.json" if profile.node_version.is_none() => {
                    if let Some(text) = read_text_limited(root, path, max_bytes.min(512 * 1024)) {
                        profile.node_version = parse_node_version_from_package_json(&text);
                    }
                }
                "go.mod" if profile.go_version.is_none() => {
                    if let Some(text) = read_text_limited(root, path, max_bytes.min(128 * 1024)) {
                        profile.go_version = parse_go_version_from_go_mod(&text);
                    }
                }
                "Cargo.toml" if profile.rust_version.is_none() => {
                    if let Some(text) = read_text_limited(root, path, max_bytes.min(256 * 1024)) {
                        profile.rust_version = parse_rust_version_from_cargo_toml(&text);
                    }
                }
                "Gemfile" if profile.ruby_version.is_none() => {
                    if let Some(text) = read_text_limited(root, path, max_bytes.min(128 * 1024)) {
                        profile.ruby_version = parse_ruby_version_from_gemfile(&text);
                    }
                }
                ".ruby-version" if profile.ruby_version.is_none() => {
                    if let Some(text) = read_text_limited(root, path, max_bytes.min(16 * 1024)) {
                        profile.ruby_version = parse_ruby_version_file(&text);
                    }
                }
                "pyproject.toml" if profile.python_version.is_none() => {
                    if let Some(text) = read_text_limited(root, path, max_bytes.min(256 * 1024)) {
                        profile.python_version = parse_python_version_from_pyproject(&text);
                    }
                }
                "runtime.txt" if profile.python_version.is_none() => {
                    if let Some(text) = read_text_limited(root, path, max_bytes.min(32 * 1024)) {
                        profile.python_version = parse_python_version_from_runtime_txt(&text);
                    }
                }
                _ => {}
            }
        }

        index_dependencies(dependency_sbom, &mut profile, flags);

        profile
    }

    pub fn has_dependency_signal(&self, token: &str) -> bool {
        self.dependency_signals
            .contains(&token.to_ascii_lowercase())
    }
}

fn index_dependencies(
    dependency_sbom: &[DependencySbomEntry],
    profile: &mut RuntimeProfile,
    flags: Vec<&pqc_scan_knowledge::Record>,
) {
    for dep in dependency_sbom {
        let name = dep.name.to_ascii_lowercase();
        profile
            .dependency_references
            .insert((dep.ecosystem.clone(), name.clone()));
        profile.dependency_signals.insert(name.clone());
        if dep.purl.starts_with("pkg:") {
            profile
                .dependency_signals
                .insert(dep.purl.to_ascii_lowercase());
        }
        for record in &flags {
            let pqc_scan_knowledge::Body::Detection { values, .. } = &record.body else {
                continue;
            };
            if values["field"] == "profile.dependency_name"
                && values.get("exclude_ecosystem") != Some(&dep.ecosystem)
                && knowledge::matches_flag(values, &name)
            {
                if let Some(signal) = values["fact"].strip_prefix("reference.dependency.") {
                    profile.dependency_signals.insert(signal.replace('_', "-"));
                }
            }
        }
    }
}

/// Annotate with the fixed bundled snapshot; only admitted advice is applied.
pub fn annotate_findings(findings: &mut [Finding], profile: &RuntimeProfile) {
    knowledge::annotate(
        findings,
        profile,
        pqc_scan_knowledge::bundled(),
        &mut BTreeSet::new(),
        &std::collections::BTreeMap::new(),
    );
}

#[cfg(test)]
fn recommend_for_finding(finding: &Finding, profile: &RuntimeProfile) -> Vec<RecommendedAction> {
    let mut findings = vec![finding.clone()];
    annotate_findings(&mut findings, profile);
    findings.remove(0).recommended_actions
}

struct LanguageNames {
    canonical: &'static str,
    aliases: &'static [&'static str],
    extensions: &'static [&'static str],
}
const LANGUAGE_NAMES: &[LanguageNames] = &[
    LanguageNames {
        canonical: "java",
        aliases: &["java"],
        extensions: &["java"],
    },
    LanguageNames {
        canonical: "javascript",
        aliases: &["javascript", "js"],
        extensions: &["js", "mjs", "cjs", "jsx"],
    },
    LanguageNames {
        canonical: "typescript",
        aliases: &["typescript", "ts"],
        extensions: &["ts", "tsx"],
    },
    LanguageNames {
        canonical: "python",
        aliases: &["python", "py"],
        extensions: &["py"],
    },
    LanguageNames {
        canonical: "go",
        aliases: &["go", "golang"],
        extensions: &["go"],
    },
    LanguageNames {
        canonical: "rust",
        aliases: &["rust", "rs"],
        extensions: &["rs"],
    },
    LanguageNames {
        canonical: "ruby",
        aliases: &["ruby", "rb"],
        extensions: &["rb"],
    },
    LanguageNames {
        canonical: "php",
        aliases: &["php"],
        extensions: &["php", "phtml"],
    },
    LanguageNames {
        canonical: "csharp",
        aliases: &["csharp", "cs"],
        extensions: &["cs"],
    },
    LanguageNames {
        canonical: "c",
        aliases: &["c"],
        extensions: &["c", "h"],
    },
    LanguageNames {
        canonical: "cpp",
        aliases: &["cpp", "c++"],
        extensions: &["cpp", "cc", "cxx", "hpp", "hh", "hxx"],
    },
];
fn detect_language(finding: &Finding) -> Option<&'static str> {
    if let Some(lang) = finding.evidence.metadata.get("language") {
        return canonical_language_name(lang);
    }

    let path = finding.location.file.to_ascii_lowercase();
    let ext = Path::new(&path)
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or_default();

    LANGUAGE_NAMES
        .iter()
        .find(|item| item.extensions.contains(&ext))
        .map(|item| item.canonical)
}

fn canonical_language_name(raw: &str) -> Option<&'static str> {
    let name = raw.trim().to_ascii_lowercase();
    LANGUAGE_NAMES
        .iter()
        .find(|item| item.aliases.contains(&name.as_str()))
        .map(|item| item.canonical)
}
#[test]
fn language_names_and_extensions_are_unique_within_each_namespace() {
    let mut aliases = std::collections::HashSet::new();
    let mut extensions = std::collections::HashSet::new();
    for entry in LANGUAGE_NAMES {
        assert!(entry.aliases.contains(&entry.canonical));
        assert!(entry.aliases.iter().all(|a| aliases.insert(a)));
        assert!(entry.extensions.iter().all(|e| extensions.insert(e)));
    }
    assert_eq!(canonical_language_name(" C++ "), Some("cpp"));
    assert_eq!(canonical_language_name("hpp"), None);
}

fn read_text_limited(root: &Path, path: &Path, max_bytes: usize) -> Option<String> {
    crate::model::ScannableFile::from_bytes(
        path.to_path_buf(),
        crate::safe_read::read(root, path, max_bytes).ok()?,
    )
    .text
}

fn parse_java_version_from_pom(text: &str) -> Option<String> {
    extract_xml_tag(text, "maven.compiler.release")
        .or_else(|| extract_xml_tag(text, "java.version"))
        .or_else(|| extract_xml_tag(text, "maven.compiler.source"))
        .map(|v| normalize_version_hint(&v))
}

fn parse_java_version_from_gradle(text: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.contains("JavaLanguageVersion.of(") {
            if let Some(start) = trimmed.find("JavaLanguageVersion.of(") {
                let chunk = &trimmed[start + "JavaLanguageVersion.of(".len()..];
                if let Some(end) = chunk.find(')') {
                    return Some(normalize_version_hint(&chunk[..end]));
                }
            }
        }
        if trimmed.starts_with("sourceCompatibility") || trimmed.starts_with("targetCompatibility")
        {
            if let Some(version) = trimmed.split('=').nth(1) {
                return Some(normalize_version_hint(version));
            }
        }
    }
    None
}

fn parse_node_version_from_package_json(text: &str) -> Option<String> {
    let value = serde_json::from_str::<JsonValue>(text).ok()?;
    let engines = value.get("engines")?.as_object()?;
    let raw = engines.get("node")?.as_str()?;
    Some(normalize_version_hint(raw))
}

fn parse_go_version_from_go_mod(text: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("go ") {
            return Some(normalize_version_hint(rest));
        }
    }
    None
}

fn parse_rust_version_from_cargo_toml(text: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("rust-version") {
            if let Some((_, rhs)) = rest.split_once('=') {
                return Some(normalize_version_hint(rhs));
            }
        }
    }
    None
}

fn parse_ruby_version_from_gemfile(text: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("ruby ") {
            return Some(normalize_version_hint(rest));
        }
    }
    None
}

fn parse_ruby_version_file(text: &str) -> Option<String> {
    text.lines()
        .map(|line| line.trim())
        .find(|line| !line.is_empty())
        .map(normalize_version_hint)
}

fn parse_python_version_from_pyproject(text: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("requires-python") {
            if let Some((_, rhs)) = rest.split_once('=') {
                return Some(normalize_version_hint(rhs));
            }
        }
    }
    None
}

fn parse_python_version_from_runtime_txt(text: &str) -> Option<String> {
    text.lines().next().map(normalize_version_hint)
}

fn extract_xml_tag(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let start = text.find(&open)? + open.len();
    let end = text[start..].find(&close)? + start;
    Some(text[start..end].trim().to_string())
}

fn normalize_version_hint(raw: &str) -> String {
    raw.trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Evidence, Finding, Location};
    use pqc_scan_rules::{Risk, Severity};
    use std::collections::BTreeMap;

    fn make_finding(rule_id: &str, category: &str, file: &str) -> Finding {
        Finding {
            finding_id: "test-finding".to_string(),
            rule_id: rule_id.to_string(),
            category: category.to_string(),
            risk: Risk::NonQuantumRisk,
            severity: Severity::Medium,
            confidence: 0.8,
            description: "test".to_string(),
            migration_hint: "hint".to_string(),
            location: Location {
                file: file.to_string(),
                line: 1,
                column: 1,
            },
            evidence: Evidence {
                r#type: "regex_match".to_string(),
                r#match: "test".to_string(),
                snippet_preview: "test".to_string(),
                metadata: BTreeMap::new(),
            },
            recommended_actions: Vec::new(),
            source_snippet: None,
        }
    }

    fn assert_has_action(rule_id: &str, file: &str, expected_action_id: &str) {
        let mut findings = vec![make_finding(rule_id, "Middleware", file)];
        annotate_findings(&mut findings, &RuntimeProfile::default());
        assert!(
            findings[0]
                .recommended_actions
                .iter()
                .any(|a| a.action_id == expected_action_id),
            "expected action {expected_action_id} to be present for {rule_id}:{file}"
        );
    }

    #[test]
    fn dependency_presence_does_not_claim_a_direct_classical_operation() {
        let mut f = make_finding("DEP_RUBY_JWT", "CryptoAPI", "Gemfile.lock");
        f.evidence.r#type = "dependency".into();
        let actions = recommend_for_finding(&f, &RuntimeProfile::default());
        assert!(actions
            .iter()
            .all(|a| a.action_id != "plan.hybrid-migration"
                && a.action_id != "cryptoapi.abstraction-layer"));
        assert!(actions
            .iter()
            .any(|a| a.action_id == "dependency.track-pqc-readiness"));
    }

    #[test]
    fn tls_local_actions_do_not_borrow_unrelated_repository_middleware() {
        let mut profile = RuntimeProfile::default();
        for target in ["nginx", "httpd", "envoy", "istio", "k8s"] {
            profile.middleware_targets.insert(target.to_string());
        }
        let mut f = make_finding("GO_TLS_RSA_IMPORT", "TLS", "go/token_service.go");
        annotate_findings(std::slice::from_mut(&mut f), &profile);
        assert!(f
            .recommended_actions
            .iter()
            .all(|a| !a.action_id.ends_with("-hardening")));
        f = make_finding("NGINX_SSL_PROTOCOLS_LEGACY", "TLS", "settings.conf");
        f.evidence.metadata.insert("scope".into(), "config".into());
        annotate_findings(std::slice::from_mut(&mut f), &profile);
        assert!(f
            .recommended_actions
            .iter()
            .any(|a| a.action_id == "tls.nginx-hardening"));
        for (rule, file) in [
            ("HTTPD_SSLPROTOCOL_LEGACY", "settings.conf"),
            ("TLS_VERSION_1_0", "middleware/httpd/httpd.conf"),
            ("TLS_VERSION_1_0", "etc/apache2/ports.conf"),
        ] {
            f = make_finding(rule, "TLS", file);
            if rule == "HTTPD_SSLPROTOCOL_LEGACY" {
                f.evidence.metadata.insert("scope".into(), "config".into());
            }
            annotate_findings(std::slice::from_mut(&mut f), &profile);
            assert_eq!(
                f.recommended_actions
                    .iter()
                    .any(|a| a.action_id == "tls.httpd-hardening"),
                rule == "HTTPD_SSLPROTOCOL_LEGACY",
                "{rule}:{file}"
            );
        }
    }

    #[test]
    fn tls_guidance_prefers_13_and_pqc_overrides_do_not_assert_rsa_use() {
        for id in [
            "PQC_GO_TLS_DISABLED",
            "PQC_JAVA_CLASSICAL_GROUPS",
            "PQC_RUBY_CLASSICAL_GROUPS",
        ] {
            let mut f = make_finding(id, "TLS", "overrides.conf");
            annotate_findings(std::slice::from_mut(&mut f), &RuntimeProfile::default());
            assert!(f
                .recommended_actions
                .iter()
                .any(|a| a.action_id == "tls.review-pqc-override"));
            assert!(f
                .recommended_actions
                .iter()
                .all(|a| a.action_id != "tls.remove-rsa-kex"));
        }
        let mut f = make_finding("NGINX_SSL_PROTOCOLS_LEGACY", "TLS", "tls.conf");
        f.evidence.metadata.insert("scope".into(), "config".into());
        annotate_findings(std::slice::from_mut(&mut f), &RuntimeProfile::default());
        let a = f
            .recommended_actions
            .iter()
            .find(|a| a.action_id == "tls.remove-rsa-kex")
            .unwrap();
        assert!(a.steps.iter().any(|s| s.contains("Prefer TLS 1.3")));
        assert!(a
            .steps
            .iter()
            .any(|s| s.contains("TLS 1.2") && s.contains("interoperability")));
    }

    #[test]
    fn crypto_api_guidance_covers_every_runtime_without_claiming_deployment_support() {
        for (file, required) in [
            ("app.java", "JDK 24"),
            ("app.go", "Go 1.27"),
            ("app.js", "24.7"),
            ("app.ts", "browser"),
            ("app.py", "cryptography 48"),
            ("app.rs", "aws-lc-rs"),
            ("app.rb", "linked"),
        ] {
            let mut finding = make_finding("API_TEST", "CryptoAPI", file);
            annotate_findings(
                std::slice::from_mut(&mut finding),
                &RuntimeProfile::default(),
            );
            let action = finding
                .recommended_actions
                .iter()
                .find(|a| a.action_id == "runtime.verify-pqc-capabilities")
                .expect("runtime guidance");
            assert!(action.steps.iter().any(|step| step.contains(required)));
            assert!(!action.references.is_empty());
        }
    }

    #[test]
    fn pqc_inventory_does_not_receive_classical_migration_actions() {
        let mut finding = make_finding("PQC_JAVA_API", "PQC", "Example.java");
        finding.risk = pqc_scan_rules::Risk::QuantumSafe;
        annotate_findings(
            std::slice::from_mut(&mut finding),
            &RuntimeProfile::default(),
        );
        assert!(finding
            .recommended_actions
            .iter()
            .all(|a| a.action_id != "plan.hybrid-migration"));
    }

    #[test]
    fn jwt_guidance_requires_protocol_compatibility_and_current_runtime_options() {
        for (file, expected) in [
            ("app.go", "crypto/mldsa"),
            ("app.py", "cryptography 48"),
            ("app.rs", "rustls"),
            ("app.rb", "groups="),
        ] {
            let mut finding = make_finding("JWT_RS256", "JWT", file);
            annotate_findings(
                std::slice::from_mut(&mut finding),
                &RuntimeProfile::default(),
            );
            let text = format!("{:?}", finding.recommended_actions);
            assert!(text.contains(expected), "missing {expected} for {file}");
            assert!(text.contains("JOSE"));
        }
    }

    #[test]
    fn adds_middleware_readiness_notes_for_all_supported_targets() {
        assert_has_action(
            "K8S_INGRESS_SSL_PROTOCOLS_LEGACY",
            "manifests/ingress.yaml",
            "k8s.pqc-signature-readiness-note",
        );
        assert_has_action(
            "NGINX_SSL_PROTOCOLS_LEGACY",
            "infra/nginx.conf",
            "nginx.pqc-signature-readiness-note",
        );
        assert_has_action(
            "ENVOY_TLS_MIN_VERSION_LEGACY",
            "mesh/envoy.yaml",
            "envoy.pqc-signature-readiness-note",
        );
        assert_has_action(
            "ISTIO_DESTINATIONRULE_TLSV1",
            "mesh/istio/dr.yaml",
            "istio.pqc-signature-readiness-note",
        );
        assert_has_action(
            "HAPROXY_BIND_TLSV1",
            "edge/haproxy.cfg",
            "haproxy.pqc-signature-readiness-note",
        );
        assert_has_action(
            "TRAEFIK_TLS_OPTIONS_LEGACY",
            "edge/traefik.yaml",
            "traefik.pqc-signature-readiness-note",
        );
    }

    #[test]
    fn does_not_add_middleware_note_for_non_middleware_category() {
        let mut findings = vec![make_finding("JWT_RS256", "JWT", "src/token_service.go")];
        annotate_findings(&mut findings, &RuntimeProfile::default());
        assert!(
            findings[0]
                .recommended_actions
                .iter()
                .all(|a| !a.action_id.ends_with("pqc-signature-readiness-note")),
            "middleware readiness note should not be added to JWT finding"
        );
    }
}

#[cfg(test)]
#[path = "recommendation/selection_tests.rs"]
mod selection_tests;
