use anyhow::Result;
use clap::Subcommand;
use pqc_scan_knowledge::{KnowledgeSnapshot, Verification};
use serde_json::json;
use std::{io::Write, path::PathBuf};

#[derive(Debug, Subcommand)]
pub(super) enum KnowledgeCommand {
    /// Compare validated snapshots by record and direct dependency, without approving changes.
    Diff { before: PathBuf, after: PathBuf },
    /// Export admitted defaults for existing --rules-dir consumers.
    ExportRules {
        #[arg(long)]
        kb_dir: Option<PathBuf>,
        #[arg(long)]
        out_dir: PathBuf,
    },
    /// Describe bundled knowledge, or a selected complete local package.
    Info {
        #[arg(long)]
        kb_dir: Option<PathBuf>,
    },
    /// Check structure, bytes and references; draft records remain unusable facts.
    Validate {
        kb_dir: PathBuf,
        /// Require all authored records to have independent verified admission.
        #[arg(long)]
        publishable: bool,
    },
}

pub(super) fn run(command: KnowledgeCommand, stdout: &mut impl Write) -> Result<()> {
    if let KnowledgeCommand::Diff { before, after } = command {
        let before = KnowledgeSnapshot::load(&before)?;
        let after = KnowledgeSnapshot::load(&after)?;
        serde_json::to_writer_pretty(&mut *stdout, &compare(&before, &after)?)?;
        writeln!(stdout)?;
        return Ok(());
    }
    if let KnowledgeCommand::ExportRules { kb_dir, out_dir } = command {
        let knowledge = load_knowledge(kb_dir)?;
        let rules = pqc_scan_rules::RuleSet::from_knowledge(knowledge)?;
        anyhow::ensure!(
            rules.definitions_sha256() == rules.knowledge().manifest().generated_rules,
            "knowledge_generated_rules_digest_mismatch"
        );
        for (name, yaml) in rules.export_knowledge_rules()? {
            export_rule_file(stdout, name, yaml, &out_dir)?;
        }
        return Ok(());
    }
    let (path, publishable) = match command {
        KnowledgeCommand::Info { kb_dir } => (kb_dir, false),
        KnowledgeCommand::Validate {
            kb_dir,
            publishable,
        } => (Some(kb_dir), publishable),
        KnowledgeCommand::ExportRules { .. } | KnowledgeCommand::Diff { .. } => unreachable!(),
    };
    let snapshot = load_knowledge(path)?;
    let mut verified = 0;
    let mut draft = 0;
    let mut rejected = 0;
    count_verification(&snapshot, &mut verified, &mut draft, &mut rejected);
    let synthetic = snapshot.records().any(|r| {
        matches!(
            r.body,
            pqc_scan_knowledge::Body::Source {
                authority: pqc_scan_knowledge::SourceAuthority::SyntheticFixture,
                ..
            }
        )
    });
    if invalid_publication(publishable, verified, draft, rejected, synthetic) {
        anyhow::bail!("knowledge_admission_incomplete");
    }
    let has_rules = contains_verified_rules(&snapshot);
    let compiled_digest = compiled_digest(&snapshot, has_rules)?;
    if publishable
        && compiled_digest.as_deref() != Some(snapshot.manifest().generated_rules.as_str())
    {
        anyhow::bail!("knowledge_generated_rules_digest_mismatch");
    }
    let generated_match =
        compiled_digest.as_deref() == Some(snapshot.manifest().generated_rules.as_str());
    let value = json!({
        "generated_default_rules":{"expected_sha256":snapshot.manifest().generated_rules,"compiled_sha256":compiled_digest,"digest_match":generated_match,"basis":"sorted_deserialized_rule_definitions_json"},
        "schema_version":snapshot.manifest().schema_version,
        "data_version":snapshot.manifest().data_version,
        "assessment_catalog_version":snapshot.manifest().assessment_catalog_version,
        "sha256":snapshot.digest(),
        "upstream_commit":snapshot.manifest().upstream.commit,
        "records":{"verified":verified,"draft":draft,"rejected":rejected},
        "structural_validation":"passed",
        "publication_admission":if draft==0 && rejected==0 && verified>0 && !synthetic && generated_match {"verified"} else {"incomplete"}
    });
    serde_json::to_writer_pretty(&mut *stdout, &value)?;
    writeln!(stdout)?;
    Ok(())
}

fn export_rule_file(
    stdout: &mut impl Write,
    name: String,
    yaml: String,
    out_dir: &std::path::Path,
) -> anyhow::Result<()> {
    let path = out_dir.join("default").join(name);
    pqc_scan_core::safe_output::write(&path, yaml)?;
    writeln!(stdout, "written {}", path.display())?;
    Ok(())
}

fn load_knowledge(kb_dir: Option<PathBuf>) -> anyhow::Result<std::sync::Arc<KnowledgeSnapshot>> {
    Ok(match kb_dir {
        Some(path) => std::sync::Arc::new(KnowledgeSnapshot::load(&path)?),
        None => pqc_scan_knowledge::bundled_shared(),
    })
}

fn invalid_publication(
    publishable: bool,
    verified: i32,
    draft: i32,
    rejected: i32,
    synthetic: bool,
) -> bool {
    publishable && (draft != 0 || rejected != 0 || verified == 0 || synthetic)
}

fn compiled_digest(
    snapshot: &std::sync::Arc<KnowledgeSnapshot>,
    has_rules: bool,
) -> std::result::Result<Option<String>, anyhow::Error> {
    Ok(if has_rules {
        Some(
            pqc_scan_rules::RuleSet::from_knowledge(std::sync::Arc::clone(snapshot))?
                .definitions_sha256(),
        )
    } else {
        None
    })
}

fn contains_verified_rules(snapshot: &std::sync::Arc<KnowledgeSnapshot>) -> bool {
    snapshot.records().any(|r| {
        snapshot
            .verified_at(&r.id, &snapshot.manifest().reference_date)
            .is_some()
            && matches!(
                &r.body,
                pqc_scan_knowledge::Body::Detection { rule: Some(_), .. }
            )
    })
}

fn count_verification(
    snapshot: &std::sync::Arc<KnowledgeSnapshot>,
    verified: &mut i32,
    draft: &mut i32,
    rejected: &mut i32,
) {
    for record in snapshot.records() {
        match record.verification {
            Verification::Verified => *verified += 1,
            Verification::Draft => *draft += 1,
            Verification::Rejected => *rejected += 1,
        }
    }
}

fn compare(before: &KnowledgeSnapshot, after: &KnowledgeSnapshot) -> Result<serde_json::Value> {
    use std::collections::{BTreeMap, BTreeSet};
    let old: BTreeMap<_, _> = before.records().map(|r| (r.id.as_str(), r)).collect();
    let new: BTreeMap<_, _> = after.records().map(|r| (r.id.as_str(), r)).collect();
    let ids: BTreeSet<_> = old.keys().chain(new.keys()).copied().collect();
    let mut changes = vec![];
    let mut changed = BTreeSet::new();
    for id in ids {
        let previous = old.get(id);
        let current = new.get(id);
        if previous == current {
            continue;
        }
        changed.insert(id);
        describe_record_change(&mut changes, id, previous, current)?;
    }
    // Both sides matter: a removed reference can invalidate an old consumer,
    // while a new one can introduce a dependency. This is direct impact only.
    let mut dependents = BTreeSet::new();
    for r in before.records().chain(after.records()) {
        let mut refs: Vec<&str> = r.evidence.iter().map(|e| e.source_ref.as_str()).collect();
        refs.extend(pqc_scan_knowledge::message_dependencies(r)?);
        refs.extend(pqc_scan_knowledge::condition_dependencies(r));
        refs.extend(pqc_scan_knowledge::source_context_dependencies(r));
        refs.extend(r.supersedes.iter().map(String::as_str));
        match &r.body {
            pqc_scan_knowledge::Body::Algorithm {
                family_ref,
                components,
                ..
            } => {
                refs.extend(family_ref.iter().map(String::as_str));
                refs.extend(components.iter().map(|c| c.algorithm_ref.as_str()));
            }
            pqc_scan_knowledge::Body::Detection {
                target_ref,
                message_ref,
                ..
            } => {
                refs.extend(target_ref.iter().map(String::as_str));
                refs.extend(message_ref.iter().map(String::as_str));
            }
            pqc_scan_knowledge::Body::Assessment { subject_ref, .. } => refs.push(subject_ref),
            pqc_scan_knowledge::Body::Capability { algorithm_ref, .. } => refs.push(algorithm_ref),
            pqc_scan_knowledge::Body::Recommendation { action_ref, .. } => {
                refs.extend(action_ref.iter().map(String::as_str))
            }
            pqc_scan_knowledge::Body::Migration {
                from_ref,
                candidate_refs,
                action_ref,
                ..
            } => {
                refs.push(from_ref);
                refs.push(action_ref);
                refs.extend(candidate_refs.iter().map(String::as_str));
            }
            pqc_scan_knowledge::Body::Source { .. } | pqc_scan_knowledge::Body::Message { .. } => {}
        }
        if refs.into_iter().any(|id| changed.contains(id)) {
            dependents.insert(&r.id);
        }
    }
    Ok(
        json!({"before":{"sha256":before.digest(),"data_version":before.manifest().data_version,"assessment_catalog_version":before.manifest().assessment_catalog_version},
        "after":{"sha256":after.digest(),"data_version":after.manifest().data_version,"assessment_catalog_version":after.manifest().assessment_catalog_version},
        "upstream_changed":before.manifest().upstream!=after.manifest().upstream ||
            before.manifest().files.iter().filter(|f| matches!(f.role,pqc_scan_knowledge::FileRole::UpstreamData|pqc_scan_knowledge::FileRole::UpstreamSchema)).ne(
                after.manifest().files.iter().filter(|f|matches!(f.role,pqc_scan_knowledge::FileRole::UpstreamData|pqc_scan_knowledge::FileRole::UpstreamSchema))),
        "changes":changes,"directly_affected_records":dependents,
        "scope":"validated_record_diff_and_direct_references_not_semantic_approval_or_transitive_impact"}),
    )
}

fn describe_record_change(
    changes: &mut Vec<serde_json::Value>,
    id: &str,
    previous: Option<&&pqc_scan_knowledge::Record>,
    current: Option<&&pqc_scan_knowledge::Record>,
) -> anyhow::Result<()> {
    let kind = if previous.is_none() {
        "added"
    } else if current.is_none() {
        "removed"
    } else {
        "changed"
    };
    let fields: Vec<_> = changed_fields(previous, current)?;
    changes.push(json!({"id":id,"change":kind,"fields":fields}));
    Ok(())
}

fn changed_fields(
    previous: Option<&&pqc_scan_knowledge::Record>,
    current: Option<&&pqc_scan_knowledge::Record>,
) -> std::result::Result<Vec<String>, anyhow::Error> {
    Ok(match (previous, current) {
        (Some(a), Some(b)) => {
            let a = serde_json::to_value(a)?;
            let b = serde_json::to_value(b)?;
            a.as_object()
                .unwrap()
                .keys()
                .filter(|k| a[*k] != b[*k])
                .cloned()
                .collect()
        }
        _ => vec![],
    })
}
