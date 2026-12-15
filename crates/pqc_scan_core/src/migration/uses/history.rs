//! Prior reports are comparison material, never a source of current facts.
use super::{
    bounded,
    input::{check, field, id_map, rows},
    parse_as_of,
    projection::{
        certificate_rows, coverage, decode_inventory, diagnostics, display_path, normalize,
        part_digests, project, validate_evidence, validate_schema, EVALUATOR, RESULT_LIMIT,
    },
    Error, InputFormat, Result, SavedEvidence,
};
use crate::diff::{self, ChangeStatus};
use crate::{
    identity::{safe_token, valid_scope},
    NativeScan,
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct InventoryChanges<'a> {
    renewed: BTreeMap<String, String>,
    rules: BTreeSet<&'a str>,
    added: Option<usize>,
    assets: Option<usize>,
}

pub(super) fn compare(
    out: &mut Value,
    v: &Value,
    scan: &NativeScan,
    evidence: &SavedEvidence,
    previous_result_bytes: Option<&[u8]>,
    previous_inventory: Option<&[u8]>,
) -> Result<()> {
    let matches = rows(v, "matches");
    let Some(bytes) = previous_result_bytes else {
        return check(matches.is_empty() && previous_inventory.is_none());
    };
    let prev = previous_result(bytes)?;
    let previous = bounded::digest(bytes);
    let a = &prev["basis"];
    let b = &out["basis"];
    let same = a["input"] == b["input"];
    if same {
        validate_inventory(&prev, evidence, scan)?;
    }
    let same_scope = same || same_repository(a, b);
    let comparisons = reviewed_uses(&prev, out, matches, &previous, same, same_scope)?;
    let delta = inventory_changes(&prev, b, scan, previous_inventory, same_scope)?;
    let (pairs, unmatched, unchanged_evidence) =
        compare_links(&comparisons, &prev, out, &delta.renewed)?;
    let changes = changed_conditions(a, b, unchanged_evidence);
    let missing_inventory = !same && previous_inventory.is_none();
    let reason = comparisons.reason(&changes, &unmatched, &pairs, missing_inventory, &delta);
    let replay = replay_status(&prev, out, &changes);
    out["comparison"] = json!({
     "previous":previous,"reason":reason,"changes":changes,"replay":replay,
     "uses":pairs,"unmatched":unmatched,"rules":delta.rules,"added":delta.added,"asset_changes":delta.assets
    });
    Ok(())
}

fn same_repository(a: &Value, b: &Value) -> bool {
    a["repository"].as_str().is_some_and(valid_scope)
        && a["repository"] == b["repository"]
        && a["scope"] == b["scope"]
}
fn unchanged_observations(
    prior: &NativeScan,
    scan: &NativeScan,
    report: &diff::DiffReport,
) -> BTreeMap<String, String> {
    let mut renewed = BTreeMap::new();
    // Run-local observation IDs change even if the referenced evidence did not.
    // Require a unique unchanged occurrence and the exact same target position.
    let before: BTreeMap<_, _> = prior
        .observations
        .iter()
        .map(|o| (&o.id, &o.target))
        .collect();
    let after: BTreeMap<_, _> = scan
        .observations
        .iter()
        .map(|o| (&o.id, &o.target))
        .collect();
    for change in &report.occurrences {
        let (ChangeStatus::Unchanged, [x], [y]) = (
            change.status,
            change.before_ids.as_slice(),
            change.after_ids.as_slice(),
        ) else {
            continue;
        };
        let (Some(left), Some(right)) = (before.get(x), after.get(y)) else {
            continue;
        };
        if left == right {
            renewed.insert(x.clone(), y.clone());
        }
    }
    renewed
}

fn inventory_changes<'a>(
    prev: &Value,
    b: &Value,
    scan: &'a NativeScan,
    raw: Option<&[u8]>,
    same_scope: bool,
) -> Result<InventoryChanges<'a>> {
    let Some(raw) = raw else {
        return Ok(InventoryChanges::default());
    };
    if bounded::digest(raw) != prev["basis"]["input"]["sha256"] {
        return Err(Error::InputBindingMismatch);
    }
    let original = SavedEvidence::from_bytes(raw, InputFormat::InventoryV1)?;
    let prior = decode_inventory(raw, &original)?;
    validate_inventory(prev, &original, &prior)?;
    if !same_scope || b["repository"].is_null() {
        return Ok(InventoryChanges::default());
    }
    let report =
        diff::compare(&prior, scan, field(b, "repository")).map_err(|_| Error::InvalidReference)?;

    Ok(summarize_changes(&prior, scan, &report))
}
fn summarize_changes<'a>(
    prior: &NativeScan,
    scan: &'a NativeScan,
    report: &diff::DiffReport,
) -> InventoryChanges<'a> {
    let renewed = unchanged_observations(prior, scan, report);
    let mut rules = BTreeSet::new();
    let ids = report
        .occurrences
        .iter()
        .filter(|x| x.status == ChangeStatus::Added)
        .flat_map(|x| &x.after_ids)
        .collect::<BTreeSet<_>>();
    let added = Some(ids.len());
    let assets = Some(
        report
            .assets
            .iter()
            .filter(|x| {
                matches!(
                    x.status,
                    ChangeStatus::Added | ChangeStatus::Changed | ChangeStatus::Removed
                )
            })
            .count(),
    );
    if report.drift == ["rules_digest_changed"] {
        let old_rules = prior
            .observations
            .iter()
            .filter_map(|x| x.rule_id.as_deref())
            .collect::<BTreeSet<_>>();
        rules.extend(
            scan.observations
                .iter()
                .filter(|o| ids.contains(&o.id))
                .filter_map(|o| o.rule_id.as_deref())
                .filter(|r| safe_token(r) && !old_rules.contains(r)),
        );
    }

    InventoryChanges {
        renewed,
        rules,
        added,
        assets,
    }
}

type Index<'a> = BTreeMap<&'a str, &'a Value>;
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct PreviousUse<'a>(&'a str);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct CurrentUse<'a>(&'a str);

#[derive(serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum ChangeReason {
    ScopeUnmatched,
    PolicyChanged,
    SameConditions,
    PreviousInventoryNeeded,
    NewDetectionsWithRuleChange,
    Undetermined,
}

struct ReviewedUses<'a> {
    old: Index<'a>,
    current: Index<'a>,
    old_scopes: Index<'a>,
    current_scopes: Index<'a>,
    mapping: BTreeMap<CurrentUse<'a>, PreviousUse<'a>>,
    seen: BTreeSet<PreviousUse<'a>>,
    same: bool,
    same_scope: bool,
}
fn reviewed_uses<'a>(
    prev: &'a Value,
    out: &'a Value,
    matches: &'a [Value],
    previous: &str,
    same: bool,
    same_scope: bool,
) -> Result<ReviewedUses<'a>> {
    let old = id_map(prev, "uses")?;
    let current = id_map(out, "uses")?;
    let old_scopes = id_map(prev, "scopes")?;
    let current_scopes = id_map(out, "scopes")?;
    let mut reviewed = ReviewedUses {
        old,
        current,
        old_scopes,
        current_scopes,
        mapping: BTreeMap::new(),
        seen: BTreeSet::new(),
        same,
        same_scope,
    };
    reviewed.apply_matches(out, matches, previous)?;
    Ok(reviewed)
}

fn compare_links<'a>(
    reviewed: &ReviewedUses<'a>,
    prev: &Value,
    out: &Value,
    renewed: &BTreeMap<String, String>,
) -> Result<(Vec<Value>, BTreeSet<&'a str>, bool)> {
    let old_evidence = id_map(prev, "evidence")?;
    let evidence = id_map(out, "evidence")?;
    let same_evidence = |id: &str| {
        let (Some(x), Some(y)) = (old_evidence.get(id), evidence.get(id)) else {
            return false;
        };
        x == y
            || (x["finding"] == y["finding"]
                && renewed
                    .get(field(x, "observation"))
                    .is_some_and(|mapped| mapped == field(y, "observation")))
    };

    let (pairs, unmatched) = reviewed.pairs(prev, out, same_evidence)?;
    let unchanged_evidence =
        old_evidence.len() == evidence.len() && evidence.keys().all(|id| same_evidence(id));
    Ok((pairs, unmatched, unchanged_evidence))
}

impl<'a> ReviewedUses<'a> {
    fn reason(
        &self,
        changes: &[&'static str],
        unmatched: &BTreeSet<&str>,
        pairs: &[Value],
        missing_inventory: bool,
        delta: &InventoryChanges<'_>,
    ) -> ChangeReason {
        let comparable = self.same_scope && unmatched.is_empty() && pairs.len() == self.old.len();
        if !comparable {
            ChangeReason::ScopeUnmatched
        } else if changes == ["policies"] {
            ChangeReason::PolicyChanged
        } else if changes.is_empty() {
            ChangeReason::SameConditions
        } else if missing_inventory {
            ChangeReason::PreviousInventoryNeeded
        } else if !delta.rules.is_empty() && changes.iter().all(|s| matches!(*s, "input" | "rules"))
        {
            ChangeReason::NewDetectionsWithRuleChange
        } else {
            ChangeReason::Undetermined
        }
    }
    fn apply_matches(&mut self, out: &Value, matches: &'a [Value], previous: &str) -> Result<()> {
        let now = parse_as_of(field(&out["basis"], "as_of"))?;

        for m in matches {
            let x = PreviousUse(field(m, "previous_use"));
            let y = CurrentUse(field(m, "current_use"));
            check(
                m["previous_result_sha256"] == previous
                    && self.old.contains_key(x.0)
                    && self.current.contains_key(y.0)
                    && self.seen.insert(x),
            )?;
            if parse_as_of(field(m, "reviewed_at"))? > now {
                return Err(Error::InvalidTime);
            }
            self.mapping.insert(y, x);
        }

        Ok(())
    }
    fn compatible(&self, p: &Value, u: &Value) -> Result<bool> {
        let before = self
            .old_scopes
            .get(field(p, "scope"))
            .ok_or(Error::InvalidReference)?;
        let now = self
            .current_scopes
            .get(field(u, "scope"))
            .ok_or(Error::InvalidReference)?;
        Ok(self.same_scope
            && ["operation", "role", "peer"].iter().all(|k| p[*k] == u[*k])
            && ["system", "environment", "configuration", "party"]
                .iter()
                .all(|k| before[*k] == now[*k]))
    }
    fn pairs(
        &self,
        prev: &Value,
        out: &Value,
        same_evidence: impl Fn(&str) -> bool,
    ) -> Result<(Vec<Value>, BTreeSet<&'a str>)> {
        let old_locations = id_map(prev, "locations")?;
        let locations = id_map(out, "locations")?;
        let mut pairs = vec![];
        let mut unmatched = BTreeSet::new();
        let mut remaining: BTreeSet<_> = self.old.keys().copied().collect();
        for (id, u) in &self.current {
            let source = self.mapping.get(&CurrentUse(id)).copied().or_else(|| {
                (self.same && !self.seen.contains(&PreviousUse(id))).then_some(PreviousUse(id))
            });
            let Some(p) = source.and_then(|x| self.old.get(x.0)) else {
                unmatched.insert(*id);
                continue;
            };
            if !self.compatible(p, u)? {
                unmatched.insert(*id);
                continue;
            }
            remaining.remove(field(p, "id"));
            let changed = changed_fields(p, u, &old_locations, &locations, &same_evidence);
            pairs.push(
                json!({"previous_use":p["id"],"current_use":id,"changed":changed,
   "before":p["need"]["margin_months"],"after":u["need"]["margin_months"]}),
            );
        }
        unmatched.extend(remaining);

        Ok((pairs, unmatched))
    }
}

fn changed_fields(
    p: &Value,
    u: &Value,
    old_locations: &Index<'_>,
    locations: &Index<'_>,
    same_evidence: &impl Fn(&str) -> bool,
) -> Vec<&'static str> {
    let changed_link = rows(u, "links").iter().any(|l| {
        ["caller", "site"]
            .iter()
            .filter_map(|key| l[key].as_str())
            .any(|id| locations.get(id) != old_locations.get(id))
            || rows(l, "evidence")
                .iter()
                .filter_map(Value::as_str)
                .any(|id| !same_evidence(id))
    });
    [
        "confirmation",
        "links",
        "need",
        "hndl",
        "options",
        "operations",
    ]
    .into_iter()
    .filter(|k| p[*k] != u[*k] || (*k == "links" && changed_link))
    .collect::<Vec<_>>()
}
fn changed_conditions(a: &Value, b: &Value, unchanged_evidence: bool) -> Vec<&'static str> {
    let mut changes = vec![];
    for key in [
        "input",
        "input_version",
        "as_of",
        "scope",
        "context_sha256",
        "rules",
        "knowledge",
        "standard",
        "catalog",
        "policy",
        "model",
        "evaluator",
    ] {
        if a[key] != b[key] {
            changes.push(key);
        }
    }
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
        if key == "evidence" && unchanged_evidence {
            continue;
        }
        if a["parts"][key] != b["parts"][key] {
            changes.push(key);
        }
    }

    changes
}
fn replay_status(prev: &Value, out: &Value, changes: &[&str]) -> &'static str {
    if !changes.is_empty() {
        "original_conditions_needed"
    } else if [
        "uses",
        "scopes",
        "coverage",
        "diagnostics",
        "sources",
        "certificates_by_key",
        "locations",
        "evidence",
        "unattributed",
    ]
    .iter()
    .all(|k| prev[*k] == out[*k])
    {
        "matched"
    } else {
        "different"
    }
}

// Rebuild the typed declarations to check cross-references and scope totals.
// Nothing from this document is allowed to supply a current declaration.
fn previous_result(bytes: &[u8]) -> Result<Value> {
    let prev = bounded::parse(bytes, RESULT_LIMIT)?;
    validate_schema(&prev, 0)?;
    validate_previous(&prev)?;
    Ok(prev)
}
fn validate_previous(prev: &Value) -> Result<()> {
    let basis = &prev["basis"];
    check(
        rows(prev, "diagnostics")
            .iter()
            .all(|d| d["file"].as_str().is_none_or(display_path)),
    )?;
    let when = field(basis, "as_of");
    let mut v = json!({"format":"pqc-scan.migration-uses","version":basis["input_version"],"input":basis["input"],"scopes":[],"uses":[],"links":[],"locations":prev["locations"],"evidence":prev["evidence"]});
    restore_declarations(&mut v, prev);
    restore_sources(&mut v, prev)?;
    normalize(&mut v)?;
    check(part_digests(&v) == basis["parts"])?;
    let rebuilt = project(&v, when)?;
    compare_projection(prev, &rebuilt)
}
fn compare_projection(prev: &Value, rebuilt: &Value) -> Result<()> {
    for (k, v) in rebuilt.as_object().unwrap() {
        if prev["basis"]["evaluator"] == EVALUATOR || k != "uses" {
            check(prev[k] == *v)?;
        } else {
            // An older evaluator may reach a different decision. Its references
            // must still resolve to declarations of the right kind and use.
            validate_older(prev, rebuilt)?;
        }
    }
    Ok(())
}
fn restore_declarations(v: &mut Value, prev: &Value) {
    for (group, keys) in [
        (
            "scopes",
            &["id", "system", "environment", "configuration", "party"][..],
        ),
        ("uses", &["id", "scope", "operation", "role", "peer"][..]),
    ] {
        for row in rows(prev, group) {
            let mut original = json!({});
            for k in keys {
                if let Some(val) = row.get(k) {
                    original[*k] = val.clone();
                }
            }
            v[group].as_array_mut().unwrap().push(original);
            for link in rows(row, "links") {
                let mut l = link.clone();
                l["use"] = row["id"].clone();
                v["links"].as_array_mut().unwrap().push(l);
            }
        }
    }
}
fn restore_sources(v: &mut Value, prev: &Value) -> Result<()> {
    for l in rows(prev, "unattributed")
        .iter()
        .filter(|l| l["unlinked"] != true)
    {
        v["links"].as_array_mut().unwrap().push(l.clone());
    }
    for s in rows(prev, "sources") {
        let k = field(s, "group");
        check(matches!(
            k,
            "records" | "policies" | "timing" | "options" | "trials" | "equivalences"
        ))?;
        if v[k].is_null() {
            v[k] = json!([]);
        }
        v[k].as_array_mut().unwrap().push(s["assertion"].clone());
    }
    Ok(())
}
fn validate_older(prev: &Value, rebuilt: &Value) -> Result<()> {
    for (old, new) in rows(prev, "uses").iter().zip(rows(rebuilt, "uses")) {
        for key in ["id", "record_ids", "links"] {
            check(old[key] == new[key])?;
        }
        for key in ["timing", "policy"] {
            check(old["need"][key] == new["need"][key])?;
        }
        validate_options(old, new)?;
    }
    Ok(())
}
fn validate_options(old: &Value, new: &Value) -> Result<()> {
    check(rows(old, "options").len() == rows(new, "options").len())?;
    for (a, b) in rows(old, "options").iter().zip(rows(new, "options")) {
        for key in ["id", "peer_use", "alternative"] {
            check(a[key] == b[key])?;
        }
        check(rows(a, "tests").len() == rows(b, "tests").len())?;
        for (x, y) in rows(a, "tests").iter().zip(rows(b, "tests")) {
            for key in ["id", "scope", "condition", "review"] {
                check(x[key] == y[key])?;
            }
        }
    }
    Ok(())
}
fn validate_inventory(prev: &Value, e: &SavedEvidence, n: &NativeScan) -> Result<()> {
    validate_evidence(prev, e, n)?;
    check(
        prev["coverage"] == coverage(n)
            && prev["diagnostics"] == json!(diagnostics(n))
            && prev["certificates_by_key"]
                == certificate_rows(
                    n,
                    matches!(field(&prev["basis"], "evaluator"), "0.6.0" | "0.6.1"),
                ),
    )?;
    let b = &prev["basis"];
    check(
        b["rules"] == bounded::digest(n.rules_digest.as_bytes())
            && b["scope"] == bounded::digest(n.scope.to_string().as_bytes())
            && b["repository"].as_str() == n.repository_scope.as_deref().filter(|s| valid_scope(s)),
    )
}
