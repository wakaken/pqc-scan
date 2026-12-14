//! Opt-in, input-bound use assessment. Never collect or resolve external evidence.
use super::{bounded, parse_as_of, Error, InputFormat, MigrationAssessment, Result, SavedEvidence};
use crate::{
    identity::{safe_token, valid_scope},
    NativeScan,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::OnceLock,
};
mod decisions;
mod history;
pub(crate) mod timing;

pub const INPUT_LIMIT: usize = 1024 * 1024;
pub const RESULT_LIMIT: usize = 16 * INPUT_LIMIT;
pub const JSON: &str = "migration.use-assessment.v1.json";
pub const HTML: &str = "migration.use-assessment.html";
pub const MARKDOWN: &str = "migration.use-assessment.md";

pub fn read_context(path: &Path) -> Result<Vec<u8>> {
    Ok(bounded::read(path, INPUT_LIMIT)?.0)
}
pub fn read_previous(path: &Path) -> Result<Vec<u8>> {
    Ok(bounded::read(path, RESULT_LIMIT)?.0)
}
pub fn read_inventory(path: &Path) -> Result<Vec<u8>> {
    Ok(bounded::read(path, InputFormat::InventoryV1.byte_limit())?.0)
}

fn rows<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}
fn field<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
fn check(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidReference)
    }
}
fn id_map<'a>(v: &'a Value, k: &str) -> Result<BTreeMap<&'a str, &'a Value>> {
    let mut map = BTreeMap::new();
    for x in rows(v, k) {
        check(map.insert(field(x, "id"), x).is_none())?;
    }
    Ok(map)
}
fn validate_schema(value: &Value, version: u64) -> Result<()> {
    static SCHEMAS: [OnceLock<Result<jsonschema::Validator>>; 3] = [const { OnceLock::new() }; 3];
    let source = match version {
        1 => include_str!("../../../../../schemas/migration-uses-v1.schema.json"),
        2 => include_str!("../../../../../schemas/migration-uses-v2.schema.json"),
        0 => include_str!("../../../../../schemas/migration-use-assessment-v1.schema.json"),
        _ => return Err(Error::UnsupportedVersion),
    };
    let schema = SCHEMAS[version as usize]
        .get_or_init(|| {
            let v: Value = serde_json::from_str(source).map_err(|_| Error::InvalidInput)?;
            jsonschema::validator_for(&v).map_err(|_| Error::InvalidInput)
        })
        .as_ref()
        .map_err(|e| *e)?;
    if !schema.is_valid(value) {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn inventory(e: &SavedEvidence) -> Result<NativeScan> {
    if e.input().format != InputFormat::InventoryV1 {
        return Err(Error::UnsupportedFormat);
    }
    let bytes;
    let data = if let Some(original) = e.reprojection.as_ref().or(e.inventory_bytes.as_ref()) {
        original.0.as_ref()
    } else {
        bytes = read_inventory(e.path.as_deref().ok_or(Error::InputUnavailable)?)?;
        &bytes
    };
    if bounded::digest(data) != e.input().sha256 {
        return Err(Error::InputBindingMismatch);
    }
    serde_json::from_slice(data).map_err(|_| Error::InvalidInput)
}

fn coverage(n: &NativeScan) -> Value {
    let mut c = json!({});
    for (k, v) in n.coverage.as_object().into_iter().flatten() {
        if matches!(
            k.as_str(),
            "analysis_failed_files"
                | "analyzed_files"
                | "enumeration_failed_entries"
                | "excluded_enumerated_files"
                | "not_applicable_files"
                | "not_enumerated_population"
                | "partial_files"
                | "read_failed_files"
                | "read_ok_files"
                | "selected_files"
                | "unknown_files"
                | "unsupported_files"
        ) && (v.is_u64() || v.is_boolean())
        {
            c[k] = v.clone()
        }
    }
    c["status"] = json!(bounded::vocabulary(
        field(&n.coverage, "status"),
        &["complete_within_scope", "partial", "failed", "unknown"]
    ));
    c
}
// These labels are display-only. Never join them to the filesystem.
fn display_path(path: &str) -> bool {
    path.chars().count() <= 128
        && path.split('/').all(|part| {
            !matches!(part.trim_matches([' ', '　']), "" | "." | "..")
                && part.chars().all(|c| {
                    c.is_ascii_alphanumeric()
                        || matches!(c,
            '_'|'.'|'-'|' '|'　'|'ぁ'..='ゖ'|'゙'..='ヿ'|'㐀'..='䶿'|'一'..='鿿'|'々'|'〇'|'〆')
                })
        })
}
fn diagnostics(n: &NativeScan) -> Vec<Value> {
    n.diagnostics
        .iter()
        .map(|d| {
            let code = d["code"].as_str().filter(|s| {
                matches!(
                    *s,
                    "read_failed"
                        | "detector_failed"
                        | "detector_not_reported"
                        | "detector_unsupported"
                        | "detector_partial"
                        | "detector_truncated"
                        | "no_detectors"
                        | "excluded_path"
                        | "file_too_large"
                        | "metadata_failed"
                        | "enumeration_failed"
                )
            });
            json!({"code":code,"file":d["file"].as_str().filter(|s|display_path(s))})
        })
        .collect()
}
fn certificates(n: &NativeScan) -> BTreeMap<&str, BTreeSet<&str>> {
    let keys: BTreeSet<_> = n
        .assets
        .iter()
        .filter(|a| a.kind == "public_key")
        .map(|a| a.id.as_str())
        .collect();
    let mut map = BTreeMap::<_, BTreeSet<_>>::new();
    for a in n.assets.iter().filter(|a| a.kind == "certificate") {
        for r in &a.relations {
            if r.relationship == "subject_key" && keys.contains(r.target.as_str()) {
                map.entry(r.target.as_str())
                    .or_default()
                    .insert(a.id.as_str());
            }
        }
    }
    map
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
 "observations":entries,"coverage":coverage(&n),"diagnostics":diagnostics(&n),"as_of":e.collection_as_of()?});
    encode(&page)?;
    Ok(page)
}

fn normalize_integers(v: &mut Value) -> Result<()> {
    match v {
        Value::Number(n) if !n.is_u64() => {
            let value = n.as_f64().ok_or(Error::InvalidInput)?;
            if value.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&value) {
                return Err(Error::InvalidInput);
            }
            *v = json!(value as u32);
        }
        Value::Array(items) => {
            for item in items {
                normalize_integers(item)?;
            }
        }
        Value::Object(items) => {
            for item in items.values_mut() {
                normalize_integers(item)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn normalize(v: &mut Value) -> Result<()> {
    let version = v["version"]
        .as_f64()
        .filter(|v| v.fract() == 0.0)
        .map(|v| v as u64)
        .filter(|n| *n == 1 || *n == 2)
        .ok_or(Error::UnsupportedVersion)?;
    validate_schema(v, version)?;
    // JSON Schema accepts mathematically integral decimals and exponents.
    // All numeric fields in the validated use input are bounded integers.
    normalize_integers(v)?;
    let mut count = 0;
    for (name, items) in v.as_object_mut().ok_or(Error::InvalidInput)? {
        let Some(items) = items.as_array_mut() else {
            continue;
        };
        for x in items.iter_mut() {
            if name == "links" {
                let ids = x["evidence"].as_array_mut().ok_or(Error::InvalidInput)?;
                count += ids.len();
                if count > 8192 {
                    return Err(Error::ResourceLimit);
                }
                ids.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
                ids.dedup();
            }
            for k in ["conditions", "horizons"] {
                if let Some(values) = x.get_mut(k).and_then(Value::as_array_mut) {
                    let key = if k == "conditions" { "name" } else { "id" };
                    values.sort_by(|a, b| field(a, key).cmp(field(b, key)));
                    check(!values.windows(2).any(|w| w[0][key] == w[1][key]))?;
                }
            }
        }
        if name == "links" {
            let mut grouped = BTreeMap::<_, BTreeSet<String>>::new();
            for item in items.drain(..) {
                let key = ["use", "caller", "site"].map(|k| field(&item, k).to_owned());
                grouped.entry(key).or_default().extend(
                    rows(&item, "evidence")
                        .iter()
                        .map(|r| r.as_str().unwrap().to_owned()),
                );
            }
            for (key, ids) in grouped {
                let mut link = json!({"evidence":ids});
                for (k, val) in ["use", "caller", "site"].into_iter().zip(key) {
                    if !val.is_empty() {
                        link[k] = Value::String(val);
                    }
                }
                items.push(link);
            }
        } else {
            let key = if name == "matches" {
                "current_use"
            } else {
                "id"
            };
            items.sort_by(|a, b| field(a, key).cmp(field(b, key)));
            check(!items.windows(2).any(|w| w[0][key] == w[1][key]))?;
        }
    }
    Ok(())
}

#[derive(Default)]
struct Counts<'a> {
    registered: usize,
    confirmed: usize,
    retired: usize,
    unknown: usize,
    conflict: usize,
    sites: BTreeSet<&'a str>,
    findings: BTreeSet<&'a str>,
}

pub struct UseInputs<'a> {
    pub context: &'a [u8],
    pub previous: Option<&'a [u8]>,
    pub previous_inventory: Option<&'a [u8]>,
}

fn validate_evidence(v: &Value, e: &SavedEvidence, n: &NativeScan) -> Result<()> {
    let observations: BTreeSet<_> = n.observations.iter().map(|o| o.id.as_str()).collect();
    let mut pairs = BTreeSet::new();
    for x in id_map(v, "evidence")?.values() {
        let obs = field(x, "observation");
        check(observations.contains(obs) && pairs.insert((obs, field(x, "finding"))))?;
        if let Some(f) = x["finding"].as_str() {
            check(e.has_finding(obs, f))?;
        }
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
    let n = inventory(e)?;
    validate_evidence(&v, e, &n)?;
    let mut result = project(&v, &base.use_clock)?;
    let mut basis = json!({"input":v["input"],"uses_sha256":bounded::digest(inputs.context),"context_sha256":base.context().map(|c|&c.sha256),
 "as_of":base.use_clock,"rules":bounded::digest(n.rules_digest.as_bytes()),"scope":bounded::digest(n.scope.to_string().as_bytes()),
 "repository":n.repository_scope.as_deref().filter(|s|valid_scope(s)),"knowledge":base.knowledge().map(|k|&k.sha256),
 "policy":base.policy(),"model":base.model(),"catalog":base.catalog(),"evaluator":env!("CARGO_PKG_VERSION"),"standard":"IR8547-2026","input_version":v["version"]});
    basis["parts"] = part_digests(&v);
    result["basis"] = basis;
    result["coverage"] = coverage(&n);
    result["diagnostics"] = json!(diagnostics(&n));
    result["certificates_by_key"] = certificate_rows(&n);
    history::compare(&mut result, &v, &n, e, inputs)?;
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

fn part_digests(v: &Value) -> Value {
    let mut parts = json!({});
    for key in [
        "scopes",
        "uses",
        "locations",
        "links",
        "evidence",
        "records",
        "policies",
        "options",
        "trials",
        "equivalences",
        "timing",
    ] {
        parts[key] = json!(bounded::digest(
            rows(v, key)
                .iter()
                .map(Value::to_string)
                .collect::<String>()
                .as_bytes()
        ));
    }
    parts
}
fn project(v: &Value, as_of: &str) -> Result<Value> {
    let scopes = id_map(v, "scopes")?;
    let mut identities = BTreeSet::new();
    for scope in scopes.values() {
        check(identities.insert(
            ["system", "environment", "configuration", "party"].map(|key| field(scope, key)),
        ))?;
    }
    let uses = id_map(v, "uses")?;
    let locations = id_map(v, "locations")?;
    for loc in locations.values() {
        check(display_path(field(loc, "path")))?;
    }
    let evidence = id_map(v, "evidence")?;

    let mut linked = BTreeMap::<_, Vec<Value>>::new();
    let mut unassigned = vec![];
    let mut selected = BTreeSet::new();
    let mut counts = BTreeMap::<_, Counts>::new();
    for link in rows(v, "links") {
        for k in ["caller", "site"] {
            if let Some(id) = link[k].as_str() {
                check(locations.contains_key(id))?;
            }
        }
        let mut refs = vec![];
        for id in rows(link, "evidence") {
            let id = id.as_str().ok_or(Error::InvalidInput)?;
            refs.push((id, evidence.get(id).ok_or(Error::InvalidReference)?));
            selected.insert(id);
        }
        let Some(id) = link["use"].as_str() else {
            unassigned.push(link.clone());
            continue;
        };
        let u = uses.get(id).ok_or(Error::InvalidReference)?;
        let c = counts.entry(field(u, "scope")).or_default();
        if let Some(site) = link["site"].as_str() {
            c.sites.insert(site);
        }
        for (_, x) in refs {
            if let Some(f) = x["finding"].as_str() {
                c.findings.insert(f);
            }
        }
        let mut item = link.clone();
        item.as_object_mut().unwrap().remove("use");
        linked.entry(id).or_default().push(item);
    }
    for id in evidence.keys().filter(|k| !selected.contains(**k)) {
        unassigned.push(json!({"evidence":[id],"unlinked":true}));
    }
    let mut identities = BTreeSet::new();
    let mut results = vec![];
    let facts = decisions::Facts::new(v, as_of)?;
    for (id, u) in uses {
        let scope = field(u, "scope");
        check(
            scopes.contains_key(scope)
                && identities.insert((
                    scope,
                    field(u, "operation"),
                    field(u, "role"),
                    field(u, "peer"),
                )),
        )?;
        let c = counts.entry(scope).or_default();
        c.registered += 1;
        let mut item = facts.evaluate(u)?;
        match field(&item, "confirmation") {
            "active" => c.confirmed += 1,
            "unused" => c.retired += 1,
            "conflict" => c.conflict += 1,
            _ => c.unknown += 1,
        }
        let links = linked.remove(id).unwrap_or_default();
        item["inference"] = json!(if links.is_empty() {
            "no_link"
        } else if links.iter().any(|l| l["caller"].is_null()) {
            "caller_unknown"
        } else {
            "declared_link"
        });
        item["links"] = json!(links);
        results.push(item);
    }
    let mut summaries = vec![];
    for (id, s) in scopes {
        let c = counts.remove(id).unwrap_or_default();
        let mut s = s.clone();
        s.as_object_mut().unwrap().extend(json!({"registered":c.registered,"confirmed":c.confirmed,"retired":c.retired,"unknown":c.unknown,"conflict":c.conflict,"sites":c.sites.len(),"findings":c.findings.len()}).as_object().unwrap().clone());
        summaries.push(s);
    }

    let mut output = json!({"format":"pqc-scan.migration-use-assessment","version":1,
        "locations":v["locations"],"evidence":v["evidence"]});
    output["sources"] = Value::Array(facts.sources);
    output["scopes"] = Value::Array(summaries);
    output["uses"] = Value::Array(results);
    output["unattributed"] = Value::Array(unassigned);
    Ok(output)
}

fn certificate_rows(n: &NativeScan) -> Value {
    json!(certificates(n)
        .into_iter()
        .map(|(k, v)| json!({"key":k,"certificates":v}))
        .collect::<Vec<_>>())
}
