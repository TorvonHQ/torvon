//! Reads the `[rule.pattern]` table: the kind, the expression, the context words and the
//! npm packages a file must import.

use toml::{Table, Value};
use torvon_cbom::PackageType;

use crate::library_check::package_fault;
use crate::rule::{ContextWords, Pattern};
use crate::rule_check::{regex_fault, PatternFault};
use crate::rule_fields::{Presence, Reader};
use crate::rule_limits::{MAX_CONTEXT_WORD_CHARS, MAX_ID_CHARS, MAX_PATTERN_CHARS};
use crate::rule_problem::{echo, ProblemKind};

const PATTERN_FIELDS: [&str; 5] = [
    "kind",
    "expression",
    "context_any",
    "context_all",
    "imports",
];
const PATTERN_PREFIX: &str = "pattern.";

/// The `[rule.pattern]` table as read. Each part is `None` after a reported problem; `imports`
/// is empty when the table names none.
pub(crate) struct PatternTable {
    pub(crate) pattern: Option<Pattern>,
    pub(crate) imports: Option<Vec<String>>,
}

impl Reader<'_> {
    pub(crate) fn pattern(&mut self, table: &Table) -> PatternTable {
        let inner = match table.get("pattern") {
            Some(Value::Table(inner)) => inner,
            Some(_) => {
                self.flag("pattern", ProblemKind::BadValue, "must be a table");
                return PatternTable::absent();
            }
            None => {
                self.flag("pattern", ProblemKind::MissingField, "missing");
                return PatternTable::absent();
            }
        };
        self.prefix = PATTERN_PREFIX;
        if inner.get("kind").and_then(Value::as_str) == Some("declaration") {
            return self.declaration_table(inner);
        }
        self.refuse_renamed_context(inner);
        let kind = self.text(inner, "kind", MAX_ID_CHARS, Presence::Required);
        let expression = self.text(inner, "expression", MAX_PATTERN_CHARS, Presence::Required);
        let any = self.words(inner, "context_any");
        let all = self.words(inner, "context_all");
        let pattern = match (kind, expression, any, all) {
            (Some(kind), Some(expression), Some(any), Some(all)) => {
                self.pattern_of(&kind, expression, ContextWords { any, all })
            }
            _ => None,
        };
        let imports = if inner.contains_key("imports") {
            self.import_names(inner)
        } else {
            Some(Vec::new())
        };
        self.prefix = "";
        PatternTable { pattern, imports }
    }

    fn declaration_table(&mut self, inner: &Table) -> PatternTable {
        let pattern = self
            .declaration_pattern(inner)
            .map(|select| Pattern::Declaration {
                select,
                context: ContextWords::default(),
            });
        self.prefix = "";
        PatternTable {
            pattern,
            imports: Some(Vec::new()),
        }
    }

    /// The `imports` of the pattern table: npm package names, at least one.
    fn import_names(&mut self, inner: &Table) -> Option<Vec<String>> {
        let names = self.list(inner, "imports", Presence::Optional)?;
        if names.is_empty() {
            self.flag(
                "imports",
                ProblemKind::BadValue,
                "must name at least one package",
            );
            return None;
        }
        if let Some(name) = names
            .iter()
            .find(|n| package_fault(n, PackageType::Npm).is_some())
        {
            let detail = format!("\"{}\" is not an npm package name", echo(name));
            self.flag("imports", ProblemKind::BadValue, detail);
            return None;
        }
        Some(names)
    }

    /// The old `context` key is named in the message, so a rule author sees what replaced it.
    fn refuse_renamed_context(&mut self, inner: &Table) {
        let others: Vec<&str> = PATTERN_FIELDS.to_vec();
        for key in inner.keys().filter(|key| !others.contains(&key.as_str())) {
            if key == "context" {
                self.flag(
                    "context",
                    ProblemKind::UnknownField,
                    "renamed: use context_any or context_all",
                );
            } else {
                self.flag(&echo(key), ProblemKind::UnknownField, "unknown field");
            }
        }
    }

    /// A list of context words; a word that is blank or too long is refused, because a blank
    /// word would match every file.
    fn words(&mut self, inner: &Table, name: &str) -> Option<Vec<String>> {
        let words = self.list(inner, name, Presence::Optional)?;
        let blank = words.iter().any(|word| word.trim().is_empty());
        let long = words
            .iter()
            .any(|word| word.chars().count() > MAX_CONTEXT_WORD_CHARS);
        if blank {
            self.flag(name, ProblemKind::BadValue, "words must not be empty");
        }
        if long {
            let detail = format!("a word is longer than {MAX_CONTEXT_WORD_CHARS} characters");
            self.flag(name, ProblemKind::OverLimit, detail);
        }
        (!blank && !long).then_some(words)
    }

    fn pattern_of(
        &mut self,
        kind: &str,
        expression: String,
        context: ContextWords,
    ) -> Option<Pattern> {
        match kind {
            "regex" => {
                if let Some(fault) = regex_fault(&expression) {
                    let problem = match fault {
                        PatternFault::MatchesEmpty => ProblemKind::PatternTooBroad,
                        PatternFault::Invalid | PatternFault::TooDeep => ProblemKind::BadPattern,
                    };
                    self.flag("expression", problem, fault.message());
                    return None;
                }
                Some(Pattern::Regex {
                    expression,
                    context,
                })
            }
            "query" if !expression.trim().is_empty() => Some(Pattern::Query {
                expression,
                context,
            }),
            "query" => {
                self.flag("expression", ProblemKind::BadValue, "must not be empty");
                None
            }
            other => {
                let detail = format!(
                    "unknown value \"{}\" (expected regex, query or declaration)",
                    echo(other)
                );
                self.flag("kind", ProblemKind::BadValue, detail);
                None
            }
        }
    }
}

impl PatternTable {
    /// The table of a rule without a usable `[rule.pattern]`.
    fn absent() -> Self {
        Self {
            pattern: None,
            imports: Some(Vec::new()),
        }
    }
}
