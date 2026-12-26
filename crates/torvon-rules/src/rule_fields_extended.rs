//! Reads the extended fields: per-algorithm values, anti-pattern, asset, primitive, file
//! scope, search, redaction and the key-size severity band.

use toml::{Table, Value};
use torvon_cbom::{AssetKind, Primitive};

use crate::algorithm_variant::AlgorithmVariant;
use crate::anti_pattern::AntiPattern;
use crate::config_grammar::ConfigGrammar;
use crate::file_scope::{FileScope, ScopeFault, ScopeTarget, MAX_SCOPE_ENTRIES};
use crate::rule::{KeySizeSeverity, Language, SearchScope, Severity};
use crate::rule_fields::{Presence, Reader};
use crate::rule_limits::{MAX_KEY_SIZE_BITS, MAX_TEXT_CHARS};
use crate::rule_problem::ProblemKind;

const BAND_FIELDS: [&str; 3] = ["below", "severity", "recommendation"];
const BAND_PREFIX: &str = "severity_by_key_size.";

/// The extended fields as read. `by_algorithm`, `asset` and `files` are `None` after a
/// reported problem.
pub(crate) struct Extended {
    pub(crate) by_algorithm: Option<Vec<AlgorithmVariant>>,
    pub(crate) grammar: Option<ConfigGrammar>,
    pub(crate) anti_pattern: Option<AntiPattern>,
    pub(crate) asset: Option<AssetKind>,
    pub(crate) primitive: Option<Primitive>,
    pub(crate) files: Option<FileScope>,
    pub(crate) search: SearchScope,
    pub(crate) redact: bool,
    pub(crate) severity_by_key_size: Option<KeySizeSeverity>,
}

impl Reader<'_> {
    pub(crate) fn extended(&mut self, table: &Table, language: Option<Language>) -> Extended {
        let grammar = self.choice::<ConfigGrammar>(table, "grammar", Presence::Optional);
        Extended {
            by_algorithm: self.by_algorithm(table),
            grammar,
            anti_pattern: self.choice::<AntiPattern>(table, "anti_pattern", Presence::Optional),
            asset: self.choice::<AssetKind>(table, "asset", Presence::Required),
            primitive: self.choice::<Primitive>(table, "primitive", Presence::Optional),
            files: self.scope(table, language, grammar),
            search: self
                .choice::<SearchScope>(table, "search", Presence::Optional)
                .unwrap_or(SearchScope::Code),
            redact: self.boolean(table, "redact").unwrap_or(false),
            severity_by_key_size: self.key_size_band(table),
        }
    }

    /// The scope the rule writes, or the language default when it writes none.
    fn scope(
        &mut self,
        table: &Table,
        language: Option<Language>,
        grammar: Option<ConfigGrammar>,
    ) -> Option<FileScope> {
        let language = language?;
        if !table.contains_key("files") {
            if table.contains_key("grammar") {
                let detail = "a rule with a grammar names the files it runs on";
                self.flag("files", ProblemKind::MissingField, detail);
                return None;
            }
            return Some(FileScope::default_for(language));
        }
        let entries = self.list(table, "files", Presence::Optional)?;
        let target = grammar.map_or(ScopeTarget::Language(language), ScopeTarget::Grammar);
        match FileScope::parse(entries, target) {
            Ok(scope) => Some(scope),
            Err(ScopeFault::TooMany) => {
                let detail = format!("more than {MAX_SCOPE_ENTRIES} entries");
                self.flag("files", ProblemKind::OverLimit, detail);
                None
            }
            Err(ScopeFault::Entry(why)) => {
                self.flag("files", ProblemKind::BadValue, why);
                None
            }
            Err(ScopeFault::WrongLanguage) => {
                let kind = grammar.map_or(language.as_str(), ConfigGrammar::as_str);
                let detail = format!("no entry can match a {kind} file");
                self.flag("files", ProblemKind::BadValue, detail);
                None
            }
        }
    }

    fn key_size_band(&mut self, table: &Table) -> Option<KeySizeSeverity> {
        let inner = match table.get("severity_by_key_size") {
            None => return None,
            Some(Value::Table(inner)) => inner,
            Some(_) => {
                self.flag(
                    "severity_by_key_size",
                    ProblemKind::BadValue,
                    "must be a table",
                );
                return None;
            }
        };
        self.prefix = BAND_PREFIX;
        self.refuse_unknown(inner, &BAND_FIELDS);
        let below = self.integer(inner, "below", (1, MAX_KEY_SIZE_BITS));
        let severity = self.choice::<Severity>(inner, "severity", Presence::Required);
        let recommendation = self.text(inner, "recommendation", MAX_TEXT_CHARS, Presence::Optional);
        self.prefix = "";
        Some(KeySizeSeverity {
            recommendation,
            below: below?,
            severity: severity?,
        })
    }
}
