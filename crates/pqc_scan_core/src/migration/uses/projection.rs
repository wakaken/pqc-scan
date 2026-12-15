//! Projection shared by current assessments and historical replay.
//! Accept only supplied bytes. Selecting or opening a path belongs to the caller.
use super::{
    bounded,
    decisions::Confirmation,
    declarations,
    input::{check, field, id_map, rows},
    Error, Result, SavedEvidence,
};
use crate::NativeScan;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

pub(super) const EVALUATOR: &str = concat!(env!("CARGO_PKG_VERSION"), "-uses.2");
pub const INPUT_LIMIT: usize = 1024 * 1024;
pub const RESULT_LIMIT: usize = 16 * INPUT_LIMIT;
fn compile_schema(source: &str) -> Result<jsonschema::Validator> {
    let v: Value = serde_json::from_str(source).map_err(|_| Error::InvalidInput)?;
    jsonschema::validator_for(&v).map_err(|_| Error::InvalidInput)
}
pub(super) fn validate_schema(value: &Value, version: u64) -> Result<()> {
    static SCHEMAS: [OnceLock<Result<jsonschema::Validator>>; 3] = [const { OnceLock::new() }; 3];
    let source = match version {
        1 => include_str!("../../../../../schemas/migration-uses-v1.schema.json"),
        2 => include_str!("../../../../../schemas/migration-uses-v2.schema.json"),
        0 => include_str!("../../../../../schemas/migration-use-assessment-v1.schema.json"),
        _ => return Err(Error::UnsupportedVersion),
    };
    let schema = SCHEMAS[version as usize]
        .get_or_init(|| compile_schema(source))
        .as_ref()
        .map_err(|e| *e)?;
    if !schema.is_valid(value) {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

pub(super) fn decode_inventory(data: &[u8], e: &SavedEvidence) -> Result<NativeScan> {
    if bounded::digest(data) != e.input().sha256 {
        return Err(Error::InputBindingMismatch);
    }
    serde_json::from_slice(data).map_err(|_| Error::InvalidInput)
}

pub(super) fn coverage(n: &NativeScan) -> Value {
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
pub(super) fn display_path(path: &str) -> bool {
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
pub(super) fn diagnostics(n: &NativeScan) -> Vec<Value> {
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
fn certificates(n: &NativeScan, legacy: bool) -> BTreeMap<&str, BTreeSet<&str>> {
    let keys: BTreeSet<_> = n
        .assets
        .iter()
        .filter(|a| a.kind == "public_key")
        .map(|a| a.id.as_str())
        .collect();
    let mut map = BTreeMap::<_, BTreeSet<_>>::new();
    for a in n.assets.iter().filter(|a| a.kind == "certificate") {
        let refs = a
            .relations
            .iter()
            .filter(|r| r.relationship == "subject_key");
        // The pre-revision projection is only used to validate a historical receipt.
        if !legacy && refs.clone().take(2).count() != 1 {
            continue;
        }
        for r in refs {
            if keys.contains(r.target.as_str()) {
                map.entry(r.target.as_str())
                    .or_default()
                    .insert(a.id.as_str());
            }
        }
    }
    map
}

fn normalize_integers(v: &mut Value) -> Result<()> {
    match v {
        Value::Number(n) if !n.is_u64() => {
            *v = json!(integral(n)?);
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

pub(super) fn normalize(v: &mut Value) -> Result<()> {
    let version = input_version(v)?;
    validate_schema(v, version)?;
    // JSON Schema accepts mathematically integral decimals and exponents.
    // All numeric fields in the validated use input are bounded integers.
    normalize_integers(v)?;

    for (name, value) in v.as_object_mut().ok_or(Error::InvalidInput)? {
        let Some(items) = value.as_array_mut() else {
            continue;
        };
        if name == "links" {
            normalize_links(items)?;
            continue;
        }
        normalize_rows(name, items)?;
    }
    Ok(())
}
fn normalize_rows(name: &str, items: &mut [Value]) -> Result<()> {
    for x in items.iter_mut() {
        for (k, key) in [("conditions", "name"), ("horizons", "id")] {
            if let Some(values) = x.get_mut(k).and_then(Value::as_array_mut) {
                sort_unique(values, key)?;
            }
        }
    }
    sort_unique(
        items,
        if name == "matches" {
            "current_use"
        } else {
            "id"
        },
    )?;
    Ok(())
}
fn input_version(v: &Value) -> Result<u64> {
    v["version"]
        .as_f64()
        .filter(|v| v.fract() == 0.0)
        .map(|v| v as u64)
        .filter(|n| *n == 1 || *n == 2)
        .ok_or(Error::UnsupportedVersion)
}
fn integral(n: &serde_json::Number) -> Result<u32> {
    let value = n.as_f64().ok_or(Error::InvalidInput)?;
    if value.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&value) {
        return Err(Error::InvalidInput);
    }
    Ok(value as u32)
}
fn sort_unique(items: &mut [Value], key: &str) -> Result<()> {
    items.sort_by(|a, b| field(a, key).cmp(field(b, key)));
    check(!items.windows(2).any(|w| w[0][key] == w[1][key]))
}
fn normalize_links(items: &mut Vec<Value>) -> Result<()> {
    // Charge every submitted reference before collapsing duplicates.
    let mut count = 0;
    let mut grouped = BTreeMap::<_, BTreeSet<String>>::new();
    const ENDPOINTS: [&str; 3] = ["use", "caller", "site"];
    for item in items.drain(..) {
        let ids = item["evidence"].as_array().ok_or(Error::InvalidInput)?;
        count += ids.len();
        if count > 8192 {
            return Err(Error::ResourceLimit);
        }
        let key = ENDPOINTS.map(|k| field(&item, k).to_owned());
        grouped
            .entry(key)
            .or_default()
            .extend(ids.iter().map(|r| r.as_str().unwrap().to_owned()));
    }
    for (key, ids) in grouped {
        let mut link = json!({"evidence":ids});
        for (k, val) in ENDPOINTS.into_iter().zip(key) {
            if !val.is_empty() {
                link[k] = Value::String(val);
            }
        }
        items.push(link);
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

pub(super) fn validate_evidence(v: &Value, e: &SavedEvidence, n: &NativeScan) -> Result<()> {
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

pub(super) fn part_digests(v: &Value) -> Value {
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
type Index<'a> = BTreeMap<&'a str, &'a Value>;
fn unique_scopes(v: &Value) -> Result<Index<'_>> {
    let scopes = id_map(v, "scopes")?;
    let mut identities = BTreeSet::new();
    for scope in scopes.values() {
        check(identities.insert(
            ["system", "environment", "configuration", "party"].map(|key| field(scope, key)),
        ))?;
    }
    Ok(scopes)
}
struct Links<'a> {
    counts: BTreeMap<&'a str, Counts<'a>>,
    linked: BTreeMap<&'a str, Vec<Value>>,
    unassigned: Vec<Value>,
}
fn link_references<'a>(
    link: &'a Value,
    locations: &Index<'_>,
    evidence: &Index<'a>,
    selected: &mut BTreeSet<&'a str>,
) -> Result<Vec<&'a Value>> {
    for k in ["caller", "site"] {
        if let Some(id) = link[k].as_str() {
            check(locations.contains_key(id))?;
        }
    }
    let mut refs = vec![];
    for id in rows(link, "evidence") {
        let id = id.as_str().ok_or(Error::InvalidInput)?;
        refs.push(*evidence.get(id).ok_or(Error::InvalidReference)?);
        selected.insert(id);
    }
    Ok(refs)
}
impl<'a> Counts<'a> {
    fn record_link(&mut self, link: &'a Value, refs: Vec<&'a Value>) {
        if let Some(site) = link["site"].as_str() {
            self.sites.insert(site);
        }
        for x in refs {
            if let Some(f) = x["finding"].as_str() {
                self.findings.insert(f);
            }
        }
    }
}
fn collect_links<'a>(v: &'a Value, uses: &Index<'a>) -> Result<Links<'a>> {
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
        let refs = link_references(link, &locations, &evidence, &mut selected)?;
        let Some(id) = link["use"].as_str() else {
            unassigned.push(link.clone());
            continue;
        };
        let u = uses.get(id).ok_or(Error::InvalidReference)?;
        let c = counts.entry(field(u, "scope")).or_default();
        c.record_link(link, refs);
        let mut item = link.clone();
        item.as_object_mut().unwrap().remove("use");
        linked.entry(id).or_default().push(item);
    }
    for id in evidence.keys().filter(|k| !selected.contains(**k)) {
        unassigned.push(json!({"evidence":[id],"unlinked":true}));
    }
    Ok(Links {
        counts,
        linked,
        unassigned,
    })
}
fn assess_operation(
    facts: &declarations::Facts<'_>,
    u: &Value,
    c: &mut Counts<'_>,
    links: Vec<Value>,
) -> Result<Value> {
    c.registered += 1;
    let assessment = facts.evaluate(u)?;
    match assessment.confirmation {
        Confirmation::Active => c.confirmed += 1,
        Confirmation::Unused => c.retired += 1,
        Confirmation::Conflict => c.conflict += 1,
        Confirmation::Unknown => c.unknown += 1,
    }

    let mut item = json!(assessment);
    item.as_object_mut()
        .ok_or(Error::InvalidReference)?
        .extend(u.as_object().ok_or(Error::InvalidReference)?.clone());
    item["inference"] = json!(if links.is_empty() {
        "no_link"
    } else if links.iter().any(|l| l["caller"].is_null()) {
        "caller_unknown"
    } else {
        "declared_link"
    });
    item["links"] = json!(links);

    Ok(item)
}
pub(super) fn project(v: &Value, as_of: &str) -> Result<Value> {
    let scopes = unique_scopes(v)?;
    let uses = id_map(v, "uses")?;
    let Links {
        mut counts,
        mut linked,
        unassigned,
    } = collect_links(v, &uses)?;
    let mut identities = BTreeSet::new();
    let mut results = vec![];
    let facts = declarations::Facts::new(v, as_of)?;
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
        let item = assess_operation(
            &facts,
            u,
            counts.entry(scope).or_default(),
            linked.remove(id).unwrap_or_default(),
        )?;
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

pub(super) fn certificate_rows(n: &NativeScan, legacy: bool) -> Value {
    json!(certificates(n, legacy)
        .into_iter()
        .map(|(k, v)| json!({"key":k,"certificates":v}))
        .collect::<Vec<_>>())
}
