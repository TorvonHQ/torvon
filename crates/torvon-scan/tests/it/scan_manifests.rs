//! Dependency manifests from the command line: the summary line, the empty-scan warning,
//! `--lang`, and libraries in `rules list` and the rule count.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::report_support;
use crate::torvon_command;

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

/// A tree with a `package.json` at the root and another in `packages/a/`, plus one source file.
fn npm_tree() -> tempfile::TempDir {
    let dir = tempfile::TempDir::new().expect("temp dir");
    let files = [
        (
            "package.json",
            "{\n  \"dependencies\": { \"jose\": \"^5.2.0\", \"express\": \"^4.0.0\" }\n}\n",
        ),
        (
            "packages/a/package.json",
            "{\n  \"devDependencies\": { \"node-forge\": \"^1.3.1\" }\n}\n",
        ),
        ("src/index.ts", "export const answer = 42;\n"),
    ];
    for (name, content) in files {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        std::fs::write(path, content).expect("file written");
    }
    dir
}

#[test]
fn npm_manifests_give_libraries_in_every_report_with_their_own_path() {
    let tree = npm_tree();
    let (out, output) = report_support::scan_to_dir(tree.path(), "json,cbom,html", &[]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("scanned 1 files (manifests 2)"), "{stderr}");
    assert!(!stderr.contains("not-source"), "{stderr}");
    let report: serde_json::Value =
        serde_json::from_str(&report_support::written(&out, "torvon.findings.json"))
            .expect("the findings are JSON");
    let mut found: Vec<(String, String, String)> = report["libraries"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|entry| {
            let field = |name: &str| entry[name].as_str().unwrap_or_default().to_string();
            (field("package"), field("file"), field("package_type"))
        })
        .collect();
    found.sort();
    let npm =
        |package: &str, file: &str| (package.to_string(), file.to_string(), "npm".to_string());
    assert_eq!(
        found,
        [
            npm("jose", "package.json"),
            npm("node-forge", "packages/a/package.json")
        ]
    );
    let cbom = report_support::written(&out, "torvon.cbom.json");
    assert!(cbom.contains("pkg:npm/jose"), "{cbom}");
    assert_eq!(
        torvon_cbom::validate_cbom(cbom.as_bytes()),
        torvon_cbom::Verdict::Valid
    );
    let html = report_support::written(&out, "torvon-report.html");
    assert!(html.contains("node-forge") && html.contains("packages/a/package.json"));
}
