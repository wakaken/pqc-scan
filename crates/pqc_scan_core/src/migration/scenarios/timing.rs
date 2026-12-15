//! DT06–10, DT18–24. Applicability and estimates come from the example,
//! never from an algorithm name, a certificate or a seconds conversion.
use super::{date, send, Role, Scope};
use chrono::{Datelike, NaiveDate};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Standard {
    BeforeDeprecation,
    Deprecated,
    Disallowed,
    OutsidePlan,
    CheckPermission,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Requirement {
    Required(Option<NaiveDate>),
    Permitted,
    CheckScope,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Policy<'a> {
    pub edition: &'a str,
    pub effective: NaiveDate,
    pub scope: Scope<'a>,
    pub requirement: Requirement,
    pub needs_key_exchange: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Duration {
    Enterprise(u32),
    Product(u32),
}
impl Duration {
    pub fn select(enterprise: Option<u32>, product: Option<u32>) -> Option<Self> {
        enterprise
            .map(Self::Enterprise)
            .or_else(|| product.map(Self::Product))
    }
    fn months(self) -> u32 {
        match self {
            Self::Enterprise(m) | Self::Product(m) => m,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Need<'a> {
    pub standard: Standard,
    pub policy: Option<Policy<'a>>,
    pub requirement: Requirement,
    pub preference: Option<NaiveDate>,
    pub duration: Option<Duration>,
    pub margin_and_start: Option<(i64, NaiveDate)>,
    pub past_deadline: Option<bool>,
}

use crate::migration::uses::timing::{self, Gap};
fn schedule(now: NaiveDate, deadline: NaiveDate, duration: Duration) -> Option<(i64, NaiveDate)> {
    timing::schedule(now, deadline, timing::DurationMonths(duration.months()))
}
fn exposure(
    confirmed: bool,
    lifetime: Option<u32>,
    criterion: Option<(u32, &str)>,
    duration: Option<Duration>,
    horizon: Option<u32>,
) -> timing::Exposure<'_> {
    timing::exposure(
        confirmed,
        lifetime.map(timing::LifetimeMonths),
        criterion.map(|(m, c)| (timing::LifetimeMonths(m), c)),
        duration.map(Duration::months).map(timing::DurationMonths),
        horizon.map(timing::HorizonMonths),
    )
}
pub(super) fn assess<'a>(
    scope: Scope<'a>,
    as_of: NaiveDate,
    covered_row: Option<bool>,
    policy: Option<Policy<'a>>,
    preference: Option<NaiveDate>,
    duration: Option<Duration>,
) -> Need<'a> {
    let standard = match (scope.role, covered_row) {
        (Role::Encrypt, _) => Standard::OutsidePlan,
        (Role::VerifyArchive | Role::Verify, _) => Standard::CheckPermission,
        (_, None) => Standard::Unknown,
        (_, Some(false)) => Standard::OutsidePlan,
        (_, Some(true)) => match as_of.year() {
            ..=2030 => Standard::BeforeDeprecation,
            2031..=2035 => Standard::Deprecated,
            _ => Standard::Disallowed,
        },
    };
    let requirement = policy
        .filter(|p| p.scope == scope && p.effective <= as_of)
        .map_or(Requirement::CheckScope, |p| p.requirement);
    let deadline = match requirement {
        Requirement::Required(d) => d,
        _ => None,
    };
    Need {
        standard,
        policy,
        requirement,
        preference,
        duration,
        margin_and_start: deadline
            .zip(duration)
            .and_then(|(d, t)| schedule(as_of, d, t)),
        past_deadline: deadline.map(|d| as_of > d),
    }
}

pub(super) fn corporate(deadline: Option<NaiveDate>) -> Policy<'static> {
    Policy {
        edition: "v2",
        effective: date(2027, 1, 1),
        scope: send(),
        requirement: Requirement::Required(deadline),
        needs_key_exchange: false,
    }
}

#[test]
fn sc06_standard_boundaries_and_corporate_scope() {
    use Standard::*;
    for (day, status) in [
        (date(2030, 12, 31), BeforeDeprecation),
        (date(2031, 1, 1), Deprecated),
        (date(2035, 12, 31), Deprecated),
        (date(2036, 1, 1), Disallowed),
    ] {
        for role in [Role::Sign, Role::Establish] {
            let result = assess(Scope { role, ..send() }, day, Some(true), None, None, None);
            assert_eq!(result.standard, status);
            assert_eq!(result.past_deadline, None);
        }
    }
    let day = date(2027, 12, 31);
    let early = corporate(Some(date(2028, 12, 31)));
    for preference in [None, Some(date(2029, 1, 31))] {
        let n = assess(send(), day, Some(true), Some(early), preference, None);
        assert_eq!(n.standard, BeforeDeprecation);
        assert_eq!(
            n.requirement,
            Requirement::Required(Some(date(2028, 12, 31)))
        );
        assert_eq!(n.policy.unwrap().edition, "v2");
        assert_eq!(n.preference, preference);
    }
    for (role, status) in [
        (Role::Encrypt, OutsidePlan),
        (Role::VerifyArchive, CheckPermission),
    ] {
        let n = assess(
            Scope { role, ..send() },
            day,
            Some(true),
            Some(early),
            None,
            None,
        );
        assert_eq!(n.standard, status);
        assert_eq!(n.requirement, Requirement::CheckScope);
    }
    assert_eq!(
        assess(send(), day, None, None, Some(day), None).past_deadline,
        None
    );
    assert_eq!(
        assess(
            send(),
            date(2026, 12, 31),
            Some(true),
            Some(early),
            None,
            None
        )
        .requirement,
        Requirement::CheckScope
    );
}

#[test]
fn sc07_sc11_sc12_month_end_and_overdue_are_independent() {
    let now = date(2027, 12, 31);
    let due = date(2030, 12, 31);
    let review = |p, d| assess(send(), now, Some(true), Some(p), None, d);
    for (m, expected) in [(9, -3), (6, 0), (4, 2)] {
        let n = review(
            corporate(Some(date(2028, 6, 30))),
            Some(Duration::Enterprise(m)),
        );
        assert_eq!(n.margin_and_start.unwrap().0, expected);
        assert_eq!(n.past_deadline, Some(false));
    }
    let p = corporate(Some(due));
    for (company, source, margin, year) in [
        (Some(48), Duration::Enterprise(48), -12, 2026),
        (None, Duration::Product(24), 12, 2028),
    ] {
        let n = review(p, Duration::select(company, Some(24)));
        assert_eq!(n.duration, Some(source));
        assert_eq!(n.margin_and_start, Some((margin, date(year, 12, 31))));
        assert_eq!(n.past_deadline, Some(false));
    }
    assert_eq!(
        review(p, Duration::select(None, None)).margin_and_start,
        None
    );
    assert_eq!(
        review(
            Policy {
                requirement: Requirement::Permitted,
                ..p
            },
            None
        )
        .requirement,
        Requirement::Permitted
    );
    let late = assess(send(), date(2031, 1, 1), Some(true), Some(p), None, None);
    assert_eq!(late.past_deadline, Some(true));
    assert_eq!(late.margin_and_start, None);
    assert_eq!(
        schedule(now, date(2028, 3, 31), Duration::Enterprise(1)),
        Some((2, date(2028, 2, 29)))
    );
    assert_eq!(schedule(now, due, Duration::Product(u32::MAX)), None);
    assert_eq!(
        schedule(now, date(2028, 3, 20), Duration::Enterprise(1)),
        None
    );
}

#[test]
fn sc08_sc13_distinguish_certificate_lifetime_and_threat_horizon() {
    let criterion = Some((120, "priority review"));
    let d = Duration::select(Some(24), None);
    let certificate = exposure(false, Some(120), criterion, d, Some(120));
    assert_eq!(certificate.missing, [Gap::KeyEstablishment]);
    assert_eq!(certificate.qualitative, None);
    assert_eq!(certificate.margin_months, None);
    let unknown = exposure(true, None, criterion, d, Some(120));
    assert_eq!(unknown.missing, [Gap::Lifetime]);
    assert_eq!(unknown.qualitative, None);
    assert_eq!(unknown.margin_months, None);
    let partial = exposure(true, Some(120), criterion, None, None);
    assert_eq!(partial.qualitative, Some("priority review"));
    assert_eq!(partial.missing, [Gap::Duration, Gap::Horizon]);
    assert_eq!(partial.margin_months, None);
    let need = assess(
        send(),
        date(2027, 12, 31),
        Some(true),
        Some(corporate(Some(date(2030, 12, 31)))),
        None,
        d,
    );
    for (horizon, expected) in [(120, -24), (144, 0), (180, 36)] {
        let risk = exposure(true, Some(120), criterion, need.duration, Some(horizon));
        assert_eq!(risk.margin_months, Some(expected));
        assert_eq!(risk.qualitative, Some("priority review"));
        assert_eq!(need.margin_and_start.unwrap().0, 12);
    }
}
