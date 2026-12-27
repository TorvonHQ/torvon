//! Runs `torvon scan repo` for the report-format tests and reads back what it wrote. Sits beside
//! `torvon_command`, which builds the command; this module only drives it.
#![allow(dead_code)] // each test crate uses a part of this module
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use tempfile::TempDir;

use crate::torvon_command::torvon;

/// Every report format, as `--format` spells it.
pub const ALL_FORMATS: &str = "cbom,json,html,sarif,text";

/// The files `ALL_FORMATS` writes, in the fixed order of the output list.
pub const ALL_FILES: [&str; 5] = [
    "torvon.cbom.json",
    "torvon.findings.json",
    "torvon-report.html",
    "torvon.sarif",
    "torvon-report.txt",
];

pub fn tree(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/trees")
        .join(name)
}

pub fn text(path: &Path) -> &str {
    path.to_str().expect("UTF-8 path")
}

/// Runs `scan repo` with a fixed epoch so the CBOM stamp is stable.
pub fn scan(arguments: &[&str]) -> Output {
    torvon()
        .env("SOURCE_DATE_EPOCH", "1700000000")
        .args(["scan", "repo"])
        .args(arguments)
        .output()
        .expect("run torvon")
}

/// The names in `dir`, sorted.
pub fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("read dir")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// Scans `path` into a new directory with the given formats; returns the directory and the
/// process output. Extra arguments go after the fixed ones.
pub fn scan_to_dir(path: &Path, formats: &str, extra: &[&str]) -> (TempDir, Output) {
    let out = TempDir::new().expect("temp dir");
    let target = out.path().join("report");
    let mut arguments = vec![text(path), "--format", formats, "--out", text(&target)];
    arguments.extend_from_slice(extra);
    let output = scan(&arguments);
    (out, output)
}

/// The content of one written file.
pub fn written(out: &TempDir, name: &str) -> String {
    fs::read_to_string(out.path().join("report").join(name)).expect("read written file")
}

/// Replaces what changes without the report changing: the source revision becomes `REV` and the
/// tool version becomes `0.0.0`, so that a version bump leaves the golden files valid.
pub fn without_revision(content: &str) -> String {
    let mut result = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(end) = rest.find(") cyclonedx-") {
        let Some(start) = rest[..end].rfind(" (") else {
            break;
        };
        result.push_str(&rest[..start]);
        result.push_str(" (REV");
        rest = &rest[end..];
    }
    result.push_str(rest);
    let version = env!("CARGO_PKG_VERSION");
    result
        .replace(&format!("torvon {version} (REV"), "torvon 0.0.0 (REV")
        .replace(
            &format!("\"version\": \"{version}\""),
            "\"version\": \"0.0.0\"",
        )
        .replace(
            &format!("\"semanticVersion\": \"{version}\""),
            "\"semanticVersion\": \"0.0.0\"",
        )
}
