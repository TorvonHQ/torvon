//! Every rule of the catalogue compiles in the engine of its language: queries against the
//! grammar, expressions within the size limit, captures from the closed set.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_detect::{LanguageEngine, SourceLanguage, TreeSitterDetector};
use torvon_rules::{builtin_rules, Pattern, RuleSet};

#[test]
fn the_whole_catalogue_builds_a_detector() {
    let set = builtin_rules().expect("the catalogue loads");
    assert!(TreeSitterDetector::new(&set).is_ok());
}

#[test]
fn each_language_engine_holds_every_rule_of_its_language_and_one_query() {
    let set = builtin_rules().expect("the catalogue loads");
    for language in SourceLanguage::ALL {
        let rules: Vec<_> = set
            .rules()
            .iter()
            .filter(|rule| language.takes(rule))
            .collect();
        if rules.is_empty() {
            continue;
        }
        let engine = LanguageEngine::new(language, &rules).expect("the rules compile");
        assert_eq!(engine.rules.len(), rules.len());
        let query_rules = rules
            .iter()
            .filter(|rule| matches!(rule.pattern, Pattern::Query { .. }))
            .count();
        assert_eq!(engine.query_rules.len(), query_rules);
        assert_eq!(
            engine.query.pattern_count(),
            engine.helper_patterns + query_rules
        );
    }
}

#[test]
fn a_rule_that_cannot_run_is_refused_by_name_before_any_file_is_read() {
    let broken = r#"schema = 1
[[rule]]
id = "broken-java"
language = "java"
pqc = "not-flagged"
severity = "high"
asset = "protocol"
algorithm = "x"
recommendation = "r"
positive = ["java/broken-java/positive-01.java"]
negative = ["java/broken-java/negative-01.java"]
[rule.pattern]
kind = "query"
expression = "(no_such_node) @finding"
"#;
    let set = torvon_rules::load_rules(&[("java.toml", broken.as_bytes())]).expect("loads");
    let error = TreeSitterDetector::new(&set).expect_err("the query does not compile");
    assert_eq!(error.rule, "broken-java");
}

/// A rule that tests a capture inside an optional node: the engine refuses it, since a present
/// node whose predicate fails drops the whole match.
const OPTIONAL_PREDICATE: &str = r#"schema = 1

[[rule]]
id = "optional-size-ts"
language = "ts"
pqc = "vulnerable"
family = "rsa"
severity = "high"
asset = "algorithm"
primitive = "unknown"
algorithm = "RSA"
recommendation = "Plan the migration."
positive = ["ts/optional-size-ts/positive-01.ts"]
negative = ["ts/optional-size-ts/negative-01.ts"]

[rule.pattern]
kind = "query"
expression = '''
(object
  (pair key: (property_identifier) @option value: (_)) @finding
  (pair key: (property_identifier) @size_option value: (number) @key_size_maybe)?
  (#eq? @option "name")
  (#eq? @size_option "modulusLength"))
'''
context_any = ["subtle"]
"#;

#[test]
fn a_predicate_on_an_optional_capture_is_refused() {
    let set = torvon_rules::load_rules(&[("optional.toml", OPTIONAL_PREDICATE.as_bytes())])
        .expect("the rule file loads");
    let reason = TreeSitterDetector::new(&set)
        .err()
        .map(|error| error.to_string())
        .expect("the engine refuses the rule");
    assert!(reason.contains("@size_option"), "{reason}");
}
