//! Rebuilds findings from the `torvon:finding:<n>:<field>` properties of a component.

use super::from_document::ReadError;
use crate::contract::{
    Context, EndpointRef, Family, Finding, Location, Place, Pqc, Severity, Status, Track,
};
use crate::property_names::{self as names, field};
use std::collections::BTreeMap;

/// Groups `torvon:finding:<n>:<field>` entries by `<n>` and builds one finding per group.
pub(super) fn read_findings(
    properties: &[(&str, &str)],
    asset: usize,
) -> Result<Vec<(usize, Finding)>, ReadError> {
    finding_groups(properties)?
        .into_iter()
        .map(|(index, fields)| Ok((index, read_finding(&fields, asset)?)))
        .collect()
}

/// Fields of each finding group, by finding index.
type Groups<'a> = BTreeMap<usize, BTreeMap<&'a str, &'a str>>;

/// Groups the `torvon:finding:<n>:<field>` entries by `<n>`.
pub(super) fn finding_groups<'a>(
    properties: &[(&'a str, &'a str)],
) -> Result<Groups<'a>, ReadError> {
    let mut groups: BTreeMap<usize, BTreeMap<&str, &str>> = BTreeMap::new();
    for (name, value) in properties {
        let Some(rest) = name.strip_prefix(names::FINDING_PREFIX) else {
            continue;
        };
        let Some((index, field_name)) = rest.split_once(':') else {
            continue;
        };
        let index = index
            .parse()
            .map_err(|_| ReadError::BadNumber("finding index"))?;
        groups.entry(index).or_default().insert(field_name, value);
    }
    Ok(groups)
}

fn read_finding(fields: &BTreeMap<&str, &str>, asset: usize) -> Result<Finding, ReadError> {
    let get = |name: &'static str| {
        fields
            .get(name)
            .copied()
            .filter(|value| !value.is_empty())
            .ok_or(ReadError::MissingField(name))
    };
    let line = fields
        .get(field::LINE)
        .map(|value| number(value, field::LINE))
        .transpose()?;
    let finding = Finding {
        asset,
        rule_id: get(field::RULE_ID)?.to_string(),
        track: optional(fields, field::TRACK, Track::parse)?,
        severity: Severity::parse(get(field::SEVERITY)?)
            .ok_or(ReadError::UnknownValue(field::SEVERITY))?,
        status: optional(fields, field::STATUS, Status::parse)?,
        language: get(field::LANGUAGE)?.to_string(),
        place: read_place(fields, get, line)?,
        recommendation: fields
            .get(field::RECOMMENDATION)
            .copied()
            .unwrap_or("")
            .to_string(),
        context: optional(fields, field::CONTEXT, Context::parse)?.unwrap_or(Context::Main),
        pqc: optional(fields, field::PQC, Pqc::parse)?.unwrap_or(Pqc::NotFlagged),
        family: optional(fields, field::FAMILY, Family::parse)?,
        name_as_written: fields
            .get(field::NAME_AS_WRITTEN)
            .copied()
            .filter(|value| !value.is_empty())
            .map(str::to_string),
    };
    finding.check()?;
    Ok(finding)
}

/// The place of a finding: a file with its line, or an endpoint, and never both.
fn read_place<'a>(
    fields: &BTreeMap<&str, &str>,
    get: impl Fn(&'static str) -> Result<&'a str, ReadError>,
    line: Option<u32>,
) -> Result<Place, ReadError> {
    let has_endpoint = fields.contains_key(field::ENDPOINT);
    if has_endpoint == fields.contains_key(field::FILE) {
        return Err(ReadError::MissingField(field::FILE));
    }
    if has_endpoint {
        let endpoint = EndpointRef::new(get(field::ENDPOINT)?)
            .ok_or(ReadError::MissingField(field::ENDPOINT))?;
        return Ok(Place::Endpoint(endpoint));
    }
    Ok(Place::File(Location::new(get(field::FILE)?, line)))
}

/// A field that may be absent: `None` when missing or empty, an error when unknown.
pub(super) fn optional<T>(
    fields: &BTreeMap<&str, &str>,
    name: &'static str,
    parse: fn(&str) -> Option<T>,
) -> Result<Option<T>, ReadError> {
    match fields.get(name).copied().filter(|value| !value.is_empty()) {
        None => Ok(None),
        Some(text) => parse(text).map(Some).ok_or(ReadError::UnknownValue(name)),
    }
}

fn number(text: &str, name: &'static str) -> Result<u32, ReadError> {
    text.parse().map_err(|_| ReadError::BadNumber(name))
}
