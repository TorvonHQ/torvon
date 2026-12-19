//! Every file name a configuration rule's scope accepts is a name the scan reads with that
//! rule's grammar. Without this, a scope could name files the walker never classifies as
//! configuration, and the rule would silently never fire.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_detect::SourceLanguage;
use torvon_rules::{builtin_rules, RuleSet};

/// A file name the entry accepts: the wildcard filled with an environment name, in the case
/// written and with a capital first letter (Visual Studio writes `Web.config`).
fn names_of(entry: &str) -> [String; 2] {
    let name = entry.replace('*', "Staging");
    let mut capital = name.clone();
    if let Some(first) = capital.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    [name, capital]
}

#[test]
fn every_scope_entry_of_a_configuration_rule_names_a_file_of_its_grammar() {
    let set = builtin_rules().expect("the catalogue loads");
    let mut checked = 0;
    for rule in set.rules().iter().filter(|rule| rule.grammar.is_some()) {
        for entry in rule.files.entries() {
            for name in names_of(entry) {
                assert!(rule.files.matches(&name), "{}: {entry} -> {name}", rule.id);
                let read_as =
                    SourceLanguage::grammar_of_name(&name).and_then(SourceLanguage::config_grammar);
                assert_eq!(read_as, rule.grammar, "{}: {name} from {entry}", rule.id);
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "the catalogue has configuration rules");
}
