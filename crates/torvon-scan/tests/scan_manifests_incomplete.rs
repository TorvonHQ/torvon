//! What a scan could not read in dependency manifests is named, fails `--strict`, and the
//! reports say what the manifest check does not cover.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

mod report_support;
mod torvon_command;

use std::fs;

use report_support::{scan, scan_to_dir, text, written, ALL_FILES, ALL_FORMATS};
use tempfile::TempDir;

fn tree(files: &[(&str, &[u8])]) -> TempDir {
    let tree = TempDir::new().expect("temporary folder");
    for (name, content) in files {
        fs::write(tree.path().join(name), content).expect("file written");
    }
    tree
}

#[test]
fn a_malformed_and_a_utf16_manifest_are_named_and_fail_strict() {
    let utf16: Vec<u8> = "\u{feff}<packages/>"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let tree = tree(&[("pom.xml", b"<project><"), ("packages.config", &utf16)]);
    let output = scan(&[text(tree.path()), "--strict"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("pom.xml (parse-unfinished)"), "{stderr}");
    assert!(stderr.contains("packages.config (binary)"), "{stderr}");
    assert_eq!(scan(&[text(tree.path())]).status.code(), Some(0));
}

#[test]
fn go_and_python_manifests_are_not_counted_as_read() {
    let tree = tree(&[("go.mod", b"module a\n"), ("requirements.txt", b"x\n")]);
    let output = scan(&[text(tree.path())]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("manifests"), "{stderr}");
    assert!(stderr.contains("not-source 2"), "{stderr}");
}

#[test]
fn the_reports_say_what_the_manifest_check_does_not_cover() {
    let tree = tree(&[(
        "packages.config",
        b"<packages><package id=\"JWT\" version=\"1.0.0\" /></packages>",
    )]);
    let (out, _) = scan_to_dir(tree.path(), "json,html", &[]);
    for name in ["torvon.findings.json", "torvon-report.html"] {
        let report = written(&out, name);
        for statement in [
            "Libraries that are not in the built-in list",
            "Whether the code calls a declared library",
            "Dependency files of Go, Python and other languages",
            "yarn.lock and pnpm-lock.yaml, npm lock files of version 1 and npm lock files over the size limit",
        ] {
            assert!(report.contains(statement), "{name}: {statement}");
        }
    }
    let html = written(&out, "torvon-report.html");
    assert!(html.contains("Dependency manifests were read"), "{html}");
}

#[test]
fn a_planted_marker_reaches_no_output_even_from_a_broken_manifest() {
    let tree = tree(&[
        (
            "pom.xml",
            b"<project><url>https://u:TORVONMARKER@h</url><dependencies><dependency>\
              <groupId>org.jasypt</groupId><artifactId>jasypt</artifactId>\
              <version>TORVONMARKER</version></dependency></dependencies></project>",
        ),
        (
            "build.gradle",
            b"dependencies { implementation 'org.jasypt:jasypt:TORVONMARKER' }\n'TORVONMARKER",
        ),
        ("libs.versions.toml", b"[libraries]\na = \"TORVONMARKER"),
    ]);
    let (out, output) = scan_to_dir(tree.path(), ALL_FORMATS, &["--verbose"]);
    let mut everything = String::from_utf8_lossy(&output.stdout).into_owned();
    everything.push_str(&String::from_utf8_lossy(&output.stderr));
    for name in ALL_FILES {
        everything.push_str(&written(&out, name));
    }
    assert!(everything.contains("org.jasypt:jasypt"), "{everything}");
    assert!(!everything.contains("TORVONMARKER"));
}
