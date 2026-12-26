//! Every class a Bouncy Castle rule matches has a name in the list of equivalent names.

use torvon_rules::{builtin_rules, Language, RuleSet};

/// `KeyParameter` holds key material and is reported as material, not as an algorithm.
const NOT_AN_ALGORITHM: &str = "KeyParameter";

/// The class names of a filter that is a plain alternation.
fn classes(filter: &str) -> impl Iterator<Item = &str> {
    filter
        .split(['|', '(', ')'])
        .filter(|class| !class.is_empty())
}

#[test]
fn every_bouncy_castle_class_has_a_name() {
    let set = builtin_rules().expect("the built-in rules are valid");
    let mut seen = 0;
    let mut missing = Vec::new();
    for rule in set.rules() {
        let bouncy = rule.id.starts_with("bc-") || rule.id.starts_with("bouncycastle-");
        let Some(filter) = rule.algorithm_match.as_deref().filter(|_| bouncy) else {
            continue;
        };
        for class in classes(filter).filter(|class| *class != NOT_AN_ALGORITHM) {
            seen += 1;
            if set.names().canonical(class, Language::Java).is_none() {
                missing.push(format!("{}: {class}", rule.id));
            }
        }
    }
    assert!(seen > 300, "{seen} classes read");
    assert!(missing.is_empty(), "{missing:?}");
}
