//! Rebuilds the scan coverage from the properties of `metadata`.

use super::from_document::ReadError;
use crate::contract::{Coverage, IncompleteEntry, IncompleteReason};
use crate::property_names::{self as names, incomplete_field};
use std::collections::BTreeMap;

/// The coverage a document states, or `None` when it states none.
pub(super) fn read_coverage(properties: &[(&str, &str)]) -> Result<Option<Coverage>, ReadError> {
    let find = |name: &str| {
        properties
            .iter()
            .find(|(candidate, _)| *candidate == name)
            .map(|(_, value)| *value)
    };
    let analyzed = find(names::FILES_ANALYZED);
    let with_errors = find(names::FILES_WITH_PARSE_ERRORS);
    let more = find(names::INCOMPLETE_MORE);
    let incomplete = read_incomplete(properties)?;
    let searched = find(names::SEARCHED_LANGUAGES);
    let not_measured = read_not_measured(properties)?;
    let marker = searched.is_some() || !not_measured.is_empty();
    if analyzed.is_none()
        && with_errors.is_none()
        && more.is_none()
        && incomplete.is_empty()
        && !marker
    {
        return Ok(None);
    }
    Ok(Some(Coverage {
        files_analyzed: count(analyzed, "files-analyzed")?,
        files_with_parse_errors: count(with_errors, "files-with-parse-errors")?,
        incomplete,
        incomplete_more: count(more, "incomplete-more")?,
        searched_languages: searched
            .map(|text| text.split(',').map(str::to_string).collect())
            .unwrap_or_default(),
        not_measured,
    }))
}

/// The `torvon:not-measured:<n>` sentences, in index order.
fn read_not_measured(properties: &[(&str, &str)]) -> Result<Vec<String>, ReadError> {
    let mut lines = BTreeMap::new();
    for (name, value) in properties {
        if let Some(index) = name.strip_prefix(names::NOT_MEASURED_PREFIX) {
            let index: usize = index
                .parse()
                .map_err(|_| ReadError::BadNumber("not-measured index"))?;
            lines.insert(index, (*value).to_string());
        }
    }
    Ok(lines.into_values().collect())
}

fn count(text: Option<&str>, name: &'static str) -> Result<u32, ReadError> {
    text.map_or(Ok(0), |text| {
        text.parse().map_err(|_| ReadError::BadNumber(name))
    })
}

/// Groups `torvon:incomplete:<n>:<field>` entries by `<n>`, in index order.
fn read_incomplete(properties: &[(&str, &str)]) -> Result<Vec<IncompleteEntry>, ReadError> {
    let mut groups: BTreeMap<usize, BTreeMap<&str, &str>> = BTreeMap::new();
    for (name, value) in properties {
        let Some(rest) = name.strip_prefix(names::INCOMPLETE_PREFIX) else {
            continue;
        };
        let Some((index, field_name)) = rest.split_once(':') else {
            continue;
        };
        let index = index
            .parse()
            .map_err(|_| ReadError::BadNumber("incomplete index"))?;
        groups.entry(index).or_default().insert(field_name, value);
    }
    groups
        .into_values()
        .map(|fields| {
            let get = |name: &'static str| {
                fields
                    .get(name)
                    .copied()
                    .filter(|value| !value.is_empty())
                    .ok_or(ReadError::MissingField(name))
            };
            Ok(IncompleteEntry {
                file: get(incomplete_field::FILE)?.to_string(),
                reason: IncompleteReason::parse(get(incomplete_field::REASON)?)
                    .ok_or(ReadError::UnknownValue(incomplete_field::REASON))?,
            })
        })
        .collect()
}
