//! The engine finds what rules describe in Java source, and only in code.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_cbom::IncompleteReason;
use torvon_detect::{LanguageEngine, Limits, SourceLanguage};
use torvon_rules::{load_rules, RuleSet};

const RULES: &str = r#"schema = 1

[[rule]]
id = "key-length-java"
language = "java"
pqc = "not-flagged"
severity = "high"
asset = "algorithm"
primitive = "pke"
algorithm = "RSA"
recommendation = "r"
positive = ["java/key-length-java/positive-01.java"]
negative = ["java/key-length-java/negative-01.java"]
[rule.pattern]
kind = "query"
expression = '''(method_invocation name: (identifier) @n (#eq? @n "initialize") arguments: (argument_list . (decimal_integer_literal) @key_size)) @finding'''
context_any = ["KeyPairGenerator"]

[[rule]]
id = "protocol-java"
language = "java"
pqc = "not-flagged"
severity = "critical"
asset = "protocol"
recommendation = "r"
positive = ["java/protocol-java/positive-01.java"]
negative = ["java/protocol-java/negative-01.java"]
[rule.pattern]
kind = "query"
expression = '''(method_invocation object: (identifier) @o name: (identifier) @m arguments: (argument_list . (string_literal) @algorithm) (#eq? @o "SSLContext") (#eq? @m "getInstance") (#match? @algorithm "^\"(SSL|TLS)[A-Za-z0-9.]*\"$")) @finding'''

[[rule]]
id = "private-key-java"
language = "java"
pqc = "not-flagged"
severity = "critical"
asset = "key"
algorithm = "private-key"
redact = true
search = "everywhere"
recommendation = "r"
positive = ["java/private-key-java/positive-01.java"]
negative = ["java/private-key-java/negative-01.java"]
[rule.pattern]
kind = "regex"
expression = '''-----BEGIN[ A-Z]*PRIVATE KEY-----'''

[[rule]]
id = "hash-text-java"
language = "java"
pqc = "not-flagged"
severity = "medium"
asset = "algorithm"
primitive = "hash"
algorithm = "MD5"
recommendation = "r"
positive = ["java/hash-text-java/positive-01.java"]
negative = ["java/hash-text-java/negative-01.java"]
[rule.pattern]
kind = "regex"
expression = '''MessageDigest\.getInstance\("MD5"\)'''
context_any = ["java.security"]
"#;

fn engine() -> LanguageEngine {
    let set = load_rules(&[("java.toml", RULES.as_bytes())]).expect("valid rules");
    let rules: Vec<_> = set.rules().iter().collect();
    LanguageEngine::new(SourceLanguage::Java, &rules).expect("compiles")
}

fn ids(source: &str) -> Vec<(String, u32)> {
    let found = engine().analyze("src/A.java", source.as_bytes(), &Limits::default());
    found
        .findings
        .iter()
        .map(|f| (f.rule.id.clone(), f.line))
        .collect()
}

#[test]
fn a_call_with_a_literal_key_size_is_found_with_its_size_and_line() {
    let source = "import java.security.KeyPairGenerator;\nclass A {\n  void f() {\n    kpg.initialize(1024);\n  }\n}\n";
    let found = engine().analyze("A.java", source.as_bytes(), &Limits::default());
    assert_eq!(found.findings.len(), 1);
    let finding = &found.findings[0];
    assert_eq!(finding.rule.id, "key-length-java");
    assert_eq!(finding.line, 4);
    assert_eq!(finding.key_size, Some(1024));
    assert_eq!(finding.algorithm, "RSA");
}

#[test]
fn a_non_literal_key_size_is_not_a_finding() {
    let source = "import java.security.KeyPairGenerator;\nclass A { void f(int bits) { kpg.initialize(bits); } }\n";
    assert!(ids(source).is_empty());
}

#[test]
fn the_same_call_in_a_comment_or_a_string_does_not_fire_a_query_rule() {
    let source = "import java.security.KeyPairGenerator;\nclass A {\n  // kpg.initialize(1024);\n  /* kpg.initialize(1024); */\n  String s = \"kpg.initialize(1024);\";\n}\n";
    assert!(ids(source).is_empty());
}

#[test]
fn a_context_word_that_appears_only_in_a_comment_does_not_count() {
    let source = "// KeyPairGenerator\nclass A { void f() { kpg.initialize(2048); } }\n";
    assert!(ids(source).is_empty());
    let with_code = "class A { KeyPairGenerator k; void f() { kpg.initialize(2048); } }\n";
    assert_eq!(ids(with_code), [("key-length-java".to_string(), 1)]);
}

#[test]
fn a_protocol_literal_is_found_and_its_name_is_the_algorithm() {
    let source = "class A { void f() throws Exception {\n SSLContext c = SSLContext.getInstance(\"TLSv1.2\");\n } }\n";
    let found = engine().analyze("A.java", source.as_bytes(), &Limits::default());
    assert_eq!(found.findings.len(), 1);
    assert_eq!(found.findings[0].algorithm, "TLSv1.2");
    assert_eq!(found.findings[0].line, 2);
}

#[test]
fn a_protocol_chosen_by_a_variable_or_another_class_is_not_found() {
    let source = "class A { void f(String p) throws Exception {\n SSLContext.getInstance(p);\n Other.getInstance(\"TLSv1.2\");\n } }\n";
    assert!(ids(source).is_empty());
}

#[test]
fn a_private_key_header_is_found_even_in_a_comment_and_carries_no_text() {
    let source = "class A {\n  // -----BEGIN RSA PRIVATE KEY-----\n  String k = \"-----BEGIN PRIVATE KEY-----\";\n}\n";
    let found = engine().analyze("A.java", source.as_bytes(), &Limits::default());
    let lines: Vec<u32> = found.findings.iter().map(|f| f.line).collect();
    assert_eq!(lines, [2, 3]);
    for finding in &found.findings {
        assert_eq!(finding.algorithm, "private-key");
        assert_eq!(finding.key_size, None);
    }
}

#[test]
fn a_regex_rule_in_code_mode_ignores_comments_but_sees_strings() {
    let comment = "import java.security.*;\n// MessageDigest.getInstance(\"MD5\")\nclass A {}\n";
    assert!(ids(comment).is_empty());
    let code =
        "import java.security.*;\nclass A { Object o = MessageDigest.getInstance(\"MD5\"); }\n";
    assert_eq!(ids(code), [("hash-text-java".to_string(), 2)]);
}

#[test]
fn two_rules_on_one_line_give_two_findings_in_rule_order() {
    let source = "import java.security.*;\nclass A { KeyPairGenerator k; void f() { k.initialize(1024); MessageDigest.getInstance(\"MD5\"); } }\n";
    let found = ids(source);
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|(_, line)| *line == 2));
}

#[test]
fn the_same_finding_twice_is_kept_once() {
    let source =
        "import java.security.*;\nclass A { void f() { MessageDigest.getInstance(\"MD5\"); } }\n";
    assert_eq!(ids(source).len(), 1);
}

#[test]
fn a_file_with_a_syntax_error_is_still_searched_and_flagged() {
    let source =
        "import java.security.*;\nclass A { void f( {\n MessageDigest.getInstance(\"MD5\");\n";
    let found = engine().analyze("A.java", source.as_bytes(), &Limits::default());
    assert!(found.parse_errors);
    assert_eq!(found.findings.len(), 1);
}

#[test]
fn a_byte_order_mark_does_not_count_as_an_error_or_move_lines() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(
        b"import java.security.*;\nclass A { Object o = MessageDigest.getInstance(\"MD5\"); }\n",
    );
    let found = engine().analyze("A.java", &bytes, &Limits::default());
    assert!(!found.parse_errors);
    assert_eq!(found.findings[0].line, 2);
}

#[test]
fn crlf_line_endings_and_non_utf8_bytes_in_a_comment_are_handled() {
    let mut bytes = b"import java.security.*;\r\n// caf\xe9 \xff\r\nclass A { Object o = MessageDigest.getInstance(\"MD5\"); }\r\n".to_vec();
    let found = engine().analyze("A.java", &bytes, &Limits::default());
    assert_eq!(found.findings.len(), 1);
    assert_eq!(found.findings[0].line, 3);
    bytes.clear();
    let empty = engine().analyze("A.java", &bytes, &Limits::default());
    assert!(empty.findings.is_empty());
}

#[test]
fn a_rule_runs_only_on_files_in_its_scope() {
    let source =
        "import java.security.*;\nclass A { Object o = MessageDigest.getInstance(\"MD5\"); }\n";
    let found = engine().analyze("src/A.txt", source.as_bytes(), &Limits::default());
    assert!(found.findings.is_empty());
}

#[test]
fn the_match_limit_stops_the_file_and_keeps_what_was_found() {
    let calls = "MessageDigest.getInstance(\"MD5\"); ".repeat(50);
    let source = format!("import java.security.*;\nclass A {{ void f() {{\n{calls}\n}} }}\n");
    let limits = Limits {
        matches: 5,
        ..Limits::default()
    };
    let found = engine().analyze("A.java", source.as_bytes(), &limits);
    assert_eq!(found.stopped, Some(IncompleteReason::MatchLimit));
}

#[test]
fn a_zero_time_limit_stops_the_file_with_the_time_reason() {
    let limits = Limits {
        time: std::time::Duration::ZERO,
        ..Limits::default()
    };
    let big = "class A { int x = 1; }\n".repeat(20_000);
    let found = engine().analyze("A.java", big.as_bytes(), &limits);
    assert_eq!(found.stopped, Some(IncompleteReason::TimeLimit));
}

const DEDUP_RULES: &str = r#"schema = 1

[[rule]]
id = "digest-weak-java"
language = "java"
pqc = "not-flagged"
severity = "medium"
asset = "algorithm"
primitive = "hash"
algorithm_match = '''(MD5|SHA1)'''
recommendation = "r"
positive = ["java/digest-weak-java/positive-01.java"]
negative = ["java/digest-weak-java/negative-01.java"]
[rule.pattern]
kind = "query"
expression = '''(method_invocation object: (identifier) @o name: (identifier) @m arguments: (argument_list . (string_literal) @algorithm) (#eq? @o "MessageDigest") (#eq? @m "getInstance")) @finding'''

[[rule]]
id = "hardcoded-algorithm-choice-java"
language = "java"
pqc = "not-flagged"
anti_pattern = "hardcoded-algorithm-choice"
severity = "high"
asset = "algorithm"
primitive = "unknown"
algorithm_match = '''[A-Za-z0-9/._+-]+'''
recommendation = "r"
positive = ["java/hardcoded-algorithm-choice-java/positive-01.java"]
negative = ["java/hardcoded-algorithm-choice-java/negative-01.java"]
[rule.pattern]
kind = "query"
expression = '''(method_invocation object: (identifier) @o name: (identifier) @m arguments: (argument_list . (string_literal) @algorithm) (#eq? @o "MessageDigest") (#eq? @m "getInstance")) @finding'''
"#;

fn dedup_ids(source: &str) -> Vec<String> {
    let set = load_rules(&[("java.toml", DEDUP_RULES.as_bytes())]).expect("valid rules");
    let rules: Vec<_> = set.rules().iter().collect();
    let engine = LanguageEngine::new(SourceLanguage::Java, &rules).expect("compiles");
    let found = engine.analyze("A.java", source.as_bytes(), &Limits::default());
    found.findings.iter().map(|f| f.rule.id.clone()).collect()
}

#[test]
fn a_specific_rule_on_a_call_silences_the_generic_rule_on_the_same_call() {
    let source = "class A { void f() { MessageDigest.getInstance(\"MD5\"); } }";
    assert_eq!(dedup_ids(source), ["digest-weak-java"]);
}

#[test]
fn the_generic_rule_still_fires_where_no_specific_rule_matches() {
    let source = "class A { void f() { MessageDigest.getInstance(\"SHA-256\"); } }";
    assert_eq!(dedup_ids(source), ["hardcoded-algorithm-choice-java"]);
}

#[test]
fn the_generic_rule_fires_on_a_call_the_specific_rule_does_not_match_even_on_the_same_line() {
    let source = "class A { void f() { MessageDigest.getInstance(\"MD5\"); MessageDigest.getInstance(\"SHA-256\"); } }";
    let mut ids = dedup_ids(source);
    ids.sort();
    assert_eq!(ids, ["digest-weak-java", "hardcoded-algorithm-choice-java"]);
}
