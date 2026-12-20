//! What was not measured, each item once.

use crate::endpoint::model::EndpointView;
use crate::endpoint::overview;
use crate::html::escape::shown;

pub(super) fn section(ordered: &[&EndpointView]) -> String {
    let items: String = overview::unmeasured(ordered)
        .into_iter()
        .map(|(item, targets)| {
            let targets = if targets.is_empty() {
                String::new()
            } else {
                format!(" ({})", targets.join(", "))
            };
            format!("<li>{}</li>\n", shown(&format!("{item}{targets}")))
        })
        .collect();
    format!("<h2>Not measured</h2>\n<ul>\n{items}</ul>\n")
}
