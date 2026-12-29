//! The rules of the text layout: order, markers, wording, color and determinism.

use torvon_endpoint::{
    ChainPath, ChainStep, ChainValidation, P256Ca, P256Result, ProbeResult, PublicTrust,
    ValidationFailure,
};
use torvon_report::{EndpointReporter, EndpointTextReporter};

use crate::endpoint_fixture::{
    answered, certificate, report_of, rich_results, with_chain, LONG_HOST,
};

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
    assert_eq!(fixes.len(), 6);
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

/// A sent certificate of a path, with whether it signs the leaf.
fn step(position: usize, signs_leaf: bool) -> ChainStep {
    ChainStep {
        position,
        signs_leaf,
        self_issued: false,
        signer_sent: true,
    }
}

/// A target whose leaf is not identified as public, with an issuer of `key` and `curve` when
/// one is sent.
fn private(issuer: Option<(&str, Option<&str>)>, result: P256Result) -> ProbeResult {
    let mut target = with_chain(answered("b.example", &["X25519"]));
    let mut steps = vec![step(0, false)];
    if let Some((key, curve)) = issuer {
        let mut signer = certificate(1, "Example CA", "Example Root");
        signer.key_algorithm = key.to_string();
        signer.key_bits = (key == "rsa").then_some(4096);
        signer.curve = curve.map(str::to_string);
        target.chain.push(signer);
        steps.push(step(1, true));
    }
    target.chain_path = ChainPath { steps };
    target.public_trust = PublicTrust::NotIndicated;
    target.p256_ca = P256Ca {
        result,
        evidence: None,
    };
    target
}

/// The `ca key` line of the only target.
fn ca_key_line(target: ProbeResult) -> String {
    let reporter = EndpointTextReporter {
        color: false,
        summary_only: false,
    };
    let text = reporter.render(&report_of(&[target])).expect("render");
    let line = text.lines().find(|l| l.trim_start().starts_with("ca key "));
    line.unwrap_or_default().to_string()
}

#[test]
fn a_ca_not_identified_as_public_is_shown_without_a_marker() {
    let p256 = Some(("ecdsa", Some("P-256")));
    let mut self_issued = private(None, P256Result::NotFound);
    self_issued.chain_path.steps[0].self_issued = true;
    let mut unreadable = private(None, P256Result::NotMeasured);
    unreadable.chain_path = ChainPath::default();
    let public = ", CA not identified as public";
    for (target, words) in [
        (
            self_issued,
            format!("none (self-issued certificate){public}"),
        ),
        (
            private(p256, P256Result::UpperCa),
            format!("ecdsa P-256 (above the issuer){public}"),
        ),
        (
            private(p256, P256Result::Issuer),
            format!("ecdsa P-256 (issuer){public}"),
        ),
        (
            private(Some(("ecdsa", Some("P-384"))), P256Result::NotFound),
            format!("ecdsa P-384 (issuer){public}"),
        ),
        (
            private(Some(("rsa", None)), P256Result::NotFound),
            format!("rsa 4096 (issuer){public}"),
        ),
        (
            private(None, P256Result::NotMeasured),
            format!("issuer not sent{public}"),
        ),
        (unreadable, "not measured".to_string()),
    ] {
        // The whole line, so it carries no marker and no `OK`.
        assert_eq!(ca_key_line(target), format!("    ca key         {words}"));
    }
}

/// A server that accepts `group` and negotiates X25519 with the browser offer.
fn not_negotiated(group: &str) -> ProbeResult {
    let mut target = answered("a.example", &[group, "X25519"]);
    target.default_negotiated = Some("X25519".to_string());
    target
}

#[test]
fn ml_kem_accepted_and_not_negotiated_is_marked_and_summarized() {
    let reporter = EndpointTextReporter {
        color: false,
        summary_only: false,
    };
    let mut with_transport = not_negotiated("X25519MLKEM768");
    with_transport.rsa_key_transport = torvon_endpoint::Acceptance::Accepted;
    for (target, words) in [
        (not_negotiated("X25519MLKEM768"), "hybrid, not negotiated"),
        (not_negotiated("MLKEM768"), "pure, not negotiated"),
        (with_transport, "hybrid, not negotiated + RSA kt"),
    ] {
        let text = reporter.render(&report_of(&[target])).expect("render");
        let row = text.lines().find(|l| l.starts_with("  a.example:443"));
        assert!(row.expect("a row").contains(words), "{words}: {text}");
        let line = text
            .lines()
            .find(|l| l.trim_start().starts_with("negotiated "));
        assert!(line.expect("the line").ends_with("HIGH"), "{text}");
    }
}

/// The line of `label` in the block of the only target.
fn line_of(target: ProbeResult, label: &str) -> String {
    let reporter = EndpointTextReporter {
        color: false,
        summary_only: false,
    };
    let text = reporter.render(&report_of(&[target])).expect("render");
    let line = text
        .lines()
        .find(|l| l.starts_with(&format!("    {label} ")));
    line.unwrap_or_default().to_string()
}

#[test]
fn weak_and_invalid_chains_mark_their_own_lines() {
    let healthy = || {
        let mut target = with_chain(answered("b.example", &["X25519"]));
        target.validation = ChainValidation::Valid;
        target
    };
    let mut small = healthy();
    small.chain[0].key_bits = Some(1024);
    assert!(line_of(small, "key").ends_with("CRITICAL"));
    let mut signed = healthy();
    signed.chain[0].signature_algorithm = "rsa-pkcs1-sha1".to_string();
    assert!(line_of(signed, "signature").ends_with("HIGH"));
    let mut expired = healthy();
    expired.validation = ChainValidation::Invalid(ValidationFailure::Expired);
    assert!(line_of(expired, "chain").ends_with("HIGH"));
    for label in ["signature", "chain"] {
        let line = line_of(healthy(), label);
        assert!(!line.is_empty() && !line.ends_with("OK"), "{line}");
    }
}
