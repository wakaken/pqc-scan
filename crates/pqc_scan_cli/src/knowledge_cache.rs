use pqc_scan_knowledge::KnowledgeSnapshot;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

fn directory() -> Option<PathBuf> {
    if std::env::var_os("PQC_SCAN_NO_KB_CACHE").is_some() {
        return None;
    }
    let path = if let Some(path) = std::env::var_os("PQC_SCAN_KB_CACHE_DIR") {
        PathBuf::from(path)
    } else if let Some(root) = std::env::var_os("XDG_CACHE_HOME").filter(|s| !s.is_empty()) {
        PathBuf::from(root).join("pqc-scan/knowledge-v1")
    } else {
        let home = PathBuf::from(std::env::var_os("HOME")?);
        home.join(if cfg!(target_os = "macos") {
            "Library/Caches/pqc-scan/knowledge-v1"
        } else {
            ".cache/pqc-scan/knowledge-v1"
        })
    };
    path.is_absolute().then_some(path)
}

fn resolved(path: &Path) -> Option<PathBuf> {
    let mut parent = path;
    let mut suffix = Vec::new();
    loop {
        if let Ok(mut real) = parent.canonicalize() {
            for part in suffix.iter().rev() {
                real.push(part);
            }
            return Some(real);
        }
        suffix.push(parent.file_name()?.to_owned());
        parent = parent.parent()?;
    }
}
fn outside(cache: &Path, authority: &Path) -> bool {
    match (resolved(cache), authority.canonicalize()) {
        (Some(cache), Ok(authority)) => !cache.starts_with(authority),
        _ => false,
    }
}

pub(super) fn load(
    path: Option<&Path>,
    scan_root: Option<&Path>,
) -> pqc_scan_knowledge::Result<Arc<KnowledgeSnapshot>> {
    // Embedded bytes are cheap to load after the JSON optimization. Avoid the
    // measured disk-cache overhead unless the caller explicitly opts in.
    let directory = enabled_directory(path, scan_root);
    match (path, directory) {
        (Some(path), Some(cache)) => KnowledgeSnapshot::load_cached(path, &cache).map(Arc::new),
        (None, Some(cache)) => pqc_scan_knowledge::bundled_cached(&cache),
        (Some(path), None) => KnowledgeSnapshot::load(path).map(Arc::new),
        (None, None) => Ok(pqc_scan_knowledge::bundled_shared()),
    }
}

fn enabled_directory(path: Option<&Path>, scan_root: Option<&Path>) -> Option<PathBuf> {
    directory()
        .filter(|_| path.is_some() || std::env::var_os("PQC_SCAN_KB_CACHE_DIR").is_some())
        .filter(|cache| {
            path.is_none_or(|source| outside(cache, source))
                && scan_root.is_none_or(|root| outside(cache, root))
        })
}
