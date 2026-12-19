//! Every TypeScript rule has a JavaScript twin and the reverse: the two files say the same
//! thing about the same call.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_rules::{builtin_rules, Language, Rule, RuleSet};

/// Rules that exist in one language only: the id without its language suffix, the language
/// that has it, and the reason. Empty while every rule has a twin.
const RECORDED_DIFFERENCES: [(&str, Language, &str); 0] = [];

/// The id without its language suffix. An id without the suffix keeps its whole text, so it
/// has no twin and the test names it.
fn stem(rule: &Rule) -> &str {
    let suffix = format!("-{}", rule.language.as_str());
    rule.id
        .strip_suffix(suffix.as_str())
        .unwrap_or(rule.id.as_str())
}

fn rules_of(set: &impl RuleSet, language: Language) -> Vec<&Rule> {
    let mut rules: Vec<&Rule> = set
        .rules()
        .iter()
        .filter(|rule| rule.language == language)
        .collect();
    rules.sort_by(|a, b| stem(a).cmp(stem(b)));
    rules
}

fn recorded(stem: &str, language: Language) -> bool {
    RECORDED_DIFFERENCES
        .iter()
        .any(|(id, lang, reason)| *id == stem && *lang == language && !reason.trim().is_empty())
}

#[test]
fn every_rule_has_a_twin_in_the_other_language_or_a_recorded_reason() {
    let set = builtin_rules().expect("the catalogue loads");
    let ts = rules_of(&set, Language::Ts);
    let js = rules_of(&set, Language::Js);
    let mut problems = Vec::new();
    for rule in &ts {
        let twin = js.iter().any(|other| stem(other) == stem(rule));
        if !twin && !recorded(stem(rule), Language::Ts) {
            problems.push(format!("{}: no js twin", rule.id));
        }
    }
    for rule in &js {
        let twin = ts.iter().any(|other| stem(other) == stem(rule));
        if !twin && !recorded(stem(rule), Language::Js) {
            problems.push(format!("{}: no ts twin", rule.id));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn twins_say_the_same_about_the_same_call() {
    let set = builtin_rules().expect("the catalogue loads");
    let ts = rules_of(&set, Language::Ts);
    let js = rules_of(&set, Language::Js);
    let mut problems = Vec::new();
    for rule in &ts {
        let Some(twin) = js.iter().find(|other| stem(other) == stem(rule)) else {
            continue;
        };
        let same = [
            ("anti_pattern", rule.anti_pattern == twin.anti_pattern),
            ("severity", rule.severity == twin.severity),
            ("asset", rule.asset == twin.asset),
            ("primitive", rule.primitive == twin.primitive),
            ("algorithm", rule.algorithm == twin.algorithm),
            (
                "algorithm_match",
                rule.algorithm_match == twin.algorithm_match,
            ),
            ("track", rule.track == twin.track),
            ("status", rule.status == twin.status),
            ("by_algorithm", rule.by_algorithm == twin.by_algorithm),
            ("imports", rule.imports == twin.imports),
            ("search", rule.search == twin.search),
            ("redact", rule.redact == twin.redact),
            (
                "severity_by_key_size",
                rule.severity_by_key_size == twin.severity_by_key_size,
            ),
            ("recommendation", rule.recommendation == twin.recommendation),
            ("pattern", rule.pattern == twin.pattern),
        ];
        for (field, equal) in same {
            if !equal {
                problems.push(format!("{} and {} differ in {field}", rule.id, twin.id));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn a_recorded_difference_names_a_rule_that_really_lacks_a_twin() {
    let set = builtin_rules().expect("the catalogue loads");
    for (id, language, reason) in RECORDED_DIFFERENCES {
        assert!(!reason.trim().is_empty(), "{id}: no reason");
        let has = rules_of(&set, language).iter().any(|rule| stem(rule) == id);
        let other = if language == Language::Ts {
            Language::Js
        } else {
            Language::Ts
        };
        let twin = rules_of(&set, other).iter().any(|rule| stem(rule) == id);
        assert!(
            has && !twin,
            "{id}: the record does not match the catalogue"
        );
    }
}
