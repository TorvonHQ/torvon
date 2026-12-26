//! Terraform declarations, declaration rules and TLS policy tables: what loads and what is refused.
#![allow(clippy::expect_used, clippy::panic)] // integration tests fail loudly

use torvon_rules::{load_rules, DeclarationPattern, Pattern, PolicyClass, RuleSet};

const DECLARATIONS: &str = r#"schema = 1

[[declaration]]
id = "acme-key-spec"
provider = "acme"
resources = ["acme_key"]
argument = "spec"
default = "PLAIN"
source = "https://example.invalid/acme"
read = "2026-12-24"
quiet = ["PLAIN"]

[[declaration]]
id = "other-key-spec"
provider = "other"
resources = ["other_key"]
block = "settings"
argument = "spec"
when_present = "name"
when_value = { argument = "protocol", values = ["HTTPS"] }

[[tls_policy]]
provider = "acme"
name = "modern"
min_version = "1.2"
rsa_key_exchange = false
mlkem = "hybrid"
source = "https://example.invalid/acme"
read = "2026-12-24"

[[tls_policy]]
provider = "other"
name = "modern"
min_version = "1.3"
rsa_key_exchange = false
mlkem = "none"
source = "https://example.invalid/other"
read = "2026-12-24"
"#;

const VALUE_RULE: &str = r#"schema = 1

[[rule]]
id = "key-terraform"
language = "terraform"
pqc = "vulnerable"
family = "rsa"
severity = "high"
asset = "algorithm"
primitive = "unknown"
recommendation = "r"
positive = ["terraform/key-terraform/positive-01.tf"]
negative = ["terraform/key-terraform/negative-01.tf"]

[rule.pattern]
kind = "declaration"

[[rule.pattern.mapping]]
declarations = ["acme-key-spec"]
usage = { argument = "usage", default = "ENC", source = "s", read = "2026-12-24" }

[[rule.pattern.mapping.value]]
match = "RSA_(?<size>[0-9]+)"
algorithm = "RSA"
on_usage.ENC = { track = "A", status = "collectable", primitive = "pke" }
"#;

const POLICY_RULE: &str = r#"schema = 1

[[rule]]
id = "policy-terraform"
language = "terraform"
pqc = "hybrid"
track = "A"
severity = "info"
asset = "protocol"
recommendation = "r"
positive = ["terraform/policy-terraform/positive-01.tf"]
negative = ["terraform/policy-terraform/negative-01.tf"]

[rule.pattern]
kind = "declaration"
declarations = ["acme-key-spec"]
policy = "hybrid-mlkem"
"#;

const UNRESOLVED_RULE: &str = r#"schema = 1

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

fn load(declarations: &str, rules: &str) -> Result<torvon_rules::LoadedRuleSet, String> {
    load_rules(&[
        ("acme.toml", declarations.as_bytes()),
        ("rules.toml", rules.as_bytes()),
    ])
    .map_err(|problems| {
        problems
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    })
}

fn refused(declarations: &str, rules: &str, words: &str) {
    let problems = load(declarations, rules).expect_err(words);
    assert!(problems.contains(words), "{words}: {problems}");
}

#[test]
fn declarations_and_policies_of_two_providers_load() {
    let set = load(DECLARATIONS, VALUE_RULE).expect("valid");
    assert_eq!(set.declarations().len(), 2);
    assert_eq!(set.declarations()[0].id, "acme-key-spec");
    assert_eq!(set.declarations()[0].default.as_deref(), Some("PLAIN"));
    assert_eq!(set.declarations()[1].block.as_deref(), Some("settings"));
    let names: Vec<_> = set
        .tls_policies()
        .iter()
        .map(|p| (p.provider.as_str(), p.name.as_str()))
        .collect();
    assert_eq!(names, [("acme", "modern"), ("other", "modern")]);
}

#[test]
fn each_kind_of_declaration_rule_loads() {
    let set = load(DECLARATIONS, VALUE_RULE).expect("valid");
    let Pattern::Declaration { select, .. } = &set.rules()[0].pattern else {
        panic!("a declaration pattern");
    };
    let DeclarationPattern::Values(mappings) = select else {
        panic!("values");
    };
    assert_eq!(mappings[0].values[0].algorithm, "RSA");
    assert_eq!(mappings[0].values[0].on_usage[0].usage, "ENC");
    let set = load(DECLARATIONS, POLICY_RULE).expect("valid");
    assert!(matches!(
        &set.rules()[0].pattern,
        Pattern::Declaration {
            select: DeclarationPattern::Policy {
                class: PolicyClass::HybridMlKem,
                ..
            },
            ..
        }
    ));
    let set = load(DECLARATIONS, UNRESOLVED_RULE).expect("valid");
    assert!(matches!(
        &set.rules()[0].pattern,
        Pattern::Declaration {
            select: DeclarationPattern::Unresolved,
            ..
        }
    ));
}

#[test]
fn a_rule_that_names_an_unknown_declaration_is_refused() {
    let rule = VALUE_RULE.replace("\"acme-key-spec\"]", "\"missing-spec\"]");
    refused(DECLARATIONS, &rule, "missing-spec");
}

#[test]
fn a_default_needs_its_source_and_date() {
    let text = DECLARATIONS.replacen("source = \"https://example.invalid/acme\"\n", "", 1);
    refused(&text, VALUE_RULE, "source");
    let rule = VALUE_RULE.replace(", read = \"2026-12-24\" }", " }");
    refused(DECLARATIONS, &rule, "read");
}

#[test]
fn a_rule_has_exactly_one_of_mapping_policy_and_on() {
    let both = VALUE_RULE.replace(
        "kind = \"declaration\"\n",
        "kind = \"declaration\"\non = \"unresolved\"\n",
    );
    refused(DECLARATIONS, &both, "exactly one");
    let none = UNRESOLVED_RULE.replace("on = \"unresolved\"\n", "");
    refused(DECLARATIONS, &none, "exactly one");
}

#[test]
fn a_bad_match_expression_is_refused() {
    let rule = VALUE_RULE.replace("RSA_(?<size>[0-9]+)", "RSA_(");
    refused(DECLARATIONS, &rule, "match");
}

#[test]
fn repeated_declaration_ids_and_policy_names_are_refused() {
    let ids = DECLARATIONS.replace("\"other-key-spec\"", "\"acme-key-spec\"");
    refused(&ids, VALUE_RULE, "duplicated");
    let policies = DECLARATIONS.replace(
        "provider = \"other\"\nname = \"modern\"",
        "provider = \"acme\"\nname = \"modern\"",
    );
    refused(&policies, VALUE_RULE, "duplicated");
}

#[test]
fn a_declaration_or_policy_needs_its_provider() {
    let declaration = DECLARATIONS.replacen("provider = \"acme\"\n", "", 1);
    refused(&declaration, VALUE_RULE, "provider");
    let policy = DECLARATIONS.replace("[[tls_policy]]\nprovider = \"other\"\n", "[[tls_policy]]\n");
    refused(&policy, VALUE_RULE, "provider");
}

#[test]
fn a_mapping_cannot_mix_providers() {
    let rule = VALUE_RULE.replace(
        "[\"acme-key-spec\"]",
        "[\"acme-key-spec\", \"other-key-spec\"]",
    );
    refused(DECLARATIONS, &rule, "one provider");
}

#[test]
fn only_a_terraform_rule_can_be_a_declaration() {
    let rule = UNRESOLVED_RULE
        .replace("language = \"terraform\"", "language = \"java\"")
        .replace("terraform/", "java/")
        .replace(".tf\"", ".java\"");
    refused(DECLARATIONS, &rule, "Terraform");
}

#[test]
fn the_built_in_policy_table_holds_every_aws_policy() {
    let set = torvon_rules::builtin_rules().expect("the catalogue loads");
    let aws: Vec<_> = set
        .tls_policies()
        .iter()
        .filter(|policy| policy.provider == "aws")
        .collect();
    assert_eq!(aws.len(), 56);
    let balancer = aws
        .iter()
        .filter(|policy| policy.name.starts_with("ELBSecurityPolicy-"));
    assert_eq!(balancer.count(), 47);
}

#[test]
fn a_forced_value_needs_its_argument_values_and_value() {
    let declaration = |forced: &str| {
        format!(
            "schema = 1\n[[declaration]]\nid = \"d\"\nprovider = \"acme\"\nresources = [\"acme_key\"]\nargument = \"spec\"\nforced = {forced}\n"
        )
    };
    let whole = r#"{ argument = "fixed", values = ["true"], value = "OLD" }"#;
    let set = load_rules(&[("a.toml", declaration(whole).as_bytes())]).expect("loads");
    let forced = set.declarations()[0].forced.as_ref().expect("forced");
    assert_eq!(
        (forced.argument.as_str(), forced.value.as_str()),
        ("fixed", "OLD")
    );
    for missing in [
        r#"{ values = ["true"], value = "OLD" }"#,
        r#"{ argument = "fixed", value = "OLD" }"#,
        r#"{ argument = "fixed", values = ["true"] }"#,
        r#""OLD""#,
    ] {
        let text = declaration(missing);
        assert!(
            load_rules(&[("a.toml", text.as_bytes())]).is_err(),
            "{missing}"
        );
    }
}
