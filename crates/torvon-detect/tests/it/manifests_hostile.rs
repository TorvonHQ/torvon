//! Hostile manifests of every format end without a panic, and a marker planted in a registry
//! address, credential or version never reaches the CBOM.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::fs;

use support::{scan, stamp};
use torvon_cbom::{to_cbom_json, IncompleteReason};

const NAMES: [&str; 11] = [
    "package.json",
    "package-lock.json",
    "npm-shrinkwrap.json",
    "App.csproj",
    "packages.config",
    "Directory.Packages.props",
    "packages.lock.json",
    "pom.xml",
    "libs.versions.toml",
    "build.gradle",
    "build.gradle.kts",
];

#[test]
fn garbage_of_every_shape_ends_without_a_panic_in_every_format() {
    let shapes: [Vec<u8>; 8] = [
        Vec::new(),
        vec![0xFF, 0xFE, 0x41],
        "<a>".repeat(20_000).into_bytes(),
        "{".repeat(20_000).into_bytes(),
        "dependencies {".repeat(20_000).into_bytes(),
        "x = [".repeat(20_000).into_bytes(),
        "'".repeat(20_001).into_bytes(),
        [r"\/*", "\u{1F512}\"\"\""]
            .concat()
            .repeat(2_000)
            .into_bytes(),
    ];
    let tree = tempfile::tempdir().expect("temporary folder");
    for (number, shape) in shapes.iter().enumerate() {
        for name in NAMES {
            let folder = tree.path().join(number.to_string());
            fs::create_dir_all(&folder).expect("folder");
            fs::write(folder.join(name), shape).expect("file written");
        }
    }
    let outcome = scan(tree.path());
    assert!(outcome.content.libraries.is_empty());
    // Every file was taken as a manifest, or named as binary.
    let binary = outcome.summary.incomplete.iter();
    let binary = binary
        .filter(|entry| entry.reason == IncompleteReason::Binary)
        .count();
    let read = outcome.summary.manifest_files as usize;
    assert_eq!(read + binary, shapes.len() * NAMES.len());
    assert!(outcome.summary.gate(None, true));
}

#[test]
fn no_planted_marker_reaches_the_cbom() {
    let files = [
        (
            "pom.xml",
            "<project><repositories><repository><url>https://u:TORVONMARKER@h</url></repository></repositories>\
             <dependencies><dependency><groupId>org.jasypt</groupId><artifactId>jasypt</artifactId>\
             <version>https://TORVONMARKER</version></dependency></dependencies></project>",
        ),
        (
            "libs.versions.toml",
            "[versions]\nv = \"TORVONMARKER\"\n[libraries]\n\
             a = { module = \"com.auth0:java-jwt\", version.ref = \"v\" }\n",
        ),
        (
            "build.gradle",
            "repositories { maven { url 'https://u:TORVONMARKER@h' } }\n\
             dependencies { implementation 'org.apache.santuario:xmlsec:1.0-TORVONMARKER' }\n",
        ),
        (
            "build.gradle.kts",
            "dependencies { implementation(\"org.jasypt:jasypt:TORVONMARKER\") }
",
        ),
        (
            "packages.config",
            "<packages><package id=\"JWT\" version=\"TORVONMARKER\" /></packages>",
        ),
    ];
    let tree = tempfile::tempdir().expect("temporary folder");
    for (name, text) in files {
        fs::write(tree.path().join(name), text).expect("file written");
    }
    let outcome = scan(tree.path());
    assert_eq!(outcome.content.libraries.len(), 5);
    let cbom = to_cbom_json(&outcome.content, &stamp()).expect("serialize");
    assert!(!cbom.contains("TORVONMARKER"), "{cbom}");
}

#[test]
fn truncated_and_deeply_closed_manifests_are_named() {
    let deep_xml = format!("{}{}", "<a>".repeat(5_000), "</a>".repeat(5_000));
    let deep_json = format!("{}1{}", "{\"a\":".repeat(5_000), "}".repeat(5_000));
    let files = [
        (
            "a/pom.xml",
            "<project><dependencies><dependency><groupId>".to_string(),
        ),
        (
            "b/packages.lock.json",
            "{\"dependencies\":{\"net8.0\":{\"JWT\":".to_string(),
        ),
        (
            "c/build.gradle",
            "dependencies { implementation group: \"a\", name:".to_string(),
        ),
        (
            "d/libs.versions.toml",
            "[libraries]\na = { module = ".to_string(),
        ),
        ("e/App.csproj", deep_xml),
        ("f/packages.lock.json", deep_json),
    ];
    let tree = tempfile::tempdir().expect("temporary folder");
    for (name, text) in &files {
        let path = tree.path().join(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, text).expect("file written");
    }
    let outcome = scan(tree.path());
    assert!(outcome.content.libraries.is_empty());
    assert_eq!(outcome.summary.manifest_files, 6);
    let named: Vec<&str> = outcome
        .summary
        .incomplete
        .iter()
        .map(|entry| entry.file.as_str())
        .collect();
    for unfinished in [
        "a/pom.xml",
        "b/packages.lock.json",
        "c/build.gradle",
        "d/libs.versions.toml",
    ] {
        assert!(named.contains(&unfinished), "{unfinished}: {named:?}");
    }
}

#[test]
fn deep_wide_and_oversized_npm_manifests_stay_within_the_limits() {
    let deep = format!(
        "{{\"dependencies\":{}1{}}}",
        "{\"jose\":".repeat(5_000),
        "}".repeat(5_000)
    );
    let wide_entries: Vec<String> = (0..60_000)
        .map(|n| format!("\"node_modules/p{n}/node_modules/jose\":{{\"version\":\"1.0.{n}\"}}"))
        .collect();
    let wide = format!(
        "{{\"lockfileVersion\":3,\"packages\":{{{}}}}}",
        wide_entries.join(",")
    );
    let oversized = format!(
        "{{\"dependencies\":{{\"jose\":\"1.0.0\",\"pad\":\"{}\"}}}}",
        "x".repeat(3 * 1024 * 1024)
    );
    let files = [
        ("a/package.json", deep),
        ("b/package-lock.json", wide),
        ("c/package.json", oversized),
        (
            "d/package-lock.json",
            "{\"lockfileVersion\":3,\"packages\":{\"node_modules/jose\":".to_string(),
        ),
    ];
    let tree = tempfile::tempdir().expect("temporary folder");
    for (name, text) in &files {
        let path = tree.path().join(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, text).expect("file written");
    }
    let outcome = scan(tree.path());
    assert!(outcome.content.libraries.len() <= 10_000);
    let named: Vec<(&str, IncompleteReason)> = outcome
        .summary
        .incomplete
        .iter()
        .map(|entry| (entry.file.as_str(), entry.reason))
        .collect();
    assert!(
        named.contains(&("c/package.json", IncompleteReason::TooLarge)),
        "{named:?}"
    );
    assert!(
        named.iter().any(|(file, _)| *file == "d/package-lock.json"),
        "{named:?}"
    );
}

#[test]
fn no_planted_npm_marker_reaches_the_cbom() {
    let tree = tempfile::tempdir().expect("temporary folder");
    fs::write(
        tree.path().join("package.json"),
        "{\"dependencies\":{\"jose\":\"https://u:TORVONMARKER@h/x.tgz\",\"node-forge\":\"1.0.0-TORVONMARKER\"},\
         \"TORVONMARKER\":{\"elliptic\":\"1.0.0\"}}",
    )
    .expect("file written");
    fs::write(
        tree.path().join("package-lock.json"),
        "{\"lockfileVersion\":3,\"packages\":{\"node_modules/jose\":{\"version\":\"TORVONMARKER\",\
         \"resolved\":\"https://u:TORVONMARKER@h\"},\"node_modules/TORVONMARKER\":{\"version\":\"1.0.0\"}}}",
    )
    .expect("file written");
    let outcome = scan(tree.path());
    assert_eq!(outcome.content.libraries.len(), 3);
    let cbom = to_cbom_json(&outcome.content, &stamp()).expect("serialize");
    assert!(!cbom.contains("TORVONMARKER"), "{cbom}");
}
