//! A file with none of the words the rules need is not parsed; a rule with no word turns the
//! skip off for its language. The skip never hides a file a rule could match.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_detect::{LanguageEngine, Limits, SourceLanguage};
use torvon_rules::{load_rules, RuleSet};

fn rule(id: &str, context: &str) -> String {
    format!(
        r#"
[[rule]]
id = "{id}"
language = "java"
pqc = "not-flagged"
severity = "high"
asset = "algorithm"
primitive = "hash"
algorithm = "MD5"
recommendation = "r"
positive = ["java/{id}/positive-01.java"]
negative = ["java/{id}/negative-01.java"]
[rule.pattern]
kind = "regex"
expression = '''getInstance\("MD5"\)'''
{context}
"#
    )
}

fn engine(rules: &[String]) -> LanguageEngine {
    let text = format!("schema = 1\n{}", rules.join("\n"));
    let set = load_rules(&[("java.toml", text.as_bytes())]).expect("valid rules");
    let rules: Vec<_> = set.rules().iter().collect();
    LanguageEngine::new(SourceLanguage::Java, &rules).expect("compiles")
}

const BROKEN: &str = "class A { void f( {\n";

#[test]
fn a_file_without_any_word_is_not_parsed_even_when_it_is_broken() {
    let engine = engine(&[rule("with-words", "context_any = [\"MessageDigest\"]")]);
    let found = engine.analyze("A.java", BROKEN.as_bytes(), &Limits::default());
    assert!(!found.parsed);
    assert!(!found.parse_errors);
    assert!(found.findings.is_empty());
}

#[test]
fn a_file_with_a_word_is_parsed_and_searched() {
    let engine = engine(&[rule("with-words", "context_any = [\"MessageDigest\"]")]);
    let source = "class A { Object o = MessageDigest.getInstance(\"MD5\"); }\n";
    let found = engine.analyze("A.java", source.as_bytes(), &Limits::default());
    assert!(found.parsed);
    assert_eq!(found.findings.len(), 1);
}

#[test]
fn a_word_only_in_a_comment_still_gets_the_file_parsed_but_the_rule_does_not_fire() {
    let engine = engine(&[rule("with-words", "context_any = [\"MessageDigest\"]")]);
    let source = "// MessageDigest\nclass A { Object o = Other.getInstance(\"MD5\"); }\n";
    let found = engine.analyze("A.java", source.as_bytes(), &Limits::default());
    assert!(found.parsed);
    assert!(found.findings.is_empty());
}

#[test]
fn a_rule_with_no_word_turns_the_skip_off() {
    let engine = engine(&[
        rule("with-words", "context_any = [\"MessageDigest\"]"),
        rule("without-words", ""),
    ]);
    let found = engine.analyze("A.java", BROKEN.as_bytes(), &Limits::default());
    assert!(found.parsed);
    assert!(found.parse_errors);
}

#[test]
fn context_all_uses_its_first_word_as_the_necessary_one() {
    let engine = engine(&[rule("needs-both", "context_all = [\"Alpha\", \"Beta\"]")]);
    assert!(
        !engine
            .analyze("A.java", b"class Beta {}", &Limits::default())
            .parsed
    );
    assert!(
        engine
            .analyze("A.java", b"class Alpha {}", &Limits::default())
            .parsed
    );
}

#[test]
fn the_words_of_all_rules_are_alternatives() {
    let engine = engine(&[
        rule("first", "context_any = [\"AlphaWord\"]"),
        rule("second", "context_any = [\"BetaWord\"]"),
    ]);
    for word in ["AlphaWord", "BetaWord"] {
        let source = format!("class {word} {{}}\n");
        assert!(
            engine
                .analyze("A.java", source.as_bytes(), &Limits::default())
                .parsed,
            "{word}"
        );
    }
    assert!(
        !engine
            .analyze("A.java", b"class Other {}", &Limits::default())
            .parsed
    );
}
