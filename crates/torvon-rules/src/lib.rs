//! torvon-rules: detection rules as data. A rule file is text; the loader turns it into
//! validated rules; detectors read them through the `RuleSet` trait.
//!
//! Boundary: text in, rules out. No filesystem, no matching, no printing.

mod algorithm_variant;
mod anti_pattern;
mod builtin_catalogue;
mod config_grammar;
mod declaration;
mod declaration_check;
mod example_path;
mod family_rule;
mod file_scope;
mod library;
mod library_check;
mod library_loader;
mod name_catalogue;
mod rule;
mod rule_check;
mod rule_consistency;
mod rule_declaration;
mod rule_fields;
mod rule_fields_extended;
mod rule_limits;
mod rule_loader;
mod rule_mapping;
mod rule_pattern;
mod rule_problem;
mod rule_set;
mod rule_text;
mod scope_entry;
mod text_enum;
mod tls_policy;

pub use algorithm_variant::AlgorithmVariant;
pub use anti_pattern::AntiPattern;
pub use builtin_catalogue::builtin_rules;
pub use config_grammar::ConfigGrammar;
pub use declaration::{Declaration, Forced, Sibling};
pub use family_rule::FamilyRule;
pub use file_scope::FileScope;
pub use library::{selects, Library};
pub use name_catalogue::{load_names, NameCatalogue};
pub use rule::{
    ContextWords, KeySizeSeverity, Language, LetterCase, Pattern, Rule, SearchScope, Severity,
    Status, Track,
};
pub use rule_declaration::{
    DeclarationPattern, Mapping, PolicyClass, SizeFrom, Usage, UsageOutcome, ValueEntry,
};
pub use rule_limits::{
    MAX_FILE_BYTES, MAX_LIST_ITEMS, MAX_PROBLEMS, MAX_RULES_PER_FILE, MAX_TEXT_CHARS,
    REGEX_NEST_LIMIT, SCANNER_REGEX_SIZE_LIMIT,
};
pub use rule_loader::load_rules;
pub use rule_problem::{ProblemKind, RuleProblem};
pub use rule_set::{LoadedRuleSet, RuleSet};
pub use tls_policy::{MlKem, TlsPolicy, TlsVersion};
