//! Per-option prerequisites, test execution and post-change evidence.
use super::{send, Role, Scope};
use crate::migration::{Candidate, Prerequisite};
use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
struct Capability<'a> {
    scope: Scope<'a>,
    option: &'a str,
    blockers: BTreeSet<&'a str>,
    missing: BTreeSet<&'a str>,
    dependencies: std::collections::BTreeMap<&'a str, BTreeSet<Option<bool>>>,
    suggested_tests: &'a [String],
}

fn capability<'a>(
    scope: Scope<'a>,
    candidate: &'a Candidate,
    option: &'a str,
    conditions: &'a [Prerequisite],
) -> Capability<'a> {
    let mut result = Capability {
        scope,
        option,
        blockers: BTreeSet::new(),
        missing: BTreeSet::new(),
        dependencies: Default::default(),
        suggested_tests: &candidate.validation_steps,
    };
    for condition in candidate.prerequisites.iter().chain(conditions) {
        let name = condition.name.as_str();
        if matches!(name, "peer" | "verifiers") {
            result
                .dependencies
                .entry(name)
                .or_default()
                .insert(condition.claimed_support);
            continue;
        }
        match condition.claimed_support {
            Some(false) => {
                result.blockers.insert(name);
            }
            None => {
                result.missing.insert(name);
            }
            Some(true) => {}
        }
    }
    result
}

#[derive(Debug, PartialEq, Eq)]
enum Support {
    Supported,
    Unsupported,
    Unknown,
    Conflict,
}

impl Capability<'_> {
    fn local(&self) -> Support {
        if !self.blockers.is_empty() {
            Support::Unsupported
        } else if !self.missing.is_empty() {
            Support::Unknown
        } else {
            Support::Supported
        }
    }
    fn partner<'a>(&self, verifier: Scope<'a>) -> (Scope<'a>, Support) {
        let answers = self.dependencies.get("peer");
        let has = |answer| answers.is_some_and(|values| values.contains(&Some(answer)));
        let status = match (has(true), has(false)) {
            (true, true) => Support::Conflict,
            (false, true) => Support::Unsupported,
            (true, false) => Support::Supported,
            _ => Support::Unknown,
        };
        (verifier, status)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Check {
    Interoperability,
    Load,
    Rollback,
    FutureCandidate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Trial<'a> {
    scope: Scope<'a>,
    option: &'a str,
    check: Check,
    passed: bool,
}

struct Equivalence<'a> {
    trial: Trial<'a>,
    destination: Scope<'a>,
    reviewer: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    PassedHere,
    Applicable,
    Failed,
    Untested,
}

fn outcome(
    scope: Scope<'_>,
    option: &str,
    check: Check,
    trial: Option<Trial<'_>>,
    review: Option<&Equivalence<'_>>,
) -> Outcome {
    let Some(t) = trial.filter(|t| t.option == option && t.check == check) else {
        return Outcome::Untested;
    };
    if t.scope == scope {
        return if t.passed {
            Outcome::PassedHere
        } else {
            Outcome::Failed
        };
    }
    if t.passed
        && review.is_some_and(|r| r.trial == t && r.destination == scope && !r.reviewer.is_empty())
        && t.scope.operation == scope.operation
        && t.scope.party == scope.party
        && t.scope.role == scope.role
    {
        Outcome::Applicable
    } else {
        Outcome::Untested
    }
}

#[derive(Debug, PartialEq, Eq)]
enum FollowUp {
    Test(Check),
    AskSupplier,
    Investigate(Check),
}

fn next_checks(scope: Scope<'_>, option: &str, trial: Option<Trial<'_>>) -> Vec<FollowUp> {
    use Check::*;
    [Interoperability, Load, Rollback, FutureCandidate]
        .into_iter()
        .filter_map(|check| match outcome(scope, option, check, trial, None) {
            Outcome::Untested if check == FutureCandidate => Some(FollowUp::AskSupplier),
            Outcome::Untested => Some(FollowUp::Test(check)),
            Outcome::Failed => Some(FollowUp::Investigate(check)),
            _ => None,
        })
        .collect()
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) struct Operations {
    pub deployed: Option<bool>,
    pub new_use: Option<bool>,
    pub stopped_old_signing: Option<bool>,
    pub retired_key: Option<bool>,
    pub rollback_prevented: Option<bool>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Retention<'a> {
    Allowed(&'a str),
    ActionRequired,
    Unknown,
}

pub(super) struct Residual<'a> {
    pub operations: Operations,
    pub interoperability: Option<bool>,
    pub retention: Retention<'a>,
}

pub(super) fn residual<'a>(
    operations: Operations,
    interoperability: Option<bool>,
    reason: Option<&'a str>,
    permitted: Option<bool>,
) -> Residual<'a> {
    let retention = match (reason.filter(|s| !s.is_empty()), permitted) {
        (Some(r), Some(true)) => Retention::Allowed(r),
        (_, Some(false)) => Retention::ActionRequired,
        _ => Retention::Unknown,
    };
    Residual {
        operations,
        interoperability,
        retention,
    }
}

fn condition(name: &str, claimed_support: Option<bool>) -> Prerequisite {
    Prerequisite {
        name: name.into(),
        claimed_support,
        applied_claim_ids: vec![],
    }
}

#[test]
fn sc03_sc09_separate_local_changes_peer_and_replacement() {
    let (_, _, assessment) = crate::migration::decision::tests::fixture();
    let candidate = &assessment.candidates()[0];
    let urgency = assessment.decisions()[0].urgency;
    let mut unanswered = candidate.clone();
    let peer = unanswered
        .prerequisites
        .iter_mut()
        .find(|p| p.name == "peer")
        .unwrap();
    assert_eq!(peer.claimed_support, Some(false));
    peer.claimed_support = None;
    peer.applied_claim_ids.clear();
    let retry = Scope {
        operation: "retry",
        ..send()
    };
    let old = [condition("device", Some(false))];
    let initial = capability(send(), &unanswered, "update", &old);
    assert!(initial.blockers.contains("device"));
    let before = capability(retry, &unanswered, "update", &old);
    let normal = capability(send(), &unanswered, "update", &[]);
    assert!(
        normal.blockers.is_empty() && normal.missing.is_empty(),
        "{normal:?}"
    );
    let partner = Scope {
        operation: "receive",
        party: "partner",
        role: Role::Verify,
        ..send()
    };
    let reviews = [
        (normal.scope, normal.local()),
        (before.scope, before.local()),
        normal.partner(partner),
    ];
    assert_eq!(
        reviews,
        [
            (send(), Support::Supported),
            (retry, Support::Unsupported),
            (partner, Support::Unknown)
        ]
    );
    assert_eq!(normal.dependencies["verifiers"], BTreeSet::from([None]));
    let rejected = capability(send(), candidate, "update", &[]);
    assert_eq!(rejected.partner(partner).1, Support::Unsupported);
    for responses in [
        [Some(false), None],
        [None, Some(false)],
        [Some(true), Some(false)],
        [Some(false), Some(true)],
    ] {
        let extra = responses.map(|value| condition("peer", value));
        let cap = capability(send(), &unanswered, "update", &extra);
        assert_eq!(
            cap.partner(partner).1,
            if responses.contains(&Some(true)) {
                Support::Conflict
            } else {
                Support::Unsupported
            }
        );
    }
    let mut ready = unanswered.clone();
    for prerequisite in &mut ready.prerequisites {
        prerequisite.claimed_support = Some(true);
    }
    let supported = capability(send(), &ready, "configure", &[]);
    assert_eq!(supported.local(), Support::Supported);
    assert_eq!(supported.partner(partner).1, Support::Supported);
    assert_eq!(
        outcome(
            send(),
            supported.option,
            Check::Interoperability,
            None,
            None
        ),
        Outcome::Untested
    );
    assert_eq!(rejected.blockers, normal.blockers);
    assert_eq!(rejected.missing, normal.missing);
    assert_eq!(before.blockers, BTreeSet::from(["device"]));
    let pending = [
        condition("supplier_delivery", None),
        condition("interoperability", None),
    ];
    let alternative = capability(retry, &unanswered, "replace", &pending);
    assert_eq!(
        alternative.missing,
        BTreeSet::from(["supplier_delivery", "interoperability"])
    );
    assert!(!alternative.suggested_tests.is_empty());
    assert_eq!(capability(retry, &unanswered, "update", &old), before);
    assert_eq!(assessment.decisions()[0].urgency, urgency);
}

#[test]
fn sc09_sc10_only_reviewed_test_condition_transfers() {
    use Check::*;
    use Outcome::*;
    let test = Scope {
        environment: "test",
        ..send()
    };
    let trial = Trial {
        scope: test,
        option: "configure",
        check: Interoperability,
        passed: true,
    };
    let review = Equivalence {
        trial,
        destination: send(),
        reviewer: "owner",
    };
    let result = |scope, check, approval| outcome(scope, "configure", check, Some(trial), approval);
    assert_eq!(result(test, Interoperability, None), PassedHere);
    assert_eq!(result(send(), Interoperability, None), Untested);
    assert_eq!(result(send(), Interoperability, Some(&review)), Applicable);
    assert_eq!(
        result(
            Scope {
                configuration: "app2",
                ..send()
            },
            Interoperability,
            Some(&review)
        ),
        Untested
    );
    assert_eq!(
        outcome(
            send(),
            "replace",
            Interoperability,
            Some(trial),
            Some(&review)
        ),
        Untested
    );
    for check in [Load, Rollback, FutureCandidate] {
        assert_eq!(result(send(), check, Some(&review)), Untested);
        assert_eq!(result(test, check, None), Untested);
    }
    assert_eq!(
        next_checks(test, "configure", Some(trial)),
        [
            FollowUp::Test(Load),
            FollowUp::Test(Rollback),
            FollowUp::AskSupplier
        ]
    );
    let failed = Trial {
        passed: false,
        ..trial
    };
    assert_eq!(
        outcome(test, "configure", Interoperability, Some(failed), None),
        Failed
    );
    assert_eq!(
        outcome(
            send(),
            "configure",
            Interoperability,
            Some(failed),
            Some(&review)
        ),
        Untested
    );
    assert_eq!(
        outcome(test, "configure", Interoperability, None, None),
        Untested
    );
    assert_eq!(trial.scope.environment, "test");
}

#[test]
fn sc10_archive_permission_is_separate_from_signing() {
    use super::timing::{assess, corporate, Policy, Requirement};
    let archive = Scope {
        role: Role::VerifyArchive,
        ..send()
    };
    let when = super::date(2030, 12, 31);
    let ops = Operations {
        deployed: Some(true),
        new_use: Some(true),
        stopped_old_signing: Some(true),
        ..Operations::default()
    };
    for (rule, expected) in [
        (Requirement::Permitted, Retention::Allowed("past contracts")),
        (Requirement::Required(None), Retention::ActionRequired),
        (Requirement::CheckScope, Retention::Unknown),
    ] {
        let policy = Policy {
            scope: archive,
            requirement: rule,
            ..corporate(None)
        };
        let n = assess(archive, when, None, Some(policy), None, None);
        let permitted = match n.requirement {
            Requirement::Permitted => Some(true),
            Requirement::Required(_) => Some(false),
            Requirement::CheckScope => None,
        };
        let risk = residual(ops, Some(true), Some("past contracts"), permitted);
        assert_eq!(risk.retention, expected);
        assert_eq!(risk.interoperability, Some(true));
        assert_eq!(risk.operations.retired_key, None);
        assert_eq!(risk.operations.rollback_prevented, None);
    }
    let accepted = residual(Operations::default(), Some(true), None, Some(true));
    assert_eq!(accepted.retention, Retention::Unknown);
    assert_eq!(accepted.operations.stopped_old_signing, None);
}
