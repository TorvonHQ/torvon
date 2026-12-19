//! What every report format must keep: no key material, no volatile data, the same bytes on one
//! core and on all.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::report_support;
use crate::torvon_command;

use std::fs;
use std::path::Path;

use report_support::{listing, scan_to_dir, text, tree, written, ALL_FILES, ALL_FORMATS};
use tempfile::TempDir;
use torvon_command::torvon;

/// The marker lines written in `corpus/trees/secrets`, as stand-ins for key material.
const SECRET_MARKERS: [&str; 3] = [
    "SECRETMARKERINCOMMENT7c41d9e2a0b8",
    "SECRETMARKERINSTRING5b83f6d1c2e4",
    "SECRETMARKERCERTIFICATE1a2b3c4d5e6f",
];

/// Planted in names of files and directories that hold no finding.
const NAME_MARKERS: [&str; 2] = ["DIRMARKER9f8e7d6c5b4a3210", "FILEMARKER0a1b2c3d4e5f6789"];

/// True when any 16-byte slice of `marker` appears in `haystack`.
fn leaks(haystack: &str, marker: &str) -> bool {
    marker
        .as_bytes()
        .windows(16)
        .any(|slice| haystack.as_bytes().windows(16).any(|part| part == slice))
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("make dir");
    for entry in fs::read_dir(from).expect("read dir") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copy");
        }
    }
}

fn everything_written(out: &TempDir, stderr: &[u8]) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = ALL_FILES
        .iter()
        .map(|name| ((*name).to_string(), written(out, name)))
        .collect();
    all.push((
        "stderr".to_string(),
        String::from_utf8_lossy(stderr).into_owned(),
    ));
    all
}

#[test]
fn no_secret_marker_reaches_any_file_or_stream() {
    let (out, output) = scan_to_dir(&tree("secrets"), ALL_FORMATS, &[]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    for (name, content) in everything_written(&out, &output.stderr) {
        for marker in SECRET_MARKERS {
            assert!(!leaks(&content, marker), "{name} leaks {marker}");
        }
    }
}

#[test]
fn names_planted_on_files_without_a_finding_appear_nowhere() {
    let work = TempDir::new().expect("temp dir");
    let root = work.path().join("tree");
    copy_tree(&tree("secrets"), &root);
    let planted = root.join(format!("src/{}", NAME_MARKERS[0]));
    fs::create_dir_all(&planted).expect("make dir");
    fs::write(planted.join("Quiet.java"), "class Quiet {}\n").expect("write");
    fs::write(
        root.join(format!("src/{}.java", NAME_MARKERS[1])),
        "class Plain {}\n",
    )
    .expect("write");
    fs::write(
        root.join(format!("{}.txt", NAME_MARKERS[1])),
        "not source\n",
    )
    .expect("write");
    let (out, output) = scan_to_dir(&root, ALL_FORMATS, &[]);
    assert_eq!(output.status.code(), Some(0));
    for (name, content) in everything_written(&out, &output.stderr) {
        for marker in NAME_MARKERS {
            assert!(!content.contains(marker), "{name} names {marker}");
        }
    }
}

#[test]
fn a_refused_format_and_a_missing_path_leak_nothing_on_stderr() {
    let output = torvon()
        .args(["scan", "repo", "--format", "text", text(&tree("secrets"))])
        .output()
        .expect("run torvon");
    let stderr = String::from_utf8_lossy(&output.stderr);
    for marker in SECRET_MARKERS {
        assert!(!leaks(&stderr, marker));
    }
}

#[test]
fn no_report_file_holds_a_time_a_host_or_a_user() {
    let (out, _) = scan_to_dir(&tree("java-mixed"), ALL_FORMATS, &[]);
    let host = std::env::var("COMPUTERNAME").unwrap_or_default();
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_default();
    for name in &ALL_FILES[1..] {
        let content = written(&out, name);
        for volatile in ["startTimeUtc", "endTimeUtc", "elapsed", "workingDirectory"] {
            assert!(!content.contains(volatile), "{name}: {volatile}");
        }
        for personal in [&host, &user] {
            if personal.len() >= 4 {
                assert!(!content.contains(personal.as_str()), "{name}: {personal}");
            }
        }
    }
}

#[test]
fn one_thread_and_all_cores_give_the_same_bytes_in_every_file() {
    let path = tree("mixed-java-ts-csharp");
    let run = |threads: Option<&str>| {
        let out = TempDir::new().expect("temp dir");
        let target = out.path().join("report");
        let mut command = torvon();
        command
            .env("SOURCE_DATE_EPOCH", "1700000000")
            .args([
                "scan",
                "repo",
                text(&path),
                "--format",
                ALL_FORMATS,
                "--out",
            ])
            .arg(&target);
        if let Some(count) = threads {
            command.env("RAYON_NUM_THREADS", count);
        }
        assert_eq!(command.output().expect("run torvon").status.code(), Some(0));
        (out, target)
    };
    let (_one_dir, one) = run(Some("1"));
    let (_all_dir, all) = run(None);
    assert_eq!(listing(&one), listing(&all));
    for name in listing(&one) {
        assert_eq!(
            fs::read(one.join(&name)).expect("read"),
            fs::read(all.join(&name)).expect("read"),
            "{name}"
        );
    }
}
