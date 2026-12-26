//! The HTML report: offline, escaped, in the order of the layout contract, readable without a
//! script.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::page_structure;
use crate::report_fixture;

use report_fixture::{build, content, empty_rules, file_of, seed, TOOL};
use torvon_cbom::{CbomContent, Context, IncompleteEntry, IncompleteReason, Severity};
use torvon_detect::ScanSummary;
use torvon_report::{visible, HtmlReporter, Report, Reporter, NOT_MEASURED};

fn render(report: &Report) -> String {
    HtmlReporter.render(report).expect("renders")
}

fn scanned() -> ScanSummary {
    ScanSummary {
        files_analyzed: 3,
        ..ScanSummary::default()
    }
}

fn sample() -> Report {
    let items = [
        seed("JAVA-RSA", Severity::High, "java", "src/A.java", 7),
        seed("JAVA-RSA", Severity::Medium, "java", "src/B.java", 3),
        seed("GO-MD5", Severity::Low, "go", "main.go", 12),
    ];
    build(&content(&items), &scanned(), &empty_rules())
}

fn clean() -> Report {
    build(&CbomContent::default(), &scanned(), &empty_rules())
}

/// Every value of `attribute="..."` in the page.
fn attribute_values<'a>(page: &'a str, attribute: &str) -> Vec<&'a str> {
    let marker = format!(" {attribute}=\"");
    let mut values = Vec::new();
    let mut rest = page;
    while let Some(start) = rest.find(&marker) {
        rest = &rest[start + marker.len()..];
        let end = rest.find('"').expect("closed attribute");
        values.push(&rest[..end]);
        rest = &rest[end..];
    }
    values
}

#[test]
fn the_page_declares_its_encoding_language_title_and_a_policy_that_allows_only_inline_style() {
    let page = render(&sample());
    assert!(page.starts_with("<!doctype html>\n<html lang=\"en\">"));
    assert!(page.contains("<meta charset=\"utf-8\">"));
    assert!(page.contains("<title>Torvon report</title>"));
    assert!(page.contains(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\">"
    ));
    assert!(page.ends_with("</html>\n"));
}

const FORBIDDEN: &[&str] = &[
    "http:",
    "https:",
    "//",
    "src=",
    "<script",
    "<link",
    "<form",
    "<img",
    "<iframe",
    "<object",
    "<embed",
    "@import",
    "url(",
    "javascript:",
    " onclick=",
    " onload=",
    " onerror=",
];

fn assert_offline(page: &str) {
    page_structure::check(page);
    for token in FORBIDDEN {
        assert!(!page.contains(token), "the page contains `{token}`");
    }
    for href in attribute_values(page, "href") {
        assert!(href.starts_with('#'), "href `{href}` leaves the page");
    }
}

#[test]
fn nothing_in_the_page_reaches_outside_it() {
    assert_offline(&render(&sample()));
    assert_offline(&render(&clean()));
    assert_offline(&render(&hostile_report()));
}

#[test]
fn identifiers_and_fragment_links_are_index_names_and_every_link_has_a_target() {
    let page = render(&sample());
    let ids = attribute_values(&page, "id");
    assert!(!ids.is_empty());
    for id in &ids {
        assert!(
            page_structure::is_index_name(id),
            "id `{id}` is not an index name"
        );
    }
    for href in attribute_values(&page, "href") {
        let target = href.trim_start_matches('#');
        assert!(
            page_structure::is_index_name(target),
            "href `{href}` is not an index name"
        );
        assert!(ids.contains(&target), "href `{href}` has no target");
    }
}

#[test]
fn identifiers_never_come_from_scanned_text() {
    let page = render(&hostile_report());
    for id in attribute_values(&page, "id") {
        assert!(page_structure::is_index_name(id), "id `{id}`");
    }
}

#[test]
fn the_sections_come_in_the_order_of_the_layout_contract() {
    let page = render(&sample());
    let positions: Vec<usize> = [
        "<nav",
        "id=\"section-1\"",
        "id=\"section-2\"",
        "id=\"section-3\"",
        "id=\"section-4\"",
    ]
    .iter()
    .map(|marker| page.find(marker).expect(marker))
    .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "{positions:?}"
    );
    for heading in [
        ">Summary<",
        ">Coverage and what was not measured<",
        ">Remediation groups<",
        ">Findings<",
    ] {
        assert!(page.contains(heading), "{heading}");
    }
}

#[test]
fn the_navbar_names_the_tool_and_links_to_the_sections_that_exist() {
    let page = render(&sample());
    assert!(page.contains(TOOL));
    let nav = &page[page.find("<nav").expect("nav")..page.find("</nav>").expect("end")];
    for target in ["#section-1", "#section-2", "#section-3", "#section-4"] {
        assert!(nav.contains(target), "{target}");
    }
    let bare = render(&clean());
    let nav = &bare[bare.find("<nav").expect("nav")..bare.find("</nav>").expect("end")];
    assert!(
        nav.contains("#section-2") && !nav.contains("#section-3") && !nav.contains("#section-4")
    );
}

#[test]
fn a_clean_result_still_shows_the_summary_and_the_coverage_and_says_so() {
    let page = render(&clean());
    assert!(page.contains("No finding was raised."));
    assert!(page.contains("id=\"section-1\"") && page.contains("id=\"section-2\""));
    assert!(!page.contains("id=\"section-3\"") && !page.contains("id=\"section-4\""));
    assert!(page.contains(">Coverage and what was not measured<"));
}

#[test]
fn a_result_with_findings_does_not_say_none_was_raised() {
    assert!(!render(&sample()).contains("No finding was raised."));
}

#[test]
fn the_zero_files_notice_appears_first_and_only_when_no_file_was_analyzed() {
    let none = build(
        &CbomContent::default(),
        &ScanSummary::default(),
        &empty_rules(),
    );
    let page = render(&none);
    let notice = page.find("No source file was analyzed.").expect("notice");
    assert!(notice < page.find("id=\"section-1\"").expect("summary"));
    assert!(!render(&clean()).contains("No source file was analyzed."));
}

#[test]
fn with_no_file_analyzed_the_summary_does_not_read_as_a_pass() {
    let none = build(
        &CbomContent::default(),
        &ScanSummary::default(),
        &empty_rules(),
    );
    let page = render(&none);
    assert!(page.contains("No finding was raised, and no file was analyzed."));
    assert!(page.contains("the language selection may exclude every file"));
    assert!(!page.contains("No finding was raised.<"));
}

#[test]
fn the_fixed_not_measured_list_is_printed_in_full() {
    let page = render(&clean());
    for line in NOT_MEASURED {
        assert!(page.contains(&format!("<li>{line}</li>")), "{line}");
    }
}

#[test]
fn coverage_names_no_unsearched_language_and_every_skip_counter() {
    let page = render(&clean());
    for language in ["go", "python"] {
        assert!(!page.contains(&format!(">{language}<")), "{language}");
    }
    assert!(!page.contains(">no detection<"));
    for counter in [
        "not-source",
        "declaration-file",
        "too-large",
        "too-deep",
        "symlink-outside-root",
        "symlink",
        "unreadable",
        "binary",
        "special",
    ] {
        assert!(page.contains(&format!(">{counter}<")), "{counter}");
    }
}

#[test]
fn incomplete_files_are_listed_with_their_reason_and_the_count_of_the_rest() {
    let summary = ScanSummary {
        files_analyzed: 1,
        incomplete: vec![IncompleteEntry {
            file: "big.java".to_string(),
            reason: IncompleteReason::TooLarge,
        }],
        incomplete_more: 37,
        ..ScanSummary::default()
    };
    let page = render(&build(&CbomContent::default(), &summary, &empty_rules()));
    assert!(page.contains(">big.java<") && page.contains(">too-large<"));
    assert!(page.contains("and 37 more"));
}

#[test]
fn severity_is_written_as_informational_never_as_info() {
    let items = [seed("R", Severity::Informational, "go", "a.go", 1)];
    let page = render(&build(&content(&items), &scanned(), &empty_rules()));
    assert!(page.contains("informational"));
    assert!(!page.contains(">info<") && !page.contains("\"info\""));
}

#[test]
fn every_group_lists_every_location_and_the_rule_text_once() {
    let page = render(&sample());
    assert!(page.contains("id=\"group-0\"") && page.contains("id=\"group-1\""));
    assert_eq!(
        page.matches("fix JAVA-RSA").count(),
        3,
        "group text and two rows"
    );
    assert!(page.contains("src/A.java:7") && page.contains("src/B.java:3"));
}

#[test]
fn the_findings_sit_in_a_scroll_region_that_a_keyboard_can_reach() {
    let page = render(&sample());
    assert!(page.contains("class=\"panel findings-scroll\" tabindex=\"0\" role=\"region\""));
    assert!(page.contains("<thead>"));
}

#[test]
fn findings_are_grouped_under_one_heading_per_severity_present() {
    let page = render(&sample());
    assert_eq!(page.matches("class=\"bucket\"").count(), 3);
    assert!(page.contains("id=\"severity-1\"") && page.contains("id=\"severity-2\""));
    assert!(page.contains("id=\"severity-3\"") && !page.contains("id=\"severity-0\""));
}

#[test]
fn counts_are_written_with_thousands_separators() {
    let mut report = sample();
    report.summary.total = 104_213;
    let page = render(&report);
    assert!(page.contains("104,213"));
}

#[test]
fn a_report_cut_by_the_limit_says_how_many_were_listed_and_how_many_were_found() {
    let mut report = sample();
    report.summary.total = 3 + 4_213;
    report.coverage.findings_left_out = 4_213;
    let page = render(&report);
    assert!(page.contains("Showing 3 of 4,216 findings."));
    assert!(page.contains("4,213 not listed"));
    assert!(page.contains("a report lists at most 100,000"));
    assert!(!render(&sample()).contains("not listed"));
}

#[test]
fn markup_in_a_path_or_a_rule_text_is_shown_as_text() {
    let mut data = content(&[seed("R", Severity::High, "java", "a.java", 1)]);
    file_of(&mut data.findings[0]).file = "<script>alert(1)</script>&\"'.java".to_string();
    data.findings[0].recommendation = "<b onclick=\"x\">fix</b>".to_string();
    data.assets[0].algorithm = "<i>RSA</i>".to_string();
    let page = render(&build(&data, &scanned(), &empty_rules()));
    assert!(!page.contains("<script"), "raw script tag");
    assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;&amp;&quot;&#39;.java"));
    assert!(page.contains("&lt;b onclick=&quot;x&quot;&gt;fix&lt;/b&gt;"));
    assert!(page.contains("&lt;i&gt;RSA&lt;/i&gt;"));
}

/// ESC and a right-to-left override, planted in every string that comes from the tree or a rule.
const HOSTILE: &str = "x\u{1b}[31m\u{202e}y\\z<&>\"'";

fn hostile_report() -> Report {
    let mut data = content(&[seed("R", Severity::High, "java", "a.java", 1)]);
    data.findings[0].rule_id = format!("R{HOSTILE}");
    data.findings[0].language = format!("java{HOSTILE}");
    file_of(&mut data.findings[0]).file = format!("f{HOSTILE}.java");
    data.findings[0].recommendation = format!("fix{HOSTILE}");
    data.assets[0].algorithm = format!("RSA{HOSTILE}");
    let summary = ScanSummary {
        files_analyzed: 1,
        incomplete: vec![IncompleteEntry {
            file: format!("i{HOSTILE}.java"),
            reason: IncompleteReason::TooLarge,
        }],
        ..ScanSummary::default()
    };
    let tool = format!("tool{HOSTILE}");
    let input = torvon_report::ReportInput {
        content: &data,
        summary: &summary,
        rules: &empty_rules(),
        tool: &tool,
    };
    Report::build(&input).expect("report builds")
}

#[test]
fn no_raw_escape_or_override_character_reaches_the_page() {
    let page = render(&hostile_report());
    assert!(!page.contains('\u{1b}') && !page.contains('\u{202e}'));
}

/// The text as the page must show it: control characters as escapes, then the five markup
/// characters as entities.
fn expected_text(text: &str) -> String {
    visible(text)
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[test]
fn every_string_from_the_tree_or_a_rule_is_shown_escaped_in_every_place_it_appears() {
    let page = render(&hostile_report());
    let shown = expected_text(HOSTILE);
    // Each field with the number of places the page writes it. A place that skips the escape
    // leaves one fewer match.
    for (expected, places) in [
        (format!("R{shown}"), 2),
        (format!("java{shown}"), 2),
        (format!("f{shown}.java"), 2),
        (format!("fix{shown}"), 2),
        (format!("RSA{shown}"), 1),
        (format!("i{shown}.java"), 1),
        (format!("tool{shown}"), 1),
    ] {
        assert_eq!(page.matches(&expected).count(), places, "`{expected}`");
    }
}

#[test]
fn a_page_built_from_hostile_text_still_has_only_the_allowed_tags_and_attributes() {
    page_structure::check(&render(&hostile_report()));
}

#[test]
fn a_test_finding_is_marked_as_test_in_the_list_and_in_its_group() {
    let mut items = vec![seed("R", Severity::High, "go", "a_test.go", 1)];
    items[0].context = Context::Test;
    let page = render(&build(&content(&items), &scanned(), &empty_rules()));
    assert_eq!(page.matches(">test<").count(), 2);
}

#[test]
fn the_same_report_gives_the_same_bytes() {
    assert_eq!(render(&sample()), render(&sample()));
}

#[test]
fn the_page_holds_no_timestamp_host_or_user_name() {
    let page = render(&sample());
    for token in ["<time", "datetime=", "Generated", "generated on"] {
        assert!(!page.contains(token), "{token}");
    }
}

#[test]
fn findings_of_one_rule_with_different_notes_keep_their_own_text() {
    let data = report_fixture::one_rule_with_a_note();
    let page = render(&build(&data, &scanned(), &empty_rules()));
    assert!(page.contains("<p>fix R</p>"));
    assert!(page.contains("<p>fix R (kind argument)</p>"));
}
