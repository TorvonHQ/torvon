//! Checks the coverage properties of `metadata`: file counts and incomplete entries.

use super::property_value::{is_decimal, is_index, Property};
use super::verdict::Violation;
use crate::property_names::{
    incomplete_field, FILES_ANALYZED, FILES_WITH_PARSE_ERRORS, INCOMPLETE_MORE, INCOMPLETE_PREFIX,
    NOT_MEASURED_PREFIX, SEARCHED_LANGUAGES,
};
use std::collections::BTreeMap;

/// Violations of the coverage properties found in `properties`.
pub fn check(pointer: &str, properties: &[Property], violations: &mut Vec<Violation>) {
    for (name, label) in [
        (FILES_ANALYZED, "files-analyzed"),
        (FILES_WITH_PARSE_ERRORS, "files-with-parse-errors"),
        (INCOMPLETE_MORE, "incomplete-more"),
    ] {
        let found = properties.iter().find(|(candidate, _)| candidate == name);
        if found.is_some_and(|(_, value)| !is_decimal(value)) {
            violations.push(Violation::new(
                pointer,
                format!("torvon property {label} is not a decimal integer"),
            ));
        }
    }
    check_entries(pointer, properties, violations);
    check_marker(pointer, properties, violations);
}

fn check_marker(pointer: &str, properties: &[Property], violations: &mut Vec<Violation>) {
    for (name, value) in properties {
        let index = name.strip_prefix(NOT_MEASURED_PREFIX);
        if index.is_some_and(|index| !is_index(index)) {
            violations.push(Violation::new(
                pointer,
                "torvon not-measured property has no valid index",
            ));
        }
        if (index.is_some() || name == SEARCHED_LANGUAGES) && value.is_empty() {
            violations.push(Violation::new(pointer, "torvon coverage marker is empty"));
        }
    }
}

fn check_entries(pointer: &str, properties: &[Property], violations: &mut Vec<Violation>) {
    let mut groups: BTreeMap<&str, BTreeMap<&str, &str>> = BTreeMap::new();
    for (name, value) in properties {
        let Some(rest) = name.strip_prefix(INCOMPLETE_PREFIX) else {
            continue;
        };
        match rest.split_once(':') {
            Some((index, field)) if is_index(index) => {
                groups.entry(index).or_default().insert(field, value);
            }
            _ => violations.push(Violation::new(
                pointer,
                "torvon incomplete property has no valid index and field",
            )),
        }
    }
    for (index, fields) in groups {
        for field in [incomplete_field::FILE, incomplete_field::REASON] {
            if fields.get(field).is_none_or(|value| value.is_empty()) {
                violations.push(Violation::new(
                    pointer,
                    format!("incomplete {index}: required torvon property is missing: {field}"),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::check;

    fn run(pairs: &[(&str, &str)]) -> usize {
        let properties: Vec<_> = pairs
            .iter()
            .map(|(n, v)| ((*n).to_string(), (*v).to_string()))
            .collect();
        let mut violations = Vec::new();
        check("/metadata/properties", &properties, &mut violations);
        violations.len()
    }

    #[test]
    fn the_marker_needs_values_and_indexes() {
        assert_eq!(run(&[("torvon:searched-languages", "java")]), 0);
        assert_eq!(run(&[("torvon:searched-languages", "")]), 1);
        assert_eq!(run(&[("torvon:not-measured:x", "Cloud")]), 1);
        assert_eq!(run(&[("torvon:not-measured:0", "")]), 1);
    }

    #[test]
    fn complete_coverage_passes() {
        let ok = [
            ("torvon:files-analyzed", "12"),
            ("torvon:files-with-parse-errors", "0"),
            ("torvon:incomplete:0:file", "a.java"),
            ("torvon:incomplete:0:reason", "too-large"),
            ("torvon:incomplete-more", "3"),
        ];
        assert_eq!(run(&ok), 0);
    }

    #[test]
    fn a_count_must_be_a_decimal_integer() {
        assert_eq!(run(&[("torvon:files-analyzed", "many")]), 1);
    }

    #[test]
    fn an_entry_needs_a_file_and_a_reason() {
        assert_eq!(run(&[("torvon:incomplete:0:file", "a.java")]), 1);
        assert_eq!(run(&[("torvon:incomplete:0:reason", "time-limit")]), 1);
    }

    #[test]
    fn a_bad_index_is_reported_without_echoing_it() {
        assert_eq!(run(&[("torvon:incomplete:FAKE-SECRET:file", "x")]), 1);
    }
}
