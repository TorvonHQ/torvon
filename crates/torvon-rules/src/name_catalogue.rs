//! Equivalent algorithm names as data: which written names mean which canonical name. A name
//! that is not listed stays as written.

use std::collections::BTreeMap;

use toml::{Table, Value};

use crate::rule::Language;
use crate::rule_limits::{MAX_FILE_BYTES, MAX_TEXT_CHARS};
use crate::rule_problem::{ProblemKind, RuleProblem, FILE_LEVEL};

const SOURCE: &str = "algorithm-names.toml";
const SCHEMA: i64 = 1;
const ENTRY_KEYS: [&str; 3] = ["canonical", "written", "language"];

/// Canonical names by written name, lower case. An entry may hold for one language only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameCatalogue {
    entries: BTreeMap<String, Vec<(Option<Language>, String)>>,
}

impl NameCatalogue {
    /// A catalogue that lists no name.
    pub(crate) const EMPTY: Self = Self {
        entries: BTreeMap::new(),
    };

    /// The canonical name of `written` in `language`, ignoring letter case and nothing else.
    #[must_use]
    pub fn canonical(&self, written: &str, language: Language) -> Option<&str> {
        let found = self.entries.get(&written.to_ascii_lowercase())?;
        let of = |wanted: Option<Language>| found.iter().find(|(l, _)| *l == wanted);
        of(Some(language))
            .or_else(|| of(None))
            .map(|(_, canonical)| canonical.as_str())
    }

    /// Adds `written`; `false` when it already has another canonical name in a language the
    /// entry holds for.
    fn add(&mut self, written: &str, language: Option<Language>, canonical: &str) -> bool {
        let found = self
            .entries
            .entry(written.to_ascii_lowercase())
            .or_default();
        let clashes = found.iter().any(|(other, name)| {
            name != canonical && (language.is_none() || other.is_none() || *other == language)
        });
        if !found.iter().any(|(other, _)| *other == language) {
            found.push((language, canonical.to_string()));
        }
        !clashes
    }
}

fn problem(kind: ProblemKind, detail: &str) -> Vec<RuleProblem> {
    vec![RuleProblem::new(SOURCE, FILE_LEVEL, None, kind, detail)]
}

/// Reads a name file. Every defect refuses the whole file.
pub fn load_names(bytes: &[u8]) -> Result<NameCatalogue, Vec<RuleProblem>> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(problem(ProblemKind::OverLimit, "the file is too large"));
    }
    let table: Table = std::str::from_utf8(bytes)
        .ok()
        .and_then(|text| toml::from_str(text).ok())
        .ok_or_else(|| problem(ProblemKind::Syntax, "not a TOML file"))?;
    if table.get("schema").and_then(Value::as_integer) != Some(SCHEMA) {
        return Err(problem(ProblemKind::UnknownSchema, "schema must be 1"));
    }
    if table.keys().any(|key| key != "schema" && key != "name") {
        return Err(problem(ProblemKind::UnknownField, "unknown key"));
    }
    let entries = table
        .get("name")
        .and_then(Value::as_array)
        .ok_or_else(|| problem(ProblemKind::MissingField, "no [[name]] entry"))?;
    let mut catalogue = NameCatalogue::default();
    for entry in entries {
        read_entry(&mut catalogue, entry)?;
    }
    Ok(catalogue)
}

fn read_entry(catalogue: &mut NameCatalogue, entry: &Value) -> Result<(), Vec<RuleProblem>> {
    let entry = entry
        .as_table()
        .ok_or_else(|| problem(ProblemKind::BadValue, "an entry must be a table"))?;
    if entry.keys().any(|key| !ENTRY_KEYS.contains(&key.as_str())) {
        return Err(problem(
            ProblemKind::UnknownField,
            "unknown key in an entry",
        ));
    }
    let canonical = entry
        .get("canonical")
        .and_then(name_text)
        .ok_or_else(|| problem(ProblemKind::BadValue, "canonical must be a name"))?;
    let language = match entry.get("language") {
        None => None,
        Some(value) => Some(
            value
                .as_str()
                .and_then(Language::parse)
                .ok_or_else(|| problem(ProblemKind::BadValue, "unknown language"))?,
        ),
    };
    let written: Option<Vec<&str>> = entry
        .get("written")
        .and_then(Value::as_array)
        .and_then(|list| list.iter().map(name_text).collect());
    let written =
        written.ok_or_else(|| problem(ProblemKind::BadValue, "written must be a list of names"))?;
    // The canonical name also matches itself, unless the entry holds for one language.
    let own = language.is_none().then_some(canonical);
    for name in written.into_iter().chain(own) {
        if !catalogue.add(name, language, canonical) {
            return Err(problem(
                ProblemKind::Inconsistent,
                "a written name has two canonical names",
            ));
        }
    }
    Ok(())
}

fn name_text(value: &Value) -> Option<&str> {
    value
        .as_str()
        .filter(|text| !text.trim().is_empty() && text.len() <= MAX_TEXT_CHARS)
}
