//! Checks one query rule on its own, so a defective rule is named before the rules of a
//! language are joined into one query.

use torvon_rules::Rule;
use tree_sitter::Query;

use super::engine_error::EngineError;
use super::query_text::{bounding_captures, predicate_on_quantified_capture, syntax_only};

/// The capture that marks the node a finding is reported on.
pub const FINDING: &str = "finding";
/// The capture that holds a key size the rule needs: when it cannot be resolved, there is no
/// finding (a hardcoded key length that is not hardcoded is not a finding).
pub const KEY_SIZE: &str = "key_size";
/// The capture that holds a key size the rule can do without: when it cannot be resolved, the
/// finding is kept with an unknown size.
pub const KEY_SIZE_MAYBE: &str = "key_size_maybe";
/// The capture that holds an algorithm name.
pub const ALGORITHM: &str = "algorithm";
/// The capture that holds the root name of a call's receiver; a hit on a name that an import
/// of another module binds is dropped.
pub const IMPORT_RECEIVER: &str = "import_receiver";

/// Compiles `expression` alone and checks it against the capture contract of
/// `crates/torvon-rules/rules/README.md`.
pub fn check(
    grammar: &tree_sitter::Language,
    rule: &Rule,
    expression: &str,
) -> Result<(), EngineError> {
    let fail = |reason: &str| EngineError::new(&rule.id, reason);
    let query = Query::new(grammar, expression).map_err(|_| fail("the query does not compile"))?;
    if query.pattern_count() != 1 {
        return Err(fail("a query rule holds exactly one pattern"));
    }
    if let Some(name) = predicate_on_quantified_capture(expression) {
        let reason = format!("a predicate on the quantified capture @{name} drops the whole match");
        return Err(fail(&reason));
    }
    if !query.general_predicates(0).is_empty()
        || !query.property_predicates(0).is_empty()
        || !query.property_settings(0).is_empty()
    {
        return Err(fail(
            "the query uses a predicate the engine does not run (only #eq?, #match? and #any-of?)",
        ));
    }
    let names = query.capture_names();
    let has = |name: &str| names.contains(&name);
    if !has(FINDING) {
        return Err(fail("the query needs a @finding capture"));
    }
    if has(IMPORT_RECEIVER) && rule.imports.is_empty() {
        return Err(fail("an @import_receiver capture needs imports"));
    }
    let key_size = has(KEY_SIZE) || has(KEY_SIZE_MAYBE);
    check_captures(rule, key_size, has(ALGORITHM), expression)
}

fn check_captures(
    rule: &Rule,
    key_size: bool,
    algorithm: bool,
    expression: &str,
) -> Result<(), EngineError> {
    let fail = |reason: &str| EngineError::new(&rule.id, reason);
    if rule.redact && (key_size || algorithm) {
        return Err(fail("a redacted rule captures nothing but @finding"));
    }
    if rule.severity_by_key_size.is_some() && !key_size {
        return Err(fail(
            "a key-size band needs a @key_size or @key_size_maybe capture",
        ));
    }
    if !rule.by_algorithm.is_empty() && !algorithm {
        return Err(fail("by_algorithm entries need an @algorithm capture"));
    }
    if rule.algorithm.is_none() && !algorithm {
        return Err(fail(
            "the rule needs an algorithm: write algorithm or capture @algorithm",
        ));
    }
    if algorithm && rule.algorithm_match.is_none() && !algorithm_is_bound(expression) {
        return Err(fail(
            "an @algorithm capture needs algorithm_match, or a #match?, #any-of? or #eq? predicate in the query",
        ));
    }
    Ok(())
}

/// True when the query text keeps `@algorithm` to written text with `#eq?`, `#match?` or
/// `#any-of?`, so the names it can capture are written in the rule. A negated predicate does
/// not count. The rule text is trusted build input.
fn algorithm_is_bound(expression: &str) -> bool {
    bounding_captures(&syntax_only(expression))
        .iter()
        .any(|name| name == ALGORITHM)
}

#[cfg(test)]
mod tests {
    use super::{algorithm_is_bound, check};
    use crate::language::{grammar, SourceLanguage};
    use torvon_rules::{ContextWords, Language, Pattern, Rule, Severity};

    fn rule(algorithm: Option<&str>) -> Rule {
        let pattern = Pattern::Query {
            expression: String::new(),
            context: ContextWords::default(),
        };
        let mut rule = Rule::new("sample-rule", Language::Java, pattern, Severity::High, "r");
        rule.algorithm = algorithm.map(ToString::to_string);
        rule
    }

    fn run(rule: &Rule, text: &str) -> Result<(), String> {
        check(&grammar(SourceLanguage::Java), rule, text).map_err(|e| e.reason)
    }

    const CALL: &str = "(method_invocation name: (identifier) @n (#eq? @n \"x\")) @finding";

    #[test]
    fn a_good_query_passes() {
        assert_eq!(run(&rule(Some("RSA")), CALL), Ok(()));
    }

    #[test]
    fn a_query_that_does_not_compile_or_has_two_patterns_is_refused() {
        assert!(run(&rule(Some("RSA")), "(not_a_node) @finding").is_err());
        let two = format!("{CALL}\n{CALL}");
        assert!(run(&rule(Some("RSA")), &two).is_err());
    }

    #[test]
    fn a_query_without_finding_is_refused() {
        let reason = run(&rule(Some("RSA")), "(method_invocation) @other").expect_err("refused");
        assert!(reason.contains("@finding"));
    }

    #[test]
    fn an_unknown_predicate_is_refused_because_the_binding_would_ignore_it() {
        let text = "(method_invocation name: (identifier) @n (#foo? @n \"x\")) @finding";
        let reason = run(&rule(Some("RSA")), text).expect_err("refused");
        assert!(reason.contains("predicate"));
    }

    #[test]
    fn the_algorithm_comes_from_the_rule_or_from_a_bound_capture() {
        assert!(run(&rule(None), CALL).is_err());
        let bound = "(method_invocation name: (identifier) @algorithm (#match? @algorithm \"^get\")) @finding";
        assert_eq!(run(&rule(None), bound), Ok(()));
        let unbound = "(method_invocation name: (identifier) @algorithm) @finding";
        assert!(run(&rule(None), unbound).is_err());
    }

    #[test]
    fn a_redacted_rule_may_not_capture_a_size_or_an_algorithm() {
        let mut secret = rule(Some("private-key"));
        secret.redact = true;
        let with_size =
            "(method_invocation (argument_list (decimal_integer_literal) @key_size)) @finding";
        assert!(run(&secret, with_size).is_err());
        assert_eq!(run(&secret, "(method_invocation) @finding"), Ok(()));
    }

    #[test]
    fn a_receiver_capture_needs_imports() {
        let text = "(method_invocation object: (identifier) @import_receiver) @finding";
        let reason = run(&rule(Some("RSA")), text).expect_err("refused");
        assert!(reason.contains("imports"));
        let mut gated = rule(Some("RSA"));
        gated.imports = vec!["node-forge".to_string()];
        assert_eq!(run(&gated, text), Ok(()));
    }

    #[test]
    fn the_binding_test_looks_at_the_predicate_target() {
        assert!(algorithm_is_bound("(#match? @algorithm \"x\")"));
        assert!(algorithm_is_bound("(#any-of? @algorithm \"a\" \"b\")"));
        assert!(!algorithm_is_bound("(#match? @other \"x\") @algorithm"));
    }
}
