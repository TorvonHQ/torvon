//! A tree of awkward configuration files is bounded and never fatal. The
//! files are written at run time, never committed. Nothing outside the scanned folder is read:
//! an XML external entity is text to the parser, not a request.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

mod support;

use std::fs;
use std::time::{Duration, Instant};

use support::{open, scan_with};
use tempfile::TempDir;
use torvon_cbom::IncompleteReason;
use torvon_detect::{Detector, ScanOptions};
use torvon_vfs::WalkLimits;

const GOOD_SETTINGS: &str =
    "{ \"Kestrel\": { \"Endpoints\": { \"Https\": { \"SslProtocols\": [ \"Tls11\" ] } } } }\n";
const BILLION_LAUGHS: &str = "<?xml version=\"1.0\"?>\n<!DOCTYPE lolz [\n <!ENTITY lol \"lol\">\n <!ENTITY lol2 \"&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;\">\n <!ENTITY lol3 \"&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;\">\n]>\n<configuration><system.web><machineKey validation=\"&lol3;\" /></system.web></configuration>\n";
const EXTERNAL_ENTITY: &str = "<?xml version=\"1.0\"?>\n<!DOCTYPE c [ <!ENTITY xxe SYSTEM \"file:///etc/passwd\"> ]>\n<configuration><system.web><machineKey validation=\"&xxe;\" /></system.web></configuration>\n";

fn hostile_tree() -> TempDir {
    let dir = TempDir::new().expect("a temporary directory");
    let root = dir.path();
    fs::write(root.join("appsettings.json"), GOOD_SETTINGS).expect("write");
    let deep = format!("{}1{}", "[".repeat(100_000), "]".repeat(100_000));
    fs::write(root.join("appsettings.Deep.json"), deep).expect("write");
    let long = format!("{{ \"Kestrel\": \"{}\" }}", "x".repeat(2_000_000));
    fs::write(root.join("appsettings.Long.json"), long).expect("write");
    let bom = format!("\u{feff}{GOOD_SETTINGS}");
    fs::write(root.join("appsettings.Bom.json"), bom).expect("write");
    fs::write(root.join("appsettings.Comment.json"), "// only a comment\n").expect("write");
    fs::write(
        root.join("appsettings.Binary.json"),
        [0xff, 0xfe, 0x00, 0x7b, 0x80],
    )
    .expect("write");
    fs::write(
        root.join("web.config"),
        "<configuration><system.web><machineKey valid",
    )
    .expect("write");
    fs::write(root.join("web.Lol.config"), BILLION_LAUGHS).expect("write");
    fs::write(root.join("web.Xxe.config"), EXTERNAL_ENTITY).expect("write");
    fs::write(root.join("app.config"), "").expect("write");
    dir
}

#[test]
fn the_tree_ends_in_time_and_keeps_the_real_finding() {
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
    assert!(files.contains(&"appsettings.json"), "{files:?}");
    assert!(
        files.contains(&"appsettings.Bom.json"),
        "a BOM is accepted: {files:?}"
    );
}

#[test]
fn a_byte_order_mark_does_not_move_the_line_of_a_finding() {
    let dir = hostile_tree();
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    let lines_of = |file: &str| -> Vec<Option<u32>> {
        outcome
            .content
            .findings
            .iter()
            .filter(|f| f.location.file == file)
            .map(|f| f.location.line)
            .collect()
    };
    let plain = lines_of("appsettings.json");
    assert!(!plain.is_empty());
    assert_eq!(plain, lines_of("appsettings.Bom.json"));
}

#[test]
fn the_scan_does_not_fail_and_no_output_holds_file_text() {
    let dir = hostile_tree();
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    let shown = format!("{:?}", outcome.summary);
    assert!(!shown.contains("passwd"), "the summary holds file text");
    assert!(!shown.contains("lol2"), "the summary holds file text");
}

#[test]
fn a_configuration_file_over_the_size_limit_is_listed_by_name() {
    let dir = hostile_tree();
    let limits = WalkLimits {
        max_file_size: 1_000_000,
        ..WalkLimits::default()
    };
    let source = open(dir.path(), limits);
    let outcome = support::detector()
        .scan(&source, &ScanOptions::default())
        .expect("the scan runs");
    assert!(
        outcome.summary.incomplete.iter().any(|entry| {
            entry.file == "appsettings.Long.json" && entry.reason == IncompleteReason::TooLarge
        }),
        "{:?}",
        outcome.summary.incomplete
    );
}

/// XML that reaches the tag-name stack of the XML grammar's own scanner: 100,000 open tags,
/// and one tag name of a million letters. Both are never closed. Each holds the context word
/// of the `machineKey` rules, so the file is parsed and not passed over by the word filter.
fn hostile_xml_tree() -> TempDir {
    let dir = TempDir::new().expect("a temporary directory");
    let open = "<configuration><system.web machineKey=\"x\">";
    let deep = format!("{open}{}", "<a>".repeat(100_000));
    fs::write(dir.path().join("web.Deep.config"), deep).expect("write");
    let name = format!("{open}<{}>", "n".repeat(1_000_000));
    fs::write(dir.path().join("web.Name.config"), name).expect("write");
    dir
}

#[test]
fn deep_and_long_named_xml_ends_in_time_counted_with_errors_or_listed() {
    let dir = hostile_xml_tree();
    let started = Instant::now();
    let outcome = scan_with(dir.path(), &ScanOptions::default());
    assert!(started.elapsed() < Duration::from_secs(120));
    let summary = &outcome.summary;
    let listed = summary
        .incomplete
        .iter()
        .filter(|entry| entry.file.starts_with("web."))
        .count();
    let counted = usize::try_from(summary.config_parse_errors).expect("small");
    assert_eq!(counted + listed, 2, "{summary:?}");
    assert!(outcome.content.findings.is_empty());
    let shown = format!("{summary:?}");
    assert!(
        !shown.contains("nnnnnnnnnnnnnnnn"),
        "the summary holds file text"
    );
}
