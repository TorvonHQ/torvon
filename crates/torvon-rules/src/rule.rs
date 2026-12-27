//! A detection rule written as data, and the value types of its fields.

use torvon_cbom::{AssetKind, MaterialType, Pqc, Primitive};

use crate::algorithm_variant::AlgorithmVariant;
use crate::anti_pattern::AntiPattern;
use crate::config_grammar::ConfigGrammar;
use crate::family_rule::FamilyRule;
use crate::file_scope::FileScope;
use crate::rule_declaration::DeclarationPattern;
use crate::text_enum::text_enum;

text_enum! {
    /// Language a rule applies to. The text forms are exactly what `--lang` accepts.
    Language {
        /// Java.
        Java => "java",
        /// Go.
        Go => "go",
        /// C# and .NET.
        Csharp => "csharp",
        /// TypeScript and TSX: `.ts`, `.tsx`, `.mts`, `.cts`.
        Ts => "ts",
        /// JavaScript and JSX: `.js`, `.jsx`, `.mjs`, `.cjs`.
        Js => "js",
        /// Terraform and `OpenTofu`: `.tf`, `.tofu`, `.tfvars`.
        Terraform => "terraform",
        /// Python.
        Python => "python",
    }
}

text_enum! {
    /// How serious a finding of the rule is.
    Severity {
        /// Most serious.
        Critical => "critical",
        /// Serious.
        High => "high",
        /// Moderate.
        Medium => "medium",
        /// Minor.
        Low => "low",
        /// Informational.
        Info => "info",
    }
}

text_enum! {
    /// Which quantum threat the algorithm falls under.
    Track {
        /// Key exchange.
        A => "A",
        /// Signature.
        B => "B",
    }
}

text_enum! {
    /// What an attacker can do with the protected data.
    Status {
        /// Can be collected today and broken later.
        Collectable => "collectable",
        /// Can be forged after the break, and the signature lives long.
        ForgeableLongLived => "forgeable-long-lived",
        /// Can be forged after the break, and the signature is short-lived.
        ForgeableEphemeral => "forgeable-ephemeral",
    }
}

text_enum! {
    /// Where a regular expression looks.
    SearchScope {
        /// Source with comments blanked out: a comment never fires the rule.
        Code => "code",
        /// The whole file, comments included. Only for rules that redact what they match.
        Everywhere => "everywhere",
    }
}

/// Words a file must contain before a rule applies. Literal, searched in the text with comments
/// blanked out, in the letter case of [`Rule::context_case`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContextWords {
    /// At least one of these must appear; empty means no condition.
    pub any: Vec<String>,
    /// All of these must appear; empty means no condition.
    pub all: Vec<String>,
}

/// How the context words of a rule compare letter case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LetterCase {
    /// `Alpha` matches `Alpha` only.
    Exact,
    /// `Alpha` also matches `alpha` and `ALPHA`.
    Folded,
}

/// What a rule looks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pattern {
    /// A regular expression, with the words the file must also contain.
    Regex {
        /// The expression.
        expression: String,
        /// Words that must also appear in the file.
        context: ContextWords,
    },
    /// A tree-sitter query, checked against its grammar by the detectors.
    Query {
        /// The query text.
        expression: String,
        /// Words that must also appear in the file.
        context: ContextWords,
    },
    /// Arguments of Terraform resources, described as data.
    Declaration {
        /// What is reported.
        select: DeclarationPattern,
        /// Always empty: the declarations name what is read.
        context: ContextWords,
    },
}

impl Pattern {
    /// The words the file must contain.
    #[must_use]
    pub fn context(&self) -> &ContextWords {
        match self {
            Self::Regex { context, .. }
            | Self::Query { context, .. }
            | Self::Declaration { context, .. } => context,
        }
    }
}

/// A different severity for keys shorter than a given size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeySizeSeverity {
    /// Key sizes in bits under this value get `severity`.
    pub below: u32,
    /// The severity for a key under `below`.
    pub severity: Severity,
    /// The text of such a finding, when the rule's does not say enough.
    pub recommendation: Option<String>,
}

/// One validated detection rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Unique name: lowercase letters, digits and hyphens.
    pub id: String,
    /// Language the rule applies to.
    pub language: Language,
    /// The configuration grammar the rule is written for; `None` for a rule on code.
    pub grammar: Option<ConfigGrammar>,
    /// What to look for.
    pub pattern: Pattern,
    /// How serious a finding is; the default when no key-size band applies.
    pub severity: Severity,
    /// What to do instead.
    pub recommendation: String,
    /// Short name of what the rule finds, the title of an alert; absent on inventory rules.
    pub title: Option<String>,
    /// Corpus cases, relative to the corpus root, that must trigger the rule.
    pub positive: Vec<String>,
    /// Corpus cases, relative to the corpus root, that must not trigger it.
    pub negative: Vec<String>,
    /// Algorithm the rule is about; a query rule may leave it to an `@algorithm` capture.
    pub algorithm: Option<String>,
    /// Which algorithm names an `@algorithm` capture accepts: a regular expression that must
    /// match the whole name, compared without regard to case. The name is the literal, or the
    /// constant or concatenation of literals it resolves to in the same file.
    pub algorithm_match: Option<String>,
    /// Track, status or primitive per algorithm name, over the rule's own; first match wins.
    pub by_algorithm: Vec<AlgorithmVariant>,
    /// Quantum threat track, when there is one.
    pub track: Option<Track>,
    /// Collectable or forgeable, when stated.
    pub status: Option<Status>,
    /// What a finding means for the post-quantum migration.
    pub pqc: Pqc,
    /// How the family of a vulnerable finding is decided; present exactly when vulnerable.
    pub family: Option<FamilyRule>,
    /// Names or links, never fetched.
    pub references: Vec<String>,
    /// The anti-pattern the rule implements, when it implements one.
    pub anti_pattern: Option<AntiPattern>,
    /// What kind of asset a finding of the rule is.
    pub asset: AssetKind,
    /// What the algorithm is for; present exactly when `asset` is an algorithm.
    pub primitive: Option<Primitive>,
    /// The kind of material; present exactly when `asset` is material.
    pub material: Option<MaterialType>,
    /// The files the rule runs on.
    pub files: FileScope,
    /// npm packages a file must import before the rule runs on it; empty means no condition.
    pub imports: Vec<String>,
    /// Where a regular expression looks.
    pub search: SearchScope,
    /// True for a rule whose matches are secrets: a finding carries no captured text.
    pub redact: bool,
    /// A different severity for small keys, when the rule has one.
    pub severity_by_key_size: Option<KeySizeSeverity>,
}

impl Rule {
    /// A rule with the required fields and the defaults for the rest: an algorithm asset of
    /// unknown primitive, the language's files, a search in code, no redaction. Used by tests
    /// and by code that builds rules in memory; the loader sets every field itself.
    #[must_use]
    pub fn new(
        id: &str,
        language: Language,
        pattern: Pattern,
        severity: Severity,
        recommendation: &str,
    ) -> Self {
        Self {
            id: id.to_string(),
            language,
            grammar: None,
            pattern,
            severity,
            recommendation: recommendation.to_string(),
            title: None,
            positive: Vec::new(),
            negative: Vec::new(),
            algorithm: None,
            algorithm_match: None,
            by_algorithm: Vec::new(),
            track: None,
            status: None,
            pqc: Pqc::NotFlagged,
            family: None,
            references: Vec::new(),
            anti_pattern: None,
            asset: AssetKind::Algorithm,
            primitive: Some(Primitive::Unknown),
            material: None,
            files: FileScope::default_for(language),
            imports: Vec::new(),
            search: SearchScope::Code,
            redact: false,
            severity_by_key_size: None,
        }
    }

    /// How the context words compare letter case: folded for a configuration rule, because
    /// .NET reads configuration keys without regard to case; exact for code.
    #[must_use]
    pub const fn context_case(&self) -> LetterCase {
        if self.grammar.is_some() {
            LetterCase::Folded
        } else {
            LetterCase::Exact
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Language, LetterCase, Pattern, Rule, SearchScope, Severity, Status, Track};
    use crate::config_grammar::ConfigGrammar;

    #[test]
    fn configuration_rules_fold_letter_case_and_code_rules_do_not() {
        let pattern = Pattern::Regex {
            expression: "x".to_string(),
            context: super::ContextWords::default(),
        };
        let mut rule = Rule::new("r", Language::Csharp, pattern, Severity::Info, "fix");
        assert_eq!(rule.context_case(), LetterCase::Exact);
        rule.grammar = Some(ConfigGrammar::Json);
        assert_eq!(rule.context_case(), LetterCase::Folded);
    }

    #[test]
    fn languages_use_the_text_forms_of_the_lang_option() {
        let forms: Vec<_> = Language::ALL.iter().map(|l| l.as_str()).collect();
        let expected = ["java", "go", "csharp", "ts", "js", "terraform", "python"];
        assert_eq!(forms, expected);
    }

    #[test]
    fn every_value_round_trips_through_its_text_form() {
        for language in Language::ALL {
            assert_eq!(Language::parse(language.as_str()), Some(*language));
        }
        for severity in Severity::ALL {
            assert_eq!(Severity::parse(severity.as_str()), Some(*severity));
        }
        for track in Track::ALL {
            assert_eq!(Track::parse(track.as_str()), Some(*track));
        }
        for status in Status::ALL {
            assert_eq!(Status::parse(status.as_str()), Some(*status));
        }
        for scope in SearchScope::ALL {
            assert_eq!(SearchScope::parse(scope.as_str()), Some(*scope));
        }
    }

    #[test]
    fn severities_and_statuses_have_the_documented_names() {
        let severities: Vec<_> = Severity::ALL.iter().map(|s| s.as_str()).collect();
        assert_eq!(severities, ["critical", "high", "medium", "low", "info"]);
        let statuses: Vec<_> = Status::ALL.iter().map(|s| s.as_str()).collect();
        assert_eq!(
            statuses,
            ["collectable", "forgeable-long-lived", "forgeable-ephemeral"]
        );
    }

    #[test]
    fn an_unknown_text_is_not_a_value() {
        assert_eq!(Language::parse("Java"), None);
        assert_eq!(Severity::parse("severe"), None);
        assert_eq!(Track::parse("a"), None);
        assert_eq!(Status::parse(""), None);
        assert_eq!(SearchScope::parse("comments"), None);
    }
}
