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
        match fields.get(*field) {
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
