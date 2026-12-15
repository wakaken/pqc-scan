//! Select matchers without extracting or discovering ambient rule files.
use std::{path::Path, sync::Arc};

use anyhow::{Context, Result};
use pqc_scan_knowledge::KnowledgeSnapshot;
use pqc_scan_rules::RuleSet;

pub(super) fn load(path: Option<&Path>, knowledge: Arc<KnowledgeSnapshot>) -> Result<RuleSet> {
    match path {
        Some(path) => {
            let rules = RuleSet::load_matchers_from_dir(path)
                .with_context(|| format!("failed to load rules from {}", path.display()))?;
            Ok(rules.with_knowledge(knowledge))
        }
        None => RuleSet::from_knowledge(knowledge),
    }
}
