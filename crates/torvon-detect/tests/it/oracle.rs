//! The oracle: every built-in rule is run over its own corpus examples. Each positive example
//! must yield a finding of the rule; each negative example must yield none from it.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::path::{Path, PathBuf};

use regex::Regex;
use torvon_detect::{Limits, TreeSitterDetector};
use torvon_rules::{builtin_rules, ConfigGrammar, Language, Pattern, Rule, RuleSet};
use torvon_vfs::read_file;

const EXAMPLE_LIMIT: usize = 1024 * 1024;

fn corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus")
}

fn example(path: &str) -> Vec<u8> {
    let bytes = read_file(&corpus().join(path), EXAMPLE_LIMIT);
    assert!(bytes.is_ok(), "example {path} cannot be read");
    bytes.unwrap_or_default()
}

/// The name a file is scanned under. A configuration example is named `positive-01.json`,
/// which is not a configuration file name, so only this harness runs it under a name the
/// scan accepts and the rule's scope matches: the first exact name in the scope of the rule.
/// The scan itself always uses the real name.
fn scan_name(rule: &Rule, path: &str) -> String {
    let fallback = match rule.grammar {
        None => return path.to_string(),
        Some(ConfigGrammar::Json) => "appsettings.json",
        Some(ConfigGrammar::Xml) => "web.config",
    };
    rule.files
        .entries()
        .iter()
        .find(|entry| !entry.contains('*'))
        .map_or(fallback.to_string(), Clone::clone)
}

fn fired(detector: &TreeSitterDetector, rule: &Rule, path: &str) -> bool {
    let bytes = example(path);
    detector
        .analyze_bytes(&scan_name(rule, path), &bytes, &Limits::default())
        .is_some_and(|found| found.findings.iter().any(|f| f.rule.id == rule.id))
}

#[test]
fn every_positive_example_fires_its_rule_and_no_negative_does() {
    let set = builtin_rules().expect("the catalogue loads");
    let detector = TreeSitterDetector::new(&set).expect("the rules compile");
    let mut failures = Vec::new();
    for rule in set.rules() {
        for path in &rule.positive {
            if !fired(&detector, rule, path) {
                failures.push(format!("{}: positive {path} does not fire", rule.id));
            }
        }
        for path in &rule.negative {
            if fired(&detector, rule, path) {
                failures.push(format!("{}: negative {path} fires", rule.id));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn a_negative_example_is_not_empty() {
    let set = builtin_rules().expect("the catalogue loads");
    for rule in set.rules() {
        for path in &rule.negative {
            let text = String::from_utf8_lossy(&example(path)).into_owned();
            assert!(
                !text.trim().is_empty(),
                "{}: negative {path} is empty",
                rule.id
            );
        }
    }
}

#[test]
fn every_rule_has_a_positive_and_a_negative_example() {
    let set = builtin_rules().expect("the catalogue loads");
    for rule in set.rules() {
        assert!(!rule.positive.is_empty(), "{}: no positive", rule.id);
        assert!(!rule.negative.is_empty(), "{}: no negative", rule.id);
    }
}

fn text_of(path: &str) -> String {
    String::from_utf8_lossy(&example(path)).into_owned()
}

/// True when some line of `texts` is a comment that names one of `words` (any comment when
/// there are no words).
fn has_comment_look_alike(texts: &[String], words: &[String]) -> bool {
    texts.iter().any(|text| {
        text.lines().any(|line| {
            let line = line.trim_start();
            (line.starts_with("//") || line.starts_with("/*"))
                && (words.is_empty() || words.iter().any(|word| line.contains(word.as_str())))
        })
    })
}

/// True when some text holds one of `words` inside a quoted or template string.
fn has_string_look_alike(texts: &[String], words: &[String]) -> bool {
    words.iter().any(|word| {
        let inside = Regex::new(&format!("[\"'`][^\"'`\n]*{}", regex::escape(word)))
            .expect("a valid pattern");
        texts.iter().any(|text| inside.is_match(text))
    })
}

#[test]
fn script_rules_have_their_look_alike_negatives_and_a_jsx_pair() {
    let set = builtin_rules().expect("the catalogue loads");
    let mut missing = Vec::new();
    for rule in set.rules() {
        let jsx = match rule.language {
            Language::Ts => ".tsx",
            Language::Js => ".jsx",
            _ => continue,
        };
        let negatives: Vec<String> = rule.negative.iter().map(|p| text_of(p)).collect();
        let words = &rule.pattern.context().any;
        // A secret rule looks inside comments on purpose, so its comment case is a positive.
        if !rule.redact && !has_comment_look_alike(&negatives, words) {
            missing.push(format!(
                "{}: no negative with the call in a comment",
                rule.id
            ));
        }
        if matches!(rule.pattern, Pattern::Query { .. })
            && !has_string_look_alike(&negatives, words)
        {
            missing.push(format!(
                "{}: no negative with the call in a string",
                rule.id
            ));
        }
        if !rule.positive.iter().any(|p| p.ends_with(jsx)) {
            missing.push(format!("{}: no {jsx} positive", rule.id));
        }
        if !rule.negative.iter().any(|p| p.ends_with(jsx)) {
            missing.push(format!("{}: no {jsx} negative", rule.id));
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

/// True when some text holds one of `words` inside a plain, verbatim or interpolated string.
fn has_csharp_string_look_alike(texts: &[String], words: &[String]) -> bool {
    words.iter().any(|word| {
        let inside =
            Regex::new(&format!("[\"][^\"\n]*{}", regex::escape(word))).expect("a valid pattern");
        texts.iter().any(|text| inside.is_match(text))
    })
}

#[test]
fn csharp_rules_have_their_look_alike_negatives() {
    let set = builtin_rules().expect("the catalogue loads");
    let mut missing = Vec::new();
    for rule in set
        .rules()
        .iter()
        .filter(|r| r.language == Language::Csharp && r.grammar.is_none())
    {
        let negatives: Vec<String> = rule.negative.iter().map(|p| text_of(p)).collect();
        let words = &rule.pattern.context().any;
        // A secret rule looks inside comments on purpose, so its comment case is a positive.
        if !rule.redact && !has_comment_look_alike(&negatives, words) {
            missing.push(format!(
                "{}: no negative with the call in a comment",
                rule.id
            ));
        }
        if matches!(rule.pattern, Pattern::Query { .. })
            && !has_csharp_string_look_alike(&negatives, words)
        {
            missing.push(format!(
                "{}: no negative with the call in a string",
                rule.id
            ));
        }
        if !rule
            .negative
            .iter()
            .all(|p| Path::new(p).extension().is_some_and(|e| e == "cs"))
        {
            missing.push(format!("{}: an example is not a .cs file", rule.id));
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

/// True when some line of `texts` is a JSON or XML comment that names one of `words`.
fn has_config_comment_look_alike(texts: &[String], words: &[String]) -> bool {
    texts.iter().any(|text| {
        text.lines().any(|line| {
            let line = line.trim_start();
            (line.starts_with("//") || line.starts_with("<!--"))
                && words.iter().any(|word| line.contains(word.as_str()))
        })
    })
}

#[test]
fn configuration_rules_have_their_look_alike_negatives() {
    let set = builtin_rules().expect("the catalogue loads");
    let mut missing = Vec::new();
    for rule in set.rules().iter().filter(|r| r.grammar.is_some()) {
        let grammar = rule.grammar.expect("filtered");
        let negatives: Vec<String> = rule.negative.iter().map(|p| text_of(p)).collect();
        let words = &rule.pattern.context().any;
        if !has_config_comment_look_alike(&negatives, words) {
            missing.push(format!(
                "{}: no negative with the word in a comment",
                rule.id
            ));
        }
        if !has_string_look_alike(&negatives, words) {
            missing.push(format!(
                "{}: no negative with the word in a string",
                rule.id
            ));
        }
        let extensions = grammar.extensions();
        if !rule.positive.iter().chain(&rule.negative).all(|p| {
            Path::new(p)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| extensions.contains(&e))
        }) {
            missing.push(format!(
                "{}: an example is not a {} file",
                rule.id,
                grammar.as_str()
            ));
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

const DANGER_RULE: &str = r#"schema = 1
[[rule]]
id = "danger-config-csharp"
language = "csharp"
pqc = "not-flagged"
grammar = "json"
files = ["appsettings.json", "appsettings.*.json"]
severity = "high"
asset = "protocol"
algorithm = "x"
recommendation = "r"
positive = ["csharp/danger-config-csharp/positive-01.json"]
negative = ["csharp/danger-config-csharp/negative-01.json"]
[rule.pattern]
kind = "query"
expression = '(pair key: (string (string_content) @_k) (#eq? @_k "Danger")) @finding'
"#;

#[test]
fn a_configuration_example_runs_under_a_name_the_scan_accepts() {
    let set = torvon_rules::load_rules(&[("danger.toml", DANGER_RULE.as_bytes())])
        .expect("the rule loads");
    let detector = TreeSitterDetector::new(&set).expect("the rule compiles");
    let rule = &set.rules()[0];
    let bytes = br#"{ "Other": 1, "Danger": true }"#;
    let example_path = "csharp/danger-config-csharp/positive-01.json";
    assert_eq!(scan_name(rule, example_path), "appsettings.json");
    let under_synthetic =
        detector.analyze_bytes(&scan_name(rule, example_path), bytes, &Limits::default());
    assert_eq!(
        under_synthetic
            .expect("a configuration file")
            .findings
            .len(),
        1
    );
    // The scan names a file by its real name, and an example name is not one.
    assert!(detector
        .analyze_bytes(example_path, bytes, &Limits::default())
        .is_none());
    let clean = detector
        .analyze_bytes("appsettings.json", br#"{ "Other": 1 }"#, &Limits::default())
        .expect("a configuration file");
    assert!(clean.findings.is_empty());
}
