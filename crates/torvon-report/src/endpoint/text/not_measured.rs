//! What was not measured, each item once.

use crate::display_text::visible;
use crate::endpoint::model::EndpointView;
use crate::endpoint::overview;
use crate::text_layout::heading;

pub(super) fn lines(ordered: &[&EndpointView]) -> Vec<String> {
    let mut lines = heading("Not measured");
    for (item, targets) in overview::unmeasured(ordered) {
        let targets = if targets.is_empty() {
            String::new()
        } else {
            format!(" ({})", targets.join(", "))
        };
        lines.push(format!("  - {}", visible(&format!("{item}{targets}"))));
    }
    lines
}
