//! The coverage block as a JSON value.

use serde_json::{json, Map, Value};
use torvon_cbom::IncompleteEntry;

use crate::display_text::visible;
use crate::model::{Coverage, LanguageCoverage, PqcSummary, NOT_MEASURED};

fn language(entry: &LanguageCoverage) -> Value {
    json!({
        "language": entry.language,
        "rules": entry.rules,
        "files_analyzed": entry.files_analyzed,
        "files_with_parse_errors": entry.files_with_parse_errors,
    })
}

fn incomplete(entry: &IncompleteEntry) -> Value {
    json!({ "file": visible(&entry.file), "reason": entry.reason.as_str() })
}

pub(super) fn coverage(coverage: &Coverage, pqc: &PqcSummary) -> Value {
    let mut skipped = Map::new();
    for (name, count) in &coverage.skipped {
        skipped.insert((*name).to_string(), json!(count));
    }
    json!({
        "files_analyzed": coverage.files_analyzed,
        "files_with_parse_errors": coverage.files_with_parse_errors,
        "languages": coverage.languages.iter().map(language).collect::<Vec<Value>>(),
        "skipped": Value::Object(skipped),
        "findings_left_out": coverage.findings_left_out,
        "incomplete": coverage.incomplete.iter().map(incomplete).collect::<Vec<Value>>(),
        "incomplete_more": coverage.incomplete_more,
        "not_measured": NOT_MEASURED,
        "no_post_quantum_detection": pqc.no_post_quantum_detection,
    })
}
