//! serde_yaml uses YAML 1.2; Python sanity covers the YAML 1.1 interpretation.
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

fn load_tasks(root: &Path) -> BTreeMap<String, serde_yaml::Value> {
    let mut tasks = BTreeMap::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        assert_ne!(
            path.extension().and_then(|s| s.to_str()),
            Some("yaml"),
            "task definitions belong in tasks/<id>/task.yaml: {}",
            path.display()
        );
        if !path.is_dir() {
            continue;
        }
        let directory_id = path.file_name().unwrap().to_str().unwrap();
        assert!(
            directory_id.len() == 3 && directory_id.bytes().all(|b| b.is_ascii_digit()),
            "invalid task directory: {}",
            path.display()
        );
        let definition = path.join("task.yaml");
        if !definition.try_exists().expect("task definition metadata")
            && ["089", "090"].contains(&directory_id)
        {
            let entries: Vec<_> = fs::read_dir(&path).unwrap().map(Result::unwrap).collect();
            assert!(
                !path.is_symlink()
                    && entries.len() == 1
                    && entries[0].file_name() == "evidence"
                    && entries[0].file_type().unwrap().is_dir(),
                "historical directory must contain only a real evidence directory: {}",
                path.display()
            );
            continue;
        }
        assert!(
            definition.is_file(),
            "missing task definition: {}",
            definition.display()
        );
        let task: serde_yaml::Value =
            serde_yaml::from_str(&fs::read_to_string(&definition).unwrap()).unwrap();
        let id = task["id"]
            .as_str()
            .expect("task id must remain a string")
            .to_string();
        assert_eq!(id, directory_id, "task ID must match its directory");
        assert!(tasks.insert(id, task).is_none(), "duplicate task id");
    }
    for (id, task) in &tasks {
        if let Some(dependencies) = task.get("depends_on") {
            for dep in dependencies.as_sequence().unwrap() {
                let dep = dep.as_str().unwrap();
                assert_ne!(id, dep);
                assert!(tasks.contains_key(dep), "{id}: unknown dependency {dep}");
            }
        }
    }
    tasks
}

#[test]
fn task_ids_are_exact_unique_strings_and_dependencies_resolve() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tasks");
    let tasks = load_tasks(&root);
    for id in 1..=62 {
        assert!(tasks.contains_key(&format!("{id:03}")), "missing task");
    }
}

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let sequence = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "pqc-task-discovery-{}-{stamp}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn history(&self, id: &str) {
        fs::create_dir_all(self.0.join(id).join("evidence")).unwrap();
    }
    fn task(&self, id: &str, text: &str) {
        fs::create_dir_all(self.0.join(id)).unwrap();
        fs::write(self.0.join(id).join("task.yaml"), text).unwrap();
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn historical_evidence_is_not_parsed_as_a_task_definition() {
    let f = Fixture::new();
    for id in ["089", "090"] {
        f.history(id);
        fs::write(
            f.0.join(id).join("evidence/task.yaml"),
            "id: invalid nested history",
        )
        .unwrap();
    }
    f.task("091", "id: '091'\n");
    assert_eq!(
        load_tasks(&f.0).keys().cloned().collect::<Vec<_>>(),
        ["091"]
    );
}

#[test]
#[should_panic(expected = "missing task definition")]
fn an_unregistered_missing_definition_is_not_ignored() {
    let f = Fixture::new();
    f.history("103");
    load_tasks(&f.0);
}

#[test]
#[should_panic(expected = "historical directory must contain only")]
fn history_with_additional_entries_is_not_ignored() {
    let f = Fixture::new();
    f.history("089");
    fs::write(f.0.join("089/active.txt"), "active").unwrap();
    load_tasks(&f.0);
}

#[test]
#[should_panic(expected = "task id must remain a string")]
fn a_definition_in_a_historical_directory_is_still_validated() {
    let f = Fixture::new();
    f.history("089");
    f.task("089", "id: 89\n");
    load_tasks(&f.0);
}

#[test]
#[should_panic(expected = "task ID must match its directory")]
fn mismatched_ids_are_rejected() {
    let f = Fixture::new();
    f.task("091", "id: '092'\n");
    load_tasks(&f.0);
}

#[test]
#[should_panic(expected = "unknown dependency")]
fn dependencies_cannot_resolve_to_history_only() {
    let f = Fixture::new();
    f.history("089");
    f.task("091", "id: '091'\ndepends_on: ['089']\n");
    load_tasks(&f.0);
}

#[cfg(unix)]
#[test]
#[should_panic(expected = "historical directory must contain only")]
fn a_symlink_is_not_a_historical_evidence_directory() {
    let f = Fixture::new();
    fs::create_dir(f.0.join("089")).unwrap();
    std::os::unix::fs::symlink(&f.0, f.0.join("089/evidence")).unwrap();
    load_tasks(&f.0);
}

#[cfg(unix)]
#[test]
#[should_panic(expected = "historical directory must contain only")]
fn a_dangling_definition_link_is_not_absent_history() {
    let f = Fixture::new();
    f.history("089");
    std::os::unix::fs::symlink("missing.yaml", f.0.join("089/task.yaml")).unwrap();
    load_tasks(&f.0);
}

#[cfg(unix)]
#[test]
#[should_panic(expected = "historical directory must contain only")]
fn a_symlink_is_not_a_historical_task_directory() {
    let f = Fixture::new();
    let archived = Fixture::new();
    archived.history("089");
    std::os::unix::fs::symlink(archived.0.join("089"), f.0.join("089")).unwrap();
    load_tasks(&f.0);
}
