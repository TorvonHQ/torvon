//! Checks the `torvon:finding:<n>:<field>` groups of one `properties` array.

use super::property_value::{is_decimal, is_index, Property};
use super::verdict::Violation;
use crate::property_names::{field, FINDING_PREFIX, REQUIRED_FINDING_FIELDS};
use std::collections::BTreeMap;

/// Groups the finding entries by `<n>` and checks each group.
pub fn check(
    pointer: &str,
    properties: &[Property],
    seen_indexes: &mut Vec<String>,
    violations: &mut Vec<Violation>,
) {
    let mut groups: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for (name, value) in properties {
        let Some(rest) = name.strip_prefix(FINDING_PREFIX) else {
            continue;
        };
        let Some((index, field)) = rest.split_once(':') else {
            violations.push(Violation::new(
                pointer,
                "torvon finding property has no field name",
            ));
            continue;
        };
        if !is_index(index) {
            violations.push(Violation::new(
                pointer,
                "torvon finding index is not a decimal integer",
            ));
            continue;
        }
        groups
            .entry(index.to_string())
            .or_default()
            .insert(field.to_string(), value.clone());
    }
    for (index, fields) in groups {
        if seen_indexes.contains(&index) {
            violations.push(Violation::new(
                pointer,
                format!("finding {index}: index is used more than once"),
            ));
        }
        check_group(pointer, &index, &fields, violations);
        seen_indexes.push(index);
    }
}

fn check_group(
    pointer: &str,
    index: &str,
    fields: &BTreeMap<String, String>,
    violations: &mut Vec<Violation>,
) {
    let of_a_library = fields
        .get(field::LANGUAGE)
        .is_some_and(|language| language == "manifest");
    let extra: &[&str] = if of_a_library {
        &[field::PACKAGE_TYPE, field::RELATION]
    } else {
        &[]
    };
    for field in REQUIRED_FINDING_FIELDS.iter().chain(extra) {
        check_present(pointer, index, fields, field, violations);
    }
    check_place(pointer, index, fields, violations);
    if fields
        .get(field::LINE)
        .is_some_and(|line| !is_decimal(line))
    {
        violations.push(Violation::new(
            pointer,
            format!("finding {index}: torvon property line is not a decimal integer"),
        ));
    }
}

/// A required field must be there and not empty.
fn check_present(
    pointer: &str,
    index: &str,
    fields: &BTreeMap<String, String>,
    field: &str,
    violations: &mut Vec<Violation>,
) {
    match fields.get(field) {
        None => violations.push(Violation::new(
            pointer,
            format!("finding {index}: required torvon property is missing: {field}"),
        )),
        Some(value) if value.is_empty() => violations.push(Violation::new(
            pointer,
            format!("finding {index}: torvon property is empty: {field}"),
        )),
        Some(_) => {}
    }
}

/// A finding is about a file or about an endpoint: exactly one of the two, and a line only
/// with a file.
fn check_place(
    pointer: &str,
    index: &str,
    fields: &BTreeMap<String, String>,
    violations: &mut Vec<Violation>,
) {
    let has_file = fields.contains_key(field::FILE);
    let has_endpoint = fields.contains_key(field::ENDPOINT);
    match (has_file, has_endpoint) {
        (true, false) => check_present(pointer, index, fields, field::FILE, violations),
        (false, true) => {
            check_present(pointer, index, fields, field::ENDPOINT, violations);
            if fields.contains_key(field::LINE) {
                violations.push(Violation::new(
                    pointer,
                    format!("finding {index}: an endpoint finding has no line"),
                ));
            }
        }
        (true, true) => violations.push(Violation::new(
            pointer,
            format!("finding {index}: torvon properties file and endpoint are both present"),
        )),
        (false, false) => violations.push(Violation::new(
            pointer,
            format!("finding {index}: required torvon property is missing: file or endpoint"),
        )),
    }
}
