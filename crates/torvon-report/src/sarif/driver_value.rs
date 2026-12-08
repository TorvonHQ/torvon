//! The tool driver: its name, its version and the rules that fired.

use serde_json::{json, Map, Value};

use super::rule_value::rules;
use crate::model::{FindingView, LibraryView, Report};

/// Where a reader of an alert learns what the tool is.
const INFORMATION_URI: &str = "https://github.com/TorvonHQ/torvon";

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

pub(super) fn driver(report: &Report, listed: &[FindingView], libraries: &[LibraryView]) -> Value {
    let mut driver = Map::new();
    driver.insert("name".to_string(), json!("torvon"));
    driver.insert("informationUri".to_string(), json!(INFORMATION_URI));
    if let Some(version) = tool_version(&report.tool) {
        driver.insert("version".to_string(), json!(version));
        driver.insert("semanticVersion".to_string(), json!(version));
    }
    let descriptors = rules(listed, libraries, &report.rule_titles);
    driver.insert("rules".to_string(), json!(descriptors));
    Value::Object(driver)
}
