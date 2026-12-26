//! Hostile Terraform input never stops or crashes a scan. The inputs are made at run time.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;
use std::time::Duration;

use tempfile::TempDir;
use torvon_cbom::IncompleteReason;
use torvon_detect::{Detector, Limits, ScanOptions, TreeSitterDetector};

use crate::support::{corpus, detector, open};
use torvon_vfs::WalkLimits;

/// Runs one input through a detector built once per test: compiling the rules is the slow part.
fn analyze(detector: &TreeSitterDetector, source: &[u8]) {
    let found = detector.analyze_bytes("main.tf", source, &Limits::default());
    assert!(found.is_some(), "a .tf file is analyzed");
}

#[test]
fn deep_nesting_and_unterminated_text_finish() {
    let compiled = detector();
    let open_blocks = "x {\n".repeat(50_000);
    let parentheses = "(".repeat(50_000);
    let interpolations = "\"${".repeat(20_000);
    for source in [
        format!("resource \"aws_kms_key\" \"a\" {{\n{open_blocks}"),
        format!("resource \"aws_kms_key\" \"a\" {{\n customer_master_key_spec = {parentheses}"),
        format!("locals {{ a = {interpolations}"),
        "resource \"aws_kms_key\" \"a\" {\n key_usage = \"SIGN".to_string(),
        "locals {\n a = <<EOF\n never closed\n".to_string(),
        "locals {\n a = <<".to_string() + &"E".repeat(200_000),
    ] {
        analyze(&compiled, source.as_bytes());
    }
}

/// A fixed sequence of bytes that looks random.
fn noise(length: usize) -> Vec<u8> {
    let mut state = 0x9E37_79B9_u32;
    (0..length)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state.to_le_bytes()[0]
        })
        .collect()
}

#[test]
fn random_bytes_finish() {
    analyze(&detector(), &noise(100_000));
}

#[test]
fn mutated_corpus_files_finish() {
    let compiled = detector();
    let mut seen = 0;
    let rules = fs::read_dir(corpus().join("terraform")).expect("the Terraform corpus");
    for rule in rules {
        for file in fs::read_dir(rule.expect("entry").path()).expect("a rule folder") {
            let source = fs::read(file.expect("entry").path()).expect("an example");
            for at in (0..source.len()).step_by(7) {
                analyze(&compiled, &source[..at]);
                let mut flipped = source.clone();
                flipped[at] = b"{}\"$<\n="[at % 7];
                analyze(&compiled, &flipped);
            }
            seen += 1;
        }
    }
    assert!(seen > 0);
}

#[test]
fn a_file_over_the_time_limit_is_incomplete_and_the_scan_goes_on() {
    let dir = TempDir::new().expect("temp dir");
    let body = "resource \"aws_kms_key\" \"a\" {}\n".repeat(10_000);
    fs::write(dir.path().join("a.tf"), &body).expect("write");
    fs::write(dir.path().join("b.tf"), &body).expect("write");
    let options = ScanOptions {
        limits: Limits {
            time: Duration::ZERO,
            ..Limits::default()
        },
        ..ScanOptions::default()
    };
    let source = open(dir.path(), WalkLimits::default());
    let outcome = detector().scan(&source, &options).expect("the scan runs");
    let coverage = outcome.content.coverage.expect("coverage");
    let reasons: Vec<_> = coverage.incomplete.iter().map(|e| e.reason).collect();
    assert_eq!(
        reasons,
        [IncompleteReason::TimeLimit, IncompleteReason::TimeLimit]
    );
}

#[test]
fn a_file_too_large_or_too_nested_to_parse_is_incomplete_and_still_searched_for_keys() {
    let compiled = detector();
    let key = format!(
        "a = <<PEM\n-----BEGIN RSA PRIVATE KEY-----\n{}\n-----END RSA PRIVATE KEY-----\nPEM\n",
        "A".repeat(64)
    );
    let nested = format!("b = {}x{}\n", "\"${".repeat(40), "}\"".repeat(40));
    let large = "# filler\n".repeat(70_000);
    for (extra, reason) in [
        (nested, IncompleteReason::TooDeep),
        (large, IncompleteReason::TooLarge),
    ] {
        let source = format!("{key}{extra}");
        let found = compiled
            .analyze_bytes("main.tf", source.as_bytes(), &Limits::default())
            .expect("a .tf file");
        assert_eq!(found.stopped, Some(reason));
        assert_eq!(found.findings.len(), 1, "{reason:?}");
    }
}
