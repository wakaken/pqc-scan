//! Explicit, evaluation-local links for SC04. A shared site never implies
//! shared evidence or an additional caller.
use super::{Error, InputFormat, InputReference, Result, SavedEvidence};
use crate::identity::safe_token;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Detection<'a> {
    pub observation: &'a str,
    pub finding: &'a str,
}

#[derive(Clone, Copy)]
pub(super) struct Link<'a> {
    pub input: &'a InputReference,
    pub detection: Detection<'a>,
    // Opaque local IDs, never names inferred from algorithms or source lines.
    pub caller: Option<Caller<'a>>,
    pub site: &'a str,
}

#[derive(Clone, Copy)]
pub(super) struct Caller<'a> {
    pub operation: &'a str,
    pub location: &'a str,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Component<'a> {
    pub caller: &'a str,
    pub site: &'a str,
    pub detection: Detection<'a>,
}

#[derive(PartialEq, Eq)]
pub(super) struct Attribution<'a> {
    pub input: &'a InputReference,
    pub uses: BTreeMap<&'a str, BTreeSet<Component<'a>>>,
    pub unresolved: BTreeSet<(&'a str, Detection<'a>)>,
    pub sites: BTreeSet<&'a str>,
}

impl Attribution<'_> {
    // Only the explicitly submitted scope can be counted.
    pub fn use_count(&self) -> Option<usize> {
        (self.unresolved.is_empty() && !self.uses.is_empty()).then_some(self.uses.len())
    }
}

pub(super) fn attribute<'a>(
    evidence: &'a SavedEvidence,
    links: &[Link<'a>],
) -> Result<Attribution<'a>> {
    let mut result = Attribution {
        input: evidence.input(),
        uses: BTreeMap::new(),
        sites: BTreeSet::new(),
        unresolved: BTreeSet::new(),
    };
    for link in links {
        if link.input.format != evidence.input().format
            || link.input.sha256 != evidence.input().sha256
        {
            return Err(Error::InputBindingMismatch);
        }
        let detection = link.detection;
        if link.input.format != InputFormat::InventoryV1
            || !safe_token(link.site)
            || !evidence.has_finding(detection.observation, detection.finding)
        {
            return Err(Error::InvalidReference);
        }
        result.sites.insert(link.site);
        match link.caller {
            Some(c) if safe_token(c.operation) && safe_token(c.location) => {
                result
                    .uses
                    .entry(c.operation)
                    .or_default()
                    .insert(Component {
                        caller: c.location,
                        site: link.site,
                        detection,
                    });
            }
            Some(_) => return Err(Error::InvalidReference),
            None => {
                result.unresolved.insert((link.site, detection));
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::identity::native_id;
    use serde_json::{json, Value};

    pub(in crate::migration) fn inventory(n: usize) -> SavedEvidence {
        let mut v: Value = serde_json::from_str(include_str!(
            "../../../pqc_scan_cli/tests/fixtures/native-v1.golden.json"
        ))
        .unwrap();
        v["run"]["id"] = native_id("scan", &["sc04"]).into();
        v["run"]["generated_at"] = "2026-11-17T00:00:00Z".into();
        let template = v["observations"][0].clone();
        for field in [
            "assets",
            "observations",
            "legacy_associations",
            "unassociated_observation_ids",
            "legacy_loss_records",
        ] {
            v[field] = json!([]);
        }
        for (i, rule) in ["RSA", "PKCS1_V1_5", "SHA256"]
            .into_iter()
            .take(n)
            .enumerate()
        {
            let mut o = template.clone();
            o["asset_ids"] = json!([]);
            o["rule_id"] = rule.into();
            o["id"] = native_id("observation", &[rule]).into();
            o["target"]["line"] = (i + 1).into();
            v["legacy_associations"].as_array_mut().unwrap().push(json!({
                "legacy_index":i, "legacy_id":native_id("finding", &[rule]), "observation_ids":[o["id"]]
            }));
            v["observations"].as_array_mut().unwrap().push(o);
        }
        SavedEvidence::from_bytes(&serde_json::to_vec(&v).unwrap(), InputFormat::InventoryV1)
            .unwrap()
    }

    pub(in crate::migration) fn links<'a>(
        e: &'a SavedEvidence,
        operation: &'a str,
    ) -> Vec<Link<'a>> {
        e.scan_references()
            .iter()
            .map(|(obs, r)| Link {
                input: e.input(),
                detection: Detection {
                    observation: obs,
                    finding: &r.findings[0],
                },
                site: "sign",
                caller: Some(Caller {
                    operation,
                    location: if operation == "send" {
                        "send42"
                    } else {
                        "retry18"
                    },
                }),
            })
            .collect()
    }

    #[test]
    fn sc04_counts_operations_and_preserves_each_component() {
        for (n, shared) in [(3, false), (2, true), (3, true)] {
            let e = inventory(n);
            let before = serde_json::to_vec(e.scan_references()).unwrap();
            let mut rows = links(&e, "send");
            if shared {
                rows.extend(links(&e, "retry"));
            }
            let a = attribute(&e, &rows).unwrap();
            assert_eq!(a.use_count(), Some(if shared { 2 } else { 1 }));
            assert_eq!(a.sites, BTreeSet::from(["sign"]));
            for (op, caller) in [("send", "send42"), ("retry", "retry18")]
                .into_iter()
                .take(a.uses.len())
            {
                assert_eq!(a.uses[op].len(), n);
                for rule in ["RSA", "PKCS1_V1_5", "SHA256"].into_iter().take(n) {
                    assert!(a.uses[op].contains(&Component {
                        caller,
                        site: "sign",
                        detection: Detection {
                            observation: &native_id("observation", &[rule]),
                            finding: &native_id("finding", &[rule]),
                        }
                    }));
                }
            }
            rows.reverse();
            rows.extend_from_within(..);
            assert!(attribute(&e, &rows).unwrap() == a);
            assert_eq!(serde_json::to_vec(e.scan_references()).unwrap(), before);
        }
    }

    #[test]
    fn only_explicit_links_are_shared() {
        let e = inventory(3);
        let send = links(&e, "send");
        let retry = links(&e, "retry");
        let second_site = Link {
            site: "other",
            ..send[1]
        };
        let a = attribute(&e, &[send[0], second_site, retry[2]]).unwrap();
        assert_eq!(a.input, e.input());
        assert_eq!(a.use_count(), Some(2));
        assert_eq!(a.sites, BTreeSet::from(["sign", "other"]));
        assert_eq!(a.uses["send"].len(), 2);
        assert_eq!(a.uses["retry"].len(), 1);
        assert!(a.uses["retry"].first().unwrap().detection == retry[2].detection);
    }

    #[test]
    fn unknown_callers_leave_evidence_and_count_pending() {
        let e = inventory(3);
        let mut rows = links(&e, "send");
        for row in &mut rows {
            row.caller = None;
        }
        let a = attribute(&e, &rows).unwrap();
        assert_eq!(a.use_count(), None);
        assert!(a.uses.is_empty());
        assert_eq!(a.unresolved.len(), 3);
        rows.extend(links(&e, "retry"));
        assert_eq!(attribute(&e, &rows).unwrap().use_count(), None);
    }

    #[test]
    fn rejects_foreign_missing_wrong_kind_and_unrelated_references() {
        let e = inventory(3);
        let other = inventory(2);
        let rows = links(&e, "send");
        let valid = rows[0];
        let foreign = Link {
            input: other.input(),
            ..valid
        };
        assert_eq!(
            attribute(&e, &[valid, foreign]).err(),
            Some(Error::InputBindingMismatch)
        );
        for finding in [
            "sensitive-placeholder",
            valid.detection.observation,
            rows[1].detection.finding,
            &native_id("finding", &["absent"]),
        ] {
            let mut bad = valid;
            bad.detection.finding = finding;
            let err = attribute(&e, &[valid, bad]).err().unwrap();
            assert_eq!(err.to_string(), "invalid_reference");
        }
    }
}
