//! `torvon-report` renders strings and does no I/O: only `torvon-vfs` touches the filesystem
//! and the CLI makes no network or process calls.
//!
//! The source check is lexical: it bounds what the report sources name, while the layering test
//! in `architecture.rs` bounds what they may depend on. A word in a comment is skipped.

use std::path::{Path, PathBuf};
use std::{fs, io};

/// Tokens a report source file must not contain: paths and macros that reach the outside world,
/// whether written in full or after a `use`.
const FORBIDDEN_TOKENS: &[&str] = &[
    "std::fs",
    "std::net",
    "std::process",
    "std::env",
    "std::io::stdout",
    "std::io::stderr",
    "std::{",
    "fs::",
    "net::",
    "process::",
    "env::",
    "stdout(",
    "stderr(",
    "print!",
    "println!",
    "eprint!",
    "eprintln!",
];

/// Direct dependencies of `torvon-report`: internal layers below it and the JSON writer.
const REPORT_DEPENDENCIES: &[&str] = &[
    "serde_json",
    "torvon-cbom",
    "torvon-detect",
    "torvon-endpoint",
    "torvon-rules",
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_files(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

#[test]
fn report_sources_do_no_io() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../torvon-report/src");
    let mut files = Vec::new();
    rust_files(&src, &mut files).expect("read report sources");
    assert!(
        !files.is_empty(),
        "no report sources found: the guard would check nothing"
    );
    let mut hits = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).expect("read source file");
        let code: String = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join(
                "
",
            );
        for token in FORBIDDEN_TOKENS {
            if code.contains(token) {
                hits.push(format!("{} contains `{token}`", file.display()));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "report sources do I/O:\n{}",
        hits.join("\n")
    );
}

#[test]
fn report_manifest_lists_only_the_declared_dependencies() {
    let meta = cargo_metadata::MetadataCommand::new()
        .exec()
        .expect("cargo metadata");
    let report = meta
        .workspace_packages()
        .into_iter()
        .find(|package| package.name == "torvon-report")
        .expect("torvon-report is in the workspace");
    for dep in &report.dependencies {
        if dep.kind == cargo_metadata::DependencyKind::Development {
            continue;
        }
        assert!(
            REPORT_DEPENDENCIES.contains(&dep.name.as_str()),
            "torvon-report depends on `{}`: add it to REPORT_DEPENDENCIES on purpose",
            dep.name
        );
    }
}
