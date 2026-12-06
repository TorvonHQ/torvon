//! The text label of a classified finding or group: words, never color alone.

use torvon_cbom::{Family, Pqc, Status, Track};

/// A family as the page writes it.
pub(super) const fn family_label(family: Family) -> &'static str {
    match family {
        Family::Unknown => "family not determined",
        known => known.as_str(),
    }
}

/// What the finding is used for, or that the rule does not say.
fn use_label(track: Option<Track>, status: Option<Status>) -> String {
    let name = match track {
        Some(Track::A) => "key exchange",
        Some(Track::B) => "signature",
        None => return "use not determined".to_string(),
    };
    status.map_or_else(
        || name.to_string(),
        |status| format!("{name}, {}", status.as_str()),
    )
}

/// The cell of the findings table.
pub(super) fn cell(
    pqc: Pqc,
    family: Option<Family>,
    track: Option<Track>,
    status: Option<Status>,
) -> String {
    match pqc {
        Pqc::NotFlagged => "<td class=\"dim\">not marked</td>".to_string(),
        Pqc::Vulnerable => format!(
            "<td><span class=\"tag pqc\">quantum-vulnerable</span> {} &middot; {}</td>",
            family_label(family.unwrap_or(Family::Unknown)),
            use_label(track, status),
        ),
        marked => format!("<td><span class=\"tag\">{}</span></td>", marked.as_str()),
    }
}

/// The label in a group's heading; empty for a group that is not marked.
pub(super) fn heading(pqc: Pqc, families: &[Family]) -> String {
    match pqc {
        Pqc::NotFlagged => String::new(),
        Pqc::Vulnerable => {
            let names: Vec<&str> = families.iter().map(|f| family_label(*f)).collect();
            format!(
                "<span class=\"tag pqc\">quantum-vulnerable: {}</span>",
                names.join(", ")
            )
        }
        marked => format!("<span class=\"tag\">{}</span>", marked.as_str()),
    }
}
