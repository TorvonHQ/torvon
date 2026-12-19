//! Producing all four outputs for 10,000 files adds less than the run-to-run spread to
//! the scan time. Ignored by default; run it in release mode:
//!
//! `cargo test -p torvon-scan --release --test it scan_formats_speed:: -- --ignored --nocapture`
#![allow(clippy::expect_used)] // the test fails loudly when setup fails

use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tempfile::TempDir;

const FILES: usize = 10_000;
const RUNS: usize = 5;

/// A Java file; one in ten holds a weak key length, so the reports have findings to list.
fn java_file(number: usize) -> String {
    let mut text = format!(
        "package p{};\nimport java.security.KeyPairGenerator;\npublic class C{number} {{\n",
        number % 50
    );
    for method in 0..22 {
        let _ = writeln!(
            text,
            "  public int m{method}(int a) {{ int x = a + {method}; return x * 2; }}"
        );
    }
    if number.is_multiple_of(10) {
        text.push_str("  void k(KeyPairGenerator g) { g.initialize(1024); }\n");
    }
    text.push_str("}\n");
    text
}

/// One scan to stdout (`cbom`) or into `out` with all four formats. Returns the elapsed time.
fn timed_scan(root: &Path, out: Option<&Path>) -> Duration {
    let program = assert_cmd::cargo::cargo_bin!("torvon");
    let mut command = Command::new(program);
    command.args(["scan", "repo"]).arg(root);
    if let Some(directory) = out {
        command
            .args(["--format", "cbom,json,html,sarif", "--out"])
            .arg(directory);
    }
    let started = Instant::now();
    let status = command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("run torvon");
    assert!(matches!(status.code(), Some(0 | 1)));
    started.elapsed()
}

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

#[test]
#[ignore = "speed measurement: run by hand in release mode"]
fn all_four_outputs_cost_less_than_the_run_to_run_spread() {
    let tree = TempDir::new().expect("temp dir");
    for number in 0..FILES {
        let folder = tree.path().join(format!("d{}", number % 100));
        fs::create_dir_all(&folder).expect("make dir");
        fs::write(folder.join(format!("C{number}.java")), java_file(number)).expect("write");
    }
    let out = TempDir::new().expect("temp dir");
    let target = out.path().join("report");
    let _ = timed_scan(tree.path(), None); // warm the file cache
    let (mut cbom, mut all) = (Vec::new(), Vec::new());
    for _ in 0..RUNS {
        cbom.push(timed_scan(tree.path(), None));
        all.push(timed_scan(tree.path(), Some(&target)));
    }
    let spread = cbom
        .iter()
        .max()
        .expect("runs")
        .saturating_sub(*cbom.iter().min().expect("runs"));
    let (cbom_median, all_median) = (median(cbom.clone()), median(all.clone()));
    println!("files={FILES} cbom median={cbom_median:?} all four median={all_median:?} spread={spread:?}");
    let extra = all_median.saturating_sub(cbom_median);
    assert!(
        extra < spread,
        "the reports added {extra:?}, spread {spread:?}"
    );
}
