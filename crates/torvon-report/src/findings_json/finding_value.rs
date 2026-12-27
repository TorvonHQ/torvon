//! One finding and one remediation group as JSON values.

use serde_json::{json, Value};

use crate::display_text::visible;
use crate::model::{FindingView, Group, GroupLocation};

pub(super) fn finding(finding: &FindingView) -> Value {
    let mut value = json!({
        "rule": visible(&finding.rule),
        "asset": finding.asset.as_str(),
        "primitive": finding.primitive.as_str(),
        "algorithm": visible(&finding.algorithm),
        "key_size": finding.key_size,
        "severity": finding.severity.as_str(),
        "context": finding.context.as_str(),
        "language": visible(&finding.language),
        "file": visible(&finding.file),
        "line": finding.line,
        "recommendation": visible(&finding.recommendation),
        "pqc": finding.pqc.as_str(),
    });
    if let Some(written) = &finding.name_as_written {
        value["name_as_written"] = json!(visible(written));
    }
    // Absent rather than null: a finding without a family, track or status states none.
    let stated = [
        ("mode", finding.mode.map(torvon_cbom::Mode::as_str)),
        ("family", finding.family.map(torvon_cbom::Family::as_str)),
        ("track", finding.track.map(torvon_cbom::Track::as_str)),
        ("status", finding.status.map(torvon_cbom::Status::as_str)),
    ];
    for (name, text) in stated {
        if let Some(text) = text {
            value[name] = json!(text);
        }
    }
    value
}

fn location(location: &GroupLocation) -> Value {
    json!({
        "file": visible(&location.file),
        "line": location.line,
        "context": location.context.as_str(),
    })
}

pub(super) fn group(group: &Group) -> Value {
    json!({
        "rule": visible(&group.rule),
        "severity": group.severity.as_str(),
        "language": visible(&group.language),
        "recommendation": visible(&group.recommendation),
        "count": group.count,
        "locations": group.locations.iter().map(location).collect::<Vec<Value>>(),
    })
}
