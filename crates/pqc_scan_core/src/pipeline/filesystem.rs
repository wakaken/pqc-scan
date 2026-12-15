//! Bind a scan's selection, root and size budget to the existing hardened readers.
use super::{
    load_snippet_source,
    ports::{Repository, WalkOutcome},
    CachedSnippetSource,
};
use crate::{
    recommendation::RuntimeProfile, walker, DependencySbomEntry, ScanConfig, ScanSelection,
};
use std::path::{Path, PathBuf};

pub(super) struct Filesystem<'a, F> {
    pub config: &'a ScanConfig,
    pub read: &'a F,
}

impl<F> Repository for Filesystem<'_, F>
where
    F: Fn(&Path) -> std::io::Result<Vec<u8>> + Sync,
{
    fn enumerate(&self, selection: ScanSelection) -> anyhow::Result<WalkOutcome> {
        walker::walk_repository_detailed_with_scope(
            &self.config.root,
            self.config.max_file_size_bytes,
            selection,
        )
    }
    fn relative(&self, path: &Path) -> String {
        walker::relative_path(&self.config.root, path)
    }
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        (self.read)(path)
    }
    fn runtime(
        &self,
        files: &[PathBuf],
        dependencies: &[DependencySbomEntry],
        knowledge: &pqc_scan_knowledge::KnowledgeSnapshot,
    ) -> RuntimeProfile {
        RuntimeProfile::from_repository_with_knowledge_limited(
            &self.config.root,
            files,
            dependencies,
            self.config.max_file_size_bytes,
            knowledge,
        )
    }
    fn context(&self, files: &[PathBuf]) -> Option<crate::RepositoryContext> {
        crate::RepositoryContext::new(&self.config.root, files, self.config.max_file_size_bytes)
    }
    fn scope(
        &self,
        files: &[PathBuf],
        project_manifests: Vec<crate::recommendation::project::ProjectManifest>,
        findings: &[crate::Finding],
        occurrence_facts: &std::collections::BTreeMap<String, pqc_scan_knowledge::Premises>,
    ) -> std::collections::BTreeMap<String, pqc_scan_knowledge::Premises> {
        let mut projects = crate::recommendation::project::ProjectIndex::new(
            &self.config.root,
            files,
            project_manifests,
        );
        findings
            .iter()
            .map(|finding| {
                let mut facts = occurrence_facts
                    .get(&finding.finding_id)
                    .cloned()
                    .unwrap_or_default();
                facts.extend(projects.for_finding(finding, &facts));
                (finding.finding_id.clone(), facts)
            })
            .collect()
    }
    fn snippet(&self, name: &str) -> CachedSnippetSource {
        let root = &self.config.root;
        let path = if root.is_file()
            && root
                .file_name()
                .is_some_and(|n| Path::new(n) == Path::new(name))
        {
            root.to_path_buf()
        } else {
            root.join(name)
        };
        load_snippet_source(root, &path, self.config.max_file_size_bytes)
    }
}
