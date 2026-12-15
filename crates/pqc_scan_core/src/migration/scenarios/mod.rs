//! Internal Phase 6 decisions on explicit synthetic inputs. These are not
//! public context fields, durable identities or new defaults for v1/v2.
use super::attribution::{
    attribute,
    tests::{inventory, links},
    Attribution,
};
use super::{ClaimFreshness, ResolvedClaim};
use chrono::NaiveDate;

mod change;
mod history;
mod timing;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Role {
    Sign,
    Verify,
    VerifyArchive,
    Establish,
    Encrypt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Scope<'a> {
    operation: &'a str,
    role: Role,
    environment: &'a str,
    configuration: &'a str,
    party: &'a str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Confirmation {
    InUse,
    Retired,
    Unknown,
    Conflict,
}

#[derive(Clone, Copy)]
struct Record<'a> {
    scope: Scope<'a>,
    reference: &'a str,
    observed: Option<bool>,
    freshness: ClaimFreshness,
}

impl<'a> Record<'a> {
    // The caller explicitly supplies the reviewed scope. No automatic transfer
    // from a Target to every operation sharing the same implementation.
    fn from_claim(scope: Scope<'a>, claim: &'a ResolvedClaim) -> Self {
        let observed = match (
            claim.field.as_str(),
            claim.state.as_str(),
            claim.active_value().and_then(|v| v.as_str()),
        ) {
            ("usage_state", "known", Some("active")) => Some(true),
            ("usage_state", "known", Some("unused")) => Some(false),
            _ => None,
        };
        Self {
            scope,
            reference: &claim.id,
            observed,
            freshness: claim.freshness,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct UseReview<'a> {
    scope: Scope<'a>,
    static_findings: std::collections::BTreeSet<&'a str>,
    records: std::collections::BTreeSet<&'a str>,
    confirmation: Confirmation,
}

// One attribution per reviewed system, environment and configuration.
fn review_use<'a>(
    scope: Scope<'a>,
    attribution: Option<&Attribution<'a>>,
    records: &[Record<'a>],
) -> UseReview<'a> {
    let static_findings = attribution
        .into_iter()
        .flat_map(|a| a.uses.get(scope.operation))
        .flatten()
        .map(|c| c.detection.finding)
        .collect();
    let mut answers = [false; 2];
    let mut references = std::collections::BTreeSet::new();
    for r in records.iter().filter(|r| r.scope == scope) {
        references.insert(r.reference);
        if let (ClaimFreshness::Active, Some(value)) = (r.freshness, r.observed) {
            answers[usize::from(value)] = true;
        }
    }
    let confirmation = match answers {
        [false, true] => Confirmation::InUse,
        [true, false] => Confirmation::Retired,
        [true, true] => Confirmation::Conflict,
        _ => Confirmation::Unknown,
    };
    UseReview {
        scope,
        static_findings,
        records: references,
        confirmation,
    }
}

fn send() -> Scope<'static> {
    Scope {
        operation: "send",
        role: Role::Sign,
        environment: "production",
        configuration: "app1",
        party: "bank",
    }
}
fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

#[test]
fn sc03_sc05_review_operations_independently_and_keep_unconfirmed_evidence() {
    let e = inventory(3);
    let normal = send();
    let retry = Scope {
        operation: "retry",
        ..normal
    };
    let optional = Scope {
        operation: "optional",
        ..normal
    };
    let mut rows = [
        links(&e, "send")[0],
        links(&e, "retry")[1],
        links(&e, "optional")[2],
    ];
    rows[1].site = "retry_sign";
    rows[2].site = "optional_sign";
    let a = attribute(&e, &rows).unwrap();
    let scopes = [normal, retry, optional];
    let before = scopes.map(|s| review_use(s, Some(&a), &[]));
    assert!(before
        .iter()
        .all(|u| u.confirmation == Confirmation::Unknown));
    let active = Record {
        scope: normal,
        reference: "operations",
        observed: Some(true),
        freshness: ClaimFreshness::Active,
    };
    let retired = Record {
        scope: retry,
        reference: "owner",
        observed: Some(false),
        ..active
    };
    let after = scopes.map(|s| review_use(s, Some(&a), &[active, retired]));
    assert_eq!(
        after.iter().map(|u| u.static_findings.len()).sum::<usize>(),
        3
    );
    assert_eq!(
        after.each_ref().map(|u| u.confirmation),
        [
            Confirmation::InUse,
            Confirmation::Retired,
            Confirmation::Unknown
        ]
    );
    assert_eq!(review_use(retry, Some(&a), &[active]), before[1]);
    assert_eq!(
        review_use(normal, None, &[active]).confirmation,
        Confirmation::InUse
    );
    let conflict = review_use(
        normal,
        None,
        &[
            active,
            Record {
                scope: normal,
                ..retired
            },
        ],
    );
    assert_eq!(conflict.confirmation, Confirmation::Conflict);
    assert_eq!(conflict.records.len(), 2);
    for scope in [
        Scope {
            environment: "test",
            ..normal
        },
        Scope {
            configuration: "app2",
            ..normal
        },
        Scope {
            role: Role::VerifyArchive,
            ..normal
        },
    ] {
        assert_eq!(
            review_use(scope, None, &[active]).confirmation,
            Confirmation::Unknown
        );
    }
}

#[test]
fn sc05_only_current_explicit_usage_can_confirm() {
    let (_, _, assessment) = super::decision::tests::fixture();
    let mut claim = assessment
        .claims()
        .iter()
        .find(|c| c.field == "usage_state")
        .unwrap()
        .clone();
    for (value, freshness, expected) in [
        ("active", ClaimFreshness::Active, Confirmation::InUse),
        ("unused", ClaimFreshness::Active, Confirmation::Retired),
        ("active", ClaimFreshness::Stale, Confirmation::Unknown),
        ("planned", ClaimFreshness::Active, Confirmation::Unknown),
        ("test_only", ClaimFreshness::Active, Confirmation::Unknown),
    ] {
        claim.value = Some(value.into());
        claim.freshness = freshness;
        assert_eq!(
            review_use(send(), None, &[Record::from_claim(send(), &claim)]).confirmation,
            expected
        );
    }
}

#[test]
fn sc03_updating_one_signer_preserves_the_other_operation() {
    let e = inventory(3);
    let normal = links(&e, "send");
    let retry = links(&e, "retry");
    let mut rows = [normal[0], retry[1]];
    rows[1].site = "retry_sign";
    let before = attribute(&e, &rows).unwrap();
    rows[0] = normal[2];
    let after = attribute(&e, &rows).unwrap();
    assert_eq!(before.use_count(), Some(2));
    assert_eq!(after.use_count(), Some(2));
    assert_eq!(after.sites.len(), 2);
    assert!(before.uses["retry"] == after.uses["retry"]);
    assert!(before.uses["send"] != after.uses["send"]);
}
