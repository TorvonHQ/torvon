//! The scan never changes the tree it reads.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::fs;
use std::path::Path;
use std::time::SystemTime;

use support::{detector, open, tree};
use tempfile::TempDir;
use torvon_detect::{Detector, ScanOptions};
use torvon_vfs::WalkLimits;

/// Every path under `root` with its size and modification time, sorted.
fn listing(root: &Path) -> Vec<(String, u64, Option<SystemTime>)> {
    let mut entries = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).expect("read dir") {
            let path = entry.expect("entry").path();
            let metadata = fs::metadata(&path).expect("metadata");
            let relative = path
                .strip_prefix(root)
                .expect("inside")
                .display()
                .to_string();
            entries.push((relative, metadata.len(), metadata.modified().ok()));
            if metadata.is_dir() {
                pending.push(path);
            }
        }
    }
    entries.sort();
    entries
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("make dir");
    for entry in fs::read_dir(from).expect("read dir") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copy");
        }
    }
}

#[test]
fn scanning_leaves_every_path_size_and_time_unchanged() {
    let copy_root = TempDir::new().expect("temp dir");
    copy(&tree("java-mixed"), copy_root.path());
    let before = listing(copy_root.path());
    let source = open(copy_root.path(), WalkLimits::default());
    let outcome = detector()
        .scan(&source, &ScanOptions::default())
        .expect("the scan runs");
    assert!(outcome.summary.findings_total() > 0);
    assert_eq!(listing(copy_root.path()), before);
}

#[test]
fn scanning_a_configuration_tree_leaves_every_path_size_and_time_unchanged() {
    let copy_root = TempDir::new().expect("temp dir");
    copy(&tree("dotnet-config"), copy_root.path());
    let before = listing(copy_root.path());
    let source = open(copy_root.path(), WalkLimits::default());
    let outcome = detector()
        .scan(&source, &ScanOptions::default())
        .expect("the scan runs");
    assert!(outcome.summary.config_files > 0);
    assert_eq!(listing(copy_root.path()), before);
}
