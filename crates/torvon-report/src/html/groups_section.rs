//! Section 3: findings grouped by rule, each group with its recommendation and every location.

use torvon_cbom::Context;

use super::escape::shown;
use super::pqc_mark;
use super::severity_class::{color, word};
use super::thousands::thousands;
use crate::model::{Group, GroupLocation, Report};

/// Width of a group's bar, in whole percent of the largest group; never below 2.
fn bar_width(count: usize, largest: usize) -> usize {
    if largest == 0 {
        return 0;
    }
    (count * 100 / largest).max(2)
}

fn location(location: &GroupLocation) -> String {
    let line = location
        .line
        .map_or_else(String::new, |line| format!(":{line}"));
    let context = if location.context == Context::Test {
        " <span class=\"tag\">test</span>"
    } else {
        ""
    };
    format!(
        "<li class=\"mono\">{}{line}{context}</li>\n",
        shown(&location.file)
    )
}

fn group(index: usize, group: &Group, largest: usize) -> String {
    let locations: String = group.locations.iter().map(location).collect();
    format!(
        "<details class=\"panel gdet\" id=\"group-{index}\">\n\
         <summary>{severity}<b class=\"mono\">{rule}</b><span class=\"tag\">{language}</span>{pqc}\
         <span class=\"gbar\"><span class=\"c-{class}\" style=\"width:{width}%\"></span></span>\
         <span class=\"n gcount\">{count}</span></summary>\n\
         <div class=\"gbody\"><p>{recommendation}</p>\n<ol>\n{locations}</ol></div>\n</details>\n",
        severity = word(group.severity),
        rule = shown(&group.rule),
        language = shown(&group.language),
        pqc = pqc_mark::heading(group.pqc, &group.families),
        class = color(group.severity),
        width = bar_width(group.count, largest),
        count = thousands(group.count as u64),
        recommendation = shown(&group.recommendation),
    )
}

/// Section 3.
pub(super) fn groups(report: &Report) -> String {
    let largest = report.groups.iter().map(|g| g.count).max().unwrap_or(0);
    let items: String = report
        .groups
        .iter()
        .enumerate()
        .map(|(index, item)| group(index, item, largest))
        .collect();
    format!(
        "<section id=\"section-3\" aria-label=\"Remediation groups\">\n<h2>Remediation groups</h2>\n{items}</section>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::bar_width;

    #[test]
    fn the_largest_group_has_the_full_bar_and_a_small_one_a_visible_bar() {
        assert_eq!(bar_width(40, 40), 100);
        assert_eq!(bar_width(20, 40), 50);
        assert_eq!(bar_width(1, 10_000), 2);
        assert_eq!(bar_width(0, 0), 0);
    }
}
