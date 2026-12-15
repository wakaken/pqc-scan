use crate::{Applicability, Condition, Premises, Record};

pub(crate) fn date(value: &str) -> Option<chrono::NaiveDate> {
    if value.len() != 10 {
        return None;
    }
    chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()
}

pub(crate) fn version(value: &str) -> Option<[u64; 4]> {
    if value.len() > 64 {
        return None;
    }
    let mut result = [0; 4];
    let parts: Vec<_> = value.split('.').collect();
    if parts.is_empty() || parts.len() > 4 {
        return None;
    }
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        result[i] = part.parse().ok()?;
    }
    Some(result)
}

pub(crate) fn edition(value: &str) -> bool {
    value.split('.').count() == 3
        && value.split('.').all(|p| p == "0" || !p.starts_with('0'))
        && version(value).is_some()
}

pub(crate) fn applies(
    record: &Record,
    when: &[Condition],
    facts: &Premises,
    as_of: &str,
) -> Applicability {
    applies_with_knowledge(record, when, facts, as_of, None)
}

pub(crate) fn applies_with_knowledge(
    record: &Record,
    when: &[Condition],
    facts: &Premises,
    as_of: &str,
    knowledge: Option<&crate::KnowledgeSnapshot>,
) -> Applicability {
    let Some(day) = date(as_of) else {
        return Applicability::Unknown;
    };
    if record
        .valid_from
        .as_deref()
        .and_then(date)
        .is_some_and(|d| day < d)
        || record
            .valid_until
            .as_deref()
            .and_then(date)
            .is_some_and(|d| day > d)
    {
        return Applicability::NotApplicable;
    }
    let mut missing = false;
    for condition in when {
        let result = match condition {
            Condition::Equal { field, value } => facts.get(field).map(|v| v == value),
            Condition::NotEqual { field, value } => facts.get(field).map(|v| v != value),
            Condition::IntegerRange { field, min, max } => {
                integer_condition(facts, field, min, max)
            }
            Condition::VersionRange {
                field,
                min,
                max_exclusive,
            } => version_baseline(facts, field, min, max_exclusive),
            Condition::VersionBaseline {
                field,
                capability_ref,
                comparison,
            } => version_condition(facts, as_of, knowledge, field, capability_ref, comparison),
        };
        match result {
            Some(false) => return Applicability::NotApplicable,
            Some(true) => {}
            None => missing = true,
        }
    }
    if missing {
        Applicability::Unknown
    } else {
        Applicability::Applicable
    }
}

fn version_condition(
    facts: &std::collections::BTreeMap<String, String>,
    as_of: &str,
    knowledge: Option<&crate::KnowledgeSnapshot>,
    field: &str,
    capability_ref: &str,
    comparison: &crate::VersionComparison,
) -> Option<bool> {
    facts
        .get(field)
        .and_then(|v| version(v))
        .zip(
            knowledge
                .and_then(|kb| kb.verified_at(capability_ref, as_of))
                .and_then(|r| crate::messages::version_value(r, "version_min"))
                .and_then(version),
        )
        .map(|(v, baseline)| match comparison {
            crate::VersionComparison::Before => v < baseline,
            crate::VersionComparison::AtLeast => v >= baseline,
        })
}

fn integer_condition(
    facts: &std::collections::BTreeMap<String, String>,
    field: &str,
    min: &u64,
    max: &u64,
) -> Option<bool> {
    facts
        .get(field)
        .and_then(|v| v.parse::<u64>().ok())
        .map(|v| *min <= v && v <= *max)
}

fn version_baseline(
    facts: &std::collections::BTreeMap<String, String>,
    field: &str,
    min: &str,
    max_exclusive: &str,
) -> Option<bool> {
    facts
        .get(field)
        .and_then(|v| version(v))
        .zip(version(min))
        .zip(version(max_exclusive))
        .map(|((v, min), max)| min <= v && v < max)
}

/// Direct edition-baseline dependencies. These are advisory comparisons, not
/// proof that the capability's provider/build conditions hold in a deployment.
pub fn condition_dependencies(record: &Record) -> impl Iterator<Item = &str> {
    let when = match &record.body {
        crate::Body::Recommendation { when, .. } => when.as_slice(),
        _ => &[],
    };
    when.iter().filter_map(|c| match c {
        Condition::VersionBaseline { capability_ref, .. } => Some(capability_ref.as_str()),
        _ => None,
    })
}
