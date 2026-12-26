//! The directory source offers the project's own files, in order, without writing.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;
use std::path::Path;

use tempfile::TempDir;
use torvon_vfs::{DirectorySource, ExcludeSet, FileSource, SourceError, WalkLimits};

fn put(root: &Path, relative: &str, content: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("a file path has a parent")).expect("make dirs");
    fs::write(path, content).expect("write file");
}

fn open(root: &Path, defaults: bool, globs: &[&str]) -> DirectorySource {
    let globs: Vec<String> = globs.iter().map(ToString::to_string).collect();
    let excludes = ExcludeSet::new(defaults, &globs, None).expect("valid globs");
    DirectorySource::open(root, WalkLimits::default(), &excludes).expect("open")
}

fn names(source: &impl FileSource) -> Vec<String> {
    source
        .files()
        .iter()
        .map(|file| file.path.clone())
        .collect()
}

fn tree_with_default_folders() -> TempDir {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "src/main.rs", "fn main() {}");
    put(dir.path(), "README.md", "hello");
    for folder in [
        ".git",
        ".terraform",
        "node_modules",
        "vendor",
        "target",
        "bin",
        "obj",
    ] {
        put(dir.path(), &format!("{folder}/inside.txt"), "x");
    }
    dir
}

#[test]
fn default_folders_are_not_offered() {
    let dir = tree_with_default_folders();
    let source = open(dir.path(), true, &[]);
    assert_eq!(names(&source), ["README.md", "src/main.rs"]);
}

#[test]
fn default_folders_are_walked_when_defaults_are_off() {
    let dir = tree_with_default_folders();
    let source = open(dir.path(), false, &[]);
    assert_eq!(source.files().len(), 9);
    assert!(names(&source).contains(&"node_modules/inside.txt".to_string()));
}

#[test]
fn downloaded_terraform_modules_are_skipped_by_default() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "main.tf", "x");
    put(dir.path(), "infra/.terraform/modules/lb/main.tf", "x");
    assert_eq!(names(&open(dir.path(), true, &[])), ["main.tf"]);
    assert_eq!(
        names(&open(dir.path(), false, &[])),
        ["infra/.terraform/modules/lb/main.tf", "main.tf"]
    );
}

#[test]
fn one_glob_skips_matching_paths() {
    let dir = tree_with_default_folders();
    put(dir.path(), "src/generated/big.rs", "x");
    let source = open(dir.path(), true, &["src/generated/**"]);
    assert_eq!(names(&source), ["README.md", "src/main.rs"]);
}

#[test]
fn several_globs_all_apply() {
    let dir = TempDir::new().expect("temp dir");
    for file in ["a.pem", "b/c.pem", "d.txt", "e.log"] {
        put(dir.path(), file, "x");
    }
    let source = open(dir.path(), true, &["*.pem", "*.log"]);
    assert_eq!(names(&source), ["d.txt"]);
}

#[test]
fn a_glob_that_matches_nothing_changes_nothing() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a.txt", "x");
    let source = open(dir.path(), true, &["*.nothing"]);
    assert_eq!(names(&source), ["a.txt"]);
}

#[test]
fn a_malformed_glob_is_refused_before_any_walk() {
    let result = ExcludeSet::new(true, &["[unclosed".to_string()], None);
    assert_eq!(result.err(), Some(SourceError::BadExcludeGlob));
}

#[test]
fn two_opens_of_one_tree_give_the_same_files_in_the_same_order() {
    let dir = TempDir::new().expect("temp dir");
    for file in ["z.txt", "a/b.txt", "a/a.txt", "B.txt", "m/n/o.txt", "é.txt"] {
        put(dir.path(), file, "x");
    }
    let first = names(&open(dir.path(), true, &[]));
    let second = names(&open(dir.path(), true, &[]));
    assert_eq!(first, second);
    let mut sorted = first.clone();
    sorted.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    assert_eq!(first, sorted);
    assert!(first.iter().all(|path| !path.contains('\\')));
}

#[test]
fn hidden_files_and_gitignored_files_are_offered() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), ".env", "SECRET=1");
    put(dir.path(), ".gitignore", "ignored.txt\n");
    put(dir.path(), "ignored.txt", "x");
    let source = open(dir.path(), true, &[]);
    assert_eq!(names(&source), [".env", ".gitignore", "ignored.txt"]);
}

fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    let source = open(root, false, &[]);
    source
        .files()
        .iter()
        .map(|file| (file.path.clone(), source.read(file).unwrap_or_default()))
        .collect()
}

#[test]
fn opening_and_reading_changes_nothing_on_disk() {
    let dir = tree_with_default_folders();
    let before = snapshot(dir.path());
    let source = open(dir.path(), true, &[]);
    for file in source.files() {
        let _ = source.read(file);
    }
    assert_eq!(snapshot(dir.path()), before);
}

fn open_error(path: &Path) -> SourceError {
    let excludes = ExcludeSet::new(true, &[], None).expect("valid");
    DirectorySource::open(path, WalkLimits::default(), &excludes).expect_err("open must fail")
}

#[test]
fn a_missing_root_is_not_found() {
    let dir = TempDir::new().expect("temp dir");
    let error = open_error(&dir.path().join("missing"));
    assert_eq!(error, SourceError::NotFound);
    assert_eq!(error.to_string(), "not found");
}

#[test]
fn a_file_as_root_is_not_a_directory() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a.txt", "x");
    let error = open_error(&dir.path().join("a.txt"));
    assert_eq!(error, SourceError::NotADirectory);
    assert_eq!(error.to_string(), "is not a directory");
}

fn open_with_out(root: &Path, out: &Path) -> DirectorySource {
    let excludes = ExcludeSet::new(true, &[], Some(out)).expect("valid");
    DirectorySource::open(root, WalkLimits::default(), &excludes).expect("open")
}

#[test]
fn out_directory_inside_the_root_is_not_offered_when_it_exists() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a.txt", "x");
    put(dir.path(), "report/torvon.cbom.json", "{}");
    let source = open_with_out(dir.path(), &dir.path().join("report"));
    assert_eq!(names(&source), ["a.txt"]);
}

#[test]
fn out_directory_inside_the_root_is_not_offered_when_it_does_not_exist_yet() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a.txt", "x");
    let source = open_with_out(dir.path(), &dir.path().join("not/yet/made"));
    assert_eq!(names(&source), ["a.txt"]);
}

#[test]
fn out_directory_outside_the_root_adds_no_exclusion() {
    let dir = TempDir::new().expect("temp dir");
    let elsewhere = TempDir::new().expect("temp dir");
    put(dir.path(), "a.txt", "x");
    put(dir.path(), "report/b.txt", "x");
    let source = open_with_out(dir.path(), &elsewhere.path().join("report"));
    assert_eq!(names(&source), ["a.txt", "report/b.txt"]);
}

#[test]
fn a_folder_with_the_same_name_elsewhere_in_the_tree_is_still_offered() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "report/out.txt", "x");
    put(dir.path(), "src/report/keep.txt", "x");
    let source = open_with_out(dir.path(), &dir.path().join("report"));
    assert_eq!(names(&source), ["src/report/keep.txt"]);
}

#[test]
fn scanning_twice_with_the_output_inside_the_root_gives_the_same_files() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a.txt", "x");
    let out = dir.path().join("report");
    let first = names(&open_with_out(dir.path(), &out));
    put(dir.path(), "report/torvon.cbom.json", "{}");
    put(dir.path(), "report/torvon-report.txt", "text");
    let second = names(&open_with_out(dir.path(), &out));
    assert_eq!(first, second);
}
