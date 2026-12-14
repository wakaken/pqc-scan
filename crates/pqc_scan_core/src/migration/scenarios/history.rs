//! Re-evaluate immutable evidence in memory. Version tokens below are explicit
//! fixture inputs, not a storage format or cross-run matching heuristic.
use super::change::{residual, Operations};
use super::timing::{assess, corporate, Duration, Need, Policy};
use super::{date, send, Scope};
use crate::migration::{MigrationAssessment, MigrationContext, SavedEvidence};
use crate::{diff, identity::native_id, NativeScan};
use chrono::NaiveDate;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Conditions<'a> {
    scope: Scope<'a>,
    date: NaiveDate,
    evidence: &'a str,
    standard: &'a str,
    rules: &'a str,
    duration: Option<Duration>,
    exchange_known: bool,
    covered_row: Option<bool>,
    // References to the versions actually used for a specific option.
    validation: Option<&'a str>,
    threat_months: Option<u32>,
}

#[derive(Debug, PartialEq, Eq)]
enum Missing {
    PolicyVersion,
    KeyEstablishment,
    SavedInputs,
    Scope,
}

#[derive(Clone, Copy)]
struct Sources<'a> {
    evidence: &'a SavedEvidence,
    context: Option<&'a MigrationContext>,
    assessment: &'a MigrationAssessment,
    standard: &'a str,
    rules: &'a str,
}

fn recompute<'a>(
    sources: Sources<'_>,
    inputs: Conditions<'a>,
    policy: Policy<'a>,
) -> Result<Need<'a>, Missing> {
    let day = chrono::DateTime::parse_from_rfc3339(sources.assessment.as_of())
        .map_err(|_| Missing::SavedInputs)?
        .date_naive();
    if inputs.evidence != sources.evidence.input().sha256
        || inputs.date != day
        || sources.assessment.input() != sources.evidence.input()
        || inputs.rules != sources.rules
        || inputs.standard != sources.standard
    {
        return Err(Missing::SavedInputs);
    }
    sources
        .assessment
        .validate_for(sources.evidence, sources.context)
        .map_err(|_| Missing::SavedInputs)?;
    if inputs.scope != policy.scope {
        return Err(Missing::Scope);
    }
    if policy.needs_key_exchange && !inputs.exchange_known {
        return Err(Missing::KeyEstablishment);
    }
    Ok(assess(
        inputs.scope,
        inputs.date,
        inputs.covered_row,
        Some(policy),
        None,
        inputs.duration,
    ))
}

struct Snapshot<'a> {
    assessment: &'a MigrationAssessment,
    inputs: Conditions<'a>,
    result: Need<'a>,
}

fn same_evaluation(a: &MigrationAssessment, b: &MigrationAssessment) -> bool {
    a.input() == b.input()
        && a.context() == b.context()
        && a.as_of() == b.as_of()
        && a.catalog() == b.catalog()
        && a.policy() == b.policy()
        && a.model() == b.model()
        && a.knowledge().map(|k| &k.sha256) == b.knowledge().map(|k| &k.sha256)
        && a.claims() == b.claims()
}

impl<'a> Snapshot<'a> {
    fn replay(&self, sources: Sources<'_>, available: Option<Policy<'a>>) -> Result<bool, Missing> {
        let policy = available
            .filter(|p| Some(*p) == self.result.policy)
            .ok_or(Missing::PolicyVersion)?;
        if !same_evaluation(sources.assessment, self.assessment) {
            return Err(Missing::SavedInputs);
        }
        Ok(recompute(sources, self.inputs, policy)? == self.result)
    }

    fn compare(&self, other: &Self) -> Result<Cause, Missing> {
        if self.inputs.scope != other.inputs.scope {
            return Err(Missing::Scope);
        }
        if self.inputs != other.inputs || !same_evaluation(self.assessment, other.assessment) {
            return Ok(Cause::Undetermined);
        }
        if self.result.policy != other.result.policy {
            Ok(Cause::Policy)
        } else if self.result == other.result {
            Ok(Cause::Unchanged)
        } else {
            Ok(Cause::Undetermined)
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Cause {
    Policy,
    Unchanged,
    Undetermined,
}

#[test]
fn sc07_sc14_replay_and_reassessment_have_independent_requirements() {
    let (e, c, earlier) = crate::migration::decision::tests::fixture();
    let assessment = crate::migration::evaluate(&e, Some(&c), "2027-12-31T00:00:00Z").unwrap();
    assert!(assessment
        .claims()
        .iter()
        .any(|c| c.freshness == crate::migration::ClaimFreshness::Stale));
    let algorithm = &assessment.targets()[0].technical.algorithm;
    assert_eq!(algorithm.identifier, "RSA");
    assert_eq!(
        algorithm.quantum,
        crate::assessment::QuantumExposure::Vulnerable
    );
    let sources = Sources {
        evidence: &e,
        context: Some(&c),
        assessment: &assessment,
        standard: "DT07",
        rules: "rules1",
    };
    let inputs = Conditions {
        scope: send(),
        date: date(2027, 12, 31),
        evidence: &e.input().sha256,
        standard: "DT07",
        rules: "rules1",
        duration: Some(Duration::Enterprise(9)),
        exchange_known: false,
        covered_row: Some(true),
        validation: None,
        threat_months: None,
    };
    let old = Policy {
        edition: "v1",
        ..corporate(None)
    };
    let new = corporate(Some(date(2028, 6, 30)));
    let original = Snapshot {
        assessment: &assessment,
        inputs,
        result: recompute(sources, inputs, old).unwrap(),
    };
    assert_eq!(original.replay(sources, Some(old)), Ok(true));
    for absent in [None, Some(new)] {
        assert_eq!(
            original.replay(sources, absent),
            Err(Missing::PolicyVersion)
        );
    }
    assert_eq!(
        original.replay(
            Sources {
                context: None,
                ..sources
            },
            Some(old)
        ),
        Err(Missing::SavedInputs)
    );
    let other = super::inventory(2);
    for mismatch in [
        Sources {
            evidence: &other,
            ..sources
        },
        Sources {
            rules: "rules2",
            ..sources
        },
        Sources {
            standard: "other",
            ..sources
        },
        Sources {
            assessment: &earlier,
            ..sources
        },
    ] {
        assert_eq!(
            original.replay(mismatch, Some(old)),
            Err(Missing::SavedInputs)
        );
        assert_eq!(recompute(mismatch, inputs, new), Err(Missing::SavedInputs));
    }
    let mut updated = Snapshot {
        assessment: &assessment,
        inputs,
        result: recompute(sources, inputs, new).unwrap(),
    };
    assert_eq!(updated.result.margin_and_start.unwrap().0, -3);
    assert_eq!(original.compare(&updated), Ok(Cause::Policy));
    assert_eq!(original.result.margin_and_start, None);
    assert_eq!(original.compare(&original), Ok(Cause::Unchanged));
    assert_eq!(
        recompute(
            sources,
            inputs,
            Policy {
                needs_key_exchange: true,
                ..new
            }
        ),
        Err(Missing::KeyEstablishment)
    );
    updated.inputs.validation = Some("new-tests");
    assert_eq!(original.compare(&updated), Ok(Cause::Undetermined));
    updated.inputs.scope.operation = "retry";
    assert_eq!(original.compare(&updated), Err(Missing::Scope));
}

fn scan(rules: &[(&str, usize)], revision: &str) -> NativeScan {
    let mut scan: NativeScan = serde_json::from_str(include_str!(
        "../../../../pqc_scan_cli/tests/fixtures/native-v1.golden.json"
    ))
    .unwrap();
    scan.repository_scope = Some("contracts".into());
    scan.run.id = native_id("scan", &[revision]);
    scan.rules_digest = revision.into();
    let template = scan.observations[0].clone();
    scan.assets.clear();
    scan.observations.clear();
    scan.legacy_associations.clear();
    scan.unassociated_observation_ids.clear();
    scan.legacy_loss_records.clear();
    for &(rule, count) in rules {
        for i in 0..count {
            let mut obs = template.clone();
            let parts = [rule, &i.to_string()];
            obs.id = native_id("observation", &parts);
            obs.occurrence_key = Some(native_id("occurrence", &parts));
            obs.identity_confidence = "weak_structural_anchor".into();
            obs.rule_id = Some(rule.into());
            obs.asset_ids.clear();
            scan.observations.push(obs);
        }
    }
    scan
}

// Require explicit same-code evidence and a rules-only change before
// attributing new observations to an added rule.
fn newly_detected<'a>(
    before: &NativeScan,
    after: &'a NativeScan,
    same_code: bool,
    added_rules: &[&str],
) -> Option<BTreeSet<(&'a str, &'a str)>> {
    let delta = diff::compare(before, after, "contracts").ok()?;
    if !same_code || delta.drift != ["rules_digest_changed"] {
        return None;
    }
    let added: BTreeSet<_> = delta
        .occurrences
        .iter()
        .filter(|o| o.status == diff::ChangeStatus::Added)
        .flat_map(|o| o.after_ids.iter())
        .collect();
    Some(
        after
            .observations
            .iter()
            .filter(|o| added.contains(&o.id))
            .filter_map(|o| {
                let rule = o.rule_id.as_deref()?;
                added_rules.contains(&rule).then_some((rule, o.id.as_str()))
            })
            .collect(),
    )
}

#[test]
fn sc14_new_detector_is_not_a_new_business_operation() {
    let before = scan(&[("old", 1)], "rules1");
    let mut after = scan(&[("old", 1), ("extra", 1)], "rules2");
    assert_eq!(
        newly_detected(&before, &after, true, &["extra"]).unwrap(),
        BTreeSet::from([("extra", after.observations[1].id.as_str())])
    );
    assert_eq!(newly_detected(&before, &after, false, &["extra"]), None);
    after.repository_scope = None;
    assert_eq!(newly_detected(&before, &after, true, &["extra"]), None);
}

// Review only the explicitly identified, unchanged archive verifications.
// The inventory supplies references, never a deployment or retirement fact.
fn archive_reviews<'a>(
    delta: &diff::DiffReport,
    after: &'a NativeScan,
    operations: Operations,
    authorized: &BTreeSet<&str>,
) -> Vec<(&'a str, super::change::Residual<'static>)> {
    let retained: BTreeSet<_> = delta
        .occurrences
        .iter()
        .filter(|o| o.status == diff::ChangeStatus::Unchanged)
        .flat_map(|o| o.after_ids.iter())
        .collect();
    after
        .observations
        .iter()
        .filter(|o| o.rule_id.as_deref() == Some("RSA_VERIFY") && retained.contains(&o.id))
        .map(|o| {
            let confirmed = authorized.contains(o.id.as_str());
            (
                o.id.as_str(),
                residual(
                    operations,
                    None,
                    confirmed.then_some("past contracts"),
                    confirmed.then_some(true),
                ),
            )
        })
        .collect()
}

#[test]
fn sc10_inventory_delta_alone_cannot_establish_production_use() {
    let before = scan(&[("RSA_SIGN", 10), ("RSA_VERIFY", 5)], "same");
    let after = scan(&[("ML_DSA_SIGN", 10), ("RSA_VERIFY", 5)], "same");
    let delta = diff::compare(&before, &after, "contracts").unwrap();
    let count = |status| {
        delta
            .occurrences
            .iter()
            .filter(|o| o.status == status)
            .count()
    };
    assert_eq!(count(diff::ChangeStatus::Added), 10);
    assert_eq!(count(diff::ChangeStatus::Unchanged), 5);
    assert_eq!(count(diff::ChangeStatus::Unresolved), 10);
    use super::change::Retention;
    let only_scan = archive_reviews(&delta, &after, Operations::default(), &BTreeSet::new());
    assert_eq!(only_scan.len(), 5);
    for (_, risk) in &only_scan {
        assert_eq!(risk.operations.new_use, None);
        assert_eq!(risk.operations.stopped_old_signing, None);
        assert_eq!(risk.retention, Retention::Unknown);
    }
    let ops = Operations {
        deployed: Some(true),
        new_use: Some(true),
        stopped_old_signing: Some(true),
        ..Operations::default()
    };
    let mut allowed: BTreeSet<_> = only_scan.iter().map(|(id, _)| *id).collect();
    let confirmed = archive_reviews(&delta, &after, ops, &allowed);
    assert_eq!(confirmed.len(), 5);
    for (_, risk) in confirmed {
        assert_eq!(risk.operations.stopped_old_signing, Some(true));
        assert_eq!(risk.retention, Retention::Allowed("past contracts"));
        assert_eq!(risk.operations.retired_key, None);
        assert_eq!(risk.operations.rollback_prevented, None);
    }
    allowed.remove(only_scan[0].0);
    assert_eq!(
        archive_reviews(&delta, &after, ops, &allowed)[0]
            .1
            .retention,
        Retention::Unknown
    );
}
