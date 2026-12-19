//! The engine finds what rules describe in C# source, in the file shapes of modern .NET.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_detect::{LanguageEngine, Limits, SourceLanguage, TreeSitterDetector};
use torvon_rules::{load_rules, RuleSet};

const RULES: &str = r#"schema = 1

[[rule]]
id = "key-length-csharp"
language = "csharp"
pqc = "not-flagged"
severity = "high"
asset = "algorithm"
primitive = "pke"
algorithm = "RSA"
recommendation = "r"
positive = ["csharp/key-length-csharp/positive-01.cs"]
negative = ["csharp/key-length-csharp/negative-01.cs"]
[rule.pattern]
kind = "query"
expression = '''(invocation_expression
  function: (member_access_expression expression: (identifier) @t name: (identifier) @m)
  arguments: (argument_list (argument (integer_literal) @key_size))
  (#eq? @t "RSA")
  (#eq? @m "Create")) @finding'''
context_any = ["RSA"]
"#;

fn engine() -> LanguageEngine {
    let set = load_rules(&[("rules.toml", RULES.as_bytes())]).expect("valid rules");
    let rules: Vec<_> = set.rules().iter().collect();
    LanguageEngine::new(SourceLanguage::Csharp, &rules).expect("the query compiles")
}

fn found(path: &str, source: &[u8]) -> Vec<(u32, Option<u32>)> {
    engine()
        .analyze(path, source, &Limits::default())
        .findings
        .iter()
        .map(|f| (f.line, f.key_size))
        .collect()
}

#[test]
fn a_call_is_found_with_a_file_scoped_namespace_and_with_top_level_statements() {
    let scoped = "using System.Security.Cryptography;\nnamespace App;\nclass K { void F() { var r = RSA.Create(512); } }\n";
    assert_eq!(found("K.cs", scoped.as_bytes()), [(3, Some(512))]);
    let top_level = "using System.Security.Cryptography;\nvar r = RSA.Create(512);\n";
    assert_eq!(found("Program.cs", top_level.as_bytes()), [(2, Some(512))]);
}

#[test]
fn modern_syntax_a_byte_order_mark_and_crlf_endings_parse_and_are_searched() {
    let source = "\u{feff}global using System;\r\nusing System.Security.Cryptography;\r\n\
         public record Key(int Size);\r\npublic partial class K\r\n{\r\n    \
         public void F() { RSA.Create(1024); }\r\n}\r\n";
    assert_eq!(found("K.cs", source.as_bytes()), [(6, Some(1024))]);
}

#[test]
fn a_call_in_a_comment_or_a_string_is_not_found() {
    let source = "using System.Security.Cryptography;\n// RSA.Create(512);\n\
         class K { string s = \"RSA.Create(512)\"; string v = @\"RSA.Create(512)\"; }\n";
    assert!(found("K.cs", source.as_bytes()).is_empty());
}

#[test]
fn only_a_cs_file_is_source() {
    assert_eq!(
        SourceLanguage::from_path("src/K.cs"),
        Some(SourceLanguage::Csharp)
    );
    for path in ["Views/Index.cshtml", "script.csx", "App.csproj"] {
        assert_eq!(SourceLanguage::from_path(path), None, "{path}");
    }
}

#[test]
fn the_detector_builds_an_engine_for_csharp_rules() {
    let set = load_rules(&[("rules.toml", RULES.as_bytes())]).expect("valid rules");
    assert!(TreeSitterDetector::new(&set).is_ok());
}
