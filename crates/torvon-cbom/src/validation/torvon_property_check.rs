//! Presence and type of the `torvon:` properties, nothing more.
//!
//! A document without any `torvon:` property is valid (a CBOM from another tool).
//! Values are never read for meaning, so `severity` may hold any text.

use super::property_value::{is_decimal, Property};
use super::verdict::Violation;
use super::{coverage_check, finding_group_check};
use crate::property_names::{CONTRACT_VERSION_PROPERTY, NAMESPACE};
use serde_json::Value;

/// The contract version this validator reads.
const SUPPORTED_VERSION: &str = "1";

/// All `torvon:` violations of `document`.
pub fn check(document: &Value) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut any_torvon = false;
    let mut seen_indexes = Vec::new();
    let version = contract_version(document);
    for (pointer, properties) in property_lists(document) {
        any_torvon |= properties
            .iter()
            .any(|(name, _)| name.starts_with(NAMESPACE));
        finding_group_check::check(&pointer, &properties, &mut seen_indexes, &mut violations);
        if pointer == "/metadata/properties" {
            coverage_check::check(&pointer, &properties, &mut violations);
        }
    }
    check_version(any_torvon, version.as_deref(), &mut violations);
    violations
}

/// The declared contract version, when it is a decimal integer.
fn contract_version(document: &Value) -> Option<String> {
    let list = document
        .pointer("/metadata/properties")
        .and_then(Value::as_array)?;
    list.iter()
        .find(|entry| entry.get("name").and_then(Value::as_str) == Some(CONTRACT_VERSION_PROPERTY))
        .and_then(|entry| entry.get("value").and_then(Value::as_str))
        .filter(|value| is_decimal(value))
        .map(str::to_string)
}

fn check_version(any_torvon: bool, version: Option<&str>, violations: &mut Vec<Violation>) {
    if !any_torvon {
        return;
    }
    match version {
        None => violations.push(Violation::new(
            "/metadata/properties",
            format!("{CONTRACT_VERSION_PROPERTY} is missing or is not a decimal integer"),
        )),
        Some(found) if found != SUPPORTED_VERSION => violations.push(Violation::new(
            "/metadata/properties",
            format!("{CONTRACT_VERSION_PROPERTY} is not a supported version (expected 1)"),
        )),
        Some(_) => {}
    }
}

/// Every `properties` array of the metadata, its tools and the components, with its pointer.
fn property_lists(document: &Value) -> Vec<(String, Vec<Property>)> {
    let mut lists = Vec::new();
    push_list(
        document.pointer("/metadata/properties"),
        "/metadata/properties",
        &mut lists,
    );
    for (kind, base) in [
        ("/metadata/tools/components", "/metadata/tools/components"),
        ("/components", "/components"),
    ] {
        let items = document.pointer(kind).and_then(Value::as_array);
        for (index, item) in items.into_iter().flatten().enumerate() {
            push_list(
                item.get("properties"),
                &format!("{base}/{index}/properties"),
                &mut lists,
            );
        }
    }
    lists
}

fn push_list(value: Option<&Value>, pointer: &str, lists: &mut Vec<(String, Vec<Property>)>) {
    let Some(array) = value.and_then(Value::as_array) else {
        return;
    };
    let properties = array
        .iter()
        .filter_map(|entry| {
            let name = entry.get("name")?.as_str()?.to_string();
            let value = entry.get("value").and_then(Value::as_str).unwrap_or("");
            Some((name, value.to_string()))
        })
        .collect();
    lists.push((pointer.to_string(), properties));
}

#[cfg(test)]
mod tests {
    use super::check;
    use serde_json::{json, Value};

    fn property(name: &str, value: &str) -> Value {
        json!({"name": name, "value": value})
    }

    fn document(component_properties: &[Value], version: Option<&str>) -> Value {
        let metadata = match version {
            Some(v) => json!({"properties": [property("torvon:contract-version", v)]}),
            None => json!({}),
        };
        json!({"metadata": metadata, "components": [{"properties": component_properties}]})
    }

    fn complete(n: &str) -> Vec<Value> {
        ["rule-id", "severity", "language", "file"]
            .iter()
            .map(|field| property(&format!("torvon:finding:{n}:{field}"), "x"))
            .collect()
    }

    #[test]
    fn a_document_without_torvon_properties_passes() {
        let doc = json!({"components": [{"properties": [property("other:thing", "x")]}]});
        assert!(check(&doc).is_empty());
    }

    #[test]
    fn a_complete_group_passes() {
        assert!(check(&document(&complete("0"), Some("1"))).is_empty());
    }

    #[test]
    fn a_missing_field_is_located_on_the_component() {
        let props = vec![property("torvon:finding:0:rule-id", "R1")];
        let found = check(&document(&props, Some("1")));
        assert!(found
            .iter()
            .all(|v| v.pointer == "/components/0/properties"));
        assert!(found.iter().any(|v| v.message.ends_with("severity")));
    }

    #[test]
    fn line_must_be_a_decimal_integer() {
        let mut props = complete("0");
        props.push(property("torvon:finding:0:line", "twelve"));
        assert_eq!(check(&document(&props, Some("1"))).len(), 1);
        let mut ok = complete("0");
        ok.push(property("torvon:finding:0:line", "12"));
        assert!(check(&document(&ok, Some("1"))).is_empty());
    }

    #[test]
    fn torvon_properties_need_the_contract_version() {
        assert_eq!(check(&document(&complete("0"), None)).len(), 1);
        assert_eq!(check(&document(&complete("0"), Some("one"))).len(), 1);
    }

    #[test]
    fn unknown_torvon_names_and_fields_pass() {
        let mut props = complete("0");
        props.push(property("torvon:future-thing", "x"));
        props.push(property("torvon:finding:0:extra", "x"));
        assert!(check(&document(&props, Some("1"))).is_empty());
    }

    #[test]
    fn a_bad_index_is_reported_without_echoing_it() {
        let props = vec![property("torvon:finding:FAKE-SECRET:rule-id", "x")];
        let found = check(&document(&props, Some("1")));
        assert_eq!(found.len(), 1);
        assert!(!found[0].message.contains("FAKE"));
    }

    #[test]
    fn a_repeated_index_is_reported() {
        let mut doc = document(&complete("0"), Some("1"));
        doc["components"] = json!([{"properties": complete("0")}, {"properties": complete("0")}]);
        assert_eq!(check(&doc).len(), 1);
    }

    #[test]
    fn only_version_one_is_supported() {
        for version in ["0", "2", "99"] {
            assert_eq!(check(&document(&complete("0"), Some(version))).len(), 1);
        }
    }
}
