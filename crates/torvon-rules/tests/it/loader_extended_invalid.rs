//! Each refusal of the extended format names the rule and the field.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::toml_samples;

use toml_samples::{
    assert_problem, changed, file_of, problems_of, valid_rule, EXTENDED_RULE, SECRET_RULE,
    VARIANT_RULE,
};
use torvon_rules::load_rules;
use torvon_rules::ProblemKind::{
    BadPattern, BadValue, Inconsistent, MissingField, OverLimit, UnknownField,
};

const EXTENDED: &str = "hardcoded-key-length-java";
const SECRET: &str = "hardcoded-private-key-java";

fn extended_with(from: &str, to: &str) -> String {
    changed(EXTENDED_RULE, from, to)
}

fn secret_with(from: &str, to: &str) -> String {
    changed(SECRET_RULE, from, to)
}

#[test]
fn an_unknown_anti_pattern_is_refused() {
    let text = extended_with(
        "asset = \"algorithm\"",
        "asset = \"algorithm\"
anti_pattern = \"hardcoded-nothing\"",
    );
    assert_problem(
        &problems_of(&text),
        BadValue,
        EXTENDED,
        Some("anti_pattern"),
    );
}

#[test]
fn a_scope_that_cannot_match_the_language_is_refused() {
    let text = extended_with("files = [\"*.java\"]", "files = [\"*.py\"]");
    assert_problem(&problems_of(&text), BadValue, EXTENDED, Some("files"));
}

#[test]
fn a_scope_entry_with_a_path_separator_or_too_many_entries_is_refused() {
    let separator = extended_with("files = [\"*.java\"]", "files = [\"src/*.java\"]");
    assert_problem(&problems_of(&separator), BadValue, EXTENDED, Some("files"));
    let many: Vec<String> = (0..17).map(|n| format!("\"A{n}.java\"")).collect();
    let text = extended_with(
        "files = [\"*.java\"]",
        &format!("files = [{}]", many.join(", ")),
    );
    assert_problem(
        &problems_of(&text),
        torvon_rules::ProblemKind::OverLimit,
        EXTENDED,
        Some("files"),
    );
}

#[test]
fn the_old_context_key_is_refused_with_the_new_names() {
    let text = extended_with(
        "context_any = [\"KeyPairGenerator\", \"RSAKeyGenParameterSpec\"]",
        "context = [\"KeyPairGenerator\"]",
    );
    let problems = problems_of(&text);
    assert_problem(&problems, UnknownField, EXTENDED, Some("pattern.context"));
    let message = problems
        .iter()
        .find(|p| p.field.as_deref() == Some("pattern.context"))
        .expect("the problem")
        .to_string();
    assert!(message.contains("context_any") && message.contains("context_all"));
}

#[test]
fn blank_context_words_are_refused() {
    let text = extended_with(
        "context_all = [\"java.security\"]",
        "context_all = [\"  \"]",
    );
    assert_problem(
        &problems_of(&text),
        BadValue,
        EXTENDED,
        Some("pattern.context_all"),
    );
}

#[test]
fn a_secret_rule_without_redaction_is_refused() {
    let off = secret_with("redact = true", "redact = false");
    assert_problem(&problems_of(&off), Inconsistent, SECRET, Some("redact"));
    let absent = secret_with("redact = true\n", "").replace("search = \"everywhere\"\n", "");
    assert_problem(&problems_of(&absent), Inconsistent, SECRET, Some("redact"));
}

#[test]
fn a_key_or_certificate_asset_needs_redaction_even_without_an_anti_pattern() {
    for asset in ["key", "certificate"] {
        let text = secret_with("asset = \"key\"", &format!("asset = \"{asset}\""))
            .replace("anti_pattern = \"hardcoded-private-key\"\n", "")
            .replace("redact = true", "redact = false")
            .replace("search = \"everywhere\"\n", "");
        assert_problem(&problems_of(&text), Inconsistent, SECRET, Some("redact"));
    }
}

#[test]
fn a_redacted_rule_cannot_have_a_size_band() {
    let band = "\n[rule.severity_by_key_size]\nbelow = 2048\nseverity = \"high\"\n";
    let text = secret_with("\n[rule.pattern]", &format!("{band}\n[rule.pattern]"));
    assert_problem(
        &problems_of(&text),
        Inconsistent,
        SECRET,
        Some("severity_by_key_size"),
    );
}

#[test]
fn a_wide_search_needs_redaction() {
    let text = extended_with("search = \"code\"", "search = \"everywhere\"");
    assert_problem(&problems_of(&text), Inconsistent, EXTENDED, Some("search"));
}

#[test]
fn an_unknown_search_value_is_refused() {
    let text = extended_with("search = \"code\"", "search = \"comments\"");
    assert_problem(&problems_of(&text), BadValue, EXTENDED, Some("search"));
}

#[test]
fn the_asset_is_required_and_must_be_known() {
    let missing = extended_with("asset = \"algorithm\"\n", "");
    assert_problem(
        &problems_of(&missing),
        MissingField,
        EXTENDED,
        Some("asset"),
    );
    let unknown = extended_with("asset = \"algorithm\"", "asset = \"secret\"");
    assert_problem(&problems_of(&unknown), BadValue, EXTENDED, Some("asset"));
}

#[test]
fn a_primitive_belongs_to_an_algorithm_asset_only() {
    let kept = extended_with("asset = \"algorithm\"", "asset = \"protocol\"");
    assert_problem(&problems_of(&kept), BadValue, EXTENDED, Some("primitive"));
    let missing = extended_with("primitive = \"pke\"\n", "");
    assert_problem(
        &problems_of(&missing),
        MissingField,
        EXTENDED,
        Some("primitive"),
    );
    let unknown = extended_with("primitive = \"pke\"", "primitive = \"magic\"");
    assert_problem(
        &problems_of(&unknown),
        BadValue,
        EXTENDED,
        Some("primitive"),
    );
}

#[test]
fn a_status_needs_a_track_and_the_two_must_agree() {
    let no_track = extended_with("track = \"B\"\n", "");
    assert_problem(
        &problems_of(&no_track),
        Inconsistent,
        EXTENDED,
        Some("status"),
    );
    let a_forgeable = extended_with("track = \"B\"", "track = \"A\"");
    assert_problem(
        &problems_of(&a_forgeable),
        Inconsistent,
        EXTENDED,
        Some("status"),
    );
    let b_collectable = extended_with(
        "status = \"forgeable-long-lived\"",
        "status = \"collectable\"",
    );
    assert_problem(
        &problems_of(&b_collectable),
        Inconsistent,
        EXTENDED,
        Some("status"),
    );
}

#[test]
fn an_algorithm_filter_needs_a_query_rule_and_a_valid_expression() {
    let regex_rule = changed(
        &valid_rule("sample-rule"),
        "algorithm = \"RSA\"\n",
        "algorithm = \"RSA\"\nalgorithm_match = 'RSA'\n",
    );
    assert_problem(
        &problems_of(&regex_rule),
        Inconsistent,
        "sample-rule",
        Some("algorithm_match"),
    );
    let broken = extended_with(
        "algorithm = \"RSA\"\n",
        "algorithm = \"RSA\"\nalgorithm_match = '(unclosed'\n",
    );
    assert_problem(
        &problems_of(&broken),
        torvon_rules::ProblemKind::BadPattern,
        EXTENDED,
        Some("algorithm_match"),
    );
}

#[test]
fn a_regex_rule_needs_an_algorithm() {
    let text = changed(&valid_rule("sample-rule"), "algorithm = \"RSA\"\n", "");
    assert_problem(
        &problems_of(&text),
        MissingField,
        "sample-rule",
        Some("algorithm"),
    );
}

#[test]
fn a_size_band_needs_a_query_a_static_algorithm_and_a_different_severity() {
    let regex = extended_with("kind = \"query\"", "kind = \"regex\"")
        .replace(
            "expression = '''(method_invocation name: (identifier) @n arguments: (argument_list (decimal_integer_literal) @key_size)) @finding'''",
            "expression = '''initialize\\(\\s*\\d+\\s*\\)'''",
        );
    assert_problem(
        &problems_of(&regex),
        Inconsistent,
        EXTENDED,
        Some("severity_by_key_size"),
    );
    let aes = extended_with("algorithm = \"RSA\"", "algorithm = \"AES\"");
    assert_problem(
        &problems_of(&aes),
        Inconsistent,
        EXTENDED,
        Some("severity_by_key_size"),
    );
    let same = extended_with(
        "severity = \"high\"\n\n[rule.pattern]",
        "severity = \"medium\"\n\n[rule.pattern]",
    );
    assert_problem(
        &problems_of(&same),
        Inconsistent,
        EXTENDED,
        Some("severity_by_key_size"),
    );
    let zero = extended_with("below = 2048", "below = 0");
    assert_problem(
        &problems_of(&zero),
        BadValue,
        EXTENDED,
        Some("severity_by_key_size.below"),
    );
    let huge = extended_with("below = 2048", "below = 70000");
    assert_problem(
        &problems_of(&huge),
        BadValue,
        EXTENDED,
        Some("severity_by_key_size.below"),
    );
}

#[test]
fn example_paths_must_follow_the_corpus_convention() {
    let wrong_rule = extended_with(
        "positive = [\"java/hardcoded-key-length-java/positive-01.java\"]",
        "positive = [\"java/another-rule/positive-01.java\"]",
    );
    assert_problem(
        &problems_of(&wrong_rule),
        BadValue,
        EXTENDED,
        Some("positive"),
    );
    let wrong_kind = extended_with(
        "positive = [\"java/hardcoded-key-length-java/positive-01.java\"]",
        "positive = [\"java/hardcoded-key-length-java/negative-01.java\"]",
    );
    assert_problem(
        &problems_of(&wrong_kind),
        BadValue,
        EXTENDED,
        Some("positive"),
    );
    let wrong_language = extended_with(
        "negative = [\"java/hardcoded-key-length-java/negative-01.java\"]",
        "negative = [\"go/hardcoded-key-length-java/negative-01.go\"]",
    );
    assert_problem(
        &problems_of(&wrong_language),
        BadValue,
        EXTENDED,
        Some("negative"),
    );
    let wrong_number = extended_with("positive-01.java", "positive-1.java");
    assert_problem(
        &problems_of(&wrong_number),
        BadValue,
        EXTENDED,
        Some("positive"),
    );
    let wrong_extension = extended_with("positive-01.java", "positive-01.txt");
    assert_problem(
        &problems_of(&wrong_extension),
        BadValue,
        EXTENDED,
        Some("positive"),
    );
}

#[test]
fn a_rule_in_a_file_named_for_another_language_is_refused() {
    let text = file_of(&[valid_rule("sample-rule")]);
    let problems = load_rules(&[("go.toml", text.as_bytes())])
        .expect_err("a Java rule in go.toml must be refused");
    assert_problem(&problems, BadValue, "sample-rule", Some("language"));
}

const VARIANT: &str = "key-sample-ts";
const LAST_ENTRY: &str = "[[rule.by_algorithm]]
match = 'x25519'
track = \"A\"
status = \"collectable\"
primitive = \"key-agree\"
";
const CONTEXT: &str = "context_any = [\"generateKeyPair\"]";

fn variant_with(from: &str, to: &str) -> String {
    changed(VARIANT_RULE, from, to)
}

fn with_last_entry(entry: &str) -> String {
    variant_with(LAST_ENTRY, entry)
}

fn refused_entry(entry: &str, kind: torvon_rules::ProblemKind, field: &str) {
    assert_problem(
        &problems_of(&with_last_entry(entry)),
        kind,
        VARIANT,
        Some(field),
    );
}

#[test]
fn a_per_algorithm_entry_needs_known_keys_a_match_and_a_value() {
    let unknown = format!("{LAST_ENTRY}weight = 2\n");
    refused_entry(&unknown, UnknownField, "by_algorithm.weight");
    let no_match = LAST_ENTRY.replace("match = 'x25519'\n", "");
    refused_entry(&no_match, MissingField, "by_algorithm.match");
    refused_entry(
        "[[rule.by_algorithm]]\nmatch = 'x25519'\n",
        MissingField,
        "by_algorithm",
    );
}

#[test]
fn a_per_algorithm_match_must_compile_and_fit() {
    let broken = LAST_ENTRY.replace("'x25519'", "'('");
    refused_entry(&broken, BadPattern, "by_algorithm.match");
    let long = LAST_ENTRY.replace("'x25519'", &format!("'{}'", "a".repeat(16_385)));
    refused_entry(&long, OverLimit, "by_algorithm.match");
}

#[test]
fn per_algorithm_entries_need_a_captured_algorithm() {
    let fixed = variant_with("(string) @algorithm", "(string) @name").replacen(
        "primitive = \"unknown\"\n",
        "primitive = \"unknown\"\nalgorithm = \"RSA\"\n",
        1,
    );
    assert_problem(
        &problems_of(&fixed),
        Inconsistent,
        VARIANT,
        Some("by_algorithm"),
    );
}

#[test]
fn a_per_algorithm_track_and_status_must_agree() {
    let no_track = "[[rule.by_algorithm]]\nmatch = 'x25519'\nstatus = \"collectable\"\n";
    refused_entry(no_track, Inconsistent, "by_algorithm");
    let b_collectable = LAST_ENTRY.replace("track = \"A\"", "track = \"B\"");
    refused_entry(&b_collectable, Inconsistent, "by_algorithm");
}

#[test]
fn a_per_algorithm_track_or_status_must_suit_the_mark() {
    let marked = |pqc: &str, entry: &str| {
        let rule = VARIANT_RULE
            .replace(
                "pqc = \"vulnerable\"\nfamily = \"rsa\"\n",
                &format!("pqc = \"{pqc}\"\n"),
            )
            .replace(LAST_ENTRY, entry);
        file_of(&[rule])
    };
    let track_only = "[[rule.by_algorithm]]\nmatch = 'x25519'\ntrack = \"A\"\n";
    let not_flagged = marked("not-flagged", track_only);
    assert_problem(
        &problems_of(&not_flagged),
        Inconsistent,
        VARIANT,
        Some("by_algorithm"),
    );
    let post_quantum = marked("post-quantum", LAST_ENTRY);
    assert_problem(
        &problems_of(&post_quantum),
        Inconsistent,
        VARIANT,
        Some("by_algorithm"),
    );
}

#[test]
fn a_per_algorithm_primitive_needs_an_algorithm_asset() {
    let protocol = variant_with(
        "asset = \"algorithm\"\nprimitive = \"unknown\"\n",
        "asset = \"protocol\"\n",
    );
    assert_problem(
        &problems_of(&protocol),
        BadValue,
        VARIANT,
        Some("by_algorithm"),
    );
}

#[test]
fn a_rule_has_at_most_thirty_two_per_algorithm_entries() {
    let many = "[[rule.by_algorithm]]\nmatch = 'x'\ntrack = \"B\"\n".repeat(32);
    refused_entry(&format!("{LAST_ENTRY}{many}"), OverLimit, "by_algorithm");
}

#[test]
fn imports_belong_to_typescript_and_javascript_rules() {
    let java = extended_with(
        "context_all = [\"java.security\"]",
        "context_all = [\"java.security\"]\nimports = [\"node-forge\"]",
    );
    assert_problem(
        &problems_of(&java),
        Inconsistent,
        EXTENDED,
        Some("pattern.imports"),
    );
}

#[test]
fn imports_must_be_npm_package_names() {
    for list in ["[]", "[\"not a name\"]", "[\"@scope\"]", "[\"a/b\"]", "[1]"] {
        let text = variant_with(CONTEXT, &format!("{CONTEXT}\nimports = {list}"));
        assert_problem(
            &problems_of(&text),
            BadValue,
            VARIANT,
            Some("pattern.imports"),
        );
    }
}
