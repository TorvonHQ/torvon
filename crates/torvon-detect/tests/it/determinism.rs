//! The same tree gives the same CBOM, byte for byte, whatever the number of threads.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use support::{scan_with, stamp, tree};
use torvon_cbom::to_cbom_json;
use torvon_detect::ScanOptions;

fn cbom(name: &str, threads: Option<usize>) -> String {
    let options = ScanOptions {
        threads,
        ..ScanOptions::default()
    };
    let outcome = scan_with(&tree(name), &options);
    to_cbom_json(&outcome.content, &stamp()).expect("serialize")
}

#[test]
fn one_thread_and_many_threads_write_the_same_bytes() {
    for name in [
        "java-mixed",
        "secrets",
        "one-high",
        "clean",
        "ts-mixed",
        "dotnet-mixed",
        "dotnet-libraries",
    ] {
        let single = cbom(name, Some(1));
        let many = cbom(name, Some(8));
        let default = cbom(name, None);
        assert_eq!(single, many, "{name}");
        assert_eq!(single, default, "{name}");
    }
}

#[test]
fn scanning_twice_gives_the_same_bytes() {
    assert_eq!(cbom("java-mixed", Some(4)), cbom("java-mixed", Some(4)));
    assert_eq!(cbom("ts-mixed", Some(4)), cbom("ts-mixed", Some(4)));
    assert_eq!(cbom("dotnet-mixed", Some(4)), cbom("dotnet-mixed", Some(4)));
}

#[test]
fn the_configuration_tree_gives_the_same_bytes_across_threads_and_runs() {
    let single = cbom("dotnet-config", Some(1));
    assert_eq!(single, cbom("dotnet-config", Some(8)));
    assert_eq!(single, cbom("dotnet-config", None));
    assert_eq!(single, cbom("dotnet-config", Some(1)));
}

#[test]
fn maven_and_gradle_manifests_give_the_same_bytes_across_threads() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let files = [
        (
            "pom.xml",
            "<project><dependencies><dependency><groupId>org.jasypt</groupId>\
             <artifactId>jasypt</artifactId></dependency></dependencies></project>",
        ),
        (
            "libs.versions.toml",
            "[libraries]\nb = \"com.auth0:java-jwt:1.0\"\na = \"org.jasypt:jasypt:1.0\"\n",
        ),
        (
            "build.gradle",
            "dependencies { implementation 'org.apache.santuario:xmlsec:1.0' }\n",
        ),
        (
            "build.gradle.kts",
            "dependencies { implementation(\"org.jasypt:jasypt:1.0\") }\n",
        ),
    ];
    for module in 0..4 {
        let path = folder.path().join(module.to_string());
        std::fs::create_dir_all(&path).expect("folder");
        for (name, text) in files {
            std::fs::write(path.join(name), text).expect("file written");
        }
    }
    let written = |threads| {
        let options = ScanOptions {
            threads,
            ..ScanOptions::default()
        };
        let outcome = scan_with(folder.path(), &options);
        assert_eq!(outcome.summary.manifest_files, 16);
        to_cbom_json(&outcome.content, &stamp()).expect("serialize")
    };
    let single = written(Some(1));
    assert_eq!(single, written(Some(8)));
    assert_eq!(single, written(None));
}
