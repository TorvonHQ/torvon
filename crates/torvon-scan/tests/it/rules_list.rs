//! `rules list` agrees with `--version` about what the binary detects.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use torvon_command::torvon;

fn run(arguments: &[&str]) -> (Option<i32>, String, String) {
    let output = torvon().args(arguments).output().expect("run torvon");
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        String::from_utf8(output.stderr).expect("stderr is UTF-8"),
    )
}

fn rule_count_in_version() -> usize {
    let (code, stdout, _) = run(&["--version"]);
    assert_eq!(code, Some(0));
    let token = stdout
        .split_whitespace()
        .find_map(|word| word.strip_prefix("rules-"))
        .expect("version line has a rules-<N> token");
    token.parse().expect("N is a number")
}

#[test]
fn rules_list_exits_0_and_prints_one_line_per_rule() {
    let (code, stdout, stderr) = run(&["rules", "list"]);
    assert_eq!(code, Some(0));
    assert!(stderr.is_empty(), "stderr must stay empty: {stderr}");
    assert_eq!(stdout.lines().count(), rule_count_in_version());
}

#[test]
fn every_line_has_five_tab_separated_columns() {
    let (_, stdout, _) = run(&["rules", "list"]);
    for line in stdout.lines() {
        assert_eq!(line.split('\t').count(), 5, "{line:?}");
    }
}

#[test]
fn piped_output_is_only_plain_lines_with_or_without_a_filter() {
    for arguments in [&["rules", "list"][..], &["rules", "list", "-l", "java"][..]] {
        let (_, stdout, _) = run(arguments);
        assert!(!stdout.contains('\u{1b}'), "{arguments:?}");
        assert!(!stdout.starts_with("ID"), "{arguments:?}");
        for line in stdout.lines() {
            assert_eq!(line.matches('\t').count(), 4, "{line:?}");
        }
    }
}

#[test]
fn lang_filters_are_accepted_alone_and_together() {
    for arguments in [
        &["rules", "list", "--lang", "csharp"][..],
        &["rules", "list", "-l", "java,csharp"][..],
        &["rules", "list", "--lang", "ts", "--lang", "java"][..],
        &["rules", "list", "--lang", "js"][..],
        &["rules", "list", "-l", "ts,js"][..],
    ] {
        let (code, stdout, stderr) = run(arguments);
        assert_eq!(code, Some(0), "{arguments:?}");
        assert!(stderr.is_empty(), "{stderr}");
        assert!(stdout.lines().count() <= rule_count_in_version());
    }
}

/// The first column of every line of `rules list --lang <language>`, without the language suffix.
fn families(language: &str) -> Vec<String> {
    let (code, stdout, _) = run(&["rules", "list", "--lang", language]);
    assert_eq!(code, Some(0));
    let suffix = format!("-{language}");
    let mut ids: Vec<String> = stdout
        .lines()
        .filter_map(|line| line.split('\t').next())
        .map(|id| id.strip_suffix(suffix.as_str()).unwrap_or(id).to_string())
        .collect();
    ids.sort();
    ids
}

#[test]
fn typescript_and_javascript_list_the_same_rule_families() {
    let ts = families("ts");
    assert!(!ts.is_empty());
    assert_eq!(families("js"), ts);
}

#[test]
fn every_language_filter_line_names_a_rule_of_that_language() {
    let (_, stdout, _) = run(&["rules", "list", "--lang", "js"]);
    for line in stdout.lines() {
        let id = line.split('\t').next().expect("a first column");
        // The libraries of the language's package manager are listed with its rules.
        assert!(
            id.ends_with("-js") || id.starts_with("library-npm-"),
            "{line:?}"
        );
    }
    assert!(stdout.lines().any(|line| line.starts_with("library-npm-")));
}

#[test]
fn an_unknown_language_is_a_usage_error() {
    let (code, stdout, stderr) = run(&["rules", "list", "--lang", "cobol"]);
    assert_eq!(code, Some(2));
    assert!(stdout.is_empty());
    assert!(stderr.contains("java"), "{stderr}");
}

#[test]
fn two_runs_print_the_same_bytes() {
    let first = run(&["rules", "list"]);
    let second = run(&["rules", "list"]);
    assert_eq!(first, second);
}

#[test]
fn the_version_line_has_the_documented_shape() {
    let (_, stdout, _) = run(&["--version"]);
    let line = stdout.trim_end();
    assert!(line.starts_with("torvon "), "{line}");
    assert!(line.contains(" cyclonedx-1.6 rules-"), "{line}");
}

#[test]
fn the_csharp_list_holds_the_code_rules_and_the_configuration_rules_with_unique_ids() {
    let (code, stdout, _) = run(&["rules", "list", "--lang", "csharp"]);
    assert_eq!(code, Some(0));
    let ids: Vec<&str> = stdout
        .lines()
        .filter_map(|line| line.split('\t').next())
        .collect();
    let mut unique = ids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), ids.len(), "a rule id is listed twice");
    for id in [
        "legacy-tls-config-csharp",
        "certificate-password-config-csharp",
        "machine-key-literal-config-csharp",
    ] {
        assert!(ids.contains(&id), "{id} is listed");
    }
    assert!(
        ids.iter().any(|id| !id.ends_with("-config-csharp")),
        "the code rules are listed too"
    );
    let (_, all, _) = run(&["rules", "list"]);
    assert_eq!(all.lines().count(), rule_count_in_version());
}

#[test]
fn langs_list_prints_the_accepted_values() {
    let (code, stdout, stderr) = run(&["langs", "list"]);
    assert_eq!(code, Some(0));
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(stdout, "java\ncsharp\nts\njs\nterraform\n");
}
