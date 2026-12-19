//! Known libraries in `NuGet` manifests: found by exact identifier, with version, relation and
//! line, and nothing else of the file kept.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use torvon_cbom::{IncompleteReason, LibraryFinding, Relation};
use torvon_detect::{skip_naming, Detector, ScanOptions, ScanOutcome, TreeSitterDetector};
use torvon_rules::{builtin_rules, Language, RuleSet};
use torvon_vfs::{DirectorySource, ExcludeSet, WalkLimits};

fn scan_with(root: &Path, options: &ScanOptions) -> ScanOutcome {
    // Compiling the rules is the slow part of a debug run, so it happens once.
    static DETECTOR: OnceLock<TreeSitterDetector> = OnceLock::new();
    let detector = DETECTOR.get_or_init(|| {
        let rules = builtin_rules().expect("rules load");
        TreeSitterDetector::new(&rules).expect("rules compile")
    });
    let excludes = ExcludeSet::new(true, &[], None).expect("valid globs");
    let source =
        DirectorySource::open_naming(root, WalkLimits::default(), &excludes, skip_naming())
            .expect("source opens");
    detector.scan(&source, options).expect("scan runs")
}

fn scan_files(files: &[(&str, &str)]) -> ScanOutcome {
    let tree = tempfile::tempdir().expect("temporary folder");
    for (name, text) in files {
        let path = tree.path().join(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("folders");
        fs::write(path, text).expect("file written");
    }
    scan_with(tree.path(), &ScanOptions::default())
}

fn facts(found: &LibraryFinding) -> (&str, Option<&str>, Option<&str>, Relation, Option<u32>) {
    (
        found.package.as_str(),
        found.resolved_version.as_deref(),
        found.version_spec.as_deref(),
        found.relation,
        found.location.line,
    )
}

#[test]
fn every_library_example_is_found_and_no_near_name_is() {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus");
    let rules = builtin_rules().expect("rules load");
    assert!(!rules.libraries().is_empty());
    for library in rules.libraries() {
        for example in &library.positive {
            let folder = corpus.join(example);
            let found = scan_with(folder.parent().expect("folder"), &ScanOptions::default());
            let packages: Vec<&str> = found
                .content
                .libraries
                .iter()
                .map(|l| l.package.as_str())
                .collect();
            for package in &library.packages {
                assert!(packages.contains(&package.as_str()), "{example}: {package}");
            }
            assert_eq!(packages.len(), library.packages.len(), "{example}");
        }
        for example in &library.negative {
            let folder = corpus.join(example);
            let found = scan_with(folder.parent().expect("folder"), &ScanOptions::default());
            assert!(found.content.libraries.is_empty(), "{example}");
            assert_eq!(found.summary.manifest_files, 1, "{example}");
        }
    }
}

#[test]
fn a_project_file_gives_the_version_as_written_or_none() {
    let outcome = scan_files(&[(
        "App.csproj",
        "<Project>\n <ItemGroup>\n  <PackageReference Include=\"bouncycastle.cryptography\" Version=\"[2.0, )\" />\n  \
         <PackageReference Include=\"JWT\">\n   <Version>10.0.0</Version>\n  </PackageReference>\n  \
         <PackageReference Include=\"jose-jwt\" Version=\"$(JoseVersion)\" />\n  \
         <!-- <PackageReference Include=\"PgpCore\" Version=\"1.0.0\" /> -->\n </ItemGroup>\n</Project>\n",
    )]);
    let found: Vec<_> = outcome.content.libraries.iter().map(facts).collect();
    let direct = Relation::Direct;
    assert!(found.contains(&(
        "BouncyCastle.Cryptography",
        None,
        Some("[2.0, )"),
        direct,
        Some(3)
    )));
    assert!(found.contains(&("JWT", None, Some("10.0.0"), direct, Some(4))));
    assert!(found.contains(&("jose-jwt", None, None, direct, Some(7))));
    assert_eq!(found.len(), 3);
    assert_eq!(outcome.summary.findings_total(), 3);
    assert_eq!(outcome.summary.manifest_files, 1);
    assert_eq!(outcome.summary.files_analyzed, 0);
}

#[test]
fn pinned_central_and_lock_files_say_what_they_know() {
    let outcome = scan_files(&[
        (
            "a/packages.config",
            "<packages>\n <package id=\"JWT\" version=\"9.0.0\" />\n</packages>\n",
        ),
        (
            "b/Directory.Packages.props",
            "<Project><ItemGroup>\n <PackageVersion Include=\"PgpCore\" Version=\"6.0.0\" />\n \
             <GlobalPackageReference Include=\"jose-jwt\" Version=\"4.0.0\" />\n</ItemGroup></Project>\n",
        ),
        (
            "c/packages.lock.json",
            "{\"version\": 1, \"dependencies\": {\n \"net8.0\": {\n  \
             \"JWT\": {\"type\": \"Direct\", \"requested\": \"[10.0.0, )\", \"resolved\": \"10.0.0\"},\n  \
             \"libsodium\": {\"type\": \"Transitive\", \"resolved\": \"1.0.19\"},\n  \
             \"PgpCore\": {\"type\": \"Project\"}\n },\n \"net6.0\": {\n  \
             \"libsodium\": {\"type\": \"Transitive\", \"resolved\": \"1.0.19\"}\n }\n}}\n",
        ),
    ]);
    let found: Vec<_> = outcome.content.libraries.iter().map(facts).collect();
    assert!(found.contains(&("JWT", Some("9.0.0"), None, Relation::Unknown, Some(2))));
    assert!(found.contains(&("PgpCore", None, Some("6.0.0"), Relation::Unknown, Some(2))));
    assert!(found.contains(&("jose-jwt", None, Some("4.0.0"), Relation::Direct, Some(3))));
    assert!(found.contains(&(
        "JWT",
        Some("10.0.0"),
        Some("[10.0.0, )"),
        Relation::Direct,
        Some(3)
    )));
    assert!(found.contains(&(
        "libsodium",
        Some("1.0.19"),
        None,
        Relation::Transitive,
        Some(4)
    )));
    assert_eq!(found.len(), 5);
}

#[test]
fn no_address_credential_or_other_package_of_a_manifest_is_kept() {
    let outcome = scan_files(&[
        (
            "App.csproj",
            "<Project><PropertyGroup><RestoreSources>https://u:TORVONMARKER1@feed</RestoreSources></PropertyGroup>\n\
             <ItemGroup><PackageReference Include=\"JWT\" Version=\"TORVONMARKER2\" />\
             <PackageReference Include=\"Internal.TORVONMARKER3\" Version=\"1.0.0\" /></ItemGroup></Project>\n",
        ),
        (
            "packages.lock.json",
            "{\"dependencies\": {\"net8.0\": {\"JWT\": {\"type\": \"Direct\", \"resolved\": \"TORVONMARKER4\", \
             \"requested\": \"https://TORVONMARKER5\", \"contentHash\": \"TORVONMARKER6\"}}}}",
        ),
    ]);
    assert_eq!(outcome.content.libraries.len(), 2);
    assert!(!format!("{:?}", outcome.content).contains("TORVONMARKER"));
}

#[test]
fn broken_or_deeply_nested_manifests_are_named_and_fail_strict() {
    let deep = "<a>".repeat(2_000);
    let outcome = scan_files(&[
        (
            "a/App.csproj",
            "<Project><ItemGroup><PackageReference Include=\"JWT\"",
        ),
        ("b/packages.lock.json", "{\"dependencies\": {"),
        ("c/App.csproj", &deep),
    ]);
    let named: Vec<(&str, IncompleteReason)> = outcome
        .summary
        .incomplete
        .iter()
        .map(|entry| (entry.file.as_str(), entry.reason))
        .collect();
    let unfinished = IncompleteReason::ParseUnfinished;
    assert_eq!(
        named,
        [
            ("a/App.csproj", unfinished),
            ("b/packages.lock.json", unfinished),
            ("c/App.csproj", unfinished),
        ]
    );
    assert!(outcome.summary.gate(None, true));
}

#[test]
fn another_language_leaves_nuget_manifests_unread() {
    let tree = tempfile::tempdir().expect("temporary folder");
    fs::write(
        tree.path().join("packages.config"),
        "<packages><package id=\"JWT\" version=\"1.0.0\" /></packages>",
    )
    .expect("file written");
    let options = ScanOptions {
        languages: vec![Language::Java],
        ..ScanOptions::default()
    };
    let outcome = scan_with(tree.path(), &options);
    assert_eq!(outcome.summary.manifest_files, 0);
    assert!(outcome.content.libraries.is_empty());
}

#[test]
fn a_utf16_manifest_is_named_and_fails_strict() {
    let tree = tempfile::tempdir().expect("temporary folder");
    let text: Vec<u8> = "\u{feff}<packages/>"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    fs::write(tree.path().join("packages.config"), text).expect("file written");
    let outcome = scan_with(tree.path(), &ScanOptions::default());
    assert_eq!(outcome.summary.incomplete.len(), 1);
    assert!(outcome.summary.gate(None, true));
}

#[test]
fn pinned_and_central_files_keep_no_other_text() {
    let outcome = scan_files(&[
        (
            "packages.config",
            "<packages><package id=\"JWT\" version=\"1.TORVONMARKER\" source=\"TORVONMARKER\" /></packages>",
        ),
        (
            "Directory.Packages.props",
            "<Project><!-- TORVONMARKER --><ItemGroup><PackageVersion Include=\"PgpCore\" Version=\"1-TORVONMARKER\" /></ItemGroup></Project>",
        ),
    ]);
    assert_eq!(outcome.content.libraries.len(), 2);
    assert!(!format!("{:?}", outcome.content).contains("TORVONMARKER"));
}
