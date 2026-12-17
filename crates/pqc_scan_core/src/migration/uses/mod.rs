//! Opt-in, input-bound use assessment. Never collect or resolve external evidence.
use super::{bounded, parse_as_of, Error, InputFormat, MigrationAssessment, Result, SavedEvidence};
use crate::{identity::valid_scope, NativeScan};
use serde_json::{json, Value};

mod decisions;
mod declarations;
mod files;
mod history;
mod input;
mod projection;
pub(crate) mod timing;

pub use files::{read_context, read_inventory, read_previous};
use projection::{
    certificate_rows, coverage, decode_inventory, diagnostics, display_path, normalize,
    part_digests, project, validate_evidence, validate_schema, EVALUATOR,
};
pub use projection::{INPUT_LIMIT, RESULT_LIMIT};

pub const JSON: &str = "migration.use-assessment.v1.json";
pub const HTML: &str = "migration.use-assessment.html";
pub const MARKDOWN: &str = "migration.use-assessment.md";

pub(crate) fn inventory(e: &SavedEvidence) -> Result<NativeScan> {
    if e.input().format != InputFormat::InventoryV1 {
        return Err(Error::UnsupportedFormat);
    }
    let bytes;
    let data = if let Some(original) = e.reprojection.as_ref().or(e.inventory_bytes.as_ref()) {
        original.0.as_ref()
    } else {
        bytes = read_inventory(e.origin.as_ref().ok_or(Error::InputUnavailable)?.path())?;
        &bytes
    };
    decode_inventory(data, e)
}

/// Offset and page size apply to observations, including ones without findings.
pub fn list(e: &SavedEvidence, offset: usize, limit: usize) -> Result<Value> {
    if limit == 0 || limit > 100 {
        return Err(Error::ResourceLimit);
    }
    let mut n = inventory(e)?;
    n.observations.sort_by(|a, b| a.id.cmp(&b.id));
    let mut entries = vec![];
    let mut remaining = RESULT_LIMIT;
    for o in n.observations.iter().skip(offset).take(limit) {
        let r = e.scan_references().get(&o.id);
        let findings = r.map_or(&[][..], |v| v.findings.as_slice());
        for id in findings {
            remaining = remaining
                .checked_sub(id.len() + 3)
                .ok_or(Error::ResourceLimit)?;
        }
        entries.push(
            json!({"observation":o.id,"rule":r.and_then(|v|v.rule.as_ref()),
    "findings":findings,
    "path":o.target.path.as_deref().filter(|p|display_path(p)),"line":o.target.line}),
        );
    }
    let page = json!({"input":{"format":"inventory-v1","sha256":e.input().sha256},"total":n.observations.len(),
 "inspection":{"max_file_size_bytes":n.scope["max_file_size_bytes"].as_u64(),
 "markdown_excluded":n.scope["markdown_excluded"].as_bool(),"git_ignore":n.scope["git_ignore"].as_bool()},
 "observations":entries,"coverage":coverage(&n),"diagnostics":diagnostics(&n),"as_of":e.collection_as_of()?});
    encode(&page)?;
    Ok(page)
}

pub struct UseInputs<'a> {
    pub context: &'a [u8],
    pub previous: Option<&'a [u8]>,
    pub previous_inventory: Option<&'a [u8]>,
}

fn validate_basis(e: &SavedEvidence, base: &MigrationAssessment, v: &Value) -> Result<()> {
    if e.input() != base.input() || v["input"]["sha256"] != e.input().sha256 {
        return Err(Error::InputBindingMismatch);
    }
    if e.knowledge.as_ref().is_none_or(|kb| {
        kb.as_of != base.as_of()
            || base
                .knowledge()
                .is_none_or(|k| k.sha256 != kb.snapshot.digest())
    }) {
        return Err(Error::InputBindingMismatch);
    }
    Ok(())
}

/// Derive counts only from explicitly linked operations in this input.
pub fn assess(
    e: &SavedEvidence,
    base: &MigrationAssessment,
    inputs: UseInputs<'_>,
) -> Result<Value> {
    let mut v = bounded::parse(inputs.context, INPUT_LIMIT)?;
    normalize(&mut v)?;
    validate_basis(e, base, &v)?;
    let n = inventory(e)?;
    validate_evidence(&v, e, &n)?;
    let mut result = project(&v, &base.use_clock)?;
    let mut basis = json!({"input":v["input"],"uses_sha256":bounded::digest(inputs.context),"context_sha256":base.context().map(|c|&c.sha256),
 "as_of":base.use_clock,"rules":bounded::digest(n.rules_digest.as_bytes()),"scope":bounded::digest(n.scope.to_string().as_bytes()),
 "repository":n.repository_scope.as_deref().filter(|s|valid_scope(s)),"knowledge":base.knowledge().map(|k|&k.sha256),
 "policy":base.policy(),"model":base.model(),"catalog":base.catalog(),"evaluator":EVALUATOR,"standard":"IR8547-2026","input_version":v["version"]});
    basis["parts"] = part_digests(&v);
    result["basis"] = basis;
    result["coverage"] = coverage(&n);
    result["diagnostics"] = json!(diagnostics(&n));
    result["certificates_by_key"] = certificate_rows(&n, false);
    history::compare(
        &mut result,
        &v,
        &n,
        e,
        inputs.previous,
        inputs.previous_inventory,
    )?;
    validate_schema(&result, 0)?;
    encode(&result)?;
    Ok(result)
}

pub fn encode(v: &Value) -> Result<Vec<u8>> {
    use std::io::Write;
    struct Limited(Vec<u8>);
    impl Write for Limited {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            if b.len() > RESULT_LIMIT - self.0.len() {
                return Err(std::io::Error::other("resource_limit"));
            }
            self.0.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut writer = Limited(vec![]);
    serde_json::to_writer(&mut writer, v).map_err(|_| Error::ResourceLimit)?;
    Ok(writer.0)
}
