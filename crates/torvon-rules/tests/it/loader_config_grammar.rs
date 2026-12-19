//! The `grammar` field and the `prefix*suffix` scope entry.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::toml_samples;

use toml_samples::{file_of, load};
use torvon_rules::{ConfigGrammar, Language, ProblemKind, RuleSet};

fn config_rule(extra: &str, files: &str, example: &str) -> String {
    format!(
        "[[rule]]\n\
         id = \"legacy-tls-config-csharp\"\n\
         language = \"csharp\"\n\
         pqc = \"not-flagged\"\n\
         severity = \"high\"\n\
         asset = \"algorithm\"\n\
         primitive = \"unknown\"\n\
         algorithm = \"TLS\"\n\
         {extra}\n\
         {files}\n\
         recommendation = \"Use TLS 1.2 or later.\"\n\
         positive = [\"csharp/legacy-tls-config-csharp/positive-01.{example}\"]\n\
         negative = [\"csharp/legacy-tls-config-csharp/negative-01.{example}\"]\n\
         \n\
         [rule.pattern]\n\
         kind = \"query\"\n\
         expression = '''(pair) @finding'''\n"
    )
}

fn json_rule() -> String {
    config_rule(
        "grammar = \"json\"",
        "files = [\"appsettings.json\", \"appsettings.*.json\"]",
        "json",
    )
}

#[test]
fn a_rule_with_a_grammar_loads_with_it() {
    let set = load(&file_of(&[json_rule()])).expect("valid");
    let rule = &set.rules()[0];
    assert_eq!(rule.grammar, Some(ConfigGrammar::Json));
    assert_eq!(rule.language, Language::Csharp);
    assert!(rule.files.matches("src/Api/appsettings.Production.json"));
    assert!(rule.files.matches("appsettings.json"));
    assert!(!rule.files.matches("package.json"));
}

#[test]
fn an_xml_rule_takes_config_names_and_config_examples() {
    let text = config_rule(
        "grammar = \"xml\"",
        "files = [\"web.config\", \"web.*.config\", \"app.config\"]",
        "config",
    );
    let set = load(&file_of(&[text])).expect("valid");
    assert_eq!(set.rules()[0].grammar, Some(ConfigGrammar::Xml));
}

#[test]
fn a_rule_without_a_grammar_has_none() {
    let set = load(&file_of(&[toml_samples::valid_rule("weak-key-java")])).expect("valid");
    assert_eq!(set.rules()[0].grammar, None);
}

#[test]
fn an_unknown_grammar_is_refused_with_the_field_named() {
    let text = config_rule(
        "grammar = \"yaml\"",
        "files = [\"appsettings.json\"]",
        "json",
    );
    let problems = load(&file_of(&[text])).expect_err("refused");
    assert!(problems
        .iter()
        .any(|p| p.field.as_deref() == Some("grammar") && p.kind == ProblemKind::BadValue));
}

#[test]
fn a_grammar_rule_must_name_its_files() {
    let text = config_rule("grammar = \"json\"", "", "json");
    let problems = load(&file_of(&[text])).expect_err("refused");
    assert!(problems
        .iter()
        .any(|p| p.field.as_deref() == Some("files") && p.kind == ProblemKind::MissingField));
}

#[test]
fn files_that_cannot_match_the_grammar_are_refused() {
    let text = config_rule("grammar = \"json\"", "files = [\"web.config\"]", "json");
    let problems = load(&file_of(&[text])).expect_err("refused");
    assert!(problems
        .iter()
        .any(|p| p.field.as_deref() == Some("files") && p.kind == ProblemKind::BadValue));
}

#[test]
fn examples_must_use_an_extension_of_the_grammar() {
    let text = config_rule("grammar = \"json\"", "files = [\"appsettings.json\"]", "cs");
    let problems = load(&file_of(&[text])).expect_err("refused");
    assert!(problems.iter().any(|p| p
        .field
        .as_deref()
        .is_some_and(|f| f.starts_with("positive"))));
}

#[test]
fn a_code_rule_cannot_use_an_infix_entry_that_matches_no_extension_of_its_language() {
    let text = config_rule("", "files = [\"appsettings.*.json\"]", "cs");
    let problems = load(&file_of(&[text])).expect_err("refused");
    assert!(problems.iter().any(|p| p.field.as_deref() == Some("files")));
}
