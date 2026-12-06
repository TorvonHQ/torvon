//! The summary block as a JSON value.

use serde_json::{json, Map, Value};
use torvon_cbom::Severity;

use super::pqc_value;
use crate::display_text::visible;
use crate::model::{PqcSummary, SeverityCounts, Summary};

/// Every severity as a key, zero when there is none.
fn severity_counts(counts: &SeverityCounts) -> Value {
    let mut map = Map::new();
    for severity in Severity::ALL {
        map.insert(severity.as_str().to_string(), json!(counts.of(*severity)));
    }
    Value::Object(map)
}

pub(super) fn summary(summary: &Summary, pqc: &PqcSummary) -> Value {
    let mut by_language = Map::new();
    for (language, counts) in &summary.by_language {
        by_language.insert(visible(language), severity_counts(counts));
    }
    json!({
        "findings": summary.total,
        "by_severity": severity_counts(&summary.by_severity),
        "by_language": Value::Object(by_language),
        "by_context": { "main": summary.main, "test": summary.test },
        "pqc": pqc_value::pqc(pqc),
    })
}
