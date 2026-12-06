//! A .NET tree full of awkward files is bounded, keeps its real findings and names what it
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

/// A Razor view or a C# script: neither is source.
fn is_not_source(file: &str) -> bool {
    std::path::Path::new(file)
        .extension()
        .is_some_and(|e| e == "cshtml" || e == "csx")
}

fn hostile_tree() -> TempDir {
    let dir = TempDir::new().expect("a temporary directory");
    let root = dir.path();
    for folder in ["src", "Views", "bin/Debug", "obj"] {
        fs::create_dir_all(root.join(folder)).expect("make dir");
    }
    fs::write(
        root.join("src/Real.cs"),
        "using System.Security.Cryptography;\nclass Real { object F() => SHA1.Create(); }\n",
    )
    .expect("write");
    // A megabyte of generated code on one line, with crypto calls inside.
    let generated = format!(
        "class G {{ string s = \"{SENTINEL}\"; void F() {{ {} }} }}",
        "SHA1.Create();".repeat(70_000)
    );
    fs::write(root.join("src/Generated.g.cs"), generated).expect("write");
    // Nesting far deeper than any real file.
    let deep = format!(
        "using System.Security.Cryptography;\nclass D {{ int x = {}1{}; }}\n",
        "(".repeat(100_000),
        ")".repeat(100_000)
    );
    fs::write(root.join("src/Deep.cs"), deep).expect("write");
    fs::write(
        root.join("src/Broken.cs"),
        "using System.Security.Cryptography;\nclass B { void F( {{ \n object h = SHA1.Create();\n}\n",
    )
    .expect("write");
    fs::write(
        root.join("Views/Index.cshtml"),
        "@{ var h = System.Security.Cryptography.SHA1.Create(); }\n",
    )
    .expect("write");
    fs::write(
        root.join("script.csx"),
        "using System.Security.Cryptography;\nvar h = SHA1.Create();\n",
    )
    .expect("write");
    let build_output =
        "using System.Security.Cryptography;\nclass O { object F() => SHA1.Create(); }\n";
    fs::write(root.join("bin/Debug/Out.cs"), build_output).expect("write");
    fs::write(root.join("obj/Out.cs"), build_output).expect("write");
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
    assert!(files.contains(&"src/Real.cs"), "{files:?}");
    assert!(
        files.contains(&"src/Broken.cs"),
        "a file with a syntax error is still searched: {files:?}"
    );
    assert!(
        files
            .iter()
            .all(|file| !file.starts_with("bin") && !file.starts_with("obj")),
        "bin and obj are not opened: {files:?}"
    );
    assert!(
        files.iter().all(|file| !is_not_source(file)),
        "a Razor view and a C# script are not source: {files:?}"
    );
    assert!(outcome.summary.files_with_parse_errors >= 1);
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
        listed
            .iter()
            .any(|(file, reason)| *file == "src/Generated.g.cs"
                && matches!(
                    reason,
                    IncompleteReason::MatchLimit | IncompleteReason::TimeLimit
                )),
        "{listed:?}"
    );
    assert!(
        listed.iter().all(|(file, _)| !is_not_source(file)),
        "files that are not source are not listed: {listed:?}"
    );
    // Real, Generated.g, Deep and Broken are read; the views, the script and the build
    // output are not.
    assert_eq!(outcome.summary.files_analyzed, 4);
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
        outcome
            .summary
            .incomplete
            .iter()
            .any(|entry| entry.file == "src/Generated.g.cs"
                && entry.reason == IncompleteReason::TooLarge),
        "{:?}",
        outcome.summary.incomplete
    );
    assert!(outcome
        .content
        .findings
        .iter()
        .any(|f| f.location.file == "src/Real.cs"));
}
