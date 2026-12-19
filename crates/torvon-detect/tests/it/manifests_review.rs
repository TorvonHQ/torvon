//! Hostile and misleading Maven and Gradle files: bounded time, nothing guessed.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::fmt::Write;
use std::fs;
use std::time::Duration;

use support::scan;
use torvon_cbom::{IncompleteReason, Relation};
use torvon_detect::{Detector, Limits, ScanOptions, ScanOutcome, TreeSitterDetector};
use torvon_rules::builtin_rules;
use torvon_vfs::{DirectorySource, ExcludeSet, WalkLimits};

fn scan_file(name: &str, text: &str) -> ScanOutcome {
    let tree = tempfile::tempdir().expect("temporary folder");
    fs::write(tree.path().join(name), text).expect("file written");
    scan(tree.path())
}

fn packages(outcome: &ScanOutcome) -> Vec<&str> {
    let found = outcome.content.libraries.iter();
    found.map(|library| library.package.as_str()).collect()
}

#[test]
fn a_catalog_or_script_out_of_time_is_named_even_with_nothing_found() {
    let rules = builtin_rules().expect("rules load");
    let detector = TreeSitterDetector::new(&rules).expect("rules compile");
    let options = ScanOptions {
        limits: Limits {
            time: Duration::ZERO,
            ..Limits::default()
        },
        ..ScanOptions::default()
    };
    for name in ["libs.versions.toml", "build.gradle"] {
        let tree = tempfile::tempdir().expect("temporary folder");
        fs::write(tree.path().join(name), "").expect("file written");
        let excludes = ExcludeSet::new(true, &[], None).expect("valid globs");
        let source = DirectorySource::open(tree.path(), WalkLimits::default(), &excludes)
            .expect("source opens");
        let outcome = detector.scan(&source, &options).expect("scan runs");
        let named: Vec<_> = outcome
            .summary
            .incomplete
            .iter()
            .map(|e| e.reason)
            .collect();
        assert_eq!(named, [IncompleteReason::TimeLimit], "{name}");
    }
}

#[test]
fn a_huge_catalog_with_one_long_shared_version_is_read_in_linear_time() {
    let mut text = format!(
        "[versions]\nv = \"{}1\"\n[libraries]\n",
        " ".repeat(500_000)
    );
    for n in 0..30_000 {
        let _ = writeln!(text, "k{n} = {{ module = \"a:b\", version.ref = \"v\" }}");
    }
    text.push_str("z = \"org.jasypt:jasypt:1.0\"\n");
    let tree = tempfile::tempdir().expect("temporary folder");
    fs::write(tree.path().join("libs.versions.toml"), &text).expect("file written");
    // The clock covers the read, not the building of the detector over the whole catalogue.
    let detector = support::detector();
    let source = support::open(tree.path(), WalkLimits::default());
    let started = std::time::Instant::now();
    let outcome = detector
        .scan(&source, &ScanOptions::default())
        .expect("the scan runs");
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_eq!(packages(&outcome), ["org.jasypt:jasypt"]);
    assert_eq!(outcome.content.libraries[0].location.line, Some(30_004));
}

#[test]
fn a_pom_property_comes_only_from_the_project_properties() {
    let outcome = scan_file(
        "pom.xml",
        "<project><profiles><profile><properties><v>9.9</v></properties></profile></profiles>\
         <dependencies><dependency><groupId>org.jasypt</groupId><artifactId>jasypt</artifactId>\
         <version>${v}</version></dependency></dependencies></project>",
    );
    assert_eq!(outcome.content.libraries[0].version_spec, None);
}

#[test]
fn a_managed_dependency_is_not_called_direct() {
    let outcome = scan_file(
        "pom.xml",
        "<project><dependencyManagement><dependencies><dependency><groupId>org.jasypt</groupId>\
         <artifactId>jasypt</artifactId><version>1.0</version></dependency></dependencies>\
         </dependencyManagement></project>",
    );
    assert_eq!(outcome.content.libraries[0].relation, Relation::Unknown);
}

#[test]
fn gradle_reasons_and_replaced_modules_are_not_declarations() {
    let outcome = scan_file(
        "build.gradle",
        "dependencies {\n because(\"org.jasypt:jasypt: old\")\n \
         modules { module(\"com.auth0:java-jwt\") { replacedBy(\"a:b\") } }\n \
         because 'org.apache.santuario:xmlsec'\n}\n",
    );
    assert!(packages(&outcome).is_empty(), "{:?}", packages(&outcome));
}

#[test]
fn a_slashy_string_cannot_silently_hide_a_declaration() {
    let outcome = scan_file(
        "build.gradle",
        concat!(
            r"def a = ~/x\/*/",
            "\ndependencies { implementation 'org.jasypt:jasypt:1.0' }\n/* end */\n"
        ),
    );
    assert!(outcome.summary.gate(None, true));
}
