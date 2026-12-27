//! What `scan repo -v` explains: files read and not read, partial reads and times.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::report_support;

use std::fs;

use report_support::{scan, text};
use tempfile::TempDir;

#[test]
fn every_file_of_the_tree_is_accounted_for() {
    let dir = TempDir::new().expect("temp dir");
    let write = |name: &str, content: &str| {
        fs::write(dir.path().join(name), content).expect("write");
    };
    write("Plain.java", "class Plain {}\n");
    write(
        "Broken.java",
        "class Broken { Cipher c = Cipher.getInstance(\"AES\"); ??? \n",
    );
    write("types.d.ts", "export declare const a: number;\n");
    write("notes.md", "nothing\n");
    write("server.pem", "not read\n");
    let output = scan(&[text(dir.path()), "-v", "--format", "cbom"]);
    let stderr = String::from_utf8(output.stderr).expect("UTF-8");
    for expected in [
        "read      2 source files in ",
        "rules     ",
        " prepared for java in ",
        "            1 had nothing that a rule looks for",
        "partial   1 file has syntax that could not be read in full",
        "            Broken.java",
        "not read  3 files of a kind that Scan does not read",
        ".md 1",
        ".pem 1",
        "type declarations 1",
        "slowest   ",
        "total     ",
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert!(
        !stderr.lines().any(|line| line.starts_with("skipped ")),
        "{stderr}"
    );
    assert!(stderr.lines().any(|line| line.starts_with("scanned ")));
}

#[test]
fn the_block_comes_with_the_text_report_and_no_summary_line() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(dir.path().join("A.java"), "class A {}\n").expect("write");
    let output = scan(&[text(dir.path()), "-v", "--format", "text"]);
    let stderr = String::from_utf8(output.stderr).expect("UTF-8");
    assert!(stderr.starts_with("walk      1 file found in "), "{stderr}");
    assert!(!stderr.contains("scanned "), "{stderr}");
}
