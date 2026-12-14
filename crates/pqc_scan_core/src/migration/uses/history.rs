//! Prior reports are comparison material, never a source of current facts.
use super::*;
use crate::diff::{self, ChangeStatus};

pub(super) fn compare(
    out: &mut Value,
    v: &Value,
    scan: &NativeScan,
    evidence: &SavedEvidence,
    input: UseInputs<'_>,
) -> Result<()> {
    let matches = rows(v, "matches");
    let Some(bytes) = input.previous else {
        return check(matches.is_empty() && input.previous_inventory.is_none());
    };
    let prev = bounded::parse(bytes, RESULT_LIMIT)?;
    validate_schema(&prev, 0)?;
    validate_previous(&prev)?;
    let previous = bounded::digest(bytes);
    let a = &prev["basis"];
    let b = &out["basis"];
    let same = a["input"] == b["input"];
    if same {
        validate_inventory(&prev, evidence, scan)?;
    }
    let same_scope = same
        || (a["repository"].as_str().is_some_and(valid_scope)
            && a["repository"] == b["repository"]
            && a["scope"] == b["scope"]);
    let old = id_map(&prev, "uses")?;
    let current = id_map(out, "uses")?;
    let old_scopes = id_map(&prev, "scopes")?;
    let current_scopes = id_map(out, "scopes")?;
    let now = parse_as_of(field(b, "as_of"))?;
    let mut mapping = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for m in matches {
        let x = field(m, "previous_use");
        let y = field(m, "current_use");
        check(
            m["previous_result_sha256"] == previous
                && old.contains_key(x)
                && current.contains_key(y)
                && seen.insert(x),
        )?;
        if parse_as_of(field(m, "reviewed_at"))? > now {
            return Err(Error::InvalidTime);
        }
        mapping.insert(y, x);
    }
    let old_locations = id_map(&prev, "locations")?;
    let locations = id_map(out, "locations")?;
    let old_evidence = id_map(&prev, "evidence")?;
    let evidence = id_map(out, "evidence")?;
    let mut pairs = vec![];
    let mut unmatched = vec![];
    for (id, u) in &current {
        let source = mapping
            .get(id)
            .copied()
            .or_else(|| (same && !seen.contains(id)).then_some(*id));
        let Some(p) = source.and_then(|x| old.get(x)) else {
            unmatched.push(*id);
            continue;
        };
        let before = old_scopes
            .get(field(p, "scope"))
            .ok_or(Error::InvalidReference)?;
        let now = current_scopes
            .get(field(u, "scope"))
            .ok_or(Error::InvalidReference)?;
        if !same_scope
            || ["operation", "role", "peer"].iter().any(|k| p[*k] != u[*k])
            || ["system", "environment", "configuration", "party"]
                .iter()
                .any(|k| before[*k] != now[*k])
        {
            unmatched.push(*id);
            continue;
        }
        let changed_link = rows(u, "links").iter().any(|l| {
            ["caller", "site"]
                .iter()
                .filter_map(|key| l[key].as_str())
                .any(|id| locations.get(id) != old_locations.get(id))
                || rows(l, "evidence")
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|id| evidence.get(id) != old_evidence.get(id))
        });
        let changed = [
            "confirmation",
            "links",
            "need",
            "hndl",
            "options",
            "operations",
        ]
        .into_iter()
        .filter(|k| p[*k] != u[*k] || (*k == "links" && changed_link))
        .collect::<Vec<_>>();
        pairs.push(
            json!({"previous_use":p["id"],"current_use":id,"changed":changed,
   "before":p["need"]["margin_months"],"after":u["need"]["margin_months"]}),
        );
    }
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
        if a["parts"][key] != b["parts"][key] {
            changes.push(key);
        }
    }
    let mut rules = BTreeSet::new();
    let mut added = None;
    let mut assets = None;
    if let Some(raw) = input.previous_inventory {
        if bounded::digest(raw) != a["input"]["sha256"] {
            return Err(Error::InputBindingMismatch);
        }
        let prior = SavedEvidence::from_bytes(raw, InputFormat::InventoryV1)?;
        let original = prior;
        let prior = inventory(&original)?;
        validate_inventory(&prev, &original, &prior)?;
        if same_scope && !b["repository"].is_null() {
            let report = diff::compare(&prior, scan, field(b, "repository"))
                .map_err(|_| Error::InvalidReference)?;
            let ids = report
                .occurrences
                .iter()
                .filter(|x| x.status == ChangeStatus::Added)
                .flat_map(|x| &x.after_ids)
                .collect::<BTreeSet<_>>();
            added = Some(ids.len());
            assets = Some(
                report
                    .assets
                    .iter()
                    .filter(|x| x.status != ChangeStatus::Unchanged)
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
        }
    }
    let comparable = same_scope && unmatched.is_empty() && pairs.len() == old.len();
    let reason = if !comparable {
        "scope_unmatched"
    } else if changes == ["policies"] {
        "policy_changed"
    } else if changes.is_empty() {
        "same_conditions"
    } else if !same && input.previous_inventory.is_none() {
        "previous_inventory_needed"
    } else if !rules.is_empty() && changes.iter().all(|s| matches!(*s, "input" | "rules")) {
        "new_detections_with_rule_change"
    } else {
        "undetermined"
    };
    let replay = if !changes.is_empty() {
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
    };
    out["comparison"] = json!({"previous":previous,"reason":reason,"changes":changes,"replay":replay,"uses":pairs,"unmatched":unmatched,"rules":rules,"added":added,"asset_changes":assets});
    Ok(())
}

// Rebuild the typed declarations to check cross-references and scope totals.
// Nothing from this document is allowed to supply a current declaration.
fn validate_previous(prev: &Value) -> Result<()> {
    let basis = &prev["basis"];
    check(
        rows(prev, "diagnostics")
            .iter()
            .all(|d| d["file"].as_str().is_none_or(display_path)),
    )?;
    let when = field(basis, "as_of");
    let mut v = json!({"format":"pqc-scan.migration-uses","version":basis["input_version"],"input":basis["input"],"scopes":[],"uses":[],"links":[],"locations":prev["locations"],"evidence":prev["evidence"]});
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
    normalize(&mut v)?;
    check(part_digests(&v) == basis["parts"])?;
    let rebuilt = project(&v, when)?;
    for (k, v) in rebuilt.as_object().unwrap() {
        if basis["evaluator"] == env!("CARGO_PKG_VERSION") || k != "uses" {
            check(prev[k] == *v)?;
        } else {
            // An older evaluator may reach a different decision. Its references
            // must still resolve to declarations of the right kind and use.
            for (old, new) in rows(prev, "uses").iter().zip(rows(&rebuilt, "uses")) {
                for key in ["id", "record_ids", "links"] {
                    check(old[key] == new[key])?;
                }
                for key in ["timing", "policy"] {
                    check(old["need"][key] == new["need"][key])?;
                }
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
            && prev["certificates_by_key"] == certificate_rows(n),
    )?;
    let b = &prev["basis"];
    check(
        b["rules"] == bounded::digest(n.rules_digest.as_bytes())
            && b["scope"] == bounded::digest(n.scope.to_string().as_bytes())
            && b["repository"].as_str() == n.repository_scope.as_deref().filter(|s| valid_scope(s)),
    )
}
