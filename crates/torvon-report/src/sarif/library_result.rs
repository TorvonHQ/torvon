//! One declared library as a SARIF result.

use serde_json::{json, Value};
use torvon_cbom::{Relation, Severity};

use super::result_value::{level, location};
use crate::display_text::visible;
use crate::model::LibraryView;

fn message(library: &LibraryView) -> String {
    let verb = if library.relation == Relation::Direct {
        "declared"
    } else {
        "listed"
    };
    let mut text = format!("Library {verb}: {}", visible(&library.package));
    if let Some(version) = &library.version {
        text.push(' ');
        text.push_str(&visible(version));
    } else if let Some(written) = &library.version_spec {
        text.push(' ');
        text.push_str(&visible(written));
        text.push_str(" (as written)");
    }
    if !library.recommendation.is_empty() {
        text.push_str(". ");
        text.push_str(&visible(&library.recommendation));
    }
    text
}

pub(super) fn result(library: &LibraryView) -> Value {
    json!({
        "ruleId": visible(&library.rule),
        "level": level(Severity::Informational),
        "message": { "text": message(library) },
        "locations": [location(&library.file, library.line)],
        "properties": {
            "kind": "library",
            "severity": Severity::Informational.as_str(),
            "context": library.context.as_str(),
            "package_type": library.package_type.as_str(),
            "relation": library.relation.as_str(),
        },
    })
}
