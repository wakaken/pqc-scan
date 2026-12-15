//! Decisions over validated declarations. Provenance and replay stay at the boundary.
use super::timing::{self, DurationMonths, HorizonMonths, LifetimeMonths};
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

type FollowUp = BTreeSet<&'static str>;
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(super) struct UseId<'a>(pub &'a str);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(super) struct ScopeId<'a>(pub &'a str);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(super) struct OptionId<'a>(pub &'a str);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(super) struct TrialId<'a>(pub &'a str);

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Role {
    Sign,
    Verify,
    VerifyArchive,
    Establish,
    Encrypt,
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Requirement {
    Required,
    Permitted,
    Unknown,
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Confirmation {
    Active,
    Unused,
    Unknown,
    Conflict,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Answer {
    Active,
    Unused,
    Planned,
    TestOnly,
    Unknown,
    Yes,
    No,
    Allowed,
    Prohibited,
    Conflict,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Usage,
    Deployment,
    NewUse,
    OldSigningStopped,
    Interoperability,
    KeyRetired,
    RollbackPrevented,
    Retention,
}
#[derive(Deserialize)]
pub(super) struct Record<'a> {
    id: &'a str,
    kind: Kind,
    source: &'a str,
    value: Answer,
    reason: Option<&'a str>,
}
impl Record<'_> {
    fn eligible(&self) -> bool {
        match self.source {
            "operations" | "owner" | "review" => true,
            "test" => self.kind == Kind::Interoperability,
            "policy" => self.kind == Kind::Retention,
            _ => false,
        }
    }
}
#[derive(Clone, Copy, Default, Deserialize)]
pub(super) struct Policy<'a> {
    id: Option<&'a str>,
    edition: Option<&'a str>,
    clause: Option<&'a str>,
    algorithm: Option<&'a str>,
    parameters: Option<&'a str>,
    standard: Option<&'a str>,
    requirement: Option<Requirement>,
    deadline: Option<NaiveDate>,
    #[serde(default)]
    needs_exchange: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Exchange {
    Vulnerable,
    Other,
    Unknown,
}
#[derive(Deserialize)]
struct Horizon<'a> {
    id: &'a str,
    months: HorizonMonths,
}
#[derive(Deserialize)]
pub(super) struct Estimate<'a> {
    id: &'a str,
    preference: Option<&'a str>,
    enterprise_months: Option<DurationMonths>,
    confidentiality_months: Option<LifetimeMonths>,
    exchange: Option<Exchange>,
    criterion: Option<&'a str>,
    classification: Option<&'a str>,
    #[serde(default, borrow)]
    horizons: Vec<Horizon<'a>>,
}

#[derive(Default)]
pub(super) struct Declarations<'a> {
    pub records: Confirmations<'a>,
    pub policies: Vec<Policy<'a>>,
    pub estimates: Vec<Estimate<'a>>,
    pub options: Vec<(bool, Change<'a>)>,
    pub trials: BTreeMap<OptionId<'a>, Vec<(bool, Trial<'a>)>>,
    pub reviews: BTreeMap<TrialId<'a>, &'a str>,
}
#[derive(Serialize)]
pub(super) struct Assessment<'a> {
    record_ids: Vec<&'a str>,
    pub confirmation: Confirmation,
    need: Need<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hndl: Option<Exposure<'a>>,
    options: Vec<ChangeAssessment<'a>>,
    operations: Operations<'a>,
    next: FollowUp,
}

impl<'a> Declarations<'a> {
    pub fn evaluate(&self, role: Role, scope: ScopeId<'_>, day: NaiveDate) -> Assessment<'a> {
        let mut next = FollowUp::new();
        let confirmation = match self
            .records
            .answers
            .get(&Kind::Usage)
            .copied()
            .unwrap_or(Answer::Unknown)
        {
            Answer::Active => Confirmation::Active,
            Answer::Unused => Confirmation::Unused,
            Answer::Conflict => Confirmation::Conflict,
            _ => Confirmation::Unknown,
        };
        if matches!(confirmation, Confirmation::Unknown | Confirmation::Conflict) {
            next.insert("confirm_usage");
        }
        let policy = Policy::resolve(&self.policies, &mut next);
        let timing = Timing::combine(&self.estimates, &mut next);
        let need = policy.assess(role, day, &timing, &mut next);
        let hndl = timing.exposure(role, &mut next);
        let options = self
            .options
            .iter()
            .map(|(active, change)| change.assess(*active, scope, self, &mut next))
            .collect();
        let operations = self.records.operations(role, need.requirement, &mut next);
        Assessment {
            record_ids: self.records.ids.clone(),
            confirmation,
            need,
            hndl,
            options,
            operations,
            next,
        }
    }
}

// Preserve every declaration ID for audit. Resolve all kinds in one pass.
// A later vote cannot reverse an existing disagreement.
#[derive(Default)]
pub(super) struct Confirmations<'a> {
    ids: Vec<&'a str>,
    answers: BTreeMap<Kind, Answer>,
    reason: Option<&'a str>,
}
impl<'a> Confirmations<'a> {
    pub fn record(&mut self, active: bool, r: Record<'a>) {
        self.ids.push(r.id);
        if !active
            || !r.eligible()
            || matches!(
                r.value,
                Answer::Unknown | Answer::Planned | Answer::TestOnly
            )
        {
            return;
        }
        if r.kind == Kind::Retention && r.value == Answer::Allowed {
            self.reason = self.reason.or(r.reason);
        }
        let answer = self.answers.entry(r.kind).or_insert(r.value);
        if *answer != r.value {
            *answer = Answer::Conflict;
        }
    }

    fn operations(
        &self,
        role: Role,
        requirement: Requirement,
        follow: &mut FollowUp,
    ) -> Operations<'a> {
        let mut status = |kind| {
            let answer = self.answers.get(&kind).copied().unwrap_or(Answer::Unknown);
            if answer == Answer::Conflict {
                follow.insert("resolve_operation_conflict");
            }
            answer
        };
        let deployment = status(Kind::Deployment);
        let new_use = status(Kind::NewUse);
        let old_signing_stopped = status(Kind::OldSigningStopped);
        let interoperability = status(Kind::Interoperability);
        let key_retired = status(Kind::KeyRetired);
        let rollback_prevented = status(Kind::RollbackPrevented);
        if new_use == Answer::Yes {
            if role == Role::Sign && old_signing_stopped != Answer::Yes {
                follow.insert("confirm_signing_stop");
            }
            if key_retired != Answer::Yes {
                follow.insert("confirm_key_retirement");
            }
            if rollback_prevented != Answer::Yes {
                follow.insert("check_rollback_risk");
            }
        }
        let (retention, reason) = self.archive_permission(role, requirement, follow);
        Operations {
            deployment,
            new_use,
            old_signing_stopped,
            interoperability,
            key_retired,
            rollback_prevented,
            retention,
            reason,
        }
    }
    fn archive_permission(
        &self,
        role: Role,
        requirement: Requirement,
        follow: &mut FollowUp,
    ) -> (Retention, Option<&'a str>) {
        let reason = self.reason;
        let answer = self
            .answers
            .get(&Kind::Retention)
            .copied()
            .unwrap_or(Answer::Unknown);
        let retention = match (role, answer, requirement, reason) {
            (Role::VerifyArchive, Answer::Allowed, Requirement::Permitted, Some(_)) => {
                Retention::Allowed
            }
            (Role::VerifyArchive, Answer::Prohibited, _, _)
            | (Role::VerifyArchive, _, Requirement::Required, _) => Retention::ActionRequired,
            (Role::VerifyArchive, _, _, _) => {
                follow.insert("review_archive_permission");
                Retention::Unknown
            }
            _ => Retention::NotApplicable,
        };
        (retention, reason)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Retention {
    Allowed,
    ActionRequired,
    Unknown,
    NotApplicable,
}
#[derive(Serialize)]
struct Operations<'a> {
    deployment: Answer,
    new_use: Answer,
    old_signing_stopped: Answer,
    interoperability: Answer,
    key_retired: Answer,
    rollback_prevented: Answer,
    retention: Retention,
    reason: Option<&'a str>,
}

#[derive(Serialize)]
struct Need<'a> {
    policy: Option<&'a str>,
    edition: Option<&'a str>,
    clause: Option<&'a str>,
    algorithm: Option<&'a str>,
    parameters: Option<&'a str>,
    standard: Standard,
    requirement: Requirement,
    deadline: Option<NaiveDate>,
    preference: Option<&'a str>,
    timing: Option<&'a str>,
    enterprise_months: Option<DurationMonths>,
    margin_months: Option<i64>,
    latest_start: Option<NaiveDate>,
    past_deadline: Option<bool>,
    urgency: &'static str,
}
#[derive(Serialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
enum Standard {
    CheckPermission,
    OutsidePlan,
    BeforeDeprecation,
    Deprecated,
    Disallowed,
    Unknown,
}

// Missing policy fields participate in comparison, unlike independent estimates.
fn retain_agreed<T: Eq>(value: &mut Option<T>, other: Option<T>, follow: &mut FollowUp) {
    if *value != other {
        *value = None;
        follow.insert("resolve_policy_conflict");
    }
}
impl<'a> Policy<'a> {
    fn resolve(policies: &[Self], follow: &mut FollowUp) -> Self {
        let Some((first, others)) = policies.split_first() else {
            return Self::default();
        };
        let mut agreed = *first;
        for p in others {
            agreed.id = None;
            agreed.needs_exchange |= p.needs_exchange;
            retain_agreed(&mut agreed.edition, p.edition, follow);
            retain_agreed(&mut agreed.clause, p.clause, follow);
            retain_agreed(&mut agreed.algorithm, p.algorithm, follow);
            retain_agreed(&mut agreed.parameters, p.parameters, follow);
            retain_agreed(&mut agreed.standard, p.standard, follow);
            retain_agreed(&mut agreed.requirement, p.requirement, follow);
            retain_agreed(&mut agreed.deadline, p.deadline, follow);
        }
        agreed
    }

    fn requirement(&self, missing: bool) -> Requirement {
        if missing || self.algorithm.is_none() || self.parameters.is_none() {
            Requirement::Unknown
        } else {
            self.requirement.unwrap_or(Requirement::Unknown)
        }
    }
    fn assess(
        &self,
        role: Role,
        day: NaiveDate,
        t: &Timing<'a>,
        follow: &mut FollowUp,
    ) -> Need<'a> {
        let missing = self.needs_exchange
            && !matches!(t.exchange, Some(Exchange::Vulnerable | Exchange::Other));
        if missing {
            follow.insert("confirm_key_establishment");
        }
        let requirement = self.requirement(missing);
        if requirement == Requirement::Unknown {
            follow.insert("check_policy_scope");
        }
        let standard = self.standard(role, day, missing);
        if standard == Standard::Unknown {
            follow.insert("check_standard_scope");
        }
        let deadline = (requirement == Requirement::Required)
            .then_some(self.deadline)
            .flatten();
        let schedule = deadline
            .zip(t.duration)
            .and_then(|(d, m)| timing::schedule(day, d, m));
        let past_deadline = deadline.map(|d| day > d);
        if requirement == Requirement::Required {
            check_schedule(deadline, t.duration, schedule, follow);
        }
        Need {
            policy: self.id,
            edition: self.edition,
            clause: self.clause,
            algorithm: self.algorithm,
            parameters: self.parameters,
            standard,
            requirement,
            deadline,
            preference: t.preference,
            timing: t.id,
            enterprise_months: t.duration,
            margin_months: schedule.map(|s| s.0),
            latest_start: schedule.map(|s| s.1),
            past_deadline,
            urgency: urgency(past_deadline, schedule),
        }
    }

    fn standard(&self, role: Role, day: NaiveDate, missing: bool) -> Standard {
        match (role, self.standard, self.algorithm) {
            (Role::VerifyArchive | Role::Verify, _, _) => return Standard::CheckPermission,
            (Role::Encrypt, _, _) | (_, Some("outside"), _) => return Standard::OutsidePlan,
            (
                Role::Sign,
                Some("table2"),
                Some("RSA" | "RSA-PSS" | "ECDSA" | "DSA" | "Ed25519" | "Ed448"),
            )
            | (Role::Establish, Some("table4"), Some("RSA" | "DH" | "ECDH" | "X25519" | "X448")) => {
            }
            _ => return Standard::Unknown,
        }
        if missing || !self.has_parameters() {
            return Standard::Unknown;
        }
        match day.year() {
            ..=2030 => Standard::BeforeDeprecation,
            2031..=2035 => Standard::Deprecated,
            _ => Standard::Disallowed,
        }
    }
    fn has_parameters(&self) -> bool {
        self.parameters.is_some_and(|p| {
            !matches!(
                p.to_ascii_lowercase().as_str(),
                "unknown" | "unspecified" | "0"
            )
        })
    }
}
fn check_schedule(
    deadline: Option<NaiveDate>,
    duration: Option<DurationMonths>,
    schedule: Option<(i64, NaiveDate)>,
    follow: &mut FollowUp,
) {
    if deadline.is_none() {
        follow.insert("confirm_deadline");
    }
    if duration.is_none() {
        follow.insert("estimate_duration");
    }
    if duration.is_some() && deadline.is_some() && schedule.is_none() {
        follow.insert("review_calendar_boundary");
    }
}
fn urgency(overdue: Option<bool>, schedule: Option<(i64, NaiveDate)>) -> &'static str {
    match (overdue, schedule) {
        (Some(true), _) => "past_deadline",
        (_, Some((m, _))) if m < 0 => "shortfall",
        (_, Some((0, _))) => "no_margin",
        (_, Some(_)) => "margin",
        _ => "unknown",
    }
}

struct Timing<'a> {
    id: Option<&'a str>,
    preference: Option<&'a str>,
    duration: Option<DurationMonths>,
    lifetime: Option<LifetimeMonths>,
    exchange: Option<Exchange>,
    criterion: Option<(&'a str, &'a str)>,
    horizons: Vec<Horizon<'a>>,
}
#[derive(Serialize)]
struct Exposure<'a> {
    months: Option<LifetimeMonths>,
    criterion: Option<&'a str>,
    classification: Option<&'a str>,
    missing: Vec<timing::Gap>,
    horizons: Vec<Scenario<'a>>,
}
#[derive(Serialize)]
struct Scenario<'a> {
    id: &'a str,
    months: HorizonMonths,
    margin_months: Option<i64>,
}

fn estimate<T: Eq>(mut values: impl Iterator<Item = T>, follow: &mut FollowUp) -> Option<T> {
    let first = values.next()?;
    if values.all(|v| v == first) {
        Some(first)
    } else {
        follow.insert("resolve_timing_conflict");
        None
    }
}
impl<'a> Horizon<'a> {
    fn agreed(rows: &[Estimate<'a>], follow: &mut FollowUp) -> Vec<Self> {
        let mut by_id = BTreeMap::new();
        for h in rows.iter().flat_map(|r| &r.horizons) {
            let current = by_id.entry(h.id).or_insert(Some(h.months));
            if *current != Some(h.months) {
                *current = None;
                follow.insert("resolve_timing_conflict");
            }
        }
        by_id
            .into_iter()
            .filter_map(|(id, months)| {
                Some(Self {
                    id,
                    months: months?,
                })
            })
            .collect()
    }
}
impl<'a> Timing<'a> {
    fn combine(rows: &[Estimate<'a>], follow: &mut FollowUp) -> Self {
        let horizons = Horizon::agreed(rows, follow);
        Self {
            id: match rows {
                [row] => Some(row.id),
                _ => None,
            },
            preference: estimate(rows.iter().filter_map(|r| r.preference), follow),
            duration: estimate(rows.iter().filter_map(|r| r.enterprise_months), follow),
            lifetime: estimate(rows.iter().filter_map(|r| r.confidentiality_months), follow),
            exchange: estimate(rows.iter().filter_map(|r| r.exchange), follow),
            criterion: estimate(
                rows.iter()
                    .filter_map(|r| r.criterion.zip(r.classification)),
                follow,
            ),
            horizons,
        }
    }

    fn exposure(&self, role: Role, follow: &mut FollowUp) -> Option<Exposure<'a>> {
        if role != Role::Establish && self.lifetime.is_none() && self.horizons.is_empty() {
            return None;
        }
        let confirmed = role == Role::Establish && self.exchange == Some(Exchange::Vulnerable);
        let criterion = self.lifetime.zip(self.criterion.map(|(_, c)| c));
        let evaluate = |h| timing::exposure(confirmed, self.lifetime, criterion, self.duration, h);
        let exp = evaluate(self.horizons.first().map(|h| h.months));
        let horizons = self
            .horizons
            .iter()
            .map(|h| Scenario {
                id: h.id,
                months: h.months,
                margin_months: evaluate(Some(h.months)).margin_months,
            })
            .collect();
        self.exposure_checks(confirmed, exp.qualitative, follow);
        Some(Exposure {
            months: self.lifetime,
            criterion: self.criterion.map(|(c, _)| c),
            classification: exp.qualitative,
            missing: exp.missing,
            horizons,
        })
    }
    fn exposure_checks(&self, confirmed: bool, qualitative: Option<&str>, follow: &mut FollowUp) {
        if !confirmed {
            follow.insert("confirm_key_establishment");
        }
        if confirmed && self.duration.is_none() {
            follow.insert("estimate_duration");
        }
        if confirmed && self.horizons.is_empty() {
            follow.insert("confirm_horizon");
        }
        if confirmed && self.lifetime.is_some() && qualitative.is_none() {
            follow.insert("confirm_criterion");
        }
        if self.lifetime.is_none() {
            follow.insert("confirm_confidentiality");
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Change<'a> {
    #[serde(borrow)]
    id: OptionId<'a>,
    candidate: &'a str,
    method: &'a str,
    conditions: Vec<Condition<'a>>,
    alternative: Option<OptionId<'a>>,
    peer_use: Option<UseId<'a>>,
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub(super) enum Status {
    Supported,
    Blocked,
    Unknown,
}
#[derive(Serialize, Deserialize, Copy, Clone)]
pub(super) struct Condition<'a> {
    name: &'a str,
    pub status: Status,
    contact: &'a str,
}

#[derive(Deserialize)]
pub(super) struct Trial<'a> {
    #[serde(borrow)]
    pub id: TrialId<'a>,
    pub option: OptionId<'a>,
    scope: ScopeId<'a>,
    condition: &'a str,
    performed_at: &'a str,
    passed: bool,
}
#[derive(Serialize)]
struct TestResult<'a> {
    id: TrialId<'a>,
    scope: ScopeId<'a>,
    condition: &'a str,
    performed_at: &'a str,
    passed: bool,
    applicable: bool,
    review: Option<&'a str>,
}
#[derive(Serialize)]
struct ChangeAssessment<'a> {
    id: OptionId<'a>,
    candidate: &'a str,
    method: &'a str,
    state: Status,
    #[serde(flatten)]
    prerequisites: Prerequisites<'a>,
    alternative: Option<OptionId<'a>>,
    peer_use: Option<UseId<'a>>,
    tests: Vec<TestResult<'a>>,
    next: Vec<&'static str>,
}

impl<'a> Change<'a> {
    fn assess(
        &self,
        active: bool,
        scope: ScopeId<'_>,
        declarations: &Declarations<'a>,
        follow: &mut FollowUp,
    ) -> ChangeAssessment<'a> {
        let prerequisites = Prerequisites::classify(&self.conditions, active);
        let state = prerequisites.state(follow);
        let mut passed = BTreeSet::new();
        let mut failed = BTreeSet::new();
        let mut tests = vec![];
        for (current, t) in declarations.trials.get(&self.id).into_iter().flatten() {
            let review = declarations.reviews.get(&t.id).copied();
            let here = t.scope == scope;
            let valid = active && *current;
            let applicable = valid && t.passed && (here || review.is_some());
            if applicable {
                passed.insert(t.condition);
            }
            if valid && !t.passed {
                if here {
                    failed.insert(t.condition);
                }
                follow.insert("investigate_failure");
            }
            tests.push(TestResult {
                id: t.id,
                scope: t.scope,
                condition: t.condition,
                performed_at: t.performed_at,
                passed: t.passed,
                applicable,
                review,
            });
        }
        let next = next_actions(&passed, &failed, &prerequisites.dependencies, follow);
        ChangeAssessment {
            id: self.id,
            candidate: self.candidate,
            method: self.method,
            state,
            prerequisites,
            alternative: self.alternative,
            peer_use: self.peer_use,
            tests,
            next,
        }
    }
}

#[derive(Default, Serialize)]
pub(super) struct Prerequisites<'a> {
    supported: Vec<Condition<'a>>,
    pub blockers: Vec<Condition<'a>>,
    pub missing: Vec<Condition<'a>>,
    pub dependencies: Vec<Condition<'a>>,
}
impl<'a> Prerequisites<'a> {
    pub fn classify(conditions: &[Condition<'a>], active: bool) -> Self {
        let mut result = Self::default();
        for mut c in conditions.iter().copied() {
            if !active {
                c.status = Status::Unknown;
            }
            match (c.name, c.status) {
                ("peer" | "verifiers" | "future_candidate", _) => result.dependencies.push(c),
                (_, Status::Blocked) => result.blockers.push(c),
                (_, Status::Unknown) => result.missing.push(c),
                (_, Status::Supported) => result.supported.push(c),
            }
        }
        result
    }
    pub fn state(&self, follow: &mut FollowUp) -> Status {
        if !self.blockers.is_empty() {
            follow.insert("review_alternative");
            Status::Blocked
        } else if !self.missing.is_empty() || self.supported.is_empty() {
            follow.insert("check_prerequisites");
            Status::Unknown
        } else {
            Status::Supported
        }
    }
}

fn next_actions(
    passed: &BTreeSet<&str>,
    failed: &BTreeSet<&str>,
    dependencies: &[Condition<'_>],
    follow: &mut FollowUp,
) -> Vec<&'static str> {
    let future = dependencies.iter().find(|c| c.name == "future_candidate");
    let mut next = vec![];
    for (condition, action) in [
        ("interoperability", "test_interoperability"),
        ("load", "test_load"),
        ("rollback", "test_rollback"),
        ("future_candidate", "ask_supplier"),
    ] {
        let confirmed = match (condition, future) {
            ("future_candidate", Some(c)) => c.status == Status::Supported,
            _ => passed.contains(condition),
        };
        if !confirmed || failed.contains(condition) {
            next.push(action);
            follow.insert(action);
        }
    }

    next
}
