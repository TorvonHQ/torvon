//! A Node tree full of awkward files is bounded, keeps its real findings and names what it
//! stopped. The large files are written at run time, never committed.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

mod support;

use std::fs;
use std::time::{Duration, Instant};

use support::{open, scan_with};
use tempfile::TempDir;
use torvon_cbom::IncompleteReason;
use torvon_detect::{Detector, ScanOptions};
use torvon_vfs::WalkLimits;

const SENTINEL: &str = "SECRETMARKERINBUNDLE9f8e7d6c5b4a";

fn hostile_tree() -> TempDir {
    let dir = TempDir::new().expect("a temporary directory");
    let root = dir.path();
    fs::create_dir_all(root.join("src")).expect("make dir");
    fs::create_dir_all(root.join("node_modules/pkg")).expect("make dir");
    fs::write(
        root.join("src/real.ts"),
        "import { createHash } from \"crypto\";\nexport const h = createHash(\"md5\");\n",
    )
    .expect("write");
    // A megabyte of minified code on one line, with crypto calls inside.
    let bundle = format!(
        "var s=\"{SENTINEL}\";{}",
        "createHash(\"md5\");".repeat(60_000)
    );
    fs::write(root.join("src/bundle.ts"), bundle).expect("write");
    // Nesting far deeper than any real file.
    let deep = format!(
        "import {{ createHash }} from \"crypto\";\nconst x = {}1{};\n",
        "(".repeat(100_000),
        ")".repeat(100_000)
    );
    fs::write(root.join("src/deep.ts"), deep).expect("write");
    fs::write(
        root.join("src/broken.ts"),
        "import { createHash } from \"crypto\";\nfunction (( {{\nexport const h = createHash(\"sha1\");\n",
    )
    .expect("write");
    fs::write(
        root.join("src/types.d.ts"),
        "export declare const x: number;\n",
    )
    .expect("write");
    fs::write(
        root.join("node_modules/pkg/index.ts"),
        "import { createHash } from \"crypto\";\ncreateHash(\"md5\");\n",
    )
    .expect("write");
    dir
}

#[test]
fn the_tree_ends_in_time_and_keeps_the_real_findings() {
    let dir = hostile_tree();
    let started = Instant::now();
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    assert!(started.elapsed() < Duration::from_secs(120));
    let files: Vec<&str> = outcome
        .content
        .findings
        .iter()
        .map(|f| f.location.file.as_str())
        .collect();
    assert!(files.contains(&"src/real.ts"), "{files:?}");
    assert!(
        files.contains(&"src/broken.ts"),
        "a file with a syntax error is still searched: {files:?}"
    );
    assert!(
        files.iter().all(|file| !file.starts_with("node_modules")),
        "node_modules is not opened: {files:?}"
    );
    assert!(outcome.summary.files_with_parse_errors >= 1);
    assert_eq!(outcome.summary.declaration_files, 1);
}

#[test]
fn a_stopped_file_is_listed_with_its_reason_and_no_source_text() {
    let dir = hostile_tree();
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    let listed: Vec<(&str, IncompleteReason)> = outcome
        .summary
        .incomplete
        .iter()
        .map(|entry| (entry.file.as_str(), entry.reason))
        .collect();
    assert!(
        listed.iter().any(|(file, reason)| *file == "src/bundle.ts"
            && matches!(
                reason,
                IncompleteReason::MatchLimit | IncompleteReason::TimeLimit
            )),
        "{listed:?}"
    );
    assert!(
        listed.iter().all(|(file, _)| *file != "src/types.d.ts"),
        "a declaration file is counted, not listed: {listed:?}"
    );
    // real, bundle, deep and broken are read; deep.ts parses (no error) and is not stopped.
    assert_eq!(outcome.summary.files_analyzed, 4);
    assert_eq!(outcome.summary.files_with_parse_errors, 1);
    assert!(
        listed.iter().all(|(file, _)| *file != "src/deep.ts"),
        "{listed:?}"
    );
    let shown = format!("{:?}", outcome.summary);
    assert!(!shown.contains(SENTINEL), "the summary holds source text");
    assert!(outcome.summary.strict_incomplete >= 1);
}

#[test]
fn a_file_over_the_size_limit_is_listed_by_name() {
    let dir = hostile_tree();
    let limits = WalkLimits {
        max_file_size: 100_000,
        ..WalkLimits::default()
    };
    let source = open(dir.path(), limits);
    let outcome = support::detector()
        .scan(&source, &ScanOptions::default())
        .expect("the scan runs");
    assert!(
        outcome.summary.incomplete.iter().any(
            |entry| entry.file == "src/bundle.ts" && entry.reason == IncompleteReason::TooLarge
        ),
        "{:?}",
        outcome.summary.incomplete
    );
    assert!(outcome
        .content
        .findings
        .iter()
        .any(|f| f.location.file == "src/real.ts"));
}
