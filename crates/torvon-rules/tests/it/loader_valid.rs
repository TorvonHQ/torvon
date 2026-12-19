//! Valid rule text loads into a sorted set with every field intact.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::toml_samples;

use toml_samples::{file_of, load, valid_rule};
use torvon_rules::{ContextWords, Language, Pattern, RuleSet, Severity, Status, Track};

const FULL_RULE: &str = r#"schema = 1

[[rule]]
id = "hardcoded-key-length"
language = "java"
pqc = "vulnerable"
family = "rsa"
severity = "high"
algorithm = "RSA"
asset = "algorithm"
primitive = "pke"
track = "B"
status = "forgeable-long-lived"
recommendation = """
Read the key length from configuration.
"""
references = ["sonar-cryptography catalogue"]
positive = ["java/hardcoded-key-length/positive-01.java"]
negative = ["java/hardcoded-key-length/negative-01.java"]

[rule.pattern]
kind = "regex"
expression = '''initialize\(\s*\d+\s*\)'''
context_any = ["KeyPairGenerator"]
"#;

#[test]
fn a_title_is_read_and_is_optional() {
    let titled = FULL_RULE.replace(
        "language = \"java\"\n",
        "language = \"java\"\ntitle = \" Fixed key length \"\n",
    );
    let set = load(&titled).expect("valid");
    assert_eq!(set.rules()[0].title.as_deref(), Some("Fixed key length"));
    let set = load(FULL_RULE).expect("valid");
    assert_eq!(set.rules()[0].title, None);
}

#[test]
fn a_rule_with_every_field_loads_intact() {
    let set = load(FULL_RULE).expect("valid");
    assert_eq!(set.len(), 1);
    let rule = &set.rules()[0];
    assert_eq!(rule.id, "hardcoded-key-length");
    assert_eq!(rule.language, Language::Java);
    assert_eq!(rule.severity, Severity::High);
    assert_eq!(rule.algorithm.as_deref(), Some("RSA"));
    assert_eq!(rule.track, Some(Track::B));
    assert_eq!(rule.status, Some(Status::ForgeableLongLived));
    assert_eq!(
        rule.recommendation.trim(),
        "Read the key length from configuration."
    );
    assert_eq!(rule.references, ["sonar-cryptography catalogue"]);
    assert_eq!(
        rule.positive,
        ["java/hardcoded-key-length/positive-01.java"]
    );
    assert_eq!(
        rule.negative,
        ["java/hardcoded-key-length/negative-01.java"]
    );
    assert_eq!(
        rule.pattern,
        Pattern::Regex {
            expression: r"initialize\(\s*\d+\s*\)".to_string(),
            context: ContextWords {
                any: vec!["KeyPairGenerator".to_string()],
                all: Vec::new(),
            },
        }
    );
}

#[test]
fn a_file_with_only_the_schema_and_comments_holds_no_rule() {
    let set = load("# nothing yet\nschema = 1\n# still nothing\n").expect("valid");
    assert!(set.is_empty());
}

#[test]
fn a_byte_order_mark_is_accepted() {
    let text = format!("\u{feff}{}", file_of(&[valid_rule("with-bom")]));
    assert_eq!(load(&text).expect("valid").len(), 1);
}

#[test]
fn a_rule_without_a_track_loads() {
    let set = load(&file_of(&[valid_rule("anti-pattern-rule")])).expect("valid");
    let rule = &set.rules()[0];
    assert_eq!(rule.algorithm.as_deref(), Some("RSA"));
    assert_eq!(rule.track, None);
    assert_eq!(rule.status, None);
}

#[test]
fn a_query_pattern_loads_as_text() {
    let text = file_of(&[valid_rule("query-rule")])
        .replace("kind = \"regex\"", "kind = \"query\"")
        .replace(
            "expression = '''initialize\\(\\s*\\d+\\s*\\)'''",
            "expression = '''(call_expression) @call'''",
        );
    let set = load(&text).expect("valid");
    assert_eq!(
        set.rules()[0].pattern,
        Pattern::Query {
            expression: "(call_expression) @call".to_string(),
            context: ContextWords::default(),
        }
    );
}

#[test]
fn rules_from_two_files_form_one_sorted_set() {
    let first = file_of(&[valid_rule("zeta-rule"), valid_rule("alpha-rule")]);
    let second = file_of(&[valid_rule("mid-rule")]);
    let set =
        torvon_rules::load_rules(&[("a.toml", first.as_bytes()), ("b.toml", second.as_bytes())])
            .expect("valid");
    let ids: Vec<_> = set.rules().iter().map(|rule| rule.id.as_str()).collect();
    assert_eq!(ids, ["alpha-rule", "mid-rule", "zeta-rule"]);
}
