//! One declared library as a JSON value.

use serde_json::{json, Value};
use torvon_cbom::Severity;

use crate::display_text::visible;
use crate::model::LibraryView;

pub(super) fn library(library: &LibraryView) -> Value {
    json!({
        "rule": visible(&library.rule),
        "package_type": library.package_type.as_str(),
        "package": visible(&library.package),
        "version": library.version.as_deref().map(visible),
        "version_spec": library.version_spec.as_deref().map(visible),
        "relation": library.relation.as_str(),
        "severity": Severity::Informational.as_str(),
        "context": library.context.as_str(),
        "file": visible(&library.file),
        "line": library.line,
        "recommendation": visible(&library.recommendation),
    })
}
