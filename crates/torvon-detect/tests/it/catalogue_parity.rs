//! The 12 anti-patterns and their severities, written here independently of the rule files
//! A rule cannot quietly change what the table says, and no
//! anti-pattern is silently missing from a language.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_rules::{builtin_rules, AntiPattern, Language, RuleSet, Severity};

/// The table, in order: id and severity.
const TABLE: [(&str, Severity); 12] = [
    ("hardcoded-protocol-choice", Severity::Critical),
    ("hardcoded-ciphersuite-choice", Severity::Critical),
    ("hardcoded-certificate", Severity::Critical),
    ("hardcoded-private-key", Severity::Critical),
    ("protocol-or-ciphersuites-set-on-ssl-object", Severity::High),
    ("hardcoded-algorithm-choice", Severity::High),
    ("hardcoded-key-length", Severity::High),
    ("hardcoded-algorithm-parameter", Severity::High),
    ("security-context-set-as-system-default", Severity::Medium),
    ("security-properties-edited-in-code", Severity::Medium),
    ("security-providers-edited-in-code", Severity::Medium),
    ("hardcoded-provider-name", Severity::Medium),
];

/// Anti-patterns that have no form in a language, with the reason. Nothing may be missing
/// from a language without an entry here.
const NOT_APPLICABLE: [(Language, &str, &str); 9] = [
    (
        Language::Ts,
        "security-properties-edited-in-code",
        "Node has no security-properties store that code edits through a call; OpenSSL settings are read by the process at start, not set through an API that names a property.",
    ),
    (
        Language::Ts,
        "security-providers-edited-in-code",
        "Node has no providers list. crypto.setEngine selects an OpenSSL engine, is deprecated and rare, and is recorded under what is not measured.",
    ),
    (
        Language::Ts,
        "hardcoded-provider-name",
        "createHash, createCipheriv and the other calls take no provider argument, so there is no provider name to fix.",
    ),
    (
        Language::Js,
        "security-properties-edited-in-code",
        "Node has no security-properties store that code edits through a call; OpenSSL settings are read by the process at start, not set through an API that names a property.",
    ),
    (
        Language::Js,
        "security-providers-edited-in-code",
        "Node has no providers list. crypto.setEngine selects an OpenSSL engine, is deprecated and rare, and is recorded under what is not measured.",
    ),
    (
        Language::Js,
        "hardcoded-provider-name",
        "createHash, createCipheriv and the other calls take no provider argument, so there is no provider name to fix.",
    ),
    (
        Language::Csharp,
        "security-properties-edited-in-code",
        ".NET has no security-properties store that code edits through a call; algorithm settings come from the application configuration, which the configuration rules read.",
    ),
    (
        Language::Csharp,
        "security-providers-edited-in-code",
        ".NET has no providers list. CryptoConfig.AddAlgorithm edits the algorithm-name mapping of the application domain, is rare, and is recorded under what is not measured.",
    ),
    (
        Language::Csharp,
        "hardcoded-provider-name",
        "The Create and CreateFromName calls take an algorithm name, not a provider name, so there is no provider name to fix.",
    ),
];

/// The languages whose catalogue is held to the table in this build.
const CHECKED: [Language; 4] = [Language::Java, Language::Ts, Language::Js, Language::Csharp];

fn severity_of(id: &str) -> Severity {
    TABLE
        .iter()
        .find(|(candidate, _)| *candidate == id)
        .map(|(_, severity)| *severity)
        .expect("the id is in the table")
}

#[test]
fn the_table_and_the_rule_type_name_the_same_twelve() {
    let from_type: Vec<&str> = AntiPattern::ALL
        .iter()
        .map(|value| value.as_str())
        .collect();
    let from_table: Vec<&str> = TABLE.iter().map(|(id, _)| *id).collect();
    assert_eq!(from_type, from_table);
}

#[test]
fn every_rule_that_names_an_anti_pattern_has_the_severity_of_the_table() {
    let set = builtin_rules().expect("the catalogue loads");
    let mut wrong = Vec::new();
    for rule in set.rules() {
        if let Some(pattern) = rule.anti_pattern {
            let expected = severity_of(pattern.as_str());
            if rule.severity != expected {
                wrong.push(format!(
                    "{}: {} instead of {}",
                    rule.id,
                    rule.severity.as_str(),
                    expected.as_str()
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_anti_pattern_has_a_rule_or_a_recorded_reason_in_each_checked_language() {
    let set = builtin_rules().expect("the catalogue loads");
    let mut missing = Vec::new();
    for language in CHECKED {
        for (id, _) in TABLE {
            let has_rule = set.rules().iter().any(|rule| {
                rule.language == language && rule.anti_pattern.map(AntiPattern::as_str) == Some(id)
            });
            let excused = NOT_APPLICABLE
                .iter()
                .any(|(lang, excused_id, _)| *lang == language && *excused_id == id);
            if !has_rule && !excused {
                missing.push(format!("{}: {id}", language.as_str()));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn a_recorded_reason_is_not_empty_and_the_excused_anti_pattern_has_no_rule() {
    let set = builtin_rules().expect("the catalogue loads");
    for (language, id, reason) in NOT_APPLICABLE {
        assert!(!reason.trim().is_empty(), "{id}: no reason");
        let has_rule = set.rules().iter().any(|rule| {
            rule.language == language && rule.anti_pattern.map(AntiPattern::as_str) == Some(id)
        });
        assert!(!has_rule, "{id} is excused but has a rule");
    }
}

#[test]
fn a_rule_that_names_an_anti_pattern_is_called_after_it_and_its_language() {
    let set = builtin_rules().expect("the catalogue loads");
    for rule in set.rules() {
        if let Some(pattern) = rule.anti_pattern {
            let expected = format!("{}-{}", pattern.as_str(), rule.language.as_str());
            assert_eq!(rule.id, expected);
        }
    }
}

#[test]
fn the_typescript_catalogue_records_the_partial_analogue_of_the_system_default() {
    // Anti-pattern 9 has a form in Node (assigning tls.DEFAULT_MIN_VERSION and its siblings);
    // it is implemented, and the rule's recommendation says it is a partial analogue.
    let set = builtin_rules().expect("the catalogue loads");
    let rule = set
        .rules()
        .iter()
        .find(|rule| rule.id == "security-context-set-as-system-default-ts")
        .expect("the rule exists");
    assert!(rule.recommendation.contains("partial analogue"));
}

#[test]
fn the_csharp_catalogue_records_the_partial_analogue_of_the_system_default() {
    // Anti-pattern 9 has a form in .NET (assigning ServicePointManager.SecurityProtocol, the
    // process-wide default); it is implemented, and the recommendation says it is a partial analogue.
    let set = builtin_rules().expect("the catalogue loads");
    let rule = set
        .rules()
        .iter()
        .find(|rule| rule.id == "security-context-set-as-system-default-csharp")
        .expect("the rule exists");
    assert!(rule.recommendation.contains("partial analogue"));
}
