use chrono::{Datelike, Months, NaiveDate};
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub(crate) struct DurationMonths(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub(crate) struct HorizonMonths(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub(crate) struct LifetimeMonths(pub u32);
fn month_end(d: NaiveDate) -> bool {
    d.succ_opt().is_some_and(|next| next.day() == 1)
}

pub(crate) fn schedule(
    as_of: NaiveDate,
    deadline: NaiveDate,
    months: DurationMonths,
) -> Option<(i64, NaiveDate)> {
    if !month_end(as_of) || !month_end(deadline) {
        return None;
    }

    let latest = deadline
        .succ_opt()?
        .checked_sub_months(Months::new(months.0))?
        .pred_opt()?;
    let remaining = i64::from(deadline.year() - as_of.year()) * 12 + i64::from(deadline.month())
        - i64::from(as_of.month());
    Some((remaining - i64::from(months.0), latest))
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Gap {
    KeyEstablishment,
    Lifetime,
    Criteria,
    Duration,
    Horizon,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Exposure<'a> {
    pub qualitative: Option<&'a str>,
    pub margin_months: Option<i64>,
    pub missing: Vec<Gap>,
}

// A reviewed qualitative outcome is supplied for a specific lifetime.
// All quantities here are already expressed in months.
pub(crate) fn exposure<'a>(
    vulnerable_exchange_confirmed: bool,
    lifetime: Option<LifetimeMonths>,
    criterion: Option<(LifetimeMonths, &'a str)>,
    duration: Option<DurationMonths>,
    horizon: Option<HorizonMonths>,
) -> Exposure<'a> {
    let mut result = Exposure {
        qualitative: None,
        margin_months: None,
        missing: vec![],
    };
    if !vulnerable_exchange_confirmed {
        result.missing.push(Gap::KeyEstablishment);
    }
    if lifetime.is_none() {
        result.missing.push(Gap::Lifetime);
    }
    if !result.missing.is_empty() {
        return result;
    }
    let Some(life) = lifetime else { return result };
    result.qualitative = criterion
        .filter(|(months, _)| *months == life)
        .map(|(_, label)| label);
    if result.qualitative.is_none() {
        result.missing.push(Gap::Criteria);
    }
    if duration.is_none() {
        result.missing.push(Gap::Duration);
    }
    if horizon.is_none() {
        result.missing.push(Gap::Horizon);
    }
    result.margin_months = horizon
        .zip(duration)
        .map(|(h, d)| i64::from(h.0) - i64::from(life.0) - i64::from(d.0));
    result
}
