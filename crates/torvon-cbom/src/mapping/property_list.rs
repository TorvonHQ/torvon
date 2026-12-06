//! Reads a `CycloneDX` `properties` array as name and value pairs.

use serde_json::{json, Value};

/// One entry of a `properties` array.
pub(super) fn property(name: &str, value: &str) -> Value {
    json!({"name": name, "value": value})
}

/// The `(name, value)` pairs of a `properties` array; entries without a name are skipped
/// and a missing value reads as empty text.
pub(super) fn properties_of(value: &Value) -> Vec<(&str, &str)> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let name = entry.get("name")?.as_str()?;
            Some((
                name,
                entry.get("value").and_then(Value::as_str).unwrap_or(""),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::properties_of;
    use serde_json::json;

    #[test]
    fn names_and_values_are_read_and_nameless_entries_are_skipped() {
        let value = json!([{"name": "a", "value": "1"}, {"value": "2"}, {"name": "b"}]);
        assert_eq!(properties_of(&value), [("a", "1"), ("b", "")]);
    }

    #[test]
    fn something_that_is_not_an_array_has_no_properties() {
        assert!(properties_of(&json!("x")).is_empty());
    }
}
