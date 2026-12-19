//! Known libraries in Gradle scripts: literal coordinates inside `dependencies` blocks.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::fs;

use support::scan;
use torvon_cbom::LibraryFinding;
use torvon_detect::ScanOutcome;

fn scan_file(name: &str, text: &str) -> ScanOutcome {
    let tree = tempfile::tempdir().expect("temporary folder");
    fs::write(tree.path().join(name), text).expect("file written");
    scan(tree.path())
}

fn facts(found: &LibraryFinding) -> (&str, Option<&str>, Option<u32>) {
    (
        found.package.as_str(),
        found.version_spec.as_deref(),
        found.location.line,
    )
}

#[test]
fn a_groovy_script_reads_strings_and_named_arguments() {
    let outcome = scan_file(
        "build.gradle",
        "def x = 'org.apache.santuario:xmlsec:1.0'\ndependencies {\n\
         implementation 'org.jasypt:jasypt:1.9.3'\n\
         api group: 'com.auth0', name: 'java-jwt', version: '4.4.0'\n\
         // implementation 'io.jsonwebtoken:jjwt:0.12.0'\n\
         runtimeOnly(\"org.conscrypt:conscrypt-openjdk:$v\") { exclude group: 'a', module: 'b' }\n\
         }\n",
    );
    let found: Vec<_> = outcome.content.libraries.iter().map(facts).collect();
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found.contains(&("org.jasypt:jasypt", Some("1.9.3"), Some(3))));
    assert!(found.contains(&("com.auth0:java-jwt", Some("4.4.0"), Some(4))));
    assert!(found.contains(&("org.conscrypt:conscrypt-openjdk", None, Some(6))));
}

#[test]
fn a_kotlin_script_reads_calls_and_nested_blocks() {
    let outcome = scan_file(
        "build.gradle.kts",
        "buildscript { dependencies { classpath(\"org.jasypt:jasypt:1.9.3@jar\") } }\n\
         dependencies {\n implementation(platform(\"com.google.crypto.tink:tink:1.0.0\"))\n \
         implementation(group = \"com.auth0\", name = \"java-jwt\")\n}\n",
    );
    let found: Vec<_> = outcome.content.libraries.iter().map(facts).collect();
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found.contains(&("org.jasypt:jasypt", Some("1.9.3"), Some(1))));
    assert!(found.contains(&("com.google.crypto.tink:tink", Some("1.0.0"), Some(3))));
    assert!(found.contains(&("com.auth0:java-jwt", None, Some(4))));
}

#[test]
fn an_unfinished_script_is_named_and_no_other_text_is_kept() {
    for text in [
        "dependencies {\n implementation 'org.jasypt:jasypt:1.0'\n",
        "dependencies { '",
    ] {
        assert!(
            scan_file("build.gradle", text).summary.gate(None, true),
            "{text}"
        );
    }
    let marked = scan_file(
        "build.gradle",
        "repositories { maven { url 'https://u:TORVONMARKER@h' } }\n\
         dependencies { implementation 'org.jasypt:jasypt:TORVONMARKER' }\n",
    );
    assert_eq!(marked.content.libraries.len(), 1);
    assert!(!format!("{:?}", marked.content).contains("TORVONMARKER"));
}
