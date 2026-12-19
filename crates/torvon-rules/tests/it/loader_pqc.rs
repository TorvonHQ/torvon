//! `pqc` and `family`.
#![allow(clippy::expect_used, clippy::unwrap_used)] // integration tests fail loudly

use crate::toml_samples;

use toml_samples::{assert_problem, load, problems_of, with_change};
use torvon_cbom::{Family, Pqc};
use torvon_rules::ProblemKind::{BadPattern, BadValue, Inconsistent, MissingField};
use torvon_rules::{FamilyRule, RuleSet};

const RULE: &str = "sample-rule";
const PQC: &str = "pqc = \"not-flagged\"\n";

fn with_pqc(lines: &str) -> String {
    with_change(PQC, lines)
}

fn family_of_sample(lines: &str) -> Option<FamilyRule> {
    let set = load(&with_pqc(lines)).expect("loads");
    let family = set.rules()[0].family.clone();
    family
}

#[test]
fn pqc_is_required_and_has_four_values() {
    assert_problem(&problems_of(&with_pqc("")), MissingField, RULE, Some("pqc"));
    let bad = with_pqc("pqc = \"safe\"\n");
    assert_problem(&problems_of(&bad), BadValue, RULE, Some("pqc"));
    for value in Pqc::ALL.iter().filter(|v| **v != Pqc::Vulnerable) {
        let text = with_pqc(&format!("pqc = \"{}\"\n", value.as_str()));
        assert_eq!(load(&text).expect("loads").rules()[0].pqc, *value);
    }
}

#[test]
fn family_goes_with_vulnerable_and_only_with_it() {
    let without = with_pqc("pqc = \"vulnerable\"\n");
    assert_problem(&problems_of(&without), MissingField, RULE, Some("family"));
    let extra = with_pqc("pqc = \"not-flagged\"\nfamily = \"rsa\"\n");
    assert_problem(&problems_of(&extra), Inconsistent, RULE, Some("family"));
}

#[test]
fn family_is_one_value_or_a_table_of_patterns() {
    assert_eq!(
        family_of_sample("pqc = \"vulnerable\"\nfamily = \"rsa\"\n"),
        Some(FamilyRule::Fixed(Family::Rsa))
    );
    let table = family_of_sample(
        "pqc = \"vulnerable\"\nfamily = { rsa = \"RSA\", elliptic-curve = \"EC|X25519\" }\n",
    );
    assert_eq!(
        table,
        Some(FamilyRule::ByName(vec![
            (Family::EllipticCurve, "EC|X25519".to_string()),
            (Family::Rsa, "RSA".to_string()),
        ]))
    );
}

#[test]
fn a_bad_family_is_refused() {
    for (lines, kind) in [
        ("family = \"ecc\"", BadValue),
        ("family = 1", BadValue),
        ("family = {}", BadValue),
        ("family = { ecc = \"EC\" }", BadValue),
        ("family = { unknown = \"X\" }", BadValue),
        ("family = { rsa = 1 }", BadValue),
        ("family = { rsa = \"(\" }", BadPattern),
    ] {
        let text = with_pqc(&format!("pqc = \"vulnerable\"\n{lines}\n"));
        assert_problem(&problems_of(&text), kind, RULE, Some("family"));
    }
}

#[test]
fn track_and_status_need_vulnerable() {
    let text = with_pqc("pqc = \"not-flagged\"\ntrack = \"A\"\n");
    assert_problem(&problems_of(&text), Inconsistent, RULE, Some("track"));
}

#[test]
fn an_anti_pattern_rule_is_not_flagged() {
    let text = with_pqc("pqc = \"post-quantum\"\nanti_pattern = \"hardcoded-protocol-choice\"\n");
    assert_problem(&problems_of(&text), Inconsistent, RULE, Some("pqc"));
}

#[test]
fn a_track_is_allowed_on_post_quantum_and_hybrid_rules() {
    for (pqc, track) in [
        ("post-quantum", "A"),
        ("hybrid", "A"),
        ("post-quantum", "B"),
    ] {
        let text = with_pqc(&format!("pqc = \"{pqc}\"\ntrack = \"{track}\"\n"));
        assert!(load(&text).is_ok(), "{pqc} with track {track} must load");
    }
}

#[test]
fn a_status_still_needs_vulnerable() {
    for pqc in ["post-quantum", "hybrid"] {
        let text = with_pqc(&format!(
            "pqc = \"{pqc}\"\ntrack = \"A\"\nstatus = \"collectable\"\n"
        ));
        assert_problem(&problems_of(&text), Inconsistent, RULE, Some("status"));
    }
}
