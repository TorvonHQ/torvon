//! Usage errors, the not-implemented outcome and env precedence.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::torvon_command;

use torvon_command::torvon;

fn failed_with_exit_2(arguments: &[&str]) -> String {
    let output = torvon().args(arguments).output().expect("run torvon");
    assert_eq!(output.status.code(), Some(2), "torvon {arguments:?}");
    assert!(output.stdout.is_empty(), "stdout must stay empty");
    String::from_utf8(output.stderr).expect("stderr is UTF-8")
}

#[test]
fn bare_torvon_prints_usage_on_stderr_and_exits_2() {
    let stderr = failed_with_exit_2(&[]);
    assert!(stderr.contains("Usage: torvon"), "{stderr}");
}

#[test]
fn bare_scan_and_bare_rules_print_usage_and_exit_2() {
    assert!(failed_with_exit_2(&["scan"]).contains("Usage: torvon scan"));
    assert!(failed_with_exit_2(&["rules"]).contains("Usage: torvon rules"));
}

#[test]
fn unknown_command_and_unknown_option_exit_2() {
    failed_with_exit_2(&["scna"]);
    failed_with_exit_2(&["scan", "repo", ".", "--no-such-option"]);
}

#[test]
fn invalid_fail_on_lists_the_valid_values() {
    let stderr = failed_with_exit_2(&["scan", "repo", ".", "--fail-on", "nope"]);
    for level in ["critical", "high", "medium", "none"] {
        assert!(stderr.contains(level), "{stderr}");
    }
}

#[test]
fn invalid_lang_lists_the_valid_values() {
    let stderr = failed_with_exit_2(&["scan", "repo", ".", "--lang", "cobol"]);
    for lang in ["java", "csharp", "ts", "js"] {
        assert!(stderr.contains(lang), "{stderr}");
    }
}

#[test]
fn a_language_without_rules_is_a_usage_error() {
    for lang in ["go", "python"] {
        let stderr = failed_with_exit_2(&["scan", "repo", ".", "--lang", lang]);
        assert!(stderr.contains("possible values"), "{stderr}");
    }
}

#[test]
fn the_environment_rejects_a_language_without_rules() {
    let output = torvon()
        .env("TORVON_LANG", "go")
        .args(["scan", "repo", "."])
        .output()
        .expect("run torvon");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn language_names_have_no_aliases() {
    for alias in ["typescript", "javascript"] {
        let stderr = failed_with_exit_2(&["scan", "repo", ".", "--lang", alias]);
        assert!(stderr.contains("possible values"), "{stderr}");
    }
}

#[test]
fn several_formats_without_out_give_the_error_and_the_hint() {
    let stderr = failed_with_exit_2(&["scan", "repo", ".", "--format", "cbom,html"]);
    assert_eq!(
        stderr.trim_end(),
        "error: --out is required when more than one --format is given\n\
         hint: add --out <DIR>, or choose a single --format to print to stdout"
    );
}

#[test]
fn environment_wins_over_the_flag() {
    // The flag asks for two formats without --out, which would be a usage error;
    // the environment says one format, so the run reaches the command.
    let output = torvon()
        .env("TORVON_FORMAT", "cbom")
        .args(["scan", "repo", ".", "--format", "cbom,html"])
        .output()
        .expect("run torvon");
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(!stderr.contains("--out is required"), "{stderr}");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn environment_with_several_formats_overrides_a_single_flag() {
    let output = torvon()
        .env("TORVON_FORMAT", "cbom,html")
        .args(["scan", "repo", ".", "--format", "text"])
        .output()
        .expect("run torvon");
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("--out is required"), "{stderr}");
}

#[test]
fn invalid_environment_value_names_the_variable() {
    let output = torvon()
        .env("TORVON_FAIL_ON", "bogus")
        .args(["scan", "repo", ".", "--fail-on", "high"])
        .output()
        .expect("run torvon");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("TORVON_FAIL_ON"), "{stderr}");
}
