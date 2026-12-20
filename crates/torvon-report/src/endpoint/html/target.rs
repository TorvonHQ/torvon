//! The section of one target.

use torvon_endpoint::GroupClass;

use super::{chain, severity, table};
use crate::endpoint::model::EndpointView;
use crate::endpoint::overview;
use crate::html::escape::shown;

/// Rows of a name and a value.
fn facts(rows: &[(&str, String)]) -> String {
    let rows: String = rows
        .iter()
        .map(|(name, value)| format!("<tr><th>{name}</th><td>{}</td></tr>\n", shown(value)))
        .collect();
    format!("<div class=\"wide\"><table>\n{rows}</table></div>\n")
}

fn connection(view: &EndpointView) -> String {
    let none = || "none".to_string();
    let others = if view.other_addresses.is_empty() {
        none()
    } else {
        view.other_addresses.join(", ")
    };
    let rows = [
        ("Address probed", view.address.clone().unwrap_or_else(none)),
        ("Addresses not probed", others),
        ("Server name sent", view.sni.clone().unwrap_or_else(none)),
    ];
    format!("<h3>Connection</h3>\n{}", facts(&rows))
}

fn groups(view: &EndpointView) -> String {
    let kinds = [
        ("Hybrid", GroupClass::HybridMlkem),
        ("Pure ML-KEM", GroupClass::PureMlkem),
        ("Classical", GroupClass::Classical),
    ];
    let rows: Vec<Vec<String>> = kinds
        .into_iter()
        .flat_map(|(kind, class)| {
            view.groups
                .iter()
                .filter(move |group| group.probed && group.class == class)
                .map(move |group| {
                    vec![
                        kind.to_string(),
                        shown(&group.name),
                        shown(&overview::answer_words(group.answer)),
                    ]
                })
        })
        .collect();
    table(&["Kind", "Group", "Answer"], &rows)
}

fn key_exchange(view: &EndpointView) -> String {
    let negotiated = view
        .negotiated
        .clone()
        .unwrap_or_else(|| "none observed".to_string());
    let mut rows = vec![("Client negotiates", negotiated)];
    rows.extend(
        view.versions
            .iter()
            .map(|(version, answer)| (*version, overview::acceptance_words(*answer))),
    );
    let rsa = overview::acceptance_words(view.rsa_key_transport);
    rows.push(("RSA key transport", rsa));
    format!("<h3>Key exchange</h3>\n{}{}", facts(&rows), groups(view))
}

fn terminator(view: &EndpointView) -> String {
    let rows = match &view.terminator {
        Some(found) => {
            let provider = format!("matches {} ({})", found.provider, found.kind);
            let mut rows = vec![
                ("Provider", provider),
                ("Evidence", found.evidence.join(", ")),
            ];
            let note = found.origin_note.clone();
            rows.extend(note.map(|note| ("Origin not measured", note)));
            rows
        }
        None => vec![(
            "Provider",
            view.unidentified_note.clone().unwrap_or_default(),
        )],
    };
    format!("<h3>Terminator</h3>\n{}", facts(&rows))
}

fn status(view: &EndpointView) -> String {
    let worst = overview::worst(view).map_or_else(|| "no findings".to_string(), severity);
    let partial = if overview::is_partial(view) {
        " · partial: some checks did not finish"
    } else {
        ""
    };
    format!("<p>Worst: {worst}{partial}</p>\n")
}

pub(super) fn section(index: usize, view: &EndpointView) -> String {
    let name = shown(&view.label);
    let title = format!("<section id=\"target-{index}\">\n<h2>{name}</h2>\n");
    if !overview::is_measured(view) {
        let reason = format!("Failed ({}): {}.", view.status, view.reason);
        return format!(
            "{title}<p>{} Nothing was measured.</p>\n</section>\n",
            shown(&reason)
        );
    }
    format!(
        "{title}{}{}{}{}{}</section>\n",
        status(view),
        connection(view),
        key_exchange(view),
        chain::certificates(view),
        terminator(view)
    )
}
