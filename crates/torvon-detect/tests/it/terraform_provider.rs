//! A provider the code has never heard of works from rule text alone (FR-029).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_cbom::Primitive;
use torvon_detect::{FileAnalysis, Limits, TreeSitterDetector};
use torvon_rules::{load_rules, Track};

const DECLARATIONS: &str = r#"schema = 1

[[declaration]]
id = "acme-spec"
provider = "acme"
resources = ["acme_key", "acme_key_alias"]
argument = "spec"
default = "PLAIN-KEY"
quiet = ["PLAIN-KEY"]
source = "https://example.invalid/acme"
read = "2026-12-24"
"#;

const RULES: &str = r#"schema = 1

[[rule]]
id = "acme-terraform"
language = "terraform"
pqc = "vulnerable"
family = "rsa"
severity = "high"
asset = "algorithm"
primitive = "unknown"
recommendation = "r"
positive = ["terraform/acme-terraform/positive-01.tf"]
negative = ["terraform/acme-terraform/negative-01.tf"]

[rule.pattern]
kind = "declaration"

[[rule.pattern.mapping]]
declarations = ["acme-spec"]
usage = { argument = "purpose", default = "seal", source = "s", read = "2026-12-24" }

[[rule.pattern.mapping.value]]
match = "acme-rsa-(?<size>[0-9]+)"
algorithm = "RSA"
on_usage.seal = { track = "A", status = "collectable", primitive = "pke" }
on_usage.sign = { track = "B", primitive = "signature" }

[[rule]]
id = "unresolved-terraform"
language = "terraform"
pqc = "not-flagged"
severity = "info"
asset = "algorithm"
primitive = "unknown"
algorithm = "unspecified"
recommendation = "r"
positive = ["terraform/unresolved-terraform/positive-01.tf"]
negative = ["terraform/unresolved-terraform/negative-01.tf"]

[rule.pattern]
kind = "declaration"
on = "unresolved"
"#;

fn analyze(source: &str, limits: &Limits) -> FileAnalysis {
    let rules = load_rules(&[
        ("acme.toml", DECLARATIONS.as_bytes()),
        ("rules.toml", RULES.as_bytes()),
    ])
    .expect("the made-up provider loads");
    TreeSitterDetector::new(&rules)
        .expect("the rules compile")
        .analyze_bytes("main.tf", source.as_bytes(), limits)
        .expect("a .tf file")
}

#[test]
fn a_value_of_a_made_up_provider_is_reported_with_its_usage() {
    let source = "resource \"acme_key_alias\" \"a\" {\n  spec = \"acme-rsa-4096\"\n  purpose = \"sign\"\n}\n";
    let found = analyze(source, &Limits::default());
    let finding = &found.findings[0];
    assert_eq!(found.findings.len(), 1);
    assert_eq!((finding.line, finding.algorithm.as_str()), (2, "RSA"));
    assert_eq!(finding.key_size, Some(4096));
    assert_eq!(finding.track, Some(Track::B));
    assert_eq!(finding.status, None);
    assert_eq!(finding.primitive, Some(Primitive::Signature));
    assert_eq!(finding.note, None);
}

#[test]
fn an_unknown_value_is_unresolved_and_names_the_resource_and_argument() {
    let source = "resource \"acme_key\" \"a\" {\n  spec = \"acme-future-1\"\n}\n";
    let found = analyze(source, &Limits::default());
    assert_eq!(found.findings[0].rule.id, "unresolved-terraform");
    assert_eq!(found.findings[0].note.as_deref(), Some("(acme_key spec)"));
}

#[test]
fn a_quiet_value_and_another_resource_give_nothing() {
    let source = "resource \"acme_key\" \"a\" {}\nresource \"other_key\" \"b\" {\n  spec = \"acme-rsa-2048\"\n}\n";
    assert!(analyze(source, &Limits::default()).findings.is_empty());
}

#[test]
fn two_unresolved_arguments_of_one_kind_of_resource_stay_two() {
    let source =
        "resource \"acme_key\" \"a\" { spec = var.a }\nresource \"acme_key_alias\" \"b\" { spec = var.b }\n";
    let joined = source.replace('\n', " ");
    let found = analyze(&joined, &Limits::default());
    assert_eq!(found.findings.len(), 2, "one line, two resources");
}

#[test]
fn the_match_limit_stops_a_file_and_says_so() {
    let limits = Limits {
        matches: 3,
        ..Limits::default()
    };
    let source = "resource \"acme_key\" \"a\" { spec = var.a }\n".repeat(10);
    let found = analyze(&source, &limits);
    assert_eq!(found.findings.len(), 3);
    assert!(found.stopped.is_some());
}

#[test]
fn a_listener_policy_of_a_made_up_provider_is_looked_up_in_its_own_table() {
    let data = r#"schema = 1

[[declaration]]
id = "acme-policy"
provider = "acme"
resources = ["acme_listener"]
argument = "policy"

[[tls_policy]]
provider = "acme"
name = "acme-old"
min_version = "1.0"
rsa_key_exchange = false
mlkem = "none"
source = "https://example.invalid/acme"
read = "2026-12-24"

[[rule]]
id = "acme-legacy-terraform"
language = "terraform"
pqc = "not-flagged"
severity = "medium"
asset = "protocol"
recommendation = "r"
positive = ["terraform/acme-legacy-terraform/positive-01.tf"]
negative = ["terraform/acme-legacy-terraform/negative-01.tf"]

[rule.pattern]
kind = "declaration"
policy = "legacy-protocol"
declarations = ["acme-policy"]
"#;
    let rules = load_rules(&[("acme.toml", data.as_bytes())]).expect("loads");
    let source = "resource \"acme_listener\" \"a\" {\n  policy = \"acme-old\"\n}\n";
    let found = TreeSitterDetector::new(&rules)
        .expect("compiles")
        .analyze_bytes("main.tf", source.as_bytes(), &Limits::default())
        .expect("a .tf file");
    assert_eq!(found.findings.len(), 1);
    assert_eq!(found.findings[0].algorithm, "acme-old");
}
