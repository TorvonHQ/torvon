//! The built-in catalogue is held to the rules every rule must follow: unique sorted ids,
//! examples that exist, expressions that compile within the scanner's limits, no key
//! material, and a load time that stays small.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::toml_samples;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use regex::RegexBuilder;
use toml_samples::{file_of, valid_rule};
use torvon_rules::{
    builtin_rules, load_rules, Language, Library, Pattern, ProblemKind, Rule, RuleSet, Severity,
    REGEX_NEST_LIMIT, SCANNER_REGEX_SIZE_LIMIT,
};

/// Folder that holds the positive and negative examples, relative to the repository root.
/// The choice between `corpus/` and `fixtures/` lives only here.
const CORPUS_DIR: &str = "corpus";

/// The languages a rule may state, written out independently of the `Language` type.
const RULE_LANGUAGE_VALUES: [&str; 7] = ["java", "go", "csharp", "ts", "js", "terraform", "python"];

const LOAD_BUDGET_RELEASE: Duration = Duration::from_millis(20);
const LOAD_BUDGET_DEBUG: Duration = Duration::from_secs(1);

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A rule that can report above `info` becomes an alert in `torvon.sarif`, where its title is
/// the only text of the list.
#[test]
fn every_rule_that_can_report_above_info_has_a_title() {
    let set = builtin_rules().expect("the built-in rules are valid");
    let untitled: Vec<&str> = set
        .rules()
        .iter()
        .filter(|rule| {
            rule.severity != Severity::Info
                || rule
                    .severity_by_key_size
                    .as_ref()
                    .is_some_and(|band| band.severity != Severity::Info)
        })
        .filter(|rule| rule.title.is_none())
        .map(|rule| rule.id.as_str())
        .collect();
    assert_eq!(untitled, Vec::<&str>::new());
}

/// One message per violation found in `rules`.
fn check_catalogue(rules: &dyn RuleSet, corpus_root: &Path) -> Vec<String> {
    let mut violations = Vec::new();
    check_ids(rules.rules(), &mut violations);
    for rule in rules.rules() {
        check_languages(rule, &mut violations);
        check_examples(rule, corpus_root, &mut violations);
        check_expression(rule, &mut violations);
    }
    violations
}

fn check_ids(rules: &[Rule], violations: &mut Vec<String>) {
    let mut seen = HashSet::new();
    for pair in rules.windows(2) {
        if pair[0].id >= pair[1].id {
            violations.push(format!("rule {}: ids are not in order", pair[1].id));
        }
    }
    for rule in rules {
        if !seen.insert(rule.id.as_str()) {
            violations.push(format!("rule {}: id is not unique", rule.id));
        }
    }
}

fn check_languages(rule: &Rule, violations: &mut Vec<String>) {
    if !RULE_LANGUAGE_VALUES.contains(&rule.language.as_str()) {
        violations.push(format!(
            "rule {}: language is not accepted by --lang",
            rule.id
        ));
    }
}

fn check_examples(rule: &Rule, corpus_root: &Path, violations: &mut Vec<String>) {
    for example in rule.positive.iter().chain(&rule.negative) {
        if !corpus_root.join(example).is_file() {
            violations.push(format!(
                "rule {}: example {example} does not exist",
                rule.id
            ));
        }
    }
}

fn check_expression(rule: &Rule, violations: &mut Vec<String>) {
    let Pattern::Regex { expression, .. } = &rule.pattern else {
        return;
    };
    let built = RegexBuilder::new(expression)
        .size_limit(SCANNER_REGEX_SIZE_LIMIT)
        .nest_limit(REGEX_NEST_LIMIT)
        .build();
    if built.is_err() {
        violations.push(format!(
            "rule {}: expression does not compile within the limits",
            rule.id
        ));
    }
}

/// A rule set that does not enforce order or uniqueness, to prove the checks catch both.
struct Unchecked(Vec<Rule>);

impl RuleSet for Unchecked {
    fn libraries(&self) -> &[Library] {
        &[]
    }

    fn rules(&self) -> &[Rule] {
        &self.0
    }
}

fn rule_from(text: &str) -> Rule {
    let set = load_rules(&[("t.toml", text.as_bytes())]).expect("valid sample");
    set.rules()[0].clone()
}

fn sample(id: &str) -> Rule {
    rule_from(&file_of(&[valid_rule(id)]))
}

#[test]
fn the_built_in_catalogue_passes_every_check() {
    let rules = builtin_rules().expect("the built-in rules load");
    let corpus = repository_root().join(CORPUS_DIR);
    let violations = check_catalogue(&rules, &corpus);
    assert!(violations.is_empty(), "{violations:#?}");
    println!("checked {} built-in rules", rules.len());
}

#[test]
fn a_rule_whose_example_is_missing_on_disk_is_reported_by_id() {
    let set = Unchecked(vec![sample("lonely-rule")]);
    let nowhere = Path::new(env!("CARGO_MANIFEST_DIR")).join("no-such-corpus");
    let violations = check_catalogue(&set, &nowhere);
    assert_eq!(violations.len(), 2, "{violations:?}");
    assert!(violations
        .iter()
        .all(|v| v.starts_with("rule lonely-rule: example ")));
}

#[test]
fn ids_out_of_order_or_repeated_are_reported() {
    let set = Unchecked(vec![sample("b-rule"), sample("a-rule"), sample("a-rule")]);
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR"));
    let violations = check_catalogue(&set, corpus);
    assert!(
        violations
            .iter()
            .any(|v| v == "rule a-rule: ids are not in order"),
        "{violations:?}"
    );
    assert!(
        violations
            .iter()
            .any(|v| v == "rule a-rule: id is not unique"),
        "{violations:?}"
    );
}

#[test]
fn an_expression_too_big_to_compile_is_reported_though_it_parses() {
    let huge = r"(\w{300}){300}";
    let text = file_of(&[valid_rule("huge-rule")]).replace(r"initialize\(\s*\d+\s*\)", huge);
    let set = Unchecked(vec![rule_from(&text)]);
    let violations = check_catalogue(&set, Path::new(env!("CARGO_MANIFEST_DIR")));
    assert!(
        violations
            .iter()
            .any(|v| v == "rule huge-rule: expression does not compile within the limits"),
        "{violations:?}"
    );
}

#[test]
fn the_language_types_are_exactly_the_rule_language_values() {
    let forms: Vec<_> = Language::ALL.iter().map(|l| l.as_str()).collect();
    assert_eq!(forms, RULE_LANGUAGE_VALUES);
}

#[test]
fn a_rule_written_without_evidence_is_refused_by_name() {
    let text = file_of(&[valid_rule("no-proof")]).replace(
        "positive = [\"java/no-proof/positive-01.java\"]",
        "positive = []",
    );
    let problems = load_rules(&[("t.toml", text.as_bytes())]).expect_err("refused");
    assert!(problems
        .iter()
        .any(|p| p.kind == ProblemKind::NoExamples && p.rule == "no-proof"));
}

#[test]
fn no_rule_file_holds_key_or_certificate_material() {
    let markers = [
        format!("{}{}", "-----BEGIN ", "PRIVATE KEY"),
        format!("{}{}", "-----BEGIN ", "RSA PRIVATE KEY"),
        format!("{}{}", "-----BEGIN ", "EC PRIVATE KEY"),
        format!("{}{}", "-----BEGIN ", "CERTIFICATE"),
    ];
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("rules");
    for entry in fs::read_dir(&folder).expect("the rules folder exists") {
        let path = entry.expect("a directory entry").path();
        let text = fs::read_to_string(&path).unwrap_or_default();
        for marker in &markers {
            assert!(
                !text.contains(marker.as_str()),
                "{} holds {marker}",
                path.display()
            );
        }
    }
}

#[test]
fn five_hundred_rules_load_within_the_budget() {
    let rules: Vec<String> = (0..500)
        .map(|n| valid_rule(&format!("synthetic-{n:03}")))
        .collect();
    let text = file_of(&rules);
    let sources = [("synthetic.toml", text.as_bytes())];
    let _warm = load_rules(&sources).expect("valid");
    let start = Instant::now();
    let set = load_rules(&sources).expect("valid");
    let elapsed = start.elapsed();
    println!("loaded {} synthetic rules in {elapsed:?}", set.len());
    let budget = if cfg!(debug_assertions) {
        LOAD_BUDGET_DEBUG
    } else {
        LOAD_BUDGET_RELEASE
    };
    assert!(elapsed < budget, "took {elapsed:?}, budget {budget:?}");
}

#[test]
fn the_rules_that_can_prove_a_small_key_carry_the_size_band() {
    let set = builtin_rules().expect("the built-in rules are valid");
    let mut banded: Vec<&str> = set
        .rules()
        .iter()
        .filter(|rule| {
            rule.severity_by_key_size
                .as_ref()
                .is_some_and(|band| band.below == 2048 && band.recommendation.is_some())
        })
        .map(|rule| rule.id.as_str())
        .collect();
    banded.sort_unstable();
    let mut expected = vec![
        "bc-rsa-key-size-java",
        "dh-key-size-java",
        "hardcoded-key-length-csharp",
        "hardcoded-key-length-java",
        "rsa-key-size-java",
    ];
    expected.extend([
        "tls-private-key-terraform",
        "dh-key-size-js",
        "dh-key-size-ts",
        "forge-rsa-key-size-js",
        "forge-rsa-key-size-ts",
        "hardcoded-key-length-js",
        "hardcoded-key-length-ts",
        "webcrypto-key-quantum-vulnerable-js",
        "webcrypto-key-quantum-vulnerable-ts",
    ]);
    expected.sort_unstable();
    assert_eq!(banded, expected);
}
