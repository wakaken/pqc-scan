//! Bounded, declaration-only project context. No dependency or runtime resolution.
use crate::{DetectorStatus, Finding};
use pqc_scan_knowledge::Premises;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

const MAX_ANCESTORS: usize = 128;
const MAX_PROJECTS: usize = 4096;
pub fn manifest_ecosystem(path: &Path) -> Option<&'static str> {
    match path.file_name()?.to_str()? {
        "package.json" => Some("npm"),
        "Cargo.toml" => Some("cargo"),
        "go.mod" => Some("golang"),
        "pom.xml" | "build.gradle" | "build.gradle.kts" => Some("maven"),
        "pyproject.toml" | "requirements.txt" | "setup.py" | "Pipfile" => Some("pypi"),
        "Gemfile" | "gems.rb" => Some("gem"),
        _ if path.extension().is_some_and(|s| s == "gemspec") => Some("gem"),
        "packages.config" | "Directory.Packages.props" | "Directory.Build.props" => Some("nuget"),
        "composer.json" => Some("composer"),
        "CMakeLists.txt" | "vcpkg.json" | "conanfile.txt" => Some("native"),
        _ if dotnet_project(path) => Some("nuget"),
        _ => None,
    }
}

fn dotnet_project(path: &Path) -> bool {
    path.extension()
        .is_some_and(|s| s == "csproj" || s == "fsproj" || s == "vbproj")
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Version {
    Exact(String),
    Unresolved,
}
fn numeric(value: &str) -> bool {
    value.len() <= 64
        && (1..=4).contains(&value.split('.').count())
        && value.split('.').all(|s| {
            !s.is_empty()
                && (s == "0" || !s.starts_with('0'))
                && s.bytes().all(|b| b.is_ascii_digit())
                && s.parse::<u64>().is_ok()
        })
}

/// A finite parser result for one already-selected manifest. Raw constraints,
/// locators, source text and arbitrary runtime values are never retained.
#[derive(Debug, Clone)]
pub struct ProjectManifest {
    file: PathBuf,
    ecosystem: String,
    status: DetectorStatus,
    versions: BTreeMap<String, BTreeSet<Version>>,
}
impl ProjectManifest {
    pub fn new(path: &Path, status: DetectorStatus) -> Option<Self> {
        Some(Self {
            file: path.to_owned(),
            ecosystem: manifest_ecosystem(path)?.into(),
            status,
            versions: BTreeMap::new(),
        })
    }
    pub fn library(
        &mut self,
        name: &str,
        declared: Option<&str>,
        parsed: bool,
        origin: crate::observation::DependencyOrigin,
    ) {
        if self.versions.len() >= 512 {
            self.status = DetectorStatus::Truncated;
            return;
        }
        if !crate::observation::valid_dependency_name(&self.ecosystem, name) {
            return;
        }
        use crate::observation::DependencyOrigin as O;
        let ordinary = matches!(
            origin,
            O::Manifest | O::ManifestDev | O::ManifestPeer | O::ManifestOptional
        );
        let exact = declared.filter(|_| parsed && ordinary).and_then(|v| {
            let value = match self.ecosystem.as_str() {
                "cargo" => v
                    .strip_prefix('=')
                    .map(str::trim)
                    .filter(|v| v.split('.').count() == 3),
                "gem" => v.strip_prefix('=').map(str::trim),
                "pypi" => v.strip_prefix("=="),
                "nuget" => v.strip_prefix('[').and_then(|v| v.strip_suffix(']')),
                "native" | "golang" => None, // module selection is a minimum, not a resolved installation
                "npm" | "composer" if v.split('.').count() == 3 => Some(v),
                "maven" => Some(v),
                _ => None,
            }?;
            numeric(value).then_some(value.to_owned())
        });
        self.versions
            .entry(format!("library.{name}"))
            .or_default()
            .insert(exact.map_or(Version::Unresolved, Version::Exact));
    }
    /// A runtime requirement remains a declaration, never an installed version.
    pub(crate) fn belongs_to(&self, file: &crate::ScannableFile) -> bool {
        self.file == file.path
    }
    pub fn runtime_unavailable(&mut self) {
        self.status = DetectorStatus::Partial;
    }
    /// A compiler target is an exact declaration, not the installed JVM.
    pub fn build_target(&mut self, name: &str, value: &str) {
        if name != "java" {
            return;
        }
        let value = value
            .strip_prefix("1.")
            .filter(|v| matches!(*v, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8"))
            .unwrap_or(value);
        self.versions
            .entry(format!("build.{name}"))
            .or_default()
            .insert(if numeric(value) && !value.contains('.') {
                Version::Exact(value.into())
            } else {
                Version::Unresolved
            });
    }
    pub fn runtime(&mut self, name: &str, value: &str, exact_syntax: bool) {
        if ![
            "node", "rust", "go", "java", "python", "ruby", "dotnet", "php",
        ]
        .contains(&name)
        {
            return;
        }
        let version = if exact_syntax
            && numeric(value)
            && (name != "node" || value.split('.').count() == 3)
        {
            Version::Exact(value.into())
        } else {
            Version::Unresolved
        };
        self.versions
            .entry(format!("runtime.{name}"))
            .or_default()
            .insert(version);
    }
}

pub(crate) struct ProjectIndex {
    root: PathBuf,
    selected: BTreeMap<(PathBuf, String), Vec<PathBuf>>,
    manifests: BTreeMap<PathBuf, Vec<ProjectManifest>>,
    cache: BTreeMap<(PathBuf, String), Premises>,
}
impl ProjectIndex {
    pub(crate) fn new(root: &Path, selected: &[PathBuf], manifests: Vec<ProjectManifest>) -> Self {
        let mut result = Self {
            root: std::path::absolute(root).unwrap_or_else(|_| root.to_owned()),
            selected: BTreeMap::new(),
            manifests: BTreeMap::new(),
            cache: BTreeMap::new(),
        };
        for selected_path in selected {
            let path = std::path::absolute(selected_path).unwrap_or_else(|_| selected_path.clone());
            if let (Some(ecosystem), Some(parent)) = (manifest_ecosystem(&path), path.parent()) {
                result
                    .selected
                    .entry((parent.to_owned(), ecosystem.into()))
                    .or_default()
                    .push(path.clone());
            }
        }
        for manifest in manifests {
            result
                .manifests
                .entry(
                    std::path::absolute(&manifest.file).unwrap_or_else(|_| manifest.file.clone()),
                )
                .or_default()
                .push(manifest);
        }
        result
    }
    pub(crate) fn for_finding(&mut self, finding: &Finding, occurrence: &Premises) -> Premises {
        let ecosystem = match occurrence
            .get("language")
            .or_else(|| occurrence.get("occurrence.language"))
            .map(String::as_str)
        {
            Some("javascript" | "typescript") => "npm",
            Some("rust") => "cargo",
            Some("java") => "maven",
            Some("go") => "golang",
            Some("python") => "pypi",
            Some("ruby") => "gem",
            Some("csharp") => "nuget",
            Some("php") => "composer",
            Some("c" | "cpp") => "native",
            _ => return Premises::new(),
        };
        if self.root.is_file() {
            return self.select(
                &Premises::from([("project.state".into(), "missing".into())]),
                ecosystem,
                occurrence,
            );
        }
        let path = self.root.join(&finding.location.file);
        let Some(parent) = path.parent() else {
            return Premises::new();
        };
        let key = (parent.to_owned(), ecosystem.to_owned());
        if let Some(facts) = self.cache.get(&key) {
            return self.select(facts, ecosystem, occurrence);
        }
        if self.cache.len() >= MAX_PROJECTS {
            return Premises::from([("project.state".into(), "unavailable".into())]);
        }
        let facts = self.nearest(parent, ecosystem);
        let selected = self.select(&facts, ecosystem, occurrence);
        self.cache.insert(key, facts);
        selected
    }
    fn select(&self, facts: &Premises, ecosystem: &str, occurrence: &Premises) -> Premises {
        let mut selected: Premises = ["project.state", "project.inspection", "project.ecosystem"]
            .into_iter()
            .filter_map(|key| facts.get(key).map(|v| (key.into(), v.clone())))
            .collect();
        let runtime = runtime_name(ecosystem);
        let runtime = format!("project.runtime.{runtime}");
        let missing = missing_reason(facts);
        let mut copy = |input: &str, output: &str| {
            for suffix in ["kind", "declared_version"] {
                if let Some(value) = facts.get(&format!("{input}.{suffix}")) {
                    selected.insert(format!("{output}.{suffix}"), value.clone());
                }
            }
            selected
                .entry(format!("{output}.kind"))
                .or_insert(missing.into());
        };
        copy(&runtime, &runtime);
        if ecosystem == "maven" {
            copy("project.build.java", "project.build.java");
        }
        if let Some(library) = occurrence.get("occurrence.library") {
            let package = occurrence.get("occurrence.package").unwrap_or(library);
            copy(
                &format!("project.library.{package}"),
                &format!("project.library.{library}"),
            );
        }
        selected
    }
    fn unselected_boundary(&self, dir: &Path, ecosystem: &str, selected: &[PathBuf]) -> bool {
        let names: &[&str] = boundary_names(ecosystem);
        crate::safe_read::project_boundaries(
            &self.root,
            dir,
            names,
            ["nuget", "gem"].contains(&ecosystem).then_some(ecosystem),
        )
        .map_or(true, |paths| {
            paths.iter().any(|path| !selected.contains(path))
        })
    }

    fn nearest(&self, parent: &Path, ecosystem: &str) -> Premises {
        for dir in parent.ancestors().take(MAX_ANCESTORS) {
            if !dir.starts_with(&self.root) {
                break;
            }
            if let Some(paths) = self.selected.get(&(dir.to_owned(), ecosystem.into())) {
                let mut facts = Premises::from([
                    ("project.state".into(), "known".into()),
                    ("project.ecosystem".into(), ecosystem.into()),
                ]);
                let mut versions: BTreeMap<String, BTreeSet<Version>> = BTreeMap::new();
                let mut incomplete = self.unselected_boundary(dir, ecosystem, paths);
                collect_manifests(&self.manifests, &mut versions, &mut incomplete, paths);
                facts.insert("project.inspection".into(), inspection_state(incomplete));
                for (name, values) in versions {
                    declaration_state(&mut facts, incomplete, name, values);
                }
                return facts;
            }
            if self.unselected_boundary(dir, ecosystem, &[]) {
                return Premises::from([("project.state".into(), "unavailable".into())]);
            }
        }
        if parent
            .ancestors()
            .take(MAX_ANCESTORS)
            .last()
            .is_some_and(|last| last.starts_with(&self.root) && last != self.root)
        {
            return Premises::from([("project.state".into(), "unavailable".into())]);
        }
        Premises::from([("project.state".into(), "missing".into())])
    }
}

fn collect_manifests(
    manifests: &BTreeMap<PathBuf, Vec<ProjectManifest>>,
    versions: &mut BTreeMap<String, BTreeSet<Version>>,
    incomplete: &mut bool,
    paths: &[PathBuf],
) {
    for path in paths {
        match manifests.get(path) {
            Some(records) if records.len() == 1 => {
                let manifest = &records[0];
                *incomplete |= manifest.status != DetectorStatus::Complete;
                for (name, values) in &manifest.versions {
                    versions
                        .entry(name.clone())
                        .or_default()
                        .extend(values.iter().cloned());
                }
            }
            _ => *incomplete = true,
        }
    }
}

fn declaration_state(
    facts: &mut BTreeMap<String, String>,
    incomplete: bool,
    name: String,
    values: BTreeSet<Version>,
) {
    let kind = if values.len() > 1 {
        "conflict"
    } else if incomplete || values.contains(&Version::Unresolved) {
        "constraint_or_unresolved"
    } else {
        "exact_declaration"
    };
    facts.insert(format!("project.{name}.kind"), kind.into());
    if kind == "exact_declaration" {
        if let Some(Version::Exact(value)) = values.first() {
            facts.insert(format!("project.{name}.declared_version"), value.clone());
        }
    }
}

fn inspection_state(incomplete: bool) -> String {
    if incomplete {
        "partial_or_unavailable"
    } else {
        "complete"
    }
    .into()
}

fn boundary_names(ecosystem: &str) -> &[&str] {
    match ecosystem {
        "npm" => &["package.json"],
        "cargo" => &["Cargo.toml"],
        "golang" => &["go.mod"],
        "maven" => &["pom.xml", "build.gradle", "build.gradle.kts"],
        "pypi" => &["pyproject.toml", "requirements.txt", "setup.py", "Pipfile"],
        "gem" => &["Gemfile", "gems.rb"],
        "composer" => &["composer.json"],
        "native" => &[
            "CMakeLists.txt",
            "vcpkg.json",
            "conanfile.txt",
            "conanfile.py",
        ],
        _ => &[],
    }
}

fn missing_reason(facts: &BTreeMap<String, String>) -> &str {
    if facts.get("project.inspection").map(String::as_str) == Some("partial_or_unavailable")
        || facts.get("project.state").map(String::as_str) == Some("unavailable")
    {
        "constraint_or_unresolved"
    } else {
        "missing"
    }
}

fn runtime_name(ecosystem: &str) -> &'static str {
    match ecosystem {
        "npm" => "node",
        "cargo" => "rust",
        "golang" => "go",
        "maven" => "java",
        "pypi" => "python",
        "gem" => "ruby",
        "nuget" => "dotnet",
        "composer" => "php",
        _ => "unknown",
    }
}

#[cfg(test)]
#[path = "project_tests.rs"]
mod tests;
