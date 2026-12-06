//! The tool driver: its name, its version and the rules that fired.

use serde_json::{json, Map, Value};

use super::rule_value::rules;
use crate::model::{FindingView, LibraryView};

/// The semantic version in the tool line (`torvon 0.1.0 (abc1234) ...`), when it has one.
fn tool_version(tool: &str) -> Option<&str> {
    let version = tool.split_whitespace().nth(1)?;
    let core = version.split(['-', '+']).next()?;
    let numbers: Vec<&str> = core.split('.').collect();
    let valid = numbers.len() == 3
        && numbers
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
    valid.then_some(version)
}

pub(super) fn driver(tool: &str, listed: &[FindingView], libraries: &[LibraryView]) -> Value {
    let mut driver = Map::new();
    driver.insert("name".to_string(), json!("torvon"));
    if let Some(version) = tool_version(tool) {
        driver.insert("version".to_string(), json!(version));
    }
    driver.insert("rules".to_string(), json!(rules(listed, libraries)));
    Value::Object(driver)
}
