//! Dependency manifests from the command line: the summary line, the empty-scan warning,
//! `--lang`, and libraries in `rules list` and the rule count.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

mod report_support;
mod torvon_command;

use report_support::{scan, text, tree};
use torvon_command::torvon;

fn scan_libraries(extra: &[&str]) -> (Option<i32>, String) {
    let path = tree("dotnet-libraries");
    let mut arguments = vec![text(&path)];
    arguments.extend_from_slice(extra);
    let output = scan(&arguments);
    (
        output.status.code(),
        String::from_utf8(output.stderr).expect("UTF-8"),
    )
}

fn listed(arguments: &[&str]) -> Vec<String> {
    let output = torvon().args(arguments).output().expect("run torvon");
    assert_eq!(output.status.code(), Some(0));
    String::from_utf8(output.stdout)
        .expect("UTF-8")
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn the_summary_counts_manifests_and_still_warns_that_no_source_was_read() {
    let (code, stderr) = scan_libraries(&[]);
    assert_eq!(code, Some(0));
    assert!(stderr.contains("scanned 0 files (manifests 2)"), "{stderr}");
    assert!(stderr.contains("warning: 0 files analyzed"), "{stderr}");
    assert!(stderr.contains("3 findings: "), "{stderr}");
}

#[test]
fn libraries_trip_only_the_info_gate() {
    assert_eq!(scan_libraries(&["--fail-on", "info"]).0, Some(1));
    assert_eq!(scan_libraries(&["--fail-on", "low"]).0, Some(0));
}

#[test]
fn another_language_reads_no_nuget_manifest() {
    let (_, stderr) = scan_libraries(&["--lang", "java"]);
    assert!(!stderr.contains("manifests"), "{stderr}");
    assert!(stderr.contains("0 findings"), "{stderr}");
}

#[test]
fn libraries_are_listed_as_info_under_their_package_type_in_id_order() {
    let all = listed(&["rules", "list"]);
    let line = "library-nuget-bouncycastle\tnuget\t-\tinfo\t-";
    assert!(all.iter().any(|found| found == line), "{line}");
    let mut ids: Vec<&str> = all.iter().filter_map(|l| l.split('\t').next()).collect();
    let printed = ids.clone();
    ids.sort_unstable();
    assert_eq!(ids, printed);
}

#[test]
fn the_language_filter_keeps_the_libraries_of_its_package_manager() {
    let csharp = listed(&["rules", "list", "--lang", "csharp"]);
    assert!(csharp.iter().any(|l| l.starts_with("library-nuget-")));
    let java = listed(&["rules", "list", "--lang", "java"]);
    assert!(!java.iter().any(|l| l.starts_with("library-nuget-")));
}
