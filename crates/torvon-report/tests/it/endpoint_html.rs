//! The structure of the HTML report.

use torvon_report::{EndpointHtmlReporter, EndpointReport, EndpointReporter};

use crate::endpoint_fixture::{answered, report_of, rich_results};

fn page_of(report: &EndpointReport) -> String {
    EndpointHtmlReporter.render(report).expect("render")
}

fn page() -> String {
    page_of(&report_of(&rich_results()))
}

#[test]
fn the_sections_come_in_order() {
    let page = page();
    let marks = [
        "<header>",
        "<h2>Summary</h2>",
        "<h2>Findings</h2>",
        "<section id=\"target-1\">",
        "<section id=\"target-5\">",
        "<h2>Not measured</h2>",
    ];
    let found: Vec<usize> = marks
        .iter()
        .map(|mark| page.find(mark).expect(mark))
        .collect();
    assert!(found.windows(2).all(|w| w[0] < w[1]), "{found:?}");
}

#[test]
fn the_header_states_the_run() {
    let page = page();
    let header = &page[..page.find("</header>").expect("a header")];
    for fact in [
        "2023-11-14T22:13:20Z",
        "0.0.0",
        "5 targets, 4 reached, 1 failed",
        "Exit code 1",
        "--fail-on high",
        "<svg",
    ] {
        assert!(header.contains(fact), "{fact}");
    }
}

#[test]
fn the_summary_links_the_worst_target_first_by_position() {
    let page = page();
    let summary = &page[..page.find("<h2>Findings</h2>").expect("findings")];
    let first = summary.find("href=\"#target-1\"").expect("a link");
    assert!(summary[first..].starts_with("href=\"#target-1\">b.example:443</a>"));
    assert!(!page.contains("id=\"b.example"));
    assert!(!page.contains("href=\"#b.example"));
}

#[test]
fn a_rule_row_has_its_targets_reason_links_and_fix() {
    let page = page();
    let row = page
        .lines()
        .find(|line| {
            line.starts_with("<tr><td><span class=\"high\">") && line.contains("kx-classical-only")
        })
        .expect("a row");
    for part in [
        "No probed ML-KEM group accepted",
        "b.example:443, c.example:443",
        "harvest-now-decrypt-later",
        "<a href=\"https://csrc.nist.gov/pubs/fips/203/final\">FIPS 203</a>",
        "Enable TLS 1.3",
    ] {
        assert!(row.contains(part), "{part}: {row}");
    }
}

#[test]
fn a_target_section_shows_groups_chain_and_terminator() {
    let page = page();
    let start = page.find("<section id=\"target-1\">").expect("first");
    let section = &page[start..start + page[start..].find("</section>").expect("end")];
    for part in [
        "192.0.2.1",
        "Server name sent",
        "Hybrid",
        "Pure ML-KEM",
        "Classical",
        "TLS 1.0",
        "RSA key transport",
        "Example Root",
        "asked for a client certificate",
        "matches Vercel",
        "origin",
    ] {
        assert!(section.contains(part), "{part}");
    }
    assert!(section.contains(&"cd".repeat(32)));
    assert!(!page.contains("san-only.example"));
}

#[test]
fn failed_partial_and_unidentified_targets_say_so() {
    let page = page();
    for part in [
        "Nothing was measured",
        "partial",
        "no answer (reset)",
        "The provider was not identified",
    ] {
        assert!(page.contains(part), "{part}");
    }
}

#[test]
fn two_instants_differ_only_in_the_date() {
    let first = report_of(&rich_results());
    let mut second = first.clone();
    second.run.timestamp = Some("2024-01-01T00:00:00Z".to_string());
    assert_eq!(
        page_of(&first),
        page_of(&second).replace("2024-01-01T00:00:00Z", "2023-11-14T22:13:20Z")
    );
}

#[test]
fn the_summary_says_ml_kem_is_accepted_and_not_negotiated() {
    let mut target = answered("a.example", &["X25519MLKEM768", "X25519"]);
    target.default_negotiated = Some("X25519".to_string());
    let page = page_of(&report_of(&[target]));
    let cell = "<td>X25519, ML-KEM accepted and not negotiated</td>";
    assert!(page.contains(cell), "{page}");
}
