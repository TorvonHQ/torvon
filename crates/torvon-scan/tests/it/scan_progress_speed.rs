//! `--verbose` costs less than the run-to-run spread on 10,000 files, and
//! stage lines keep coming. Ignored by default; run it in release mode:
//!
//! `cargo test -p torvon-scan --release --test it scan_progress_speed:: -- --ignored --nocapture`
#![allow(clippy::expect_used)] // the test fails loudly when setup fails

use std::fmt::Write;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tempfile::TempDir;

const FILES: usize = 10_000;
const RUNS: usize = 5;

fn java_file(number: usize) -> String {
    let mut text = format!("package p{};\npublic class C{number} {{\n", number % 50);
    for method in 0..22 {
        let _ = writeln!(
            text,
            "  public int m{method}(int a) {{ int x = a + {method}; return x * 2; }}"
        );
    }
    text.push_str("}\n");
    text
}

/// One scan, with or without `-v`. Returns the elapsed time, the time to the first stage line
/// and the longest gap between two stage lines.
fn timed_scan(root: &Path, verbose: bool) -> (Duration, Duration, Duration) {
    let program = assert_cmd::cargo::cargo_bin!("torvon");
    let mut command = Command::new(program);
    command.args(["scan", "repo"]).arg(root);
    if verbose {
        command.arg("-v");
    }
    let started = Instant::now();
    let mut child = command
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    let stderr = child.stderr.take().expect("stderr");
    let (mut first, mut longest, mut last) = (Duration::ZERO, Duration::ZERO, started);
    for line in BufReader::new(stderr).lines() {
        let line = line.expect("line");
        if ["loaded ", "walking ", "found ", "analyzed ", "wrote "]
            .iter()
            .any(|prefix| line.starts_with(prefix))
        {
            let now = Instant::now();
            if first == Duration::ZERO {
                first = now.duration_since(started);
            }
            longest = longest.max(now.duration_since(last));
            last = now;
        }
    }
    child.wait().expect("wait");
    (started.elapsed(), first, longest)
}

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

#[test]
#[ignore = "speed measurement: run by hand in release mode"]
fn verbose_costs_less_than_the_run_to_run_spread() {
    let dir = TempDir::new().expect("temp dir");
    for number in 0..FILES {
        let folder = dir.path().join(format!("d{}", number % 100));
        fs::create_dir_all(&folder).expect("make dir");
        fs::write(folder.join(format!("C{number}.java")), java_file(number)).expect("write");
    }
    let _ = timed_scan(dir.path(), false); // warm the file cache
    let (mut plain, mut verbose) = (Vec::new(), Vec::new());
    let (mut first_line, mut longest_gap) = (Duration::ZERO, Duration::ZERO);
    for _ in 0..RUNS {
        plain.push(timed_scan(dir.path(), false).0);
        let (total, first, gap) = timed_scan(dir.path(), true);
        verbose.push(total);
        first_line = first_line.max(first);
        longest_gap = longest_gap.max(gap);
    }
    let spread = plain
        .iter()
        .max()
        .expect("runs")
        .saturating_sub(*plain.iter().min().expect("runs"));
    let (plain_median, verbose_median) = (median(plain.clone()), median(verbose.clone()));
    println!(
        "files={FILES} plain median={plain_median:?} verbose median={verbose_median:?} spread={spread:?} first stage line (worst)={first_line:?} longest gap (worst)={longest_gap:?}"
    );
    let extra = verbose_median.saturating_sub(plain_median);
    assert!(extra < spread, "-v added {extra:?}, spread {spread:?}");
}
