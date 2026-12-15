//! Per-run receipts bind captured knowledge to bytes handed to the output publisher.
use anyhow::{Context, Result};
use pqc_scan_core::{policy::AssessmentReport, safe_output::OutputReceipt, ScanDocument};
use pqc_scan_knowledge::{Body, KnowledgeSnapshot};
use pqc_scan_rules::RuleSet;
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub fn write(
    kb: &KnowledgeSnapshot,
    rules: &RuleSet,
    document: &ScanDocument,
    assessment: Option<&AssessmentReport>,
    outputs: &[OutputReceipt],
    out_dir: &Path,
) -> Result<OutputReceipt> {
    let mut consulted = document.knowledge_record_ids().clone();
    if let Some(assessment) = assessment {
        consulted.extend(assessment.knowledge_record_ids().iter().cloned());
    }
    // Rule metadata is actually used to construct each retained finding. Require
    // the whole definition to match; a custom rule ID alone is not provenance.
    let finding_rules: BTreeSet<_> = document
        .legacy()
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    for record in kb.records() {
        let Body::Detection {
            rule: Some(binding),
            message_ref,
            ..
        } = &record.body
        else {
            continue;
        };
        if kb
            .verified_at(&record.id, &kb.manifest().reference_date)
            .is_none()
            || !finding_rules.contains(binding.id.as_str())
        {
            continue;
        }
        let Some(actual) = rules.get(&binding.id) else {
            continue;
        };
        verify_consulted_rule(kb, &mut consulted, record, message_ref, actual)?;
    }
    write_receipt(kb, &consulted,
        json!({"sha256":rules.definitions_sha256(),"basis":"sorted_deserialized_rule_definitions_json"}),
        assessment.map(serde_json::to_value).transpose()?.map(|a|json!({"schema_version":a["schema_version"],"catalog_version":a["catalog_version"],"profile":a["profile"],"reference_date":a["knowledge"]["reference_date"]})).unwrap_or(serde_json::Value::Null),
        "explicit_knowledge_observation_and_assessment_paths_and_matching_finding_rules", outputs, out_dir)
}

fn verify_consulted_rule(
    kb: &KnowledgeSnapshot,
    consulted: &mut BTreeSet<String>,
    record: &pqc_scan_knowledge::Record,
    message_ref: &Option<String>,
    actual: &pqc_scan_rules::Rule,
) -> anyhow::Result<()> {
    let expected = pqc_scan_rules::Rule::from_knowledge_record(kb, record)?;
    if serde_json::to_value(&expected)? == serde_json::to_value(actual)? {
        consulted.insert(record.id.clone());
        consulted.extend(message_ref.iter().cloned());
    }
    Ok(())
}

pub fn write_saved(
    kb: &KnowledgeSnapshot,
    evidence: &pqc_scan_core::migration::SavedEvidence,
    context: Option<&pqc_scan_core::migration::MigrationContext>,
    assessment: &pqc_scan_core::migration::MigrationAssessment,
    outputs: &[OutputReceipt],
    out_dir: &Path,
) -> Result<OutputReceipt> {
    assessment.validate_for(evidence, context)?;
    evidence.validate_output_paths(context, &[out_dir.join("scan.knowledge.v2.json")])?;
    write_receipt(
        kb,
        assessment.knowledge_record_ids(),
        serde_json::Value::Null,
        json!({"schema_version":2,"catalog_version":assessment.catalog().version,"profile":assessment.policy(),"reference_date":assessment.knowledge().context("knowledge_reference_missing")?.reference_date}),
        "saved_observation_projection_and_migration_decisions",
        outputs,
        out_dir,
    )
}

#[cfg(any(
    feature = "probe-tls",
    feature = "probe-ssh",
    feature = "probe-ssh-kex"
))]
pub fn write_probe(
    kb: &KnowledgeSnapshot,
    consulted: &BTreeSet<String>,
    outputs: &[OutputReceipt],
    out_dir: &Path,
) -> Result<OutputReceipt> {
    write_receipt(
        kb,
        consulted,
        serde_json::Value::Null,
        serde_json::Value::Null,
        "explicit_knowledge_observation_and_assessment_paths_and_matching_finding_rules",
        outputs,
        out_dir,
    )
}

fn write_receipt(
    kb: &KnowledgeSnapshot,
    consulted: &BTreeSet<String>,
    rules: serde_json::Value,
    evaluation: serde_json::Value,
    coverage: &str,
    outputs: &[OutputReceipt],
    out_dir: &Path,
) -> Result<OutputReceipt> {
    let mut sources = BTreeSet::new();
    let mut consulted_records = Vec::new();
    for id in consulted {
        let record = kb.verified(id).context("knowledge_trace_unresolved")?;
        sources.extend(record.evidence.iter().map(|e| e.source_ref.clone()));
        consulted_records.push(record);
    }
    let source_numbers: BTreeMap<_, _> = sources
        .iter()
        .enumerate()
        .map(|(i, id)| (id.as_str(), i + 1))
        .collect();
    let records: Vec<_> = consulted_records.into_iter().map(|record| {
        let refs: BTreeSet<_> = record.evidence.iter().map(|e|source_numbers[e.source_ref.as_str()]).collect();
        json!({"description":pqc_scan_core::knowledge::public::record_title(kb,record),"sha256":pqc_scan_knowledge::sha256(&serde_json::to_vec(record).expect("serializable knowledge record")),"sources":refs})
    }).collect();
    let source_records: Vec<_> = sources
        .iter()
        .map(|id| {
            let record = kb.verified(id).context("knowledge_source_unresolved")?;
            let source = pqc_scan_core::knowledge::public::source(record)
                .context("knowledge_source_invalid")?;
            let mut source = serde_json::to_value(source)?;
            source["number"] = json!(source_numbers[id.as_str()]);
            Ok(source)
        })
        .collect::<Result<_>>()?;
    let mut artifacts = BTreeMap::new();
    for receipt in outputs {
        let name = receipt
            .path
            .strip_prefix(out_dir)
            .ok()
            .and_then(|p| p.to_str())
            .context("knowledge_output_location_invalid")?;
        anyhow::ensure!(
            !name.contains(['/', '\\']),
            "knowledge_output_location_invalid"
        );
        anyhow::ensure!(
            artifacts
                .insert(name, json!({"sha256":receipt.sha256,"bytes":receipt.bytes}))
                .is_none(),
            "knowledge_duplicate_output"
        );
    }
    let upstream: Vec<_> = upstream_files(kb);
    let value = json!({
        "schema_version":2,
        "knowledge":{"data_version":kb.manifest().data_version,"schema_version":kb.manifest().schema_version,
            "sha256":kb.digest(),"upstream_commit":kb.manifest().upstream.commit,"upstream_files":upstream},
        "rules":rules,
        "evaluation":evaluation,
        "trace":{"meaning":"consulted_records_including_condition_checks_not_only_applied_assertions",
            "coverage":coverage,
            "records":records,"sources":source_records},
        "artifacts":{"hash_basis":"published_bytes_captured_at_write_time_excludes_this_receipt","files":artifacts}
    });
    Ok(pqc_scan_core::safe_output::write_with_receipt(
        &out_dir.join("scan.knowledge.v2.json"),
        serde_json::to_vec_pretty(&value)?,
    )?)
}

fn upstream_files(kb: &KnowledgeSnapshot) -> Vec<serde_json::Value> {
    kb.manifest()
        .files
        .iter()
        .filter(|f| {
            matches!(
                f.role,
                pqc_scan_knowledge::FileRole::UpstreamData
                    | pqc_scan_knowledge::FileRole::UpstreamSchema
            )
        })
        .map(|f| json!({"path":f.path,"sha256":f.sha256}))
        .collect()
}
