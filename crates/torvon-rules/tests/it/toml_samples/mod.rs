//! Rule text built in memory for the loader tests.
#![allow(dead_code)] // each test file uses some of these builders, not all
#![allow(clippy::panic)] // test helper: a wrong expectation must fail loudly

use torvon_rules::{load_rules, LoadedRuleSet, ProblemKind, RuleProblem};

/// A complete, valid rule with the given id.
pub fn valid_rule(id: &str) -> String {
    format!(
        "[[rule]]\n\
         id = \"{id}\"\n\
         language = \"java\"\n\
         pqc = \"not-flagged\"\n\
         severity = \"high\"\n\
         asset = \"algorithm\"\n\
         primitive = \"pke\"\n\
         algorithm = \"RSA\"\n\
         recommendation = \"Read it from configuration.\"\n\
         positive = [\"java/{id}/positive-01.java\"]\n\
         negative = [\"java/{id}/negative-01.java\"]\n\
         \n\
         [rule.pattern]\n\
         kind = \"regex\"\n\
         expression = '''initialize\\(\\s*\\d+\\s*\\)'''\n\
         \n"
    )
}

/// A rule that uses every extended field, in the id `hardcoded-key-length-java`.
pub const EXTENDED_RULE: &str = r#"[[rule]]
id = "hardcoded-key-length-java"
language = "java"
pqc = "vulnerable"
family = "rsa"
severity = "medium"
asset = "algorithm"
primitive = "pke"
algorithm = "RSA"
track = "B"
status = "forgeable-long-lived"
files = ["*.java"]
redact = false
search = "code"
recommendation = "Read the key length from configuration."
references = ["sonar-cryptography catalogue"]
positive = ["java/hardcoded-key-length-java/positive-01.java"]
negative = ["java/hardcoded-key-length-java/negative-01.java"]

[rule.severity_by_key_size]
below = 2048
severity = "high"

[rule.pattern]
kind = "query"
expression = '''(method_invocation name: (identifier) @n arguments: (argument_list (decimal_integer_literal) @key_size)) @finding'''
context_any = ["KeyPairGenerator", "RSAKeyGenParameterSpec"]
context_all = ["java.security"]
"#;

/// A secret rule: redacted, searches comments too, reports the kind of object only.
pub const SECRET_RULE: &str = r#"[[rule]]
id = "hardcoded-private-key-java"
language = "java"
pqc = "not-flagged"
anti_pattern = "hardcoded-private-key"
severity = "critical"
asset = "key"
algorithm = "private-key"
redact = true
search = "everywhere"
recommendation = "Load the key from a secret store."
positive = ["java/hardcoded-private-key-java/positive-01.java"]
negative = ["java/hardcoded-private-key-java/negative-01.java"]

[rule.pattern]
kind = "regex"
expression = '''-----BEGIN[ A-Z]*PRIVATE KEY-----'''
"#;

/// A TypeScript query rule whose findings take track, status and primitive by algorithm name,
/// in the id `key-sample-ts`.
pub const VARIANT_RULE: &str = r#"[[rule]]
id = "key-sample-ts"
language = "ts"
pqc = "vulnerable"
family = "rsa"
severity = "high"
asset = "algorithm"
primitive = "unknown"
algorithm_match = 'rsa|rsa-pss|x25519'
recommendation = "Plan the migration of this key."
positive = ["ts/key-sample-ts/positive-01.ts"]
negative = ["ts/key-sample-ts/negative-01.ts"]

[rule.pattern]
kind = "query"
expression = '''(call_expression arguments: (arguments (string) @algorithm)) @finding'''
context_any = ["generateKeyPair"]

[[rule.by_algorithm]]
match = 'rsa-pss'
track = "B"
primitive = "signature"

[[rule.by_algorithm]]
match = 'x25519'
track = "A"
status = "collectable"
primitive = "key-agree"
"#;

/// A file with the schema line followed by the given rules.
pub fn file_of(rules: &[String]) -> String {
    let mut text = String::from("schema = 1\n\n");
    for rule in rules {
        text.push_str(rule);
    }
    text
}

/// A valid one-rule file in which `from` is replaced by `to`.
pub fn with_change(from: &str, to: &str) -> String {
    let text = file_of(&[valid_rule("sample-rule")]);
    assert!(text.contains(from), "the sample does not contain {from:?}");
    text.replacen(from, to, 1)
}

/// A file holding `rule` in which `from` is replaced by `to`.
pub fn changed(rule: &str, from: &str, to: &str) -> String {
    assert!(rule.contains(from), "the sample does not contain {from:?}");
    file_of(&[rule.replacen(from, to, 1)])
}

/// Loads one text as one source.
pub fn load(text: &str) -> Result<LoadedRuleSet, Vec<RuleProblem>> {
    load_rules(&[("test.toml", text.as_bytes())])
}

/// Loads a text that must be refused and returns its problems.
pub fn problems_of(text: &str) -> Vec<RuleProblem> {
    match load(text) {
        Ok(set) => panic!("expected a refusal, got {} rules", torvon_rules_len(&set)),
        Err(problems) => problems,
    }
}

fn torvon_rules_len(set: &LoadedRuleSet) -> usize {
    use torvon_rules::RuleSet;
    set.len()
}

/// Asserts that some problem has this kind, rule and field.
pub fn assert_problem(
    problems: &[RuleProblem],
    kind: ProblemKind,
    rule: &str,
    field: Option<&str>,
) {
    let found = problems
        .iter()
        .any(|p| p.kind == kind && p.rule == rule && p.field.as_deref() == field);
    assert!(
        found,
        "no problem {kind:?} for rule {rule:?} field {field:?} in {:#?}",
        problems.iter().map(ToString::to_string).collect::<Vec<_>>()
    );
}
