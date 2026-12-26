//! A key size sits on the asset that names its algorithm, and only when the code proves that
//! both belong to the same key.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_detect::{LanguageEngine, Limits, SourceLanguage};
use torvon_rules::{builtin_rules, Language, RuleSet};

use crate::support;

/// Line, algorithm and key size of one finding.
type Row = (u32, String, Option<u32>);

fn rows(language: SourceLanguage, rules: Language, path: &str, source: &str) -> Vec<Row> {
    let set = builtin_rules().expect("the catalogue loads");
    let mut code = set.for_languages(&[rules]);
    code.retain(|rule| rule.grammar.is_none());
    let engine = LanguageEngine::new(language, &code).expect("compiles");
    let mut rows: Vec<Row> = engine
        .analyze(path, source.as_bytes(), &Limits::default())
        .findings
        .into_iter()
        .map(|f| (f.line, f.algorithm, f.key_size))
        .collect();
    rows.sort();
    rows
}

fn row(line: u32, algorithm: &str, size: Option<u32>) -> Row {
    (line, algorithm.to_string(), size)
}

/// The rows of a Java method body; its first statement is on line 3.
fn java(members: &str, parameters: &str, body: &str) -> Vec<Row> {
    let source =
        format!("class A {{ {members}\nvoid f({parameters}) throws Exception {{\n{body}\n}} }}\n");
    rows(SourceLanguage::Java, Language::Java, "A.java", &source)
}

/// The rows of one JavaScript statement and of its TypeScript twin, which must agree.
fn script(statement: &str) -> Vec<Row> {
    let source = format!("const crypto = require(\"crypto\");\n{statement}\n");
    let js = rows(SourceLanguage::Js, Language::Js, "a.js", &source);
    let ts = rows(SourceLanguage::Ts, Language::Ts, "a.ts", &source);
    assert_eq!(js, ts, "{statement}");
    js
}

/// The rows of a C# method body on line 3.
fn csharp(body: &str) -> Vec<Row> {
    let source =
        format!("using System.Security.Cryptography;\nclass A {{ void F() {{\n{body}\n}} }}\n");
    rows(SourceLanguage::Csharp, Language::Csharp, "A.cs", &source)
}

const GENERATOR: &str = "KeyPairGenerator g = KeyPairGenerator.getInstance(\"RSA\");";

#[test]
fn a_java_generator_and_its_size_are_one_key() {
    let found = java("", "", &format!("{GENERATOR}\ng.initialize(1024);"));
    assert_eq!(
        found,
        [row(3, "RSA", Some(1024)), row(4, "RSA", Some(1024))]
    );
    let found = java(
        "",
        "",
        "KeyGenerator k = KeyGenerator.getInstance(\"AES\");\nk.init(128);",
    );
    assert_eq!(found, [row(3, "AES", Some(128)), row(4, "AES", Some(128))]);
}

#[test]
fn a_same_file_constant_names_the_generator() {
    let found = java(
        "static final String ALG = \"RSA\";",
        "",
        "KeyPairGenerator g = KeyPairGenerator.getInstance(ALG);\ng.initialize(1024);",
    );
    assert_eq!(
        found,
        [row(3, "RSA", Some(1024)), row(4, "RSA", Some(1024))]
    );
}

#[test]
fn two_methods_that_both_use_g_keep_their_own_sizes() {
    let source = "class A {\n\
        void a() throws Exception { KeyPairGenerator g = KeyPairGenerator.getInstance(\"RSA\"); g.initialize(2048); }\n\
        void b() throws Exception { KeyPairGenerator g = KeyPairGenerator.getInstance(\"EC\"); g.initialize(256); }\n\
        }\n";
    let found = rows(SourceLanguage::Java, Language::Java, "A.java", source);
    let expected = [
        row(2, "RSA", Some(2048)),
        row(2, "RSA", Some(2048)),
        row(3, "EC", Some(256)),
        row(3, "EC", Some(256)),
    ];
    assert_eq!(found, expected);
}

/// The size stays on `unspecified` and the generator keeps no size, as before.
fn assert_not_joined(parameters: &str, body: &str) {
    let found = java("KeyPairGenerator field;", parameters, body);
    assert!(
        found
            .iter()
            .all(|(_, a, size)| (a == "unspecified") == size.is_some()),
        "{body}: {found:?}"
    );
}

#[test]
fn java_cases_that_are_not_proof_are_not_joined() {
    assert_not_joined(
        "String name",
        "KeyPairGenerator g = KeyPairGenerator.getInstance(name);\ng.initialize(1024);",
    );
    assert_not_joined("KeyPairGenerator g", "g.initialize(1024);");
    assert_not_joined(
        "",
        "field = KeyPairGenerator.getInstance(\"RSA\");\nfield.initialize(1024);",
    );
    assert_not_joined(
        "KeyPairGenerator other",
        &format!("{GENERATOR}\ng.initialize(1024);\ng = other;"),
    );
    assert_not_joined(
        "boolean strong",
        &format!("{GENERATOR}\ng.initialize(1024);\nif (strong) {{ g.initialize(4096); }}"),
    );
    assert_not_joined(
        "int bits",
        &format!("{GENERATOR}\ng.initialize(1024);\ng.initialize(bits);"),
    );
}

#[test]
fn a_script_call_joins_its_type_and_modulus_length() {
    let found = script("crypto.generateKeyPairSync(\"rsa\", { modulusLength: 1024 });");
    assert_eq!(
        found,
        [row(2, "rsa", Some(1024)), row(2, "rsa", Some(1024))]
    );
}

#[test]
fn a_divisor_length_is_not_the_size_of_the_key() {
    let found = script("crypto.generateKeyPairSync(\"dsa\", { divisorLength: 224 });");
    assert_eq!(
        found,
        [row(2, "dsa", None), row(2, "unspecified", Some(224))]
    );
    for options in [
        "{ modulusLength: 2048, divisorLength: 224 }",
        "{ divisorLength: 224, modulusLength: 2048 }",
    ] {
        let found = script(&format!("crypto.generateKeyPairSync(\"dsa\", {options});"));
        assert_eq!(
            found,
            [row(2, "dsa", Some(2048)), row(2, "dsa", Some(2048))],
            "{options}"
        );
    }
}

#[test]
fn a_chained_call_does_not_lend_its_algorithm() {
    let found =
        csharp("RSA.Create(1024).Dispose(); var other = RSA.Create(); other.KeySize = 1024;");
    assert!(
        found.contains(&row(3, "unspecified", Some(1024))),
        "{found:?}"
    );
    assert!(found.contains(&row(3, "RSA", Some(1024))), "{found:?}");
    assert!(found.contains(&row(3, "RSA", None)), "{found:?}");
}

#[test]
fn a_csharp_size_argument_belongs_to_the_named_algorithm() {
    for (body, name) in [
        ("var r = RSA.Create(1024);", "RSA"),
        (
            "var r = new RSACryptoServiceProvider(1024);",
            "RSACryptoServiceProvider",
        ),
    ] {
        assert_eq!(
            csharp(body),
            [row(3, name, Some(1024)), row(3, name, Some(1024))],
            "{body}"
        );
    }
}

#[test]
fn two_sizes_in_one_file_stay_on_their_own_keys() {
    let found = csharp("var a = RSA.Create(1024);\nvar b = RSA.Create(2048);");
    let expected = [
        row(3, "RSA", Some(1024)),
        row(3, "RSA", Some(1024)),
        row(4, "RSA", Some(2048)),
        row(4, "RSA", Some(2048)),
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_same_tree_scanned_twice_gives_the_same_output() {
    let first = support::scan(&support::tree("cbom-assets")).content;
    let second = support::scan(&support::tree("cbom-assets")).content;
    assert_eq!(first, second);
}

#[test]
fn many_sizes_in_one_block_are_bound_in_one_pass() {
    let calls = "g.initialize(2048);\n".repeat(5000);
    let found = java("", "", &format!("{GENERATOR}\n{calls}"));
    assert_eq!(found.len(), 5001);
    assert!(found
        .iter()
        .all(|row| row.1 == "RSA" && row.2 == Some(2048)));
}

#[test]
fn a_parameter_does_not_take_the_value_of_a_constant_with_its_name() {
    let body = format!("{GENERATOR}\ng.initialize(keySize);");
    let found = java("void a() { int keySize = 1024; }", "int keySize", &body);
    assert!(
        found.iter().all(|row| row.1 != "RSA" || row.2.is_none()),
        "{found:?}"
    );
}

#[test]
fn a_rule_that_reads_its_own_size_ignores_a_parameter_too() {
    let body = "void b(int size) { new java.security.spec.RSAKeyGenParameterSpec((size), null); }";
    let found = java(
        &format!("void a() {{ int size = 1024; }}\n{body}"),
        "",
        "Runnable r = null;",
    );
    assert!(found.iter().all(|row| row.2 != Some(1024)), "{found:?}");
}

#[test]
fn a_loop_variable_does_not_take_the_value_of_a_constant_with_its_name() {
    let body = format!("for (int bits : new int[0]) {{ {GENERATOR}\ng.initialize(bits); }}");
    let found = java("void a() { int bits = 1024; }", "", &body);
    assert!(found.iter().all(|row| row.2 != Some(1024)), "{found:?}");
}
