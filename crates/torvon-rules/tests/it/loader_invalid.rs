//! Every defect is refused with a message that names the rule and the field.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::toml_samples;

use toml_samples::{assert_problem, file_of, load, problems_of, valid_rule, with_change};
use torvon_rules::ProblemKind::{
    BadId, BadPattern, BadValue, DuplicateId, MissingField, NoExamples, OverLimit, PatternTooBroad,
    Syntax, Truncated, UnknownField, UnknownSchema,
};
use torvon_rules::{
    load_rules, MAX_FILE_BYTES, MAX_LIST_ITEMS, MAX_PROBLEMS, MAX_RULES_PER_FILE, MAX_TEXT_CHARS,
};

const RULE: &str = "sample-rule";

#[test]
fn each_required_field_is_reported_when_missing() {
    let lines = [
        ("id = \"sample-rule\"\n", "id"),
        ("language = \"java\"\n", "language"),
        ("severity = \"high\"\n", "severity"),
        (
            "recommendation = \"Read it from configuration.\"\n",
            "recommendation",
        ),
        (
            "positive = [\"java/sample-rule/positive-01.java\"]\n",
            "positive",
        ),
        (
            "negative = [\"java/sample-rule/negative-01.java\"]\n",
            "negative",
        ),
    ];
    for (line, field) in lines {
        let problems = problems_of(&with_change(line, ""));
        let rule = if field == "id" { "rule #1" } else { RULE };
        assert_problem(&problems, MissingField, rule, Some(field));
    }
}

#[test]
fn a_missing_pattern_and_its_parts_are_reported() {
    let no_table = with_change("[rule.pattern]\n", "[rule.other]\n");
    assert_problem(&problems_of(&no_table), MissingField, RULE, Some("pattern"));
    let no_kind = with_change("kind = \"regex\"\n", "");
    assert_problem(
        &problems_of(&no_kind),
        MissingField,
        RULE,
        Some("pattern.kind"),
    );
    let no_expression = with_change("expression = '''initialize\\(\\s*\\d+\\s*\\)'''\n", "");
    assert_problem(
        &problems_of(&no_expression),
        MissingField,
        RULE,
        Some("pattern.expression"),
    );
}

#[test]
fn a_title_must_hold_one_to_eighty_characters() {
    let with_title = |title: &str| {
        with_change(
            "language = \"java\"\n",
            &format!("language = \"java\"\ntitle = \"{title}\"\n"),
        )
    };
    assert!(load(&with_title(&"x".repeat(80))).is_ok());
    assert_problem(
        &problems_of(&with_title("  ")),
        BadValue,
        RULE,
        Some("title"),
    );
    let long = with_title(&"x".repeat(81));
    assert_problem(&problems_of(&long), OverLimit, RULE, Some("title"));
}

#[test]
fn an_unknown_field_is_refused() {
    let problems = problems_of(&with_change(
        "language = \"java\"\n",
        "language = \"java\"\ncolour = \"red\"\n",
    ));
    assert_problem(&problems, UnknownField, RULE, Some("colour"));
    let in_pattern = with_change("kind = \"regex\"\n", "kind = \"regex\"\nflags = \"i\"\n");
    assert_problem(
        &problems_of(&in_pattern),
        UnknownField,
        RULE,
        Some("pattern.flags"),
    );
}

#[test]
fn an_unknown_top_level_key_is_refused() {
    let problems = problems_of("schema = 1\nextra = true\n");
    assert_problem(&problems, UnknownField, "<file>", Some("extra"));
}

#[test]
fn unknown_values_are_refused_and_named() {
    let cases = [
        ("language = \"java\"", "language = \"cobol\"", "language"),
        ("severity = \"high\"", "severity = \"severe\"", "severity"),
        ("severity = \"high\"", "severity = \"High\"", "severity"),
        (
            "severity = \"high\"\n",
            "severity = \"high\"\ntrack = \"C\"\n",
            "track",
        ),
        (
            "severity = \"high\"\n",
            "severity = \"high\"\nstatus = \"soon\"\n",
            "status",
        ),
        ("kind = \"regex\"", "kind = \"glob\"", "pattern.kind"),
    ];
    for (from, to, field) in cases {
        assert_problem(
            &problems_of(&with_change(from, to)),
            BadValue,
            RULE,
            Some(field),
        );
    }
}

#[test]
fn a_value_of_the_wrong_type_is_refused() {
    let problems = problems_of(&with_change("severity = \"high\"", "severity = 3"));
    assert_problem(&problems, BadValue, RULE, Some("severity"));
    let list = with_change(
        "positive = [\"java/sample-rule/positive-01.java\"]",
        "positive = \"one\"",
    );
    assert_problem(&problems_of(&list), BadValue, RULE, Some("positive"));
}

#[test]
fn a_bad_id_is_refused() {
    for id in [
        "Has-Capitals",
        "has space",
        "1-starts-with-digit",
        "under_score",
        "",
    ] {
        let text = with_change("id = \"sample-rule\"", &format!("id = \"{id}\""));
        let problems = problems_of(&text);
        let shown = if id.is_empty() { "rule #1" } else { id };
        assert_problem(&problems, BadId, shown, Some("id"));
    }
}

#[test]
fn a_duplicate_id_across_two_sources_names_both() {
    let one = file_of(&[valid_rule("same-id")]);
    let two = file_of(&[valid_rule("same-id")]);
    let result = load_rules(&[("a.toml", one.as_bytes()), ("b.toml", two.as_bytes())]);
    let problems = result.expect_err("duplicate");
    assert_problem(&problems, DuplicateId, "same-id", Some("id"));
    let text = problems[0].to_string();
    assert!(text.contains("a.toml") && text.contains("b.toml"), "{text}");
}

#[test]
fn a_regular_expression_that_does_not_parse_is_refused() {
    let text = with_change("initialize\\(\\s*\\d+\\s*\\)", "initialize(");
    assert_problem(
        &problems_of(&text),
        BadPattern,
        RULE,
        Some("pattern.expression"),
    );
}

#[test]
fn a_regular_expression_that_matches_the_empty_string_is_refused() {
    for expression in ["a*", "(foo)?", "^$", ""] {
        let text = with_change("initialize\\(\\s*\\d+\\s*\\)", expression);
        assert_problem(
            &problems_of(&text),
            PatternTooBroad,
            RULE,
            Some("pattern.expression"),
        );
    }
}

#[test]
fn a_deeply_nested_expression_is_refused_not_run() {
    let nested = format!("{}a{}", "(".repeat(500), ")".repeat(500));
    let text = with_change("initialize\\(\\s*\\d+\\s*\\)", &nested);
    assert_problem(
        &problems_of(&text),
        BadPattern,
        RULE,
        Some("pattern.expression"),
    );
}

#[test]
fn a_rule_without_a_positive_or_negative_example_is_refused() {
    let none_positive = with_change(
        "positive = [\"java/sample-rule/positive-01.java\"]",
        "positive = []",
    );
    assert_problem(
        &problems_of(&none_positive),
        NoExamples,
        RULE,
        Some("positive"),
    );
    let none_negative = with_change(
        "negative = [\"java/sample-rule/negative-01.java\"]",
        "negative = []",
    );
    assert_problem(
        &problems_of(&none_negative),
        NoExamples,
        RULE,
        Some("negative"),
    );
}

#[test]
fn invalid_toml_reports_the_line() {
    let problems = problems_of("schema = 1\n[[rule]\nid = \"x\"\n");
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].kind, Syntax);
    assert_eq!(problems[0].line, Some(2));
}

#[test]
fn input_that_is_not_utf8_is_refused() {
    let problems = load_rules(&[("bad.toml", &[0x73, 0xff, 0xfe, 0x00][..])]).expect_err("bad");
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].kind, Syntax);
}

#[test]
fn a_missing_or_unknown_schema_is_refused() {
    for text in [
        "",
        "# only a comment\n",
        "schema = 2\n",
        "schema = \"1\"\n",
        "schema = 0\n",
    ] {
        let problems = problems_of(text);
        assert_eq!(problems.len(), 1, "{text:?}");
        assert_eq!(problems[0].kind, UnknownSchema, "{text:?}");
    }
}

#[test]
fn an_input_over_the_file_size_limit_stops_at_once() {
    let big = vec![b' '; MAX_FILE_BYTES + 1];
    let problems = load_rules(&[("big.toml", &big[..])]).expect_err("too big");
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].kind, OverLimit);
    assert!(
        problems[0].to_string().contains("file size"),
        "{}",
        problems[0]
    );
}

#[test]
fn too_many_rules_in_one_file_is_refused() {
    let rules: Vec<String> = (0..=MAX_RULES_PER_FILE)
        .map(|n| valid_rule(&format!("rule-{n}")))
        .collect();
    let problems = problems_of(&file_of(&rules));
    assert!(problems.iter().any(|p| p.kind == OverLimit), "{problems:?}");
}

#[test]
fn a_field_over_its_length_limit_is_refused() {
    let long = "x".repeat(MAX_TEXT_CHARS + 1);
    let text = with_change("Read it from configuration.", &long);
    assert_problem(&problems_of(&text), OverLimit, RULE, Some("recommendation"));
}

#[test]
fn a_list_over_its_item_limit_is_refused() {
    let items: Vec<String> = (0..=MAX_LIST_ITEMS)
        .map(|n| format!("\"java/x/p-{n}.java\""))
        .collect();
    let text = with_change(
        "positive = [\"java/sample-rule/positive-01.java\"]",
        &format!("positive = [{}]", items.join(", ")),
    );
    assert_problem(&problems_of(&text), OverLimit, RULE, Some("positive"));
}

#[test]
fn twenty_defects_in_one_file_are_all_reported() {
    let rules: Vec<String> = (0..20)
        .map(|n| {
            valid_rule(&format!("bad-{n:02}"))
                .replace("severity = \"high\"", "severity = \"severe\"")
        })
        .collect();
    let problems = problems_of(&file_of(&rules));
    assert_eq!(problems.len(), 20);
    let order: Vec<_> = problems.iter().map(|p| p.rule.clone()).collect();
    let expected: Vec<_> = (0..20).map(|n| format!("bad-{n:02}")).collect();
    assert_eq!(order, expected);
}

#[test]
fn sixty_defects_report_fifty_and_count_the_rest() {
    let rules: Vec<String> = (0..60)
        .map(|n| {
            valid_rule(&format!("bad-{n:02}"))
                .replace("severity = \"high\"", "severity = \"severe\"")
        })
        .collect();
    let problems = problems_of(&file_of(&rules));
    assert_eq!(problems.len(), MAX_PROBLEMS + 1);
    let last = problems.last().expect("a last problem");
    assert_eq!(last.kind, Truncated);
    assert_eq!(last.to_string(), "... and 10 more");
}

#[test]
fn a_valid_rule_next_to_a_bad_one_does_not_hide_the_bad_one() {
    let text = file_of(&[
        valid_rule("good-rule"),
        valid_rule("bad-rule").replace("language = \"java\"", "language = \"cobol\""),
    ]);
    assert_problem(&problems_of(&text), BadValue, "bad-rule", Some("language"));
    assert!(load(&file_of(&[valid_rule("good-rule")])).is_ok());
}

#[test]
fn an_example_path_that_could_leave_the_corpus_is_refused() {
    // In TOML a double backslash is one backslash; a lone `\b` would be a backspace.
    for path in [
        "../secret",
        "/etc/passwd",
        "C:/x",
        "a\\\\b",
        "a\\b",
        "a//b",
        " a",
    ] {
        let text = with_change(
            "positive = [\"java/sample-rule/positive-01.java\"]",
            &format!("positive = [\"{path}\"]"),
        );
        assert_problem(&problems_of(&text), BadValue, RULE, Some("positive"));
    }
}

#[test]
fn an_empty_context_word_is_refused() {
    let text = with_change(
        "kind = \"regex\"\n",
        "kind = \"regex\"\ncontext_any = [\"KeyPairGenerator\", \"  \"]\n",
    );
    assert_problem(
        &problems_of(&text),
        BadValue,
        RULE,
        Some("pattern.context_any"),
    );
}

#[test]
fn an_empty_recommendation_is_refused() {
    let text = with_change("Read it from configuration.", "   ");
    assert_problem(&problems_of(&text), BadValue, RULE, Some("recommendation"));
}
