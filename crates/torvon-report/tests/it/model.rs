//! The findings model on hand-made scan results: order, groups, counts, coverage and limits.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_cbom::{AssetKind, CbomContent, Context, Primitive, Severity};
use torvon_detect::ScanSummary;
use torvon_report::{Report, ReportInput, MAX_LISTED_FINDINGS, NOT_MEASURED};
use torvon_rules::{builtin_rules, Language, RuleSet};

use crate::report_fixture;
use report_fixture::{build, content, empty_rules, seed, FindingSeed};

#[test]
fn findings_are_ordered_by_severity_language_file_line_and_rule() {
    let items = [
        seed("B", Severity::Low, "java", "A.java", 1),
        seed("A", Severity::High, "go", "z.go", 9),
        seed("A", Severity::High, "java", "b.java", 5),
        seed("A", Severity::High, "java", "a.java", 7),
        seed("A", Severity::High, "java", "a.java", 2),
        seed("C", Severity::Critical, "python", "x.py", 1),
        seed("A", Severity::High, "java", "a.java", 2),
        seed("A", Severity::High, "csharp", "a.cs", 1),
    ];
    let report = build(&content(&items), &ScanSummary::default(), &empty_rules());
    let order: Vec<(&str, &str, Option<u32>)> = report
        .findings
        .iter()
        .map(|f| (f.language.as_str(), f.file.as_str(), f.line))
        .collect();
    assert_eq!(
        order,
        vec![
            ("python", "x.py", Some(1)),
            ("java", "a.java", Some(2)),
            ("java", "a.java", Some(2)),
            ("java", "a.java", Some(7)),
            ("java", "b.java", Some(5)),
            ("go", "z.go", Some(9)),
            ("csharp", "a.cs", Some(1)),
            ("java", "A.java", Some(1)),
        ]
    );
}

#[test]
fn the_order_does_not_depend_on_the_order_the_scan_listed_them() {
    let items = [
        seed("A", Severity::High, "java", "b.java", 5),
        seed("B", Severity::Low, "go", "a.go", 1),
        seed("C", Severity::High, "go", "a.go", 3),
    ];
    let forward = build(&content(&items), &ScanSummary::default(), &empty_rules());
    let mut reversed = content(&items);
    reversed.findings.reverse();
    let backward = build(&reversed, &ScanSummary::default(), &empty_rules());
    assert_eq!(forward.findings, backward.findings);
    assert_eq!(forward.groups, backward.groups);
}

#[test]
fn a_finding_carries_its_asset_facts_and_no_source_text() {
    let report = build(
        &content(&[seed("R", Severity::High, "java", "a.java", 3)]),
        &ScanSummary::default(),
        &empty_rules(),
    );
    let finding = &report.findings[0];
    assert_eq!(finding.asset, AssetKind::Algorithm);
    assert_eq!(finding.primitive, Primitive::Signature);
    assert_eq!(finding.algorithm, "RSA");
    assert_eq!(finding.key_size, Some(1024));
    assert_eq!(finding.recommendation, "fix R");
}

#[test]
fn one_group_per_rule_with_every_location_in_report_order() {
    let items = [
        seed("LOW", Severity::Low, "java", "a.java", 1),
        seed("HIGH", Severity::High, "java", "b.java", 2),
        seed("HIGH", Severity::High, "java", "a.java", 9),
        seed("LOW", Severity::Low, "go", "c.go", 4),
    ];
    let report = build(&content(&items), &ScanSummary::default(), &empty_rules());
    let rules: Vec<&str> = report.groups.iter().map(|g| g.rule.as_str()).collect();
    assert_eq!(rules, ["HIGH", "LOW"]);
    let high = &report.groups[0];
    assert_eq!((high.count, high.locations.len()), (2, 2));
    assert_eq!(high.locations[0].file, "a.java");
    assert_eq!(high.recommendation, "fix HIGH");
    assert_eq!(report.groups[1].count, 2);
}

#[test]
fn a_group_takes_the_most_serious_severity_of_its_findings() {
    let items = [
        seed("RSA", Severity::Medium, "java", "a.java", 1),
        seed("RSA", Severity::Critical, "java", "b.java", 1),
    ];
    let report = build(&content(&items), &ScanSummary::default(), &empty_rules());
    assert_eq!(report.groups.len(), 1);
    assert_eq!(report.groups[0].severity, Severity::Critical);
}

#[test]
fn counts_by_severity_language_and_context_cover_every_finding() {
    let mut items = vec![
        seed("A", Severity::High, "java", "a.java", 1),
        seed("A", Severity::Low, "go", "a.go", 1),
        seed("A", Severity::High, "go", "b.go", 1),
    ];
    items[2].context = Context::Test;
    let report = build(&content(&items), &ScanSummary::default(), &empty_rules());
    let summary = &report.summary;
    assert_eq!(summary.total, 3);
    assert_eq!(summary.by_severity.of(Severity::High), 2);
    assert_eq!(summary.by_severity.of(Severity::Informational), 0);
    assert_eq!((summary.main, summary.test), (2, 1));
    let languages: Vec<&str> = summary
        .by_language
        .iter()
        .map(|(n, _)| n.as_str())
        .collect();
    assert_eq!(languages, ["java", "go"]);
    assert_eq!(summary.by_language[1].1.of(Severity::Low), 1);
    assert_eq!(summary.by_language[1].1.total(), 2);
}

#[test]
fn no_findings_gives_an_empty_report_that_still_has_coverage() {
    let report = build(
        &CbomContent::default(),
        &ScanSummary::default(),
        &empty_rules(),
    );
    assert_eq!(report.summary.total, 0);
    assert!(report.findings.is_empty() && report.groups.is_empty());
    assert!(report.coverage.languages.is_empty());
    assert_eq!(report.coverage.files_analyzed, 0);
    assert_eq!(report.coverage.findings_left_out, 0);
    assert_eq!(NOT_MEASURED.len(), 23);
}

#[test]
fn the_coverage_lists_the_searched_languages_only() {
    let builtin = builtin_rules().expect("built-in catalogue loads");
    let names = |content: &CbomContent| {
        let report = build(content, &ScanSummary::default(), &builtin);
        for entry in &report.coverage.languages {
            let language = Language::parse(entry.language).expect("known language");
            assert_eq!(entry.rules, builtin.for_languages(&[language]).len());
        }
        report
            .coverage
            .languages
            .iter()
            .map(|l| l.language)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(&CbomContent::default()),
        ["java", "csharp", "ts", "js", "terraform"]
    );
    let only_csharp = CbomContent {
        coverage: Some(torvon_cbom::Coverage {
            searched_languages: vec!["csharp".to_string()],
            ..Default::default()
        }),
        ..CbomContent::default()
    };
    assert_eq!(names(&only_csharp), ["csharp"]);
    let none_searched = CbomContent {
        coverage: Some(torvon_cbom::Coverage::default()),
        ..CbomContent::default()
    };
    assert!(names(&none_searched).is_empty());
}

#[test]
fn coverage_carries_the_file_counts_and_the_nine_skip_counters_of_the_scan() {
    let mut summary = ScanSummary {
        files_analyzed: 4,
        files_with_parse_errors: 1,
        not_source: 7,
        ..ScanSummary::default()
    };
    summary.by_language.record(Language::Go, false);
    summary.by_language.record(Language::Go, true);
    let content = CbomContent {
        coverage: Some(torvon_cbom::Coverage {
            searched_languages: vec!["go".to_string()],
            ..Default::default()
        }),
        ..CbomContent::default()
    };
    let report = build(&content, &summary, &empty_rules());
    let coverage = &report.coverage;
    assert_eq!(
        (coverage.files_analyzed, coverage.files_with_parse_errors),
        (4, 1)
    );
    let go = &coverage.languages[0];
    assert_eq!((go.files_analyzed, go.files_with_parse_errors), (2, 1));
    assert_eq!(coverage.skipped.len(), 9);
    assert_eq!(coverage.skipped[0], ("not-source", 7));
}

#[test]
fn above_the_limit_the_list_is_cut_and_the_counts_and_left_out_account_for_it() {
    let extra = 3;
    let items: Vec<FindingSeed> = (0..MAX_LISTED_FINDINGS + extra)
        .map(|n| {
            seed(
                "R",
                Severity::High,
                "java",
                "a.java",
                u32::try_from(n).unwrap_or(0) + 1,
            )
        })
        .collect();
    let report = build(&content(&items), &ScanSummary::default(), &empty_rules());
    assert_eq!(report.findings.len(), MAX_LISTED_FINDINGS);
    assert_eq!(report.findings[0].line, Some(1));
    assert_eq!(report.groups[0].count, MAX_LISTED_FINDINGS);
    assert_eq!(report.summary.total as usize, MAX_LISTED_FINDINGS + extra);
    assert_eq!(report.coverage.findings_left_out as usize, extra);
}

#[test]
fn exactly_at_the_limit_nothing_is_left_out() {
    let items: Vec<FindingSeed> = (0..MAX_LISTED_FINDINGS)
        .map(|n| {
            seed(
                "R",
                Severity::Low,
                "go",
                "a.go",
                u32::try_from(n).unwrap_or(0) + 1,
            )
        })
        .collect();
    let report = build(&content(&items), &ScanSummary::default(), &empty_rules());
    assert_eq!(report.findings.len(), MAX_LISTED_FINDINGS);
    assert_eq!(report.coverage.findings_left_out, 0);
}

#[test]
fn a_finding_that_points_at_no_asset_is_refused_not_dropped() {
    let mut broken = content(&[seed("R", Severity::High, "java", "a.java", 1)]);
    broken.findings[0].asset = 9;
    let input = ReportInput {
        content: &broken,
        summary: &ScanSummary::default(),
        rules: &empty_rules(),
        tool: "t",
    };
    assert!(Report::build(&input).is_err());
}

#[test]
fn the_model_keeps_text_as_found_and_leaves_escaping_to_the_format() {
    let hostile = "a\u{202e}b\n<script>.java";
    let report = build(
        &content(&[seed("R", Severity::High, "java", hostile, 1)]),
        &ScanSummary::default(),
        &empty_rules(),
    );
    assert_eq!(report.findings[0].file, hostile);
}

#[test]
fn findings_that_differ_only_in_asset_facts_come_out_in_one_order() {
    let mut first = content(&[
        seed("R", Severity::High, "java", "a.java", 1),
        seed("R", Severity::High, "java", "a.java", 1),
    ]);
    first.assets[0].algorithm = "RSA-2048".to_string();
    first.assets[1].key_size = Some(512);
    first.findings[1].context = Context::Test;
    let mut second = first.clone();
    second.findings.reverse();
    let one = build(&first, &ScanSummary::default(), &empty_rules());
    let two = build(&second, &ScanSummary::default(), &empty_rules());
    assert_eq!(one.findings, two.findings);
}

#[test]
fn each_severity_has_its_own_count_slot() {
    for (position, severity) in Severity::ALL.iter().enumerate() {
        assert_eq!(*severity as usize, position);
    }
}

#[test]
fn the_incomplete_list_is_capped_at_the_cbom_limit() {
    let entries = (0..=torvon_cbom::MAX_INCOMPLETE_ENTRIES)
        .map(|n| torvon_cbom::IncompleteEntry {
            file: format!("f{n}.java"),
            reason: torvon_cbom::IncompleteReason::Binary,
        })
        .collect();
    let summary = ScanSummary {
        incomplete: entries,
        ..ScanSummary::default()
    };
    let report = build(&CbomContent::default(), &summary, &empty_rules());
    assert_eq!(
        report.coverage.incomplete.len(),
        torvon_cbom::MAX_INCOMPLETE_ENTRIES
    );
}

#[test]
fn the_text_report_gets_the_counts_it_states() {
    let mut in_test = seed("A", Severity::High, "java", "t.java", 2);
    in_test.context = Context::Test;
    let items = [seed("A", Severity::High, "java", "a.java", 1), in_test];
    let summary = ScanSummary {
        config_files: 2,
        manifest_files: 3,
        ..ScanSummary::default()
    };
    let report = build(&content(&items), &summary, &empty_rules());
    assert_eq!(report.coverage.config_files, 2);
    assert_eq!(report.coverage.manifest_files, 3);
    for location in &report.groups[0].locations {
        assert_eq!(report.findings[location.finding].file, location.file);
    }
}
