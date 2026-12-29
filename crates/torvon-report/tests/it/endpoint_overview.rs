//! What both layouts derive from the targets: order, partial targets, rules and gaps.

use torvon_report::endpoint_overview as overview;
use torvon_report::EndpointView;

use crate::endpoint_fixture::{report_of, rich_results, LONG_HOST};

fn views() -> Vec<EndpointView> {
    report_of(&rich_results()).targets
}

fn named<'a>(views: &'a [EndpointView], host: &str) -> &'a EndpointView {
    views
        .iter()
        .find(|view| view.endpoint.starts_with(host))
        .expect("a target")
}

#[test]
fn targets_go_from_the_worst_to_the_failed_ones() {
    let views = views();
    let order: Vec<&str> = overview::ordered(&views)
        .iter()
        .map(|view| view.endpoint.as_str())
        .collect();
    let long = format!("{LONG_HOST}:443");
    assert_eq!(
        order,
        [
            "b.example:443",
            "c.example:443",
            &long,
            "a.example:443",
            "d.example:443"
        ]
    );
}

#[test]
fn a_target_is_partial_when_a_check_did_not_finish() {
    let views = views();
    assert!(overview::is_partial(named(&views, "c.example")));
    assert!(!overview::is_partial(named(&views, "a.example")));
    assert!(!overview::is_partial(named(&views, "d.example")));
}

#[test]
fn the_key_exchange_kind_names_rsa_key_transport() {
    let views = views();
    let kind = |host: &str| overview::key_exchange_kind(named(&views, host));
    assert_eq!(kind("a.example"), "hybrid");
    assert_eq!(kind("b.example"), "classical + RSA kt");
    assert_eq!(kind("d.example"), "unknown");
}

#[test]
fn each_rule_appears_once_with_its_targets_and_each_gap_once() {
    let views = views();
    let ordered = overview::ordered(&views);
    let rules = overview::rules(&ordered);
    let ids: Vec<&str> = rules.iter().map(|rule| rule.finding.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "kx-rsa-key-transport",
            "kx-classical-only",
            "kx-legacy-protocol",
            "cert-classical-key",
            "cert-untrusted-issuer",
            "kx-hybrid-mlkem"
        ]
    );
    assert_eq!(rules[1].targets, ["b.example:443", "c.example:443"]);
    let gaps = overview::unmeasured(&ordered);
    let reset: Vec<_> = gaps
        .iter()
        .filter(|(item, _)| item == "secp384r1: no answer (reset)")
        .collect();
    assert_eq!(reset.len(), 1);
    assert_eq!(reset[0].1, ["c.example:443"]);
    let limit = gaps
        .iter()
        .filter(|(item, _)| item == "Certificate revocation.")
        .collect::<Vec<_>>();
    assert_eq!(limit.len(), 1);
    assert!(limit[0].1.is_empty(), "applies to all");
}

#[test]
fn targets_that_share_an_address_are_named_by_their_server_name() {
    let mut results = rich_results();
    results.push(results[0].clone());
    let report = report_of(&results);
    assert_eq!(report.targets[0].label, "a.example:443 (sni a.example)");
    assert_eq!(report.targets[1].label, "b.example:443");
}
