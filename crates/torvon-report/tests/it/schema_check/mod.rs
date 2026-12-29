//! The checks of a report schema: a report against it, as published, where lists and objects
//! are open, and strict, where a field or a listed value it does not describe is refused; and
//! the schema itself, for its `$id`, its lists and any keyword that would close it.

use serde_json::Value;

fn parsed(schema_text: &str) -> Value {
    serde_json::from_str(schema_text).expect("schema is JSON")
}

fn errors(schema: &Value, document: &Value) -> Vec<String> {
    jsonschema::validator_for(schema)
        .expect("schema compiles")
        .iter_errors(document)
        .map(|error| format!("{}: {error}", error.instance_path()))
        .collect()
}

pub fn published_errors(schema_text: &str, document: &Value) -> Vec<String> {
    errors(&parsed(schema_text), document)
}

pub fn strict_errors(schema_text: &str, document: &Value) -> Vec<String> {
    let mut schema = parsed(schema_text);
    close(&mut schema);
    errors(&schema, document)
}

/// Closes every object that names its properties and every list of examples.
fn close(node: &mut Value) {
    match node {
        Value::Object(map) => {
            if map.contains_key("properties") && !map.contains_key("additionalProperties") {
                map.insert("additionalProperties".to_string(), Value::Bool(false));
            }
            if let Some(known) = map.get("examples").cloned() {
                map.insert("enum".to_string(), known);
            }
            map.values_mut().for_each(close);
        }
        Value::Array(items) => items.iter_mut().for_each(close),
        _ => {}
    }
}

/// What would make the published schema refuse a newer report of the same number.
pub fn closing_keywords(schema_text: &str) -> Vec<String> {
    let mut found = Vec::new();
    find_closing_keywords(&parsed(schema_text), "", &mut found);
    found
}

fn find_closing_keywords(node: &Value, path: &str, found: &mut Vec<String>) {
    match node {
        Value::Object(map) => {
            for (key, value) in map {
                let closes = key == "enum"
                    || (key == "additionalProperties" && value == &Value::Bool(false))
                    || (key == "const" && path != "/properties/schema");
                if closes {
                    found.push(format!("{path}/{key}"));
                }
                find_closing_keywords(value, &format!("{path}/{key}"), found);
            }
        }
        Value::Array(items) => items
            .iter()
            .for_each(|item| find_closing_keywords(item, path, found)),
        _ => {}
    }
}

/// The values of `values` that the list at `pointer` does not name.
pub fn unlisted<'a>(
    schema_text: &str,
    pointer: &str,
    values: impl IntoIterator<Item = &'a str>,
) -> Vec<String> {
    let schema = parsed(schema_text);
    let known = schema
        .pointer(pointer)
        .and_then(|node| node["examples"].as_array());
    assert!(known.is_some(), "no examples at {pointer}");
    values
        .into_iter()
        .filter(|value| !known.into_iter().flatten().any(|entry| entry == value))
        .map(str::to_string)
        .collect()
}

/// The `$id` of the schema.
pub fn id_of(schema_text: &str) -> Value {
    parsed(schema_text)["$id"].clone()
}
