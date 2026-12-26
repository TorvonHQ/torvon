//! The port detectors read rules through, and its loaded implementation.

use crate::declaration::Declaration;
use crate::library::Library;
use crate::name_catalogue::NameCatalogue;
use crate::rule::{Language, Rule};
use crate::tls_policy::TlsPolicy;

/// A set of validated rules in a stable order.
pub trait RuleSet {
    /// All rules, sorted by id.
    fn rules(&self) -> &[Rule];

    /// Rules of the given languages, sorted by id. An empty list means all languages.
    fn for_languages(&self, languages: &[Language]) -> Vec<&Rule> {
        self.rules()
            .iter()
            .filter(|rule| languages.is_empty() || languages.contains(&rule.language))
            .collect()
    }

    /// All known libraries, sorted by id.
    fn libraries(&self) -> &[Library];

    /// The equivalent algorithm names; none unless the set carries a list.
    fn names(&self) -> &NameCatalogue {
        static NONE: NameCatalogue = NameCatalogue::EMPTY;
        &NONE
    }

    /// Terraform arguments that declaration rules read, sorted by id.
    fn declarations(&self) -> &[Declaration] {
        &[]
    }

    /// Named TLS policies, sorted by provider and name.
    fn tls_policies(&self) -> &[TlsPolicy] {
        &[]
    }

    /// What the tool detects: rules and known libraries together.
    fn catalogue_len(&self) -> usize {
        self.rules().len() + self.libraries().len()
    }

    /// Number of rules.
    fn len(&self) -> usize {
        self.rules().len()
    }

    /// True when the set holds no rule.
    fn is_empty(&self) -> bool {
        self.rules().is_empty()
    }
}

/// Rules that passed every check, sorted by id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoadedRuleSet {
    rules: Vec<Rule>,
    libraries: Vec<Library>,
    names: NameCatalogue,
    declarations: Vec<Declaration>,
    tls_policies: Vec<TlsPolicy>,
}

impl LoadedRuleSet {
    /// Builds the set, sorting the rules by id. Ids must already be unique.
    #[must_use]
    pub fn new(mut rules: Vec<Rule>) -> Self {
        rules.sort_by(|a, b| a.id.cmp(&b.id));
        Self {
            rules,
            libraries: Vec::new(),
            names: NameCatalogue::default(),
            declarations: Vec::new(),
            tls_policies: Vec::new(),
        }
    }

    /// The same set with these declarations and policies, sorted.
    #[must_use]
    pub(crate) fn with_terraform(
        mut self,
        mut declarations: Vec<Declaration>,
        mut policies: Vec<TlsPolicy>,
    ) -> Self {
        declarations.sort_by(|a, b| a.id.cmp(&b.id));
        policies.sort_by(|a, b| (&a.provider, &a.name).cmp(&(&b.provider, &b.name)));
        self.declarations = declarations;
        self.tls_policies = policies;
        self
    }

    /// The same set with these libraries, sorted by id.
    #[must_use]
    pub(crate) fn with_libraries(mut self, mut libraries: Vec<Library>) -> Self {
        libraries.sort_by(|a, b| a.id.cmp(&b.id));
        self.libraries = libraries;
        self
    }
}

impl LoadedRuleSet {
    /// The same set with this list of equivalent names.
    #[must_use]
    pub(crate) fn with_names(mut self, names: NameCatalogue) -> Self {
        self.names = names;
        self
    }
}

impl RuleSet for LoadedRuleSet {
    fn names(&self) -> &NameCatalogue {
        &self.names
    }

    fn rules(&self) -> &[Rule] {
        &self.rules
    }

    fn libraries(&self) -> &[Library] {
        &self.libraries
    }

    fn declarations(&self) -> &[Declaration] {
        &self.declarations
    }

    fn tls_policies(&self) -> &[TlsPolicy] {
        &self.tls_policies
    }
}

#[cfg(test)]
mod tests {
    use super::{LoadedRuleSet, RuleSet};
    use crate::rule::{ContextWords, Language, Pattern, Rule, Severity};

    pub(crate) fn rule(id: &str, language: Language) -> Rule {
        Rule {
            positive: vec!["p".to_string()],
            negative: vec!["n".to_string()],
            ..Rule::new(
                id,
                language,
                Pattern::Regex {
                    expression: "x".to_string(),
                    context: ContextWords::default(),
                },
                Severity::High,
                "r",
            )
        }
    }

    fn sample() -> LoadedRuleSet {
        LoadedRuleSet::new(vec![
            rule("b-go", Language::Go),
            rule("a-java", Language::Java),
            rule("c-go", Language::Go),
        ])
    }

    fn ids(rules: &[&Rule]) -> Vec<String> {
        rules.iter().map(|rule| rule.id.clone()).collect()
    }

    #[test]
    fn rules_are_sorted_by_id() {
        let set = sample();
        let ids: Vec<_> = set.rules().iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["a-java", "b-go", "c-go"]);
        assert_eq!(set.len(), 3);
    }

    #[test]
    fn an_empty_filter_returns_every_rule() {
        assert_eq!(ids(&sample().for_languages(&[])).len(), 3);
    }

    #[test]
    fn a_filter_keeps_the_order_and_only_the_languages_asked() {
        let set = sample();
        assert_eq!(ids(&set.for_languages(&[Language::Go])), ["b-go", "c-go"]);
        assert_eq!(
            ids(&set.for_languages(&[Language::Go, Language::Java])),
            ["a-java", "b-go", "c-go"]
        );
        assert!(set.for_languages(&[Language::Python]).is_empty());
    }

    #[test]
    fn an_empty_set_is_empty() {
        assert!(LoadedRuleSet::default().is_empty());
    }
}
