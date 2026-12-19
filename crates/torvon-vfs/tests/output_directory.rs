//! The output directory creates itself and writes one named file, and nothing else.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;

use tempfile::TempDir;
use torvon_vfs::{OutputDirectory, OutputError, OutputFile};

fn listing(dir: &std::path::Path) -> Vec<String> {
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

#[test]
fn a_missing_directory_is_created_with_its_parents_and_holds_only_the_file() {
    let base = TempDir::new().expect("temp dir");
    let target = base.path().join("a").join("b").join("out");
    let output = OutputDirectory::create(&target).expect("create");
    output
        .write(OutputFile::CbomJson, b"{\"x\":1}\n")
        .expect("write");
    assert_eq!(listing(&target), ["torvon.cbom.json"]);
    assert_eq!(
        fs::read(target.join("torvon.cbom.json")).expect("read back"),
        b"{\"x\":1}\n"
    );
}

#[test]
fn other_files_in_an_existing_directory_are_left_alone() {
    let base = TempDir::new().expect("temp dir");
    fs::write(base.path().join("keep.txt"), "mine").expect("seed");
    let output = OutputDirectory::create(base.path()).expect("create");
    output.write(OutputFile::CbomJson, b"one").expect("write");
    assert_eq!(listing(base.path()), ["keep.txt", "torvon.cbom.json"]);
    assert_eq!(
        fs::read_to_string(base.path().join("keep.txt")).expect("read"),
        "mine"
    );
}

#[test]
fn writing_again_replaces_the_file_and_leaves_no_temporary_file() {
    let base = TempDir::new().expect("temp dir");
    let output = OutputDirectory::create(base.path()).expect("create");
    output.write(OutputFile::CbomJson, b"first").expect("write");
    output
        .write(OutputFile::CbomJson, b"second")
        .expect("write again");
    assert_eq!(listing(base.path()), ["torvon.cbom.json"]);
    assert_eq!(
        fs::read(base.path().join("torvon.cbom.json")).expect("read"),
        b"second"
    );
}

#[test]
fn a_path_that_is_a_file_is_refused() {
    let base = TempDir::new().expect("temp dir");
    let file = base.path().join("plain");
    fs::write(&file, "x").expect("seed");
    assert_eq!(
        OutputDirectory::create(&file).expect_err("a file is not a directory"),
        OutputError::NotADirectory
    );
}

#[test]
fn a_directory_that_cannot_be_created_is_refused() {
    let base = TempDir::new().expect("temp dir");
    let file = base.path().join("plain");
    fs::write(&file, "x").expect("seed");
    // A parent that is a regular file can never become a directory.
    let target = file.join("child");
    assert!(OutputDirectory::create(&target).is_err());
}

#[test]
fn the_file_names_are_fixed() {
    assert_eq!(OutputFile::CbomJson.name(), "torvon.cbom.json");
    assert_eq!(OutputFile::FindingsJson.name(), "torvon.findings.json");
    assert_eq!(OutputFile::ReportHtml.name(), "torvon-report.html");
    assert_eq!(OutputFile::Sarif.name(), "torvon.sarif");
    assert_eq!(OutputFile::ReportText.name(), "torvon-report.txt");
}

#[test]
fn every_file_is_listed_once_in_a_fixed_order() {
    let names: Vec<&str> = OutputFile::ALL.iter().map(|file| file.name()).collect();
    assert_eq!(
        names,
        [
            "torvon.cbom.json",
            "torvon.findings.json",
            "torvon-report.html",
            "torvon.sarif",
            "torvon-report.txt",
        ]
    );
}

#[test]
fn removing_a_file_leaves_every_other_file_alone() {
    let base = TempDir::new().expect("temp dir");
    fs::write(base.path().join("keep.txt"), "mine").expect("seed");
    let output = OutputDirectory::create(base.path()).expect("create");
    output.write(OutputFile::CbomJson, b"cbom").expect("write");
    output.write(OutputFile::Sarif, b"sarif").expect("write");
    output.remove(OutputFile::Sarif).expect("remove");
    assert_eq!(listing(base.path()), ["keep.txt", "torvon.cbom.json"]);
}

#[test]
fn removing_a_file_that_is_not_there_is_not_an_error() {
    let base = TempDir::new().expect("temp dir");
    let output = OutputDirectory::create(base.path()).expect("create");
    output
        .remove(OutputFile::ReportHtml)
        .expect("nothing to do");
    assert!(listing(base.path()).is_empty());
}

#[test]
fn a_directory_under_an_output_name_is_refused_and_left_untouched() {
    let base = TempDir::new().expect("temp dir");
    let squatter = base.path().join("torvon.sarif");
    fs::create_dir(&squatter).expect("seed dir");
    fs::write(squatter.join("inner.txt"), "mine").expect("seed file");
    let output = OutputDirectory::create(base.path()).expect("create");
    assert_eq!(
        output.remove(OutputFile::Sarif).expect_err("a directory"),
        OutputError::CannotRemove
    );
    assert_eq!(
        fs::read_to_string(squatter.join("inner.txt")).expect("still there"),
        "mine"
    );
}

#[test]
fn every_variant_is_in_the_list() {
    for file in OutputFile::ALL {
        // An exhaustive match: a new variant stops this from compiling until it is handled.
        let listed = match file {
            OutputFile::CbomJson
            | OutputFile::FindingsJson
            | OutputFile::ReportHtml
            | OutputFile::Sarif
            | OutputFile::ReportText => OutputFile::ALL.contains(&file),
        };
        assert!(listed, "{}", file.name());
    }
    assert_eq!(OutputFile::ALL.len(), 5);
}

#[cfg(unix)]
#[test]
fn removing_a_link_to_a_directory_removes_the_link_and_never_the_directory() {
    let base = TempDir::new().expect("temp dir");
    let outside = TempDir::new().expect("temp dir");
    fs::write(outside.path().join("precious.txt"), "mine").expect("seed");
    std::os::unix::fs::symlink(outside.path(), base.path().join("torvon.sarif")).expect("link");
    let output = OutputDirectory::create(base.path()).expect("create");
    output.remove(OutputFile::Sarif).expect("remove the link");
    assert!(listing(base.path()).is_empty());
    assert_eq!(
        fs::read_to_string(outside.path().join("precious.txt")).expect("target"),
        "mine"
    );
}

#[cfg(windows)]
#[test]
fn a_link_under_an_output_name_never_costs_its_target() {
    let base = TempDir::new().expect("temp dir");
    let outside = TempDir::new().expect("temp dir");
    let target = outside.path().join("precious.txt");
    fs::write(&target, "mine").expect("seed");
    // Creating a link needs a privilege on Windows; without it there is nothing to check.
    if std::os::windows::fs::symlink_file(&target, base.path().join("torvon.sarif")).is_err() {
        return;
    }
    let output = OutputDirectory::create(base.path()).expect("create");
    // Either the link goes or the call fails loudly; the target must survive both.
    let _ = output.remove(OutputFile::Sarif);
    assert_eq!(fs::read_to_string(&target).expect("target"), "mine");
}

#[cfg(unix)]
#[test]
fn removing_a_link_removes_the_link_and_never_its_target() {
    let base = TempDir::new().expect("temp dir");
    let outside = TempDir::new().expect("temp dir");
    let target = outside.path().join("precious.txt");
    fs::write(&target, "mine").expect("seed");
    std::os::unix::fs::symlink(&target, base.path().join("torvon.sarif")).expect("link");
    let output = OutputDirectory::create(base.path()).expect("create");
    output.remove(OutputFile::Sarif).expect("remove the link");
    assert!(listing(base.path()).is_empty());
    assert_eq!(fs::read_to_string(&target).expect("target"), "mine");
}

#[test]
fn a_failed_write_leaves_the_directory_with_what_it_had() {
    let base = TempDir::new().expect("temp dir");
    // A directory where the temporary file would go makes the write fail.
    let blocker = base.path().join(".torvon.sarif.tmp");
    fs::create_dir(&blocker).expect("seed dir");
    fs::write(blocker.join("inner.txt"), "mine").expect("seed file");
    let output = OutputDirectory::create(base.path()).expect("create");
    assert_eq!(
        output.write(OutputFile::Sarif, b"x").expect_err("blocked"),
        OutputError::CannotWrite
    );
    assert_eq!(listing(base.path()), [".torvon.sarif.tmp"]);
    assert!(blocker.join("inner.txt").exists());
}
