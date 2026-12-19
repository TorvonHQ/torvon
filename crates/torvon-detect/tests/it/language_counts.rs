//! The per-language file counts and the named skip counts a report is built from.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use support::{scan, tree};
use torvon_rules::Language;

#[test]
fn tsx_and_ts_files_are_counted_together_under_ts() {
    let summary = scan(&tree("ts-mixed")).summary;
    let ts = summary.by_language.of(Language::Ts);
    assert_eq!(ts.analyzed, 6, "five .ts files and one .tsx file");
    assert_eq!(ts.with_parse_errors, 0);
}

#[test]
fn a_language_with_no_files_counts_zero() {
    let summary = scan(&tree("ts-mixed")).summary;
    for language in [Language::Java, Language::Csharp, Language::Python] {
        assert_eq!(summary.by_language.of(language).analyzed, 0, "{language:?}");
    }
}

#[test]
fn the_per_language_counts_add_up_to_the_totals() {
    for name in [
        "mixed-java-ts-csharp",
        "ts-mixed",
        "java-mixed",
        "dotnet-mixed",
    ] {
        let summary = scan(&tree(name)).summary;
        let analyzed: u32 = Language::ALL
            .iter()
            .map(|language| summary.by_language.of(*language).analyzed)
            .sum();
        let errors: u32 = Language::ALL
            .iter()
            .map(|language| summary.by_language.of(*language).with_parse_errors)
            .sum();
        assert_eq!(analyzed, summary.files_analyzed, "{name}: analyzed");
        assert_eq!(errors, summary.files_with_parse_errors, "{name}: errors");
    }
}

#[test]
fn skip_counts_name_every_reason_in_a_fixed_order() {
    let names: Vec<&str> = scan(&tree("ts-mixed"))
        .summary
        .skip_counts()
        .iter()
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(
        names,
        [
            "not-source",
            "declaration-file",
            "too-large",
            "too-deep",
            "symlink-outside-root",
            "symlink",
            "unreadable",
            "binary",
            "special",
        ]
    );
}

#[test]
fn skip_counts_carry_the_declaration_file_and_not_source_counts() {
    let summary = scan(&tree("ts-mixed")).summary;
    let counts = summary.skip_counts();
    let of = |name: &str| counts.iter().find(|(n, _)| *n == name).map(|(_, c)| *c);
    assert_eq!(of("declaration-file"), Some(1), "types.d.ts");
    assert_eq!(of("not-source"), Some(u64::from(summary.not_source)));
}

#[test]
fn configuration_files_are_counted_apart_and_leave_the_code_counts_alone() {
    let summary = scan(&tree("dotnet-config")).summary;
    // appsettings.json, appsettings.Production.json, appsettings.Broken.json, web.config, app.config
    assert_eq!(summary.config_files, 5);
    assert_eq!(summary.config_parse_errors, 1, "appsettings.Broken.json");
    // src/Program.cs is the only code file.
    assert_eq!(summary.files_analyzed, 1);
    assert_eq!(summary.files_with_parse_errors, 0);
    assert_eq!(summary.by_language.of(Language::Csharp).analyzed, 1);
    assert_eq!(
        summary.by_language.of(Language::Csharp).with_parse_errors,
        0
    );
}

#[test]
fn a_tree_without_configuration_files_counts_none() {
    let summary = scan(&tree("dotnet-mixed")).summary;
    assert_eq!(summary.config_files, 0);
    assert_eq!(summary.config_parse_errors, 0);
}

fn scan_languages(name: &str, languages: Vec<Language>) -> torvon_detect::ScanSummary {
    let options = torvon_detect::ScanOptions {
        languages,
        ..torvon_detect::ScanOptions::default()
    };
    support::scan_with(&tree(name), &options).summary
}

#[test]
fn lang_java_neither_reads_nor_counts_configuration_files() {
    let summary = scan_languages("dotnet-config", vec![Language::Java]);
    assert_eq!(summary.config_files, 0);
    assert_eq!(summary.config_parse_errors, 0);
    assert_eq!(summary.findings_total(), 0);
}

#[test]
fn lang_csharp_reads_and_counts_configuration_files() {
    let summary = scan_languages("dotnet-config", vec![Language::Csharp]);
    assert!(summary.config_files > 0);
}
