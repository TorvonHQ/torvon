//! The engine finds what rules describe in TypeScript, TSX and JavaScript source, and only in
//! code, with one rule text compiled for every grammar of its language.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_detect::{LanguageEngine, Limits, SourceLanguage, TreeSitterDetector};
use torvon_rules::{load_rules, Language, RuleSet};

const QUERY: &str = r#"(call_expression
  function: (member_expression property: (property_identifier) @m)
  arguments: (arguments (_) (object (pair key: (property_identifier) @k value: (number) @key_size)))
  (#eq? @m "generateKeyPairSync")
  (#eq? @k "modulusLength")) @finding"#;

fn rules_text(language: &str, extension: &str) -> String {
    format!(
        r#"schema = 1

[[rule]]
id = "key-length-{language}"
language = "{language}"
pqc = "not-flagged"
severity = "high"
asset = "algorithm"
primitive = "pke"
algorithm = "RSA"
recommendation = "r"
positive = ["{language}/key-length-{language}/positive-01.{extension}"]
negative = ["{language}/key-length-{language}/negative-01.{extension}"]
[rule.pattern]
kind = "query"
expression = '''{QUERY}'''
context_any = ["crypto"]
"#
    )
}

fn set(language: &str, extension: &str) -> impl RuleSet {
    let text = rules_text(language, extension);
    load_rules(&[("rules.toml", text.as_bytes())]).expect("valid rules")
}

fn engine(grammar: SourceLanguage, language: &str, extension: &str) -> LanguageEngine {
    let set = set(language, extension);
    let rules: Vec<_> = set.rules().iter().collect();
    LanguageEngine::new(grammar, &rules).expect("the shared query text compiles")
}

fn lines(engine: &LanguageEngine, path: &str, source: &str) -> Vec<(u32, Option<u32>)> {
    let found = engine.analyze(path, source.as_bytes(), &Limits::default());
    found
        .findings
        .iter()
        .map(|f| (f.line, f.key_size))
        .collect()
}

const CALL: &str = "crypto.generateKeyPairSync('rsa', { modulusLength: 1024 });";

#[test]
fn a_typescript_rule_finds_the_call_in_ts_and_in_tsx_around_jsx() {
    for (grammar, path, source) in [
        (
            SourceLanguage::Ts,
            "a.ts",
            format!("const x: number = 1;\n{CALL}\n"),
        ),
        (
            SourceLanguage::Tsx,
            "view.tsx",
            format!("const v = () => <div onClick={{() => {CALL}}}>hi</div>;\n"),
        ),
    ] {
        let engine = engine(grammar, "ts", "ts");
        let found = lines(&engine, path, &source);
        assert_eq!(found.len(), 1, "{path}: {found:?}");
        assert_eq!(found[0].1, Some(1024), "{path}");
    }
}

#[test]
fn a_javascript_rule_finds_the_call_in_js_and_in_jsx() {
    let engine = engine(SourceLanguage::Js, "js", "js");
    let plain = format!("const k = 1;\n{CALL}\n");
    assert_eq!(lines(&engine, "a.js", &plain), [(2, Some(1024))]);
    let jsx = format!("const v = () => <p onClick={{() => {CALL}}}>x</p>;\n");
    assert_eq!(lines(&engine, "v.jsx", &jsx).len(), 1);
}

#[test]
fn comments_strings_and_templates_do_not_fire_a_query_rule() {
    let engine = engine(SourceLanguage::Ts, "ts", "ts");
    let source = format!(
        "// {CALL}\n/* {CALL} */\nconst s = \"{CALL}\";\nconst t = `{CALL}`;\nconst crypto = 1;\n"
    );
    assert!(lines(&engine, "a.ts", &source).is_empty());
}

#[test]
fn a_rule_that_asks_for_a_number_literal_does_not_match_a_name() {
    let engine = engine(SourceLanguage::Ts, "ts", "ts");
    let source =
        "const BITS = 2048;\ncrypto.generateKeyPairSync('rsa', { modulusLength: BITS });\n";
    // This query asks for a `number` node. A rule that wants constants captures any
    // expression and lets the engine resolve it.
    assert!(lines(&engine, "a.ts", source).is_empty());
}

#[test]
fn the_detector_runs_a_ts_rule_on_ts_and_tsx_and_nothing_on_js() {
    let set = set("ts", "ts");
    let detector = TreeSitterDetector::new(&set).expect("compiles");
    let source = format!("{CALL}\n");
    let limits = Limits::default();
    for path in ["a.ts", "a.mts", "a.cts", "a.tsx"] {
        let found = detector
            .analyze_bytes(path, source.as_bytes(), &limits)
            .expect("an engine exists");
        assert_eq!(found.findings.len(), 1, "{path}");
    }
    for path in ["a.js", "a.jsx", "a.java", "types.d.ts"] {
        assert!(
            detector
                .analyze_bytes(path, source.as_bytes(), &limits)
                .is_none(),
            "{path}"
        );
    }
}

#[test]
fn the_rule_languages_name_the_grammars_that_serve_them() {
    assert_eq!(SourceLanguage::grammars_of(Language::Ts).len(), 2);
    assert_eq!(SourceLanguage::grammars_of(Language::Js).len(), 1);
}
