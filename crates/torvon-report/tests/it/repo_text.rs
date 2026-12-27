//! The text report of `scan repo` against its golden files. `TORVON_BLESS=1` rewrites them;
//! review the diff by hand.

use std::path::Path;

use torvon_cbom::{
    AssetKind, CbomContent, Context, Coverage, CryptoAsset, Finding, IncompleteEntry,
    IncompleteReason, LibraryFinding, Location, PackageType, Pqc, Primitive, Relation, Severity,
};
use torvon_detect::ScanSummary;
use torvon_report::{Report, ReportInput, Reporter, TextReporter};
use torvon_rules::{Language, LoadedRuleSet};

const PLAIN: TextReporter = TextReporter {
    tool_version: "0.0.0",
    color: false,
    exit_code: 0,
    fail_on: "none",
    strict_failed: false,
};

/// One finding of the invented project.
#[derive(Clone, Copy)]
struct Seed {
    rule: &'static str,
    algorithm: &'static str,
    primitive: Primitive,
    severity: Severity,
    pqc: Pqc,
    context: Context,
    kind: AssetKind,
}

const RS256: Seed = Seed {
    rule: "jwt-asymmetric-algorithm-ts",
    algorithm: "RS256",
    primitive: Primitive::Signature,
    severity: Severity::High,
    pqc: Pqc::Vulnerable,
    context: Context::Main,
    kind: AssetKind::Algorithm,
};

fn add(content: &mut CbomContent, seed: Seed, file: &str, line: Option<u32>) {
    let place = Location::new(file, line);
    let asset = CryptoAsset::new(
        seed.kind,
        seed.algorithm,
        seed.primitive,
        None,
        vec![place.clone()],
    )
    .expect("valid asset");
    content.assets.push(asset);
    content.findings.push(Finding {
        name_as_written: None,
        asset: content.assets.len() - 1,
        rule_id: seed.rule.to_string(),
        track: None,
        severity: seed.severity,
        status: None,
        language: "ts".to_string(),
        place: place.into(),
        recommendation: format!("Recommendation of {}.", seed.rule),
        context: seed.context,
        pqc: seed.pqc,
        family: None,
    });
}

fn library(package: &str, version: Option<&str>) -> LibraryFinding {
    LibraryFinding {
        rule_id: "library-npm".to_string(),
        package_type: PackageType::Npm,
        package: package.to_string(),
        resolved_version: version.map(str::to_string),
        version_spec: None,
        relation: Relation::Direct,
        context: Context::Main,
        location: Location::new("package.json", Some(3)),
        recommendation: "Review.".to_string(),
    }
}

fn scanned(files: u32) -> ScanSummary {
    let mut summary = ScanSummary::default();
    for _ in 0..files {
        summary.files_analyzed += 1;
        summary.by_language.record(Language::Ts, false);
    }
    summary
}

fn render(mut content: CbomContent, summary: &ScanSummary, reporter: &TextReporter) -> String {
    content.coverage = Some(Coverage {
        searched_languages: vec!["ts".to_string(), "js".to_string()],
        incomplete: summary.incomplete.clone(),
        ..Coverage::default()
    });
    let rules: LoadedRuleSet = torvon_rules::builtin_rules().expect("rules");
    let report = Report::build(&ReportInput {
        content: &content,
        summary,
        rules: &rules,
        tool: "torvon 0.0.0",
    })
    .expect("report builds");
    reporter.render(&report).expect("render")
}

fn assert_golden(name: &str, text: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/repo")
        .join(name);
    if std::env::var_os("TORVON_BLESS").is_some() {
        std::fs::write(&path, text).expect("write golden");
    }
    let expected = std::fs::read_to_string(path).expect("golden file");
    assert_eq!(text, expected.replace("\r\n", "\n"), "{name}");
}

/// Code and test findings, the inventory, libraries and parse errors.
fn rich() -> CbomContent {
    let mut content = CbomContent::default();
    add_findings(&mut content);
    add_assets_without_a_name(&mut content);
    add_inventory(&mut content);
    content
}

fn add_findings(content: &mut CbomContent) {
    let test = Seed {
        context: Context::Test,
        ..RS256
    };
    for line in 1..=7 {
        add(content, RS256, "src/auth/issue.ts", Some(line));
    }
    add(content, test, "test/auth.test.ts", Some(4));
    add(content, RS256, "src/no-line.ts", None);
    add(content, RS256, "src/a\u{202e}b\u{7}.ts", Some(1));
    let digest = Seed {
        rule: "rule-without-title",
        algorithm: "SHA-256",
        ..RS256
    };
    add(content, digest, "src/sign.ts", Some(2));
    let only_tests = Seed {
        rule: "only-in-tests",
        algorithm: "ES256",
        context: Context::Test,
        ..RS256
    };
    add(content, only_tests, "test/keys.test.ts", Some(7));
    add(content, only_tests, "test/keys.test.ts", Some(9));
}

fn add_assets_without_a_name(content: &mut CbomContent) {
    let key = Seed {
        rule: "committed-key",
        algorithm: "private-key",
        primitive: Primitive::Unknown,
        pqc: Pqc::NotFlagged,
        kind: AssetKind::Key,
        ..RS256
    };
    add(content, key, "src/key.ts", Some(1));
    let protocol = Seed {
        rule: "protocol-unspecified",
        algorithm: "unspecified",
        severity: Severity::Medium,
        kind: AssetKind::Protocol,
        ..key
    };
    add(content, protocol, "src/tls.ts", Some(1));
}

fn add_inventory(content: &mut CbomContent) {
    let inventory = Seed {
        rule: "inventory",
        algorithm: "ML-KEM-768",
        primitive: Primitive::Kem,
        severity: Severity::Informational,
        pqc: Pqc::PostQuantum,
        ..RS256
    };
    add(content, inventory, "src/kem.ts", Some(1));
    let hash = Seed {
        algorithm: "SHA-256",
        primitive: Primitive::Hash,
        pqc: Pqc::NotFlagged,
        ..inventory
    };
    add(content, hash, "src/hash.ts", Some(1));
    content.libraries.push(library("jose", Some("5.9.6")));
    content.libraries.push(library("node-forge", None));
}

#[test]
fn findings_in_code_and_tests_match_the_golden_file() {
    let mut summary = scanned(12);
    summary.files_with_parse_errors = 1;
    let text = render(rich(), &summary, &PLAIN);
    assert_golden("findings.txt", &text);
    assert!(!text.contains(" OK"), "{text}");
    assert!(!text.contains('\u{1b}'), "{text}");
}

#[test]
fn what_is_over_a_limit_is_counted() {
    const RULES: [&str; 22] = [
        "r00", "r01", "r02", "r03", "r04", "r05", "r06", "r07", "r08", "r09", "r10", "r11", "r12",
        "r13", "r14", "r15", "r16", "r17", "r18", "r19", "r20", "r21",
    ];
    const TEST_RULES: [&str; 12] = [
        "t00", "t01", "t02", "t03", "t04", "t05", "t06", "t07", "t08", "t09", "t10", "t11",
    ];
    const NAMES: [&str; 10] = ["A0", "A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "A9"];
    let mut content = CbomContent::default();
    for (at, rule) in RULES.into_iter().enumerate() {
        let seed = Seed {
            rule,
            algorithm: NAMES[at % NAMES.len()],
            ..RS256
        };
        add(&mut content, seed, "src/a.ts", Some(1));
        let test = Seed {
            context: Context::Test,
            ..seed
        };
        if at < 12 {
            let only = Seed {
                rule: NAMES[0],
                ..test
            };
            add(&mut content, only, "test/a.ts", Some(1));
        }
    }
    for rule in TEST_RULES {
        let seed = Seed {
            rule,
            context: Context::Test,
            ..RS256
        };
        add(&mut content, seed, "test/b.ts", Some(1));
    }
    let text = render(content, &scanned(3), &PLAIN);
    assert!(text.contains("  and 3 more\n"), "{text}");
    assert!(
        text.contains("and 2 more rules, listed by --format html"),
        "{text}"
    );
    assert!(
        text.contains("and 3 more rules, listed by --format html"),
        "{text}"
    );
}

#[test]
fn the_inventory_names_the_first_place_in_code_and_counts_the_rest() {
    let curve = Seed {
        rule: "elliptic-curve-js",
        algorithm: "P-256",
        primitive: Primitive::Kem,
        severity: Severity::Informational,
        pqc: Pqc::Hybrid,
        ..RS256
    };
    let in_test = Seed {
        context: Context::Test,
        ..curve
    };
    let mut content = CbomContent::default();
    add(&mut content, in_test, "a/kem.test.js", Some(1));
    add(&mut content, curve, "src/kem.js", Some(57));
    add(&mut content, curve, "src/other.js", Some(3));
    let text = render(content, &scanned(3), &PLAIN);
    let expected = "  pq or hybrid:\n    P-256 in a hybrid KEM  src/kem.js:57  + 2 more\n";
    assert!(text.contains(expected), "{text}");
}

#[test]
fn the_inventory_lists_ten_names_and_counts_the_others() {
    const NAMES: [&str; 12] = [
        "H00", "H01", "H02", "H03", "H04", "H05", "H06", "H07", "H08", "H09", "H10", "H11",
    ];
    let mut content = CbomContent::default();
    for algorithm in NAMES {
        let seed = Seed {
            rule: "inventory",
            algorithm,
            severity: Severity::Informational,
            pqc: Pqc::NotFlagged,
            ..RS256
        };
        add(&mut content, seed, "src/a.ts", Some(1));
    }
    for package in NAMES {
        content.libraries.push(library(package, None));
    }
    let text = render(content, &scanned(1), &PLAIN);
    assert!(
        text.contains("H09\n    and 2 more, listed by --format html\n"),
        "{text}"
    );
    assert!(text.contains("    H09  src/a.ts:1\n"), "{text}");
    assert!(!text.contains("    H10"), "{text}");
    assert!(
        text.contains("    and 2 more, listed by --format html\n"),
        "{text}"
    );
}

#[test]
fn findings_in_tests_only_leave_out_the_code_section() {
    let mut content = CbomContent::default();
    let in_tests = Seed {
        context: Context::Test,
        ..RS256
    };
    add(&mut content, in_tests, "test/a.ts", Some(1));
    let text = render(content, &scanned(1), &PLAIN);
    assert!(text.contains("HIGH · tests only"), "{text}");
    assert!(!text.contains("Findings in code"), "{text}");
}

#[test]
fn a_run_with_no_finding_is_not_called_a_pass() {
    let text = render(CbomContent::default(), &scanned(2), &PLAIN);
    assert_golden("no-finding.txt", &text);
}

#[test]
fn a_run_that_read_nothing_says_that_nothing_was_checked() {
    let summary = ScanSummary {
        not_source: 50,
        ..ScanSummary::default()
    };
    let text = render(CbomContent::default(), &summary, &PLAIN);
    assert_golden("nothing-read.txt", &text);
}

#[test]
fn manifests_alone_are_not_a_pass_for_the_source_code() {
    let summary = ScanSummary {
        manifest_files: 1,
        ..ScanSummary::default()
    };
    let mut content = CbomContent::default();
    content.libraries.push(library("jose", None));
    let text = render(content, &summary, &PLAIN);
    assert!(text.contains("No source file was checked."), "{text}");
    assert!(!text.contains("No finding above informational"), "{text}");
    assert!(!text.contains("Nothing to scan"), "{text}");
}

#[test]
fn an_incomplete_entry_is_not_hidden_behind_nothing_to_scan() {
    let mut summary = ScanSummary::default();
    summary.set_incomplete(vec![IncompleteEntry {
        file: "A.java".to_string(),
        reason: IncompleteReason::TooLarge,
    }]);
    let strict = TextReporter {
        exit_code: 1,
        strict_failed: true,
        ..PLAIN
    };
    let text = render(CbomContent::default(), &summary, &strict);
    assert!(text.contains("(too-large 1)"), "{text}");
    assert!(text.contains("No source file was checked."), "{text}");
    assert!(
        text.contains("exit 1 (--fail-on none) · failed by --strict"),
        "{text}"
    );
    assert!(!text.contains("Nothing to scan"), "{text}");
}

#[test]
fn color_is_on_the_severity_word_only() {
    let color = TextReporter {
        color: true,
        ..PLAIN
    };
    let text = render(rich(), &scanned(12), &color);
    assert!(text.contains("\u{1b}[31mHIGH\u{1b}[0m"), "{text}");
}
