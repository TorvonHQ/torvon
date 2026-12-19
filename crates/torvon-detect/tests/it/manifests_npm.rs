//! Known libraries in `package.json`, `package-lock.json` and `npm-shrinkwrap.json`: the four
//! dependency objects of a manifest, the `packages` map of a lockfile, never a file under
//! `node_modules`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use std::fs;
use std::path::Path;

use support::{detector, open_without_default_excludes, scan};
use torvon_cbom::{Context, LibraryFinding, PackageType, Relation};
use torvon_detect::{Detector, ScanOptions, ScanOutcome};

fn scan_files(files: &[(&str, &str)]) -> ScanOutcome {
    let tree = tempfile::tempdir().expect("temporary folder");
    write(tree.path(), files);
    scan(tree.path())
}

fn write(root: &Path, files: &[(&str, &str)]) {
    for (name, text) in files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, text).expect("file written");
    }
}

type Facts<'a> = (
    &'a str,
    Option<&'a str>,
    Option<&'a str>,
    Relation,
    Option<u32>,
);

fn facts(found: &LibraryFinding) -> Facts<'_> {
    (
        found.package.as_str(),
        found.version_spec.as_deref(),
        found.resolved_version.as_deref(),
        found.relation,
        found.location.line,
    )
}

#[test]
fn the_four_dependency_objects_are_read_as_direct_with_their_line() {
    let outcome = scan_files(&[(
        "package.json",
        "{\n  \"name\": \"app\",\n  \"dependencies\": {\n    \"jose\": \"^5.2.0\",\n    \"express\": \"^4.0.0\"\n  },\n\
         \"devDependencies\": { \"node-forge\": \"~1.3.1\" },\n\
         \"optionalDependencies\": { \"elliptic\": \"6.5.4\" },\n\
         \"peerDependencies\": { \"@noble/curves\": \">=1.4.0 <2\" },\n\
         \"scripts\": { \"jsonwebtoken\": \"9.0.0\" }\n}\n",
    )]);
    let found: Vec<_> = outcome.content.libraries.iter().map(facts).collect();
    assert_eq!(found.len(), 4, "{found:?}");
    for wanted in [
        ("jose", Some("^5.2.0"), None, Relation::Direct, Some(4)),
        (
            "node-forge",
            Some("~1.3.1"),
            None,
            Relation::Direct,
            Some(7),
        ),
        ("elliptic", Some("6.5.4"), None, Relation::Direct, Some(8)),
        (
            "@noble/curves",
            Some(">=1.4.0 <2"),
            None,
            Relation::Direct,
            Some(9),
        ),
    ] {
        assert!(found.contains(&wanted), "{wanted:?} in {found:?}");
    }
    assert!(outcome.content.libraries.iter().all(
        |found| found.package_type == PackageType::Npm && found.location.file == "package.json"
    ));
}

#[test]
fn a_spec_that_is_not_a_version_range_keeps_the_package_without_a_version() {
    let outcome = scan_files(&[(
        "package.json",
        "{ \"dependencies\": {\n\"jose\": \"npm:other@5\",\n\"node-forge\": \"git+https://h/x.git\",\n\
         \"elliptic\": \"file:../elliptic\",\n\"tweetnacl\": \"workspace:*\",\n\"node-rsa\": \"latest\",\n\"ssh2\": \"1.x\"\n} }\n",
    )]);
    let mut found: Vec<_> = outcome
        .content
        .libraries
        .iter()
        .map(|f| (f.package.as_str(), f.version_spec.as_deref()))
        .collect();
    found.sort_unstable();
    assert_eq!(
        found,
        [
            ("elliptic", None),
            ("node-forge", None),
            ("node-rsa", None),
            ("ssh2", Some("1.x")),
            ("tweetnacl", None),
        ]
    );
}

#[test]
fn sixteen_listed_packages_give_sixteen_entries() {
    let listed = [
        "jsonwebtoken",
        "jose",
        "node-jose",
        "fast-jwt",
        "express-jwt",
        "passport-jwt",
        "jwks-rsa",
        "@nestjs/jwt",
        "node-forge",
        "elliptic",
        "@noble/curves",
        "@noble/post-quantum",
        "tweetnacl",
        "node-rsa",
        "openpgp",
        "selfsigned",
    ];
    let unlisted = ["express", "react", "lodash", "@nestjs/core", "jose-extra"];
    let entries: Vec<String> = listed
        .iter()
        .chain(unlisted.iter())
        .map(|name| format!("    \"{name}\": \"^1.0.0\""))
        .collect();
    let manifest = format!(
        "{{\n  \"dependencies\": {{\n{}\n  }}\n}}\n",
        entries.join(",\n")
    );
    let outcome = scan_files(&[("package.json", &manifest)]);
    let mut found: Vec<&str> = outcome
        .content
        .libraries
        .iter()
        .map(|f| f.package.as_str())
        .collect();
    found.sort_unstable();
    let mut wanted = listed.to_vec();
    wanted.sort_unstable();
    assert_eq!(found, wanted);
}

const LOCK_V3: &str = "{\n  \"name\": \"app\",\n  \"lockfileVersion\": 3,\n  \"packages\": {\n\
    \"\": {\n      \"name\": \"app\",\n      \"dependencies\": { \"jose\": \"^5.0.0\" },\n      \"devDependencies\": { \"node-forge\": \"^1.3.0\" }\n    },\n\
    \"node_modules/jose\": { \"version\": \"5.2.0\" },\n\
    \"node_modules/node-forge\": { \"version\": \"1.3.1\", \"dev\": true },\n\
    \"node_modules/express/node_modules/elliptic\": { \"version\": \"6.5.4\" },\n\
    \"node_modules/@noble/curves\": { \"version\": \"1.4.0\" },\n\
    \"node_modules/tweetnacl\": { \"version\": \"https://h/x\" },\n\
    \"node_modules/openpgp\": { \"resolved\": \"packages/openpgp\", \"link\": true },\n\
    \"packages/jsrsasign\": { \"version\": \"11.0.0\" }\n  }\n}\n";

#[test]
fn a_lockfile_gives_the_resolved_version_and_the_relation_from_the_root_entry() {
    for name in ["package-lock.json", "npm-shrinkwrap.json"] {
        let outcome = scan_files(&[(name, LOCK_V3)]);
        let found: Vec<_> = outcome.content.libraries.iter().map(facts).collect();
        assert_eq!(found.len(), 5, "{name}: {found:?}");
        for wanted in [
            ("jose", None, Some("5.2.0"), Relation::Direct, Some(10)),
            (
                "node-forge",
                None,
                Some("1.3.1"),
                Relation::Direct,
                Some(11),
            ),
            (
                "elliptic",
                None,
                Some("6.5.4"),
                Relation::Transitive,
                Some(12),
            ),
            (
                "@noble/curves",
                None,
                Some("1.4.0"),
                Relation::Transitive,
                Some(13),
            ),
            ("tweetnacl", None, None, Relation::Transitive, Some(14)),
        ] {
            assert!(found.contains(&wanted), "{name}: {wanted:?} in {found:?}");
        }
    }
}

#[test]
fn a_lockfile_v2_reads_its_packages_map_and_a_v1_gives_nothing() {
    let v2 = LOCK_V3
        .replace("\"lockfileVersion\": 3", "\"lockfileVersion\": 2")
        .replace(
            "\n  }\n}\n",
            "\n  },\n  \"dependencies\": { \"jsonwebtoken\": { \"version\": \"9.0.0\" } }\n}\n",
        );
    let outcome = scan_files(&[("package-lock.json", &v2)]);
    assert_eq!(outcome.content.libraries.len(), 5);
    let v1 =
        "{ \"lockfileVersion\": 1, \"dependencies\": { \"jose\": { \"version\": \"4.0.0\" } } }\n";
    let outcome = scan_files(&[("package-lock.json", v1)]);
    assert!(outcome.content.libraries.is_empty());
    assert!(outcome.summary.incomplete.is_empty());
    assert_eq!(outcome.summary.manifest_files, 1);
}

#[test]
fn a_manifest_under_node_modules_is_never_read() {
    let tree = tempfile::tempdir().expect("temporary folder");
    write(
        tree.path(),
        &[
            (
                "node_modules/jose/package.json",
                "{ \"dependencies\": { \"node-forge\": \"1.0.0\" } }",
            ),
            ("a/node_modules/b/package-lock.json", LOCK_V3),
        ],
    );
    let source = open_without_default_excludes(tree.path());
    let outcome = detector()
        .scan(&source, &ScanOptions::default())
        .expect("the scan runs");
    assert!(outcome.content.libraries.is_empty());
    assert_eq!(outcome.summary.manifest_files, 0);
}

#[test]
fn an_oversized_manifest_under_node_modules_is_not_named_as_unread() {
    let tree = tempfile::tempdir().expect("temporary folder");
    let big = format!("{{\"pad\":\"{}\"}}", "x".repeat(3 * 1024 * 1024));
    write(
        tree.path(),
        &[
            ("node_modules/x/package.json", &big),
            ("package.json", &big),
        ],
    );
    let source = open_without_default_excludes(tree.path());
    let outcome = detector()
        .scan(&source, &ScanOptions::default())
        .expect("the scan runs");
    let named: Vec<&str> = outcome
        .summary
        .incomplete
        .iter()
        .map(|entry| entry.file.as_str())
        .collect();
    assert_eq!(named, ["package.json"]);
}

#[test]
fn every_entry_takes_the_context_of_its_manifest() {
    let outcome = scan_files(&[
        (
            "package.json",
            "{ \"devDependencies\": { \"jose\": \"^5.0.0\" } }",
        ),
        (
            "test/fixtures/package.json",
            "{ \"dependencies\": { \"node-forge\": \"^1.0.0\" } }",
        ),
    ]);
    let contexts: Vec<_> = outcome
        .content
        .libraries
        .iter()
        .map(|f| (f.package.as_str(), f.context))
        .collect();
    assert!(contexts.contains(&("jose", Context::Main)), "{contexts:?}");
    assert!(
        contexts.contains(&("node-forge", Context::Test)),
        "{contexts:?}"
    );
}

#[test]
fn an_alias_declares_the_package_it_names() {
    let outcome = scan_files(&[
        (
            "package.json",
            "{ \"dependencies\": {\n\"jwt4\": \"npm:jsonwebtoken@^9.0.0\",\n\"curves\": \"npm:@noble/curves@1.4.0\",\n\"jose\": \"npm:not-jose@1\"\n} }\n",
        ),
        (
            "lock/package-lock.json",
            "{ \"lockfileVersion\": 3, \"packages\": {\n\"\": { \"dependencies\": { \"jwt4\": \"npm:jsonwebtoken@9\" } },\n\
             \"node_modules/jwt4\": { \"name\": \"jsonwebtoken\", \"version\": \"9.0.2\" },\n\
             \"node_modules/jose\": { \"name\": \"not-jose\", \"version\": \"1.0.0\" }\n} }\n",
        ),
    ]);
    let mut found: Vec<_> = outcome
        .content
        .libraries
        .iter()
        .map(|f| {
            (
                f.package.as_str(),
                f.version_spec.as_deref(),
                f.resolved_version.as_deref(),
                f.relation,
            )
        })
        .collect();
    found.sort_unstable_by_key(|entry| (entry.0, entry.1, entry.2));
    assert_eq!(
        found,
        [
            ("@noble/curves", Some("1.4.0"), None, Relation::Direct),
            ("jsonwebtoken", None, Some("9.0.2"), Relation::Direct),
            ("jsonwebtoken", Some("^9.0.0"), None, Relation::Direct),
        ]
    );
}

#[test]
fn a_workspace_dependency_is_direct_and_an_extraneous_package_is_left_out() {
    let lock = "{ \"lockfileVersion\": 3, \"packages\": {\n\
        \"\": { \"workspaces\": [\"packages/app\"] },\n\
        \"packages/app\": { \"dependencies\": { \"jose\": \"^5.0.0\", \"elliptic\": \"^6.0.0\" } },\n\
        \"node_modules/jose\": { \"version\": \"5.2.0\" },\n\
        \"packages/app/node_modules/elliptic\": { \"version\": \"6.5.4\" },\n\
        \"node_modules/jose/node_modules/elliptic\": { \"version\": \"6.5.5\" },\n\
        \"node_modules/node-forge\": { \"version\": \"1.3.1\", \"extraneous\": true }\n} }\n";
    let outcome = scan_files(&[("package-lock.json", lock)]);
    let mut found: Vec<_> = outcome
        .content
        .libraries
        .iter()
        .map(|f| {
            (
                f.package.as_str(),
                f.resolved_version.as_deref(),
                f.relation,
            )
        })
        .collect();
    found.sort_unstable_by_key(|entry| (entry.0, entry.1));
    assert_eq!(
        found,
        [
            ("elliptic", Some("6.5.4"), Relation::Direct),
            ("elliptic", Some("6.5.5"), Relation::Transitive),
            ("jose", Some("5.2.0"), Relation::Direct),
        ]
    );
}

#[test]
fn a_repeated_key_takes_its_last_value_as_npm_does() {
    let lock = "{ \"lockfileVersion\": 3, \"packages\": {}, \"packages\": {\n\
        \"node_modules/jose\": { \"link\": true, \"link\": false, \"version\": \"5.2.0\" }\n} }\n";
    let outcome = scan_files(&[("package-lock.json", lock)]);
    let found: Vec<_> = outcome
        .content
        .libraries
        .iter()
        .map(|f| f.package.as_str())
        .collect();
    assert_eq!(found, ["jose"]);
}
