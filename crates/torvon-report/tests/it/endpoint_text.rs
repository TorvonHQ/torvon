//! The rules of the text layout: order, markers, wording, color and determinism.

use torvon_endpoint::{ChainValidation, ValidationFailure};
use torvon_report::{EndpointReporter, EndpointTextReporter};

use crate::endpoint_fixture::{report_of, rich_results, LONG_HOST};

fn render(color: bool, summary_only: bool) -> String {
    let reporter = EndpointTextReporter {
        color,
        summary_only,
    };
    reporter
        .render(&report_of(&rich_results()))
        .expect("render")
}

/// The block of one target.
fn block<'a>(text: &'a str, host: &str) -> &'a str {
    let start = text.find(&format!("── {host}:443 ──")).expect("a block");
    let rest = &text[start..];
    let end = rest[3..].find("\n── ").map_or(rest.len(), |at| at + 3);
    &rest[..end]
}

#[test]
fn the_header_has_no_date_and_the_summary_goes_from_worst_to_failed() {
    let text = render(false, false);
    assert_eq!(
        text.lines().next(),
        Some("Torvon Scan 0.0.0 · endpoint · 5 targets")
    );
    assert!(!text.contains("2023-11-14"));
    let summary = &text[..text.find("── b.example:443 ──").expect("blocks")];
    let at = |host: &str| summary.find(host).expect("listed");
    assert!(at("b.example") < at("c.example"));
    assert!(at("c.example") < at("a.example"));
    assert!(at("a.example") < at("d.example"));
    assert!(summary
        .lines()
        .any(|line| line.contains("d.example") && line.ends_with("FAILED")));
    assert!(summary
        .lines()
        .any(|line| line.contains("c.example") && line.ends_with("· partial")));
}

#[test]
fn each_fix_appears_once() {
    let text = render(false, false);
    let fixes: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("    fix: "))
        .collect();
    assert_eq!(fixes.len(), 5);
    for fix in fixes {
        assert_eq!(text.matches(fix).count(), 1, "{fix}");
    }
}

#[test]
fn ok_is_only_on_the_four_lines_and_never_with_an_unmeasured_part() {
    let text = render(false, false);
    for line in text.lines().filter(|line| line.ends_with(" OK")) {
        let label = line.trim_start();
        assert!(
            ["accepted", "RSA transport", "versions", "key "]
                .iter()
                .any(|start| label.starts_with(start)),
            "{line}"
        );
        assert_eq!(line.chars().count(), 81, "{line}");
    }
    let partial = block(&text, "c.example");
    assert!(!partial
        .lines()
        .any(|l| l.trim_start().starts_with("accepted") && l.ends_with(" OK")));
}

#[test]
fn a_group_without_an_answer_is_named_even_without_the_blocks() {
    let text = render(false, true);
    assert!(text.contains("secp384r1: no answer (reset) (c.example:443)"));
    assert!(!text.contains("── b.example:443 ──"));
    assert!(!text.contains("refused: not"));
    assert!(!render(false, false).contains("not-accepted"));
}

#[test]
fn color_only_adds_escape_codes() {
    let plain = render(false, false);
    let colored = render(true, false);
    assert!(!plain.contains('\u{1b}'));
    assert!(colored.contains('\u{1b}'));
    let mut stripped = String::new();
    let mut escape = false;
    for character in colored.chars() {
        match character {
            '\u{1b}' => escape = true,
            'm' if escape => escape = false,
            other if !escape => stripped.push(other),
            _ => {}
        }
    }
    assert_eq!(stripped, plain);
}

#[test]
fn values_are_written_whole_and_lists_wrap() {
    let text = render(false, false);
    assert!(text.contains(LONG_HOST));
    assert!(text.contains(&"ab".repeat(32)));
    let long = block(&text, LONG_HOST);
    let accepted = long
        .lines()
        .position(|l| l.trim_start().starts_with("accepted"))
        .expect("accepted");
    let lines: Vec<&str> = long.lines().skip(accepted).take(2).collect();
    assert!(lines[1].contains("secp384r1"), "{long}");
    assert!(lines.iter().all(|l| l.chars().count() < 90), "{long}");
}

#[test]
fn only_the_leaf_is_listed_and_a_server_value_cannot_add_control_characters() {
    let mut results = rich_results();
    results[1].chain[0].subject = "CN=a\u{1b}[31m".to_string();
    results[1].validation = ChainValidation::Invalid(ValidationFailure::Expired);
    let reporter = EndpointTextReporter {
        color: false,
        summary_only: false,
    };
    let text = reporter.render(&report_of(&results)).expect("render");
    assert!(!text.contains('\u{1b}'));
    assert!(text.contains("CN=a\\u{001b}[31m"));
    assert!(!text.contains(&"cd".repeat(32)));
    let worst = block(&text, "b.example");
    assert!(worst
        .lines()
        .any(|l| l.contains("chain") && l.contains("invalid (expired), 2 certificates")));
}

#[test]
fn two_renders_are_identical() {
    assert_eq!(render(false, false), render(false, false));
}

#[test]
fn a_certificate_that_was_never_seen_is_not_read_as_absent() {
    let mut results = rich_results();
    results[0].validation = ChainValidation::NotRun;
    let reporter = EndpointTextReporter {
        color: false,
        summary_only: false,
    };
    let text = reporter.render(&report_of(&results)).expect("render");
    let target = block(&text, "a.example");
    assert!(
        target.contains("\n    not measured (no completed handshake)"),
        "{target}"
    );
    assert!(target
        .lines()
        .next()
        .is_some_and(|l| l.ends_with("partial")));
    assert!(!target.contains("no certificate was sent"));
}
