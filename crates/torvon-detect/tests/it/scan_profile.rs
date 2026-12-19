//! Where the time of one file goes. Ignored by default; a measurement, not a check.
//!
//! `cargo test -p torvon-detect --release --test it scan_profile:: -- --ignored --nocapture`
#![allow(clippy::expect_used)] // the test fails loudly when setup fails

use crate::support;

use std::fmt::Write;
use std::time::Instant;

use support::detector;
use torvon_detect::Limits;

fn java_file(number: usize) -> String {
    let mut text = format!("package p;\nimport java.security.*;\npublic class C{number} {{\n");
    for method in 0..22 {
        let _ = write!(
            text,
            "  // method {method}\n  public int m{method}(int a, String b) {{\n    int x = a + {method};\n    String t = b + \"v\" + x;\n    if (x > 3) {{ x = x * 2; }} else {{ x = x - 1; }}\n    for (int k = 0; k < x; k++) {{ t = t + k; }}\n    return t.length() + x;\n  }}\n"
        );
    }
    text.push_str("}\n");
    text
}

#[test]
#[ignore = "measurement: run by hand in release mode"]
fn time_per_file_with_the_builtin_rules() {
    let detector = detector();
    let files: Vec<String> = (0..500).map(java_file).collect();
    let limits = Limits::default();
    let started = Instant::now();
    for (number, text) in files.iter().enumerate() {
        let path = format!("C{number}.java");
        let _ = detector.analyze_bytes(&path, text.as_bytes(), &limits);
    }
    let total = started.elapsed();
    println!(
        "500 files, {} bytes each: {:?} in total, {:?} per file",
        files[0].len(),
        total,
        total / 500
    );
}

#[test]
#[ignore = "measurement: run by hand in release mode"]
fn time_of_each_stage() {
    use torvon_detect::{LanguageEngine, SourceLanguage};
    use torvon_rules::{builtin_rules, RuleSet};
    use tree_sitter::{Parser, QueryCursor, StreamingIterator};

    let set = builtin_rules().expect("rules");
    let rules: Vec<_> = set.rules().iter().collect();
    let engine = LanguageEngine::new(SourceLanguage::Java, &rules).expect("engine");
    let files: Vec<String> = (0..500).map(java_file).collect();
    let mut parser = Parser::new();
    parser.set_language(&engine.grammar).expect("language");

    let started = Instant::now();
    let trees: Vec<_> = files
        .iter()
        .map(|text| parser.parse(text.as_bytes(), None).expect("parse"))
        .collect();
    println!(
        "parse only:                 {:?} per file",
        started.elapsed() / 500
    );

    let started = Instant::now();
    let mut cursor = QueryCursor::new();
    let mut count = 0;
    for (tree, text) in trees.iter().zip(&files) {
        let mut matches = cursor.matches(&engine.query, tree.root_node(), text.as_bytes());
        while matches.next().is_some() {
            count += 1;
        }
    }
    println!(
        "combined query ({count} matches): {:?} per file",
        started.elapsed() / 500
    );

    let started = Instant::now();
    let limits = Limits::default();
    for (number, text) in files.iter().enumerate() {
        let _ = engine.analyze(&format!("C{number}.java"), text.as_bytes(), &limits);
    }
    println!(
        "full analyze:               {:?} per file",
        started.elapsed() / 500
    );
}
