//! All the rules of one language, compiled once: one tree-sitter query that holds the helper
//! patterns and every query rule, and one regular expression per regex rule.
//!
//! One query per language, not one per rule: the cost of a query grows with its patterns far
//! more slowly than the cost of running as many queries.

use std::sync::Arc;

use regex::bytes::{Regex, RegexBuilder, RegexSet, RegexSetBuilder};
use torvon_rules::{Declaration, LetterCase, Pattern, Rule, TlsPolicy, SCANNER_REGEX_SIZE_LIMIT};
use tree_sitter::Query;

use super::engine_error::EngineError;
use super::family_resolver::FamilyResolver;
use super::query_rule::{self, ALGORITHM, FINDING, IMPORT_RECEIVER, KEY_SIZE, KEY_SIZE_MAYBE};
use super::rule_context::ContextCheck;
use super::terraform::Table;
use super::variant_resolver::VariantResolver;
use super::whole_name::whole_name_regex;
use crate::language::{grammar, helper_patterns, SourceLanguage};

/// How a compiled rule finds its matches.
#[derive(Debug)]
pub enum Matcher {
    /// A pattern of the combined query; the index into [`LanguageEngine::query_rules`].
    Query,
    /// A regular expression over the (masked) text.
    Regex(Regex),
    /// Evaluated over the resources of a Terraform file.
    Declaration,
}

/// One rule ready to run.
#[derive(Debug)]
pub struct CompiledRule {
    /// The rule, shared with every finding it produces.
    pub rule: Arc<Rule>,
    /// How it matches.
    pub matcher: Matcher,
    /// Its context words, compiled.
    pub context: ContextCheck,
    /// The filter on the algorithm names it accepts, compiled to match the whole name without
    /// regard to case.
    pub algorithm_filter: Option<Regex>,
    /// Decides the family of its findings.
    pub family_resolver: FamilyResolver,
    /// Decides the track, status and primitive of its findings.
    pub variant_resolver: VariantResolver,
}

/// The capture slots of the combined query, by index.
#[derive(Debug, Clone, Copy, Default)]
pub struct CaptureSlots {
    /// The node a finding is reported on.
    pub finding: Option<u32>,
    /// A key size the rule needs.
    pub key_size: Option<u32>,
    /// A key size the rule can do without.
    pub key_size_maybe: Option<u32>,
    /// An algorithm name.
    pub algorithm: Option<u32>,
    /// A comment.
    pub comment: Option<u32>,
    /// The name in a declaration with an initializer.
    pub const_name: Option<u32>,
    /// The initializer in a declaration.
    pub const_value: Option<u32>,
    /// A name that is assigned again.
    pub assigned: Option<u32>,
    /// Every declared name, with or without a usable initializer.
    pub declared: Option<u32>,
    /// The root name of a call's receiver, for a rule that requires an import.
    pub import_receiver: Option<u32>,
    /// The module an import names.
    pub import_source: Option<u32>,
    /// The local name an import binds.
    pub import_binding: Option<u32>,
}

impl CaptureSlots {
    /// The slot of each capture name the engine reads, in `query`.
    fn of(query: &Query) -> Self {
        let slot = |name: &str| query.capture_index_for_name(name);
        Self {
            finding: slot(FINDING),
            key_size: slot(KEY_SIZE),
            key_size_maybe: slot(KEY_SIZE_MAYBE),
            algorithm: slot(ALGORITHM),
            comment: slot("comment"),
            const_name: slot("const_name"),
            const_value: slot("const_value"),
            assigned: slot("assigned"),
            declared: slot("declared"),
            import_receiver: slot(IMPORT_RECEIVER),
            import_source: slot("import_source"),
            import_binding: slot("import_binding"),
        }
    }
}

/// The compiled rules of one language.
#[derive(Debug)]
pub struct LanguageEngine {
    /// The language.
    pub language: SourceLanguage,
    /// Its grammar.
    pub grammar: tree_sitter::Language,
    /// Helper patterns first, then one pattern per query rule.
    pub query: Query,
    /// How many patterns at the front of `query` are helper patterns.
    pub helper_patterns: usize,
    /// Every rule of the language, query rules and regex rules.
    pub rules: Vec<CompiledRule>,
    /// For each query rule pattern, in order, the index of its rule in `rules`.
    pub query_rules: Vec<usize>,
    /// Capture slots of `query`.
    pub captures: CaptureSlots,
    /// Words of which a file must contain at least one for any rule to apply; `None` when
    /// some rule names no word, so every file must be parsed. Checked on the raw bytes, which
    /// hold every word the comment-masked text holds, so it never skips a file a rule could match.
    pub prefilter: Option<RegexSet>,
    /// What the declaration rules read; set by [`Self::with_declarations`].
    pub declared: Option<Table>,
    /// Whether a file is checked for cost before it is parsed.
    pub guarded: bool,
}

impl LanguageEngine {
    /// Compiles `rules`, which must all be written for `language`.
    pub fn new(language: SourceLanguage, rules: &[&Rule]) -> Result<Self, EngineError> {
        let grammar = grammar(language);
        let helpers = helper_patterns(language);
        let helper_count = Query::new(&grammar, helpers)
            .map_err(|_| EngineError::new("<helpers>", "the helper patterns do not compile"))?
            .pattern_count();
        let mut text = helpers.to_string();
        let mut compiled = Vec::with_capacity(rules.len());
        let mut query_rules = Vec::new();
        for rule in rules {
            let matcher = match &rule.pattern {
                Pattern::Query { expression, .. } => {
                    query_rule::check(&grammar, rule, expression)?;
                    text.push_str(expression);
                    text.push('\n');
                    query_rules.push(compiled.len());
                    Matcher::Query
                }
                Pattern::Regex { expression, .. } => Matcher::Regex(regex_of(rule, expression)?),
                Pattern::Declaration { .. } => Matcher::Declaration,
            };
            compiled.push(compile(rule, matcher)?);
        }
        let query = Query::new(&grammar, &text).map_err(|_| {
            EngineError::new(
                "<all>",
                "the rules of a language do not join into one query",
            )
        })?;
        let captures = CaptureSlots::of(&query);
        Ok(Self {
            language,
            grammar,
            helper_patterns: helper_count,
            prefilter: prefilter_of(rules),
            rules: compiled,
            query_rules,
            captures,
            query,
            declared: None,
            guarded: language == SourceLanguage::Terraform,
        })
    }

    /// The same engine able to evaluate its declaration rules over `declarations`.
    pub fn with_declarations(
        mut self,
        declarations: &[Declaration],
        policies: &[TlsPolicy],
    ) -> Result<Self, EngineError> {
        let table = Table::new(&self.rules, declarations, policies)?;
        self.declared = (!table.is_empty()).then_some(table);
        Ok(self)
    }
}

/// The words that decide whether a file can match any rule: for each rule, its `context_any`
/// words, or the first of its `context_all` words (a file must hold all of them, so any one
/// is necessary). A rule with no context makes the filter useless, and then there is none.
/// Each rule's words keep the letter case of [`Rule::context_case`].
fn prefilter_of(rules: &[&Rule]) -> Option<RegexSet> {
    let mut words: Vec<String> = Vec::new();
    for rule in rules {
        let context = rule.pattern.context();
        let fold = match rule.context_case() {
            LetterCase::Folded => "(?i)",
            LetterCase::Exact => "",
        };
        if context.any.is_empty() {
            words.push(format!("{fold}{}", regex::escape(context.all.first()?)));
        } else {
            words.extend(
                context
                    .any
                    .iter()
                    .map(|word| format!("{fold}{}", regex::escape(word))),
            );
        }
    }
    RegexSetBuilder::new(words)
        .size_limit(SCANNER_REGEX_SIZE_LIMIT)
        .build()
        .ok()
}

fn compile(rule: &Rule, matcher: Matcher) -> Result<CompiledRule, EngineError> {
    let context = ContextCheck::new(rule.pattern.context(), rule.context_case())
        .ok_or_else(|| EngineError::new(&rule.id, "the context words are too large"))?;
    let algorithm_filter = rule
        .algorithm_match
        .as_deref()
        .map(|expression| algorithm_filter_of(rule, expression))
        .transpose()?;
    Ok(CompiledRule {
        rule: Arc::new(rule.clone()),
        matcher,
        context,
        algorithm_filter,
        family_resolver: FamilyResolver::new(rule)?,
        variant_resolver: VariantResolver::new(rule)?,
    })
}

/// The whole-name, case-insensitive form of `algorithm_match`.
fn algorithm_filter_of(rule: &Rule, expression: &str) -> Result<Regex, EngineError> {
    whole_name_regex(expression)
        .ok_or_else(|| EngineError::new(&rule.id, "the algorithm filter does not compile"))
}

fn regex_of(rule: &Rule, expression: &str) -> Result<Regex, EngineError> {
    RegexBuilder::new(expression)
        .size_limit(SCANNER_REGEX_SIZE_LIMIT)
        .build()
        .map_err(|_| EngineError::new(&rule.id, "the regular expression does not compile"))
}

#[cfg(test)]
mod tests {
    use super::LanguageEngine;
    use crate::language::SourceLanguage;
    use torvon_rules::{load_rules, RuleSet};

    const TWO_RULES: &str = r#"schema = 1
[[rule]]
id = "call-rule"
language = "java"
pqc = "not-flagged"
severity = "high"
asset = "algorithm"
primitive = "pke"
algorithm = "RSA"
recommendation = "r"
positive = ["java/call-rule/positive-01.java"]
negative = ["java/call-rule/negative-01.java"]
[rule.pattern]
kind = "query"
expression = '''(method_invocation name: (identifier) @n (#eq? @n "initialize")) @finding'''

[[rule]]
id = "text-rule"
language = "java"
pqc = "not-flagged"
severity = "high"
asset = "algorithm"
primitive = "pke"
algorithm = "RSA"
recommendation = "r"
positive = ["java/text-rule/positive-01.java"]
negative = ["java/text-rule/negative-01.java"]
[rule.pattern]
kind = "regex"
expression = '''initialize\('''
"#;

    #[test]
    fn query_rules_join_into_one_query_and_regex_rules_stay_apart() {
        let set = load_rules(&[("test.toml", TWO_RULES.as_bytes())]).expect("valid");
        let rules: Vec<_> = set.rules().iter().collect();
        let engine = LanguageEngine::new(SourceLanguage::Java, &rules).expect("compiles");
        assert_eq!(engine.rules.len(), 2);
        assert_eq!(engine.query_rules.len(), 1);
        assert_eq!(engine.query.pattern_count(), engine.helper_patterns + 1);
        assert!(engine.captures.finding.is_some());
        assert!(engine.captures.key_size.is_none());
        assert!(engine.captures.comment.is_some());
        assert!(engine.captures.const_name.is_some());
    }

    #[test]
    fn a_language_with_only_regex_rules_still_runs_the_helper_patterns() {
        let set = load_rules(&[("test.toml", TWO_RULES.as_bytes())]).expect("valid");
        let rules: Vec<_> = set.rules().iter().filter(|r| r.id == "text-rule").collect();
        let engine = LanguageEngine::new(SourceLanguage::Java, &rules).expect("compiles");
        assert_eq!(engine.query.pattern_count(), engine.helper_patterns);
        assert!(engine.captures.finding.is_none());
    }
}
