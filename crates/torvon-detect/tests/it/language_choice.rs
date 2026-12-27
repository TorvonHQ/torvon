//! A scan prepares only the languages present, and that changes nothing it reports (FR-036 to
//! FR-038 of spec 010).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::fs;
use std::sync::Mutex;

use support::{corpus, detector, open, tree};
use torvon_detect::{
    Detector, ScanOptions, ScanOutcome, ScanProgress, SourceLanguage, TreeSitterDetector,
};
use torvon_rules::{builtin_rules, Language, RuleSet};
use torvon_vfs::WalkLimits;

/// Remembers the stage events of the preparation.
#[derive(Default)]
struct Preparation(Mutex<Vec<String>>);

impl ScanProgress for Preparation {
    fn files_found(&self, _count: usize) {}

    fn preparing_language(&self, language: Language, position: usize, languages: usize) {
        let line = format!("{} {position}/{languages}", language.as_str());
        self.0.lock().expect("lock").push(line);
    }

    fn rules_prepared(&self, rules: usize, languages: &[Language]) {
        let line = format!("done {rules} {}", languages.len());
        self.0.lock().expect("lock").push(line);
    }

    fn files_analyzed(&self, _done: usize, _total: usize) {}
}

fn choosing(name: &str, options: &ScanOptions, progress: &Preparation) -> ScanOutcome {
    let rules = builtin_rules().expect("the catalogue loads");
    let source = open(&tree(name), WalkLimits::default());
    TreeSitterDetector::for_source(&rules, &source, options, progress)
        .expect("the rules compile")
        .scan(&source, options)
        .expect("scan")
}

#[test]
fn every_corpus_tree_gives_what_all_the_rules_would_give() {
    let full = detector();
    let options = ScanOptions::default();
    for entry in fs::read_dir(corpus().join("trees")).expect("corpus") {
        let name = entry.expect("entry").file_name();
        let name = name.to_str().expect("UTF-8");
        let source = open(&tree(name), WalkLimits::default());
        let all = full.scan(&source, &options).expect("scan");
        let chosen = choosing(name, &options, &Preparation::default());
        assert_eq!(chosen.content, all.content, "{name}");
        assert_eq!(
            format!("{:?}", chosen.summary),
            format!("{:?}", all.summary),
            "{name}"
        );
    }
}

#[test]
fn only_the_languages_present_and_asked_for_are_prepared() {
    let progress = Preparation::default();
    let java = ScanOptions {
        languages: vec![Language::Java],
        ..ScanOptions::default()
    };
    let outcome = choosing("mixed-java-ts-csharp", &java, &progress);
    assert_eq!(outcome.rules.languages, [Language::Java]);
    let events = progress.0.lock().expect("lock").clone();
    assert_eq!(events[0], "java 1/1");
    assert_eq!(events[1], format!("done {} 1", outcome.rules.count));
}

#[test]
fn a_tree_with_no_language_prepares_nothing_and_still_says_what_is_searched() {
    let dir = tempfile::TempDir::new().expect("temp dir");
    fs::write(dir.path().join("a.py"), "print(1)\n").expect("write");
    let rules = builtin_rules().expect("the catalogue loads");
    let source = open(dir.path(), WalkLimits::default());
    let options = ScanOptions::default();
    let progress = Preparation::default();
    let detector = TreeSitterDetector::for_source(&rules, &source, &options, &progress)
        .expect("nothing to compile");
    let outcome = detector.scan(&source, &options).expect("scan");
    assert_eq!(progress.0.lock().expect("lock").as_slice(), ["done 0 0"]);
    let searched = outcome
        .content
        .coverage
        .expect("coverage")
        .searched_languages;
    assert_eq!(searched, ["java", "csharp", "ts", "js", "terraform"]);
}

/// A scan no longer compiles every rule, so this test does (FR-038).
#[test]
fn every_built_in_rule_is_taken_by_a_grammar_and_compiles_there() {
    let rules = builtin_rules().expect("the catalogue loads");
    for rule in rules.rules() {
        let taken = SourceLanguage::ALL.iter().any(|g| g.takes(rule));
        assert!(taken, "{}", rule.id);
    }
    assert!(TreeSitterDetector::new(&rules).is_ok());
}
