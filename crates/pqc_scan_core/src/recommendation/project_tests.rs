use super::*;
use crate::{Evidence, Location};
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pqc-task093-project-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn write(&self, name: &str) -> PathBuf {
        let p = self.0.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "{}").unwrap();
        p
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
fn finding(path: &str) -> Finding {
    Finding {
        finding_id: "test".into(),
        rule_id: "test".into(),
        category: "CryptoAPI".into(),
        risk: pqc_scan_rules::Risk::QuantumVulnerable,
        severity: pqc_scan_rules::Severity::High,
        confidence: 0.9,
        description: String::new(),
        migration_hint: String::new(),
        location: Location {
            file: path.into(),
            line: 1,
            column: 1,
        },
        evidence: Evidence {
            r#type: "test".into(),
            r#match: String::new(),
            snippet_preview: String::new(),
            metadata: BTreeMap::new(),
        },
        recommended_actions: vec![],
        source_snippet: None,
    }
}
fn occurrence(language: &str, library: &str) -> Premises {
    Premises::from([
        ("occurrence.language".into(), language.into()),
        ("occurrence.library".into(), library.into()),
    ])
}
fn manifest(path: &Path, library: &str, value: &str) -> ProjectManifest {
    let mut m = ProjectManifest::new(path, DetectorStatus::Complete).unwrap();
    m.library(
        library,
        Some(value),
        true,
        crate::observation::DependencyOrigin::Manifest,
    );
    m
}

#[test]
fn nearest_boundary_keeps_monorepo_siblings_and_nested_dependencies_separate() {
    let fixture = Fixture::new();
    let root = fixture.write("package.json");
    fixture.write("a/src/app.js");
    let a = fixture.write("a/package.json");
    let b = fixture.write("b/package.json");
    let mut index = ProjectIndex::new(
        &fixture.0,
        &[root.clone(), a.clone(), b.clone()],
        vec![
            manifest(&root, "jose", "6.0.0"),
            manifest(&a, "jose", "5.0.0"),
            manifest(&b, "jose", "4.0.0"),
        ],
    );
    for (path, expected) in [
        ("root.js", "6.0.0"),
        ("a/src/app.js", "5.0.0"),
        ("b/app.js", "4.0.0"),
    ] {
        let facts = index.for_finding(&finding(path), &occurrence("javascript", "jose"));
        assert_eq!(facts["project.library.jose.declared_version"], expected);
        assert!(!facts.contains_key("runtime.node.declared_version"));
    }
    // A nested project without that dependency cannot inherit it from the root.
    let mut index = ProjectIndex::new(
        &fixture.0,
        &[root.clone(), a.clone()],
        vec![
            manifest(&root, "jose", "6.0.0"),
            ProjectManifest::new(&a, DetectorStatus::Complete).unwrap(),
        ],
    );
    let facts = index.for_finding(&finding("a/app.js"), &occurrence("javascript", "jose"));
    assert_eq!(facts["project.library.jose.kind"], "missing");
}

#[test]
fn failed_partial_excluded_and_linked_nearest_manifests_block_outer_fallback() {
    let fixture = Fixture::new();
    let root = fixture.write("Cargo.toml");
    let nested = fixture.write("child/Cargo.toml");
    for status in [
        None,
        Some(DetectorStatus::Partial),
        Some(DetectorStatus::Truncated),
    ] {
        let mut records = vec![manifest(&root, "openssl", "=0.10.70")];
        if let Some(status) = status {
            let mut m = manifest(&nested, "openssl", "=0.10.71");
            m.status = status;
            records.push(m);
        }
        let mut index = ProjectIndex::new(&fixture.0, &[root.clone(), nested.clone()], records);
        let facts = index.for_finding(&finding("child/app.rs"), &occurrence("rust", "openssl"));
        assert_eq!(
            facts["project.library.openssl.kind"],
            "constraint_or_unresolved"
        );
        assert!(!facts.contains_key("project.library.openssl.declared_version"));
    }
    // The nearer file exists but was excluded before reading.
    let mut index = ProjectIndex::new(
        &fixture.0,
        std::slice::from_ref(&root),
        vec![manifest(&root, "openssl", "=0.10.70")],
    );
    assert_eq!(
        index.for_finding(&finding("child/app.rs"), &occurrence("rust", "openssl"))
            ["project.state"],
        "unavailable"
    );
    #[cfg(unix)]
    {
        std::fs::remove_file(&nested).unwrap();
        std::os::unix::fs::symlink(&root, &nested).unwrap();
        let mut index = ProjectIndex::new(
            &fixture.0,
            std::slice::from_ref(&root),
            vec![manifest(&root, "openssl", "=0.10.70")],
        );
        assert_eq!(
            index.for_finding(&finding("child/app.rs"), &occurrence("rust", "openssl"))
                ["project.state"],
            "unavailable"
        );
    }
}

#[test]
fn declarations_keep_exact_constraints_conflicts_and_runtime_roles_distinct() {
    let fixture = Fixture::new();
    let cargo = fixture.write("Cargo.toml");
    let mut m = manifest(&cargo, "openssl", "0.10.70");
    m.runtime("rust", "1.93.1", false);
    let mut index = ProjectIndex::new(&fixture.0, std::slice::from_ref(&cargo), vec![m]);
    let facts = index.for_finding(&finding("app.rs"), &occurrence("rust", "openssl"));
    assert_eq!(
        facts["project.library.openssl.kind"],
        "constraint_or_unresolved"
    );
    assert_eq!(
        facts["project.runtime.rust.kind"],
        "constraint_or_unresolved"
    );
    assert!(!facts.keys().any(|k| k.ends_with("declared_version")));
    let package = fixture.write("package.json");
    let mut m = manifest(&package, "jose", "6.0.0");
    m.library(
        "jose",
        Some("5.0.0"),
        true,
        crate::observation::DependencyOrigin::ManifestDev,
    );
    m.runtime("node", "25.9.0", true);
    let mut index = ProjectIndex::new(&fixture.0, std::slice::from_ref(&package), vec![m]);
    let facts = index.for_finding(&finding("app.js"), &occurrence("javascript", "jose"));
    assert_eq!(facts["project.library.jose.kind"], "conflict");
    assert_eq!(facts["project.runtime.node.declared_version"], "25.9.0");
    assert!(!facts.contains_key("project.library.jose.declared_version"));
    for raw in ["^6.0.0", "${version}", "workspace:*", "secret-canary-093"] {
        let mut index = ProjectIndex::new(
            &fixture.0,
            std::slice::from_ref(&package),
            vec![manifest(&package, "jose", raw)],
        );
        let facts = index.for_finding(&finding("app.js"), &occurrence("javascript", "jose"));
        assert_eq!(
            facts["project.library.jose.kind"],
            "constraint_or_unresolved"
        );
        assert!(!format!("{facts:?}").contains(raw));
    }
}

#[test]
fn same_scope_conflicts_missing_and_single_file_roots_stay_explicit() {
    let fixture = Fixture::new();
    fixture.write("src/Main.java");
    let a = fixture.write("pom.xml");
    let b = fixture.write("build.gradle");
    let mut index = ProjectIndex::new(
        &fixture.0,
        &[a.clone(), b.clone()],
        vec![manifest(&a, "test", "1.0.0"), manifest(&b, "test", "2.0.0")],
    );
    assert_eq!(
        index.for_finding(&finding("src/Main.java"), &occurrence("java", "test"))
            ["project.library.test.kind"],
        "conflict"
    );
    let source = fixture.write("single.rs");
    let mut index = ProjectIndex::new(&source, &[], vec![]);
    assert_eq!(
        index.for_finding(&finding("single.rs"), &occurrence("rust", "openssl"))["project.state"],
        "missing"
    );
    let mut index = ProjectIndex::new(&fixture.0, &[], vec![]);
    assert!(index
        .for_finding(&finding("app.rs"), &Premises::new())
        .is_empty());
}

#[test]
fn omitted_same_scope_manifests_and_nuget_boundaries_preserve_unknowns() {
    let fixture = Fixture::new();
    let pom = fixture.write("pom.xml");
    fixture.write("build.gradle");
    let mut index = ProjectIndex::new(
        &fixture.0,
        std::slice::from_ref(&pom),
        vec![manifest(&pom, "test", "1.0.0")],
    );
    let facts = index.for_finding(&finding("Main.java"), &occurrence("java", "test"));
    assert_eq!(
        facts["project.library.test.kind"],
        "constraint_or_unresolved"
    );
    let cs = fixture.write("outer.csproj");
    fixture.write("child/inner.csproj");
    let mut index = ProjectIndex::new(
        &fixture.0,
        std::slice::from_ref(&cs),
        vec![manifest(&cs, "test", "[1.0.0]")],
    );
    assert_eq!(
        index.for_finding(&finding("child/app.cs"), &occurrence("csharp", "test"))["project.state"],
        "unavailable"
    );
    // Exhausted traversal is a limit, never evidence of a missing declaration.
    let nested = std::iter::repeat_n("nested", 130)
        .collect::<Vec<_>>()
        .join("/");
    std::fs::create_dir_all(fixture.0.join(&nested)).unwrap();
    let mut index = ProjectIndex::new(&fixture.0, &[], vec![]);
    assert_eq!(
        index.for_finding(
            &finding(&format!("{nested}/app.js")),
            &occurrence("javascript", "jose")
        )["project.state"],
        "unavailable"
    );
}

#[cfg(unix)]
#[test]
fn metadata_probes_do_not_follow_replaced_parent_directories() {
    let fixture = Fixture::new();
    let root = fixture.write("package.json");
    fixture.write("child/input.js");
    std::fs::rename(fixture.0.join("child"), fixture.0.join("moved")).unwrap();
    std::os::unix::fs::symlink(fixture.0.join("moved"), fixture.0.join("child")).unwrap();
    let mut index = ProjectIndex::new(
        &fixture.0,
        std::slice::from_ref(&root),
        vec![manifest(&root, "jose", "6.0.0")],
    );
    assert_eq!(
        index.for_finding(&finding("child/app.js"), &occurrence("javascript", "jose"))
            ["project.state"],
        "unavailable"
    );
}

#[test]
fn relative_root_and_legacy_project_boundaries_keep_their_scope() {
    let mut index = ProjectIndex::new(
        Path::new("."),
        &[PathBuf::from("Cargo.toml")],
        vec![manifest(Path::new("Cargo.toml"), "openssl", "=0.10.70")],
    );
    let facts = index.for_finding(&finding("app.rs"), &occurrence("rust", "openssl"));
    assert_eq!(facts["project.library.openssl.declared_version"], "0.10.70");
    let fixture = Fixture::new();
    let root = fixture.write("Gemfile");
    fixture.write("child/local.gemspec");
    let mut index = ProjectIndex::new(
        &fixture.0,
        std::slice::from_ref(&root),
        vec![manifest(&root, "openssl", "=3.3.0")],
    );
    assert_eq!(
        index.for_finding(&finding("child/app.rb"), &occurrence("ruby", "openssl"))
            ["project.state"],
        "unavailable"
    );
    let cs = fixture.write("outer.csproj");
    fixture.write("legacy/packages.config");
    let mut index = ProjectIndex::new(
        &fixture.0,
        std::slice::from_ref(&cs),
        vec![manifest(&cs, "test", "[1.0.0]")],
    );
    assert_eq!(
        index.for_finding(&finding("legacy/app.cs"), &occurrence("csharp", "test"))
            ["project.state"],
        "unavailable"
    );
}
