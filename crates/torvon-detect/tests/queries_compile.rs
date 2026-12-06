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
