//! Scanner-to-guidance acceptance. Sources are inspected, never executed.
use pqc_scan_core::{scan_repository_detailed, Detector, ScanConfig, ScanDocument};
use pqc_scan_detectors::{
    dependency_detector::DependencyDetector, regex_detector::RegexDetector,
    tree_sitter_detector::TreeSitterDetector,
};
use pqc_scan_knowledge::{Body, DeclaredVersion, MigrationRole};
use pqc_scan_rules::RuleSet;
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

struct Input(PathBuf);
impl Input {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "pqc095-policy-{}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    fn scan(&self) -> ScanDocument {
        let rules =
            RuleSet::load_from_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules"))
                .unwrap();
        let detectors: Vec<Arc<dyn Detector>> = vec![
            Arc::new(TreeSitterDetector),
            Arc::new(RegexDetector),
            Arc::new(DependencyDetector),
        ];
        scan_repository_detailed(
            &ScanConfig {
                root: self.0.clone(),
                max_file_size_bytes: 1024 * 1024,
                threads: 1,
            },
            &rules,
            &detectors,
        )
        .unwrap()
    }
}
impl Drop for Input {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn concrete(doc: &ScanDocument, path: &str) -> Vec<String> {
    doc.legacy()
        .findings
        .iter()
        .filter(|f| f.location.file == path)
        .flat_map(|f| f.recommended_actions.iter())
        .filter(|a| !a.code_examples.is_empty())
        .map(|a| a.action_id.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

#[test]
fn java_preserves_standard_and_bc_routes_and_scoped_upgrade_information() {
    let input = Input::new();
    input.write("standard/pom.xml","<project><properties><maven.compiler.release>17</maven.compiler.release></properties></project>");
    input.write("standard/C.java","import java.security.Signature; class C { void f() throws Exception { Signature.getInstance(\"SHA256withRSA\",\"SunRsaSign\"); }}");
    input.write("bc/pom.xml","<project><properties><maven.compiler.release>21</maven.compiler.release></properties><dependencies><dependency><groupId>org.bouncycastle</groupId><artifactId>bcprov-jdk18on</artifactId><version>1.78.1</version></dependency></dependencies></project>");
    input.write("bc/C.java","import java.security.Signature; class C { void f() throws Exception { Signature.getInstance(\"SHA256withRSA\",\"BC\"); }}");
    input.write("unknown/C.java","import java.security.Signature; class C { void f() throws Exception { Signature.getInstance(\"SHA256withRSA\"); }}");
    let doc = input.scan();
    assert_eq!(concrete(&doc, "standard/C.java"), ["reference.java-jca"]);
    assert_eq!(concrete(&doc, "bc/C.java"), ["reference.java-bc"]);
    assert!(concrete(&doc, "unknown/C.java").is_empty());
    let findings: Vec<_> = doc
        .legacy()
        .findings
        .iter()
        .filter(|f| f.location.file.ends_with("C.java") && f.rule_id == "TS_JAVA_RSA_API")
        .collect();
    assert_eq!(findings.len(), 3);
    for f in findings {
        for a in &f.recommended_actions {
            if a.code_examples.is_empty() {
                continue;
            }
            let plan = doc.migration_guidance(&f.finding_id, a).unwrap();
            assert_eq!(plan.role, MigrationRole::Primary);
            if f.location.file.starts_with("bc/") {
                assert_eq!(
                    plan.declared_version,
                    DeclaredVersion::Below("1.78.1".into())
                );
                assert_eq!(plan.build_target.as_deref(), Some("21"));
            } else {
                assert_eq!(plan.declared_version, DeclaredVersion::Unresolved);
                assert_eq!(plan.build_target.as_deref(), Some("17"));
                assert!(a.steps[1].contains("not the running JVM version"));
            }
            assert!(a.steps[0].contains("not evidence of current support"));
            let ja = doc
                .knowledge_presentation()
                .unwrap()
                .action_message(a, "ja")
                .unwrap();
            let Body::Message { fields, steps, .. } = ja.body else {
                panic!()
            };
            assert!(fields["title"].starts_with("更新後の移行例（第一候補）"));
            assert!(steps[0].contains("現在環境で使えること"));
            let mut changed = a.clone();
            changed.title.push_str("custom");
            assert!(doc.migration_guidance(&f.finding_id, &changed).is_none());
        }
        if !f
            .recommended_actions
            .iter()
            .any(|a| !a.code_examples.is_empty())
        {
            continue;
        }
        assert_eq!(
            doc.migration_role(&f.finding_id, &f.recommended_actions[0]),
            Some(MigrationRole::Primary)
        );
        let alternatives: Vec<_> = f
            .recommended_actions
            .iter()
            .filter(|a| doc.migration_role(&f.finding_id, a) == Some(MigrationRole::Alternative))
            .collect();
        assert_eq!(alternatives.len(), 1);
        assert!(alternatives[0].code_examples.is_empty());
    }
}

#[test]
fn node_crypto_and_webcrypto_keep_distinct_js_ts_source_routes() {
    let input = Input::new();
    let crypto="import * as c from 'node:crypto'; const p=c.generateKeyPairSync('rsa',{modulusLength:2048}); const s=c.createSign('SHA256'); s.sign(p.privateKey);";
    let web="import {webcrypto} from 'node:crypto'; async function f() { return webcrypto.subtle.generateKey({name:'RSA-PSS',modulusLength:2048,publicExponent:new Uint8Array([1,0,1]),hash:'SHA-256'},false,['sign','verify']); }";
    for ext in ["js", "ts"] {
        input.write(
            &format!("crypto-{ext}/package.json"),
            "{\"engines\":{\"node\":\"18.20.0\"}}",
        );
        input.write(&format!("crypto-{ext}/app.{ext}"), crypto);
        input.write(
            &format!("web-{ext}/package.json"),
            "{\"engines\":{\"node\":\"24.7.0\"}}",
        );
        input.write(&format!("web-{ext}/app.{ext}"), web);
    }
    let doc = input.scan();
    for ext in ["js", "ts"] {
        assert_eq!(
            concrete(&doc, &format!("crypto-{ext}/app.{ext}")),
            [format!("reference.node-crypto-{ext}")]
        );
        assert_eq!(
            concrete(&doc, &format!("web-{ext}/app.{ext}")),
            [format!("reference.node-webcrypto-{ext}")]
        );
    }
    for f in &doc.legacy().findings {
        for a in f
            .recommended_actions
            .iter()
            .filter(|a| !a.code_examples.is_empty())
        {
            let plan = doc.migration_guidance(&f.finding_id, a).unwrap();
            if f.location.file.starts_with("crypto-") {
                assert_eq!(
                    plan.declared_version,
                    DeclaredVersion::Below("18.20.0".into())
                );
            } else {
                assert_eq!(
                    plan.declared_version,
                    DeclaredVersion::AtOrAbove("24.7.0".into())
                );
            }
        }
    }
}

#[test]
fn bc_dependency_does_not_reclassify_default_provider_or_borrow_sibling_versions() {
    let input = Input::new();
    input.write("other/pom.xml","<project><dependencies><dependency><groupId>org.bouncycastle</groupId><artifactId>bcprov-jdk18on</artifactId><version>1.85</version></dependency></dependencies></project>");
    input.write("own/C.java","class C { void f() throws Exception { java.security.Signature.getInstance(\"SHA256withRSA\",\"BC\"); }}");
    input.write("default/C.java","class C { void f() throws Exception { java.security.Signature.getInstance(\"SHA256withRSA\"); }}");
    let doc = input.scan();
    assert!(concrete(&doc, "default/C.java").is_empty());
    for f in doc
        .legacy()
        .findings
        .iter()
        .filter(|f| f.location.file == "own/C.java")
    {
        for a in f
            .recommended_actions
            .iter()
            .filter(|a| !a.code_examples.is_empty())
        {
            assert_eq!(
                doc.migration_guidance(&f.finding_id, a)
                    .unwrap()
                    .declared_version,
                DeclaredVersion::Missing
            );
        }
    }
}

#[test]
fn distinct_build_declarations_keep_distinct_localized_payloads_and_conflicts_stay_code_free() {
    let input = Input::new();
    let source="import java.security.Signature; class C { void f() throws Exception { Signature.getInstance(\"SHA256withRSA\",\"SunRsaSign\"); }}";
    for (project, properties) in [
        ("a", "<maven.compiler.release>17</maven.compiler.release>"),
        ("b", "<maven.compiler.release>21</maven.compiler.release>"),
        ("property", "<java.version>21</java.version>"),
        (
            "conflict",
                "<maven.compiler.release>17</maven.compiler.release><maven.compiler.source>21</maven.compiler.source>",
        ),
    ] {
        input.write(
            &format!("{project}/pom.xml"),
            &format!("<project><properties>{properties}</properties></project>"),
        );
        input.write(&format!("{project}/C.java"), source);
    }
    let doc = input.scan();
    assert!(concrete(&doc, "conflict/C.java").is_empty());
    for finding in doc
        .legacy()
        .findings
        .iter()
        .filter(|f| f.location.file == "property/C.java")
    {
        for action in finding
            .recommended_actions
            .iter()
            .filter(|a| !a.code_examples.is_empty())
        {
            let plan = doc.migration_guidance(&finding.finding_id, action).unwrap();
            assert_eq!(plan.build_target, None);
            assert_eq!(plan.declared_version, DeclaredVersion::Unresolved);
        }
    }
    let actions: Vec<_> = doc
        .legacy()
        .findings
        .iter()
        .filter(|f| f.location.file == "a/C.java" || f.location.file == "b/C.java")
        .flat_map(|f| f.recommended_actions.iter())
        .filter(|a| a.action_id == "reference.java-jca")
        .collect();
    assert_eq!(actions.len(), 2);
    assert_ne!(
        serde_json::to_value(actions[0]).unwrap(),
        serde_json::to_value(actions[1]).unwrap()
    );
    let presentation = doc.knowledge_presentation().unwrap();
    for locale in ["en", "ja"] {
        let messages: Vec<_> = actions
            .iter()
            .map(|a| {
                serde_json::to_string(&presentation.action_message(a, locale).unwrap()).unwrap()
            })
            .collect();
        assert_ne!(messages[0], messages[1]);
        assert!(messages.iter().any(|m| m.contains("17")));
        assert!(messages.iter().any(|m| m.contains("21")));
    }
}

#[test]
fn java_legacy_source_levels_are_normalized_without_inventing_runtime_versions() {
    let input = Input::new();
    let source="class C { void f() throws Exception { java.security.Signature.getInstance(\"SHA256withRSA\",\"BC\"); }}";
    for (project, property, value) in [
        ("java8", "maven.compiler.source", "1.8"),
        ("java7", "maven.compiler.source", "1.7"),
        ("release8", "maven.compiler.release", "8"),
        ("badrelease", "maven.compiler.release", "1.8"),
        ("property", "java.version", "1.8"),
    ] {
        input.write(
            &format!("{project}/pom.xml"),
            &format!(
                "<project><properties><{property}>{value}</{property}></properties></project>"
            ),
        );
        input.write(&format!("{project}/C.java"), source);
    }
    let doc = input.scan();
    let findings: Vec<_> = doc
        .legacy()
        .findings
        .iter()
        .filter(|f| f.location.file.ends_with("C.java") && f.rule_id == "TS_JAVA_RSA_API")
        .collect();
    assert_eq!(findings.len(), 5);
    for f in findings {
        let baseline = f
            .recommended_actions
            .iter()
            .any(|a| a.action_id == "reference.java-bc-runtime-upgrade");
        assert_eq!(
            baseline,
            f.location.file.starts_with("java7/"),
            "{}",
            f.location.file
        );
        let actions: Vec<_> = f
            .recommended_actions
            .iter()
            .filter(|a| !a.code_examples.is_empty())
            .collect();
        assert_eq!(actions.len(), 1, "{}", f.location.file);
        let plan = doc.migration_guidance(&f.finding_id, actions[0]).unwrap();
        let expected =
            if f.location.file.starts_with("java8/") || f.location.file.starts_with("release8/") {
                Some("8")
            } else if f.location.file.starts_with("java7/") {
                Some("7")
            } else {
                None
            };
        assert_eq!(
            plan.build_target.as_deref(),
            expected,
            "{}",
            f.location.file
        );
    }
}
