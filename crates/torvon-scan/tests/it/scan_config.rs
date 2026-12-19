//! Scanning configuration files from the command line: the `config N` part of the stderr line
//! and the zero-file warning.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use std::fs;
use std::path::Path;

use tempfile::TempDir;
use torvon_command::torvon;

fn run(path: &Path) -> (Option<i32>, String, String) {
    let output = torvon()
        .args(["scan", "repo", path.to_str().expect("UTF-8 path")])
        .output()
        .expect("run torvon");
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("UTF-8"),
        String::from_utf8(output.stderr).expect("UTF-8"),
    )
}

#[test]
fn a_tree_with_only_web_config_says_config_1_and_does_not_warn() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(
        dir.path().join("web.config"),
        "<configuration><system.web><machineKey validation=\"SHA1\" /></system.web></configuration>\n",
    )
    .expect("write");
    let (code, _, stderr) = run(dir.path());
    assert_eq!(code, Some(0));
    assert!(stderr.starts_with("scanned 0 files (config 1)"), "{stderr}");
    assert!(!stderr.contains("warning: 0 files analyzed"), "{stderr}");
}

#[test]
fn an_empty_tree_still_warns() {
    let dir = TempDir::new().expect("temp dir");
    let (code, _, stderr) = run(dir.path());
    assert_eq!(code, Some(0));
    assert!(stderr.starts_with("warning: 0 files analyzed"), "{stderr}");
}

#[test]
fn a_tree_of_decoys_only_still_warns_and_shows_no_config_part() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(dir.path().join("package.json"), "{}\n").expect("write");
    fs::write(dir.path().join("nuget.config"), "<configuration/>\n").expect("write");
    let (_, _, stderr) = run(dir.path());
    assert!(stderr.starts_with("warning: 0 files analyzed"), "{stderr}");
    assert!(!stderr.contains("config "), "{stderr}");
}

#[test]
fn the_configuration_tree_shows_both_configuration_counts() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/trees/dotnet-config");
    let (code, stdout, stderr) = run(&path);
    assert_eq!(code, Some(0), "no --fail-on, no gate");
    assert!(
        stderr.contains("scanned 1 files (config 5, manifests 1, 1 config with parse errors)"),
        "{stderr}"
    );
    assert!(!stdout.contains("TreeMarkerPass"), "no secret in the CBOM");
    assert!(!stderr.contains("TreeMarkerPass"), "no secret on stderr");
}
