//! Bounded factual substitutions; no expressions, nested templates or code.
use crate::{Body, Condition, Error, KnowledgeSnapshot, Record, Result};
use std::collections::BTreeSet;

fn substitutions(text: &str) -> Result<Vec<(usize, usize, &str, &str)>> {
    let mut result = vec![];
    let mut offset = 0;
    while let Some(start) = text[offset..].find("{{kb:") {
        let start = offset + start;
        let end = text[start..].find("}}").ok_or(Error::InvalidData)? + start + 2;
        let (id, property) = text[start + 5..end - 2]
            .split_once('#')
            .ok_or(Error::InvalidData)?;
        if !id.starts_with("cap:")
            || id.len() > 256
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b":._/-".contains(&b))
            || ![
                "version_min",
                "version_max_exclusive",
                "backend_version_min",
                "backend_version_max_exclusive",
            ]
            .contains(&property)
            || result.len() >= 8
        {
            return Err(Error::InvalidData);
        }
        result.push((start, end, id, property));
        offset = end;
    }
    Ok(result)
}

fn text_fields(record: &Record) -> impl Iterator<Item = (&str, bool)> {
    let fields = match &record.body {
        Body::Message { fields, steps, .. } => Some((fields, steps)),
        _ => None,
    };
    fields.into_iter().flat_map(|(fields, steps)| {
        fields
            .iter()
            .map(|(key, value)| {
                (
                    value.as_str(),
                    [
                        "title",
                        "rationale",
                        "description",
                        "migration_hint",
                        "example.before",
                        "example.after",
                    ]
                    .contains(&key.as_str())
                        || crate::remediation::is_text(key),
                )
            })
            .chain(steps.iter().map(|s| (s.as_str(), true)))
    })
}

/// Direct factual references for validation and update impact reporting.
pub fn message_dependencies(record: &Record) -> Result<BTreeSet<&str>> {
    let mut refs = BTreeSet::new();
    refs.extend(crate::remediation::dependencies(record).map(|(_, id)| id));
    let mut count = 0;
    for (text, allowed) in text_fields(record) {
        let parts = substitutions(text)?;
        if !allowed && !parts.is_empty() {
            return Err(Error::InvalidData);
        }
        count += parts.len();
        if count > 128 {
            return Err(Error::ResourceLimit);
        }
        refs.extend(parts.into_iter().map(|(_, _, id, _)| id));
    }
    Ok(refs)
}

pub(crate) fn substitution_dependencies(record: &Record) -> Result<BTreeSet<(&str, &str)>> {
    let mut refs = BTreeSet::new();
    for (text, _) in text_fields(record) {
        refs.extend(
            substitutions(text)?
                .into_iter()
                .map(|(_, _, id, property)| (id, property)),
        );
    }
    Ok(refs)
}

pub(crate) fn version_value<'a>(record: &'a Record, property: &str) -> Option<&'a str> {
    let Body::Capability { when, .. } = &record.body else {
        return None;
    };
    let (selected_field, select_max) = match property {
        "version_min" => ("library.version", false),
        "version_max_exclusive" => ("library.version", true),
        "backend_version_min" => ("backend.version", false),
        "backend_version_max_exclusive" => ("backend.version", true),
        _ => return None,
    };
    let mut ranges = when.iter().filter_map(|condition| match condition {
        Condition::VersionRange {
            field,
            min,
            max_exclusive,
        } if field == selected_field => Some((min, max_exclusive)),
        _ => None,
    });
    let (min, max) = ranges.next()?;
    if ranges.next().is_some() {
        return None;
    }
    Some(if select_max { max } else { min })
}

pub(crate) fn validate_references(
    record: &Record,
    records: &std::collections::BTreeMap<String, Record>,
) -> Result<()> {
    message_dependencies(record)?;
    for (text, _) in text_fields(record) {
        for (_, _, id, property) in substitutions(text)? {
            let target = records.get(id).ok_or(Error::InvalidReference)?;
            if version_value(target, property).is_none()
                || (record.verification == crate::Verification::Verified
                    && target.verification != crate::Verification::Verified)
            {
                return Err(Error::InvalidReference);
            }
        }
    }
    Ok(())
}

impl KnowledgeSnapshot {
    /// Render catalog facts, without asserting that their deployment conditions hold.
    /// Callers must keep the explanatory conditions in their message text.
    pub fn render_message(
        &self,
        record: &Record,
        date: &str,
    ) -> Option<(Record, BTreeSet<String>)> {
        let record = self.verified_at(&record.id, date)?;
        let mut used = BTreeSet::from([record.id.clone()]);
        used.extend(
            crate::remediation::current_dependencies(record, |id| self.record(id), date)?
                .into_iter()
                .map(str::to_owned),
        );

        let mut result = record.clone();
        let Body::Message { fields, steps, .. } = &mut result.body else {
            return None;
        };
        for value in fields.values_mut().chain(steps.iter_mut()) {
            *value = substitute_message(value, &mut used, |id| self.verified_at(id, date))?;
        }
        Some((result, used))
    }
}

fn substitute_message<'a>(
    text: &str,
    used: &mut BTreeSet<String>,
    verified: impl Fn(&str) -> Option<&'a Record>,
) -> Option<String> {
    let mut output = String::new();
    let mut offset = 0;
    for (start, end, id, property) in substitutions(text).ok()? {
        output.push_str(&text[offset..start]);
        let target = verified(id)?;
        output.push_str(version_value(target, property)?);
        used.insert(id.into());
        offset = end;
    }
    output.push_str(&text[offset..]);
    (output.len() <= 4096).then_some(output)
}
