//! The classes of a key exchange finding, read from data built into the binary (FR-010).

use std::collections::BTreeSet;

use serde::Deserialize;
use torvon_cbom::Severity;

use crate::data_error::DataError;

const FILE: &str = "taxonomy.toml";
const BUILTIN: &str = include_str!("../data/taxonomy.toml");

/// A public document that supports the explanation of a class.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    /// The name of the document.
    pub label: String,
    /// Where it is published.
    pub url: String,
}

/// One class of a key exchange finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxonomyClass {
    /// The rule id written in findings.
    pub id: String,
    /// The name of the class.
    pub row: String,
    /// The severity of its finding.
    pub severity: Severity,
    /// One sentence on what to do.
    pub fix: String,
    /// An extra sentence; may be empty.
    pub note: String,
    /// What the finding is, in a few words.
    pub title: String,
    /// One sentence on why it matters.
    pub why: String,
    /// The documents behind `why`; may be empty.
    pub references: Vec<Reference>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClassEntry {
    id: String,
    row: String,
    severity: String,
    fix: String,
    note: String,
    title: String,
    why: String,
    #[serde(default)]
    references: Vec<Reference>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TaxonomyFile {
    #[serde(default)]
    origin_note: String,
    #[serde(default)]
    unknown_terminator_note: String,
    class: Vec<ClassEntry>,
}

/// The classes, most severe first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taxonomy {
    classes: Vec<TaxonomyClass>,
    origin_note: String,
    unknown_terminator_note: String,
}

impl Taxonomy {
    /// Every class, most severe first.
    pub fn classes(&self) -> &[TaxonomyClass] {
        &self.classes
    }

    /// How to measure the origin behind a terminator.
    pub fn origin_note(&self) -> &str {
        &self.origin_note
    }

    /// What an unidentified terminator may leave unmeasured.
    pub fn unknown_terminator_note(&self) -> &str {
        &self.unknown_terminator_note
    }

    /// The class with this id.
    pub fn class(&self, id: &str) -> Option<&TaxonomyClass> {
        self.classes.iter().find(|class| class.id == id)
    }
}

/// The taxonomy built into this binary.
pub fn builtin_taxonomy() -> Result<Taxonomy, DataError> {
    parse_taxonomy(BUILTIN)
}

/// Reads a taxonomy, refusing unknown keys, repeated ids, unknown severities and a class
/// listed after a less severe one.
pub fn parse_taxonomy(text: &str) -> Result<Taxonomy, DataError> {
    let fail = |problem| DataError {
        file: FILE,
        problem,
    };
    let file: TaxonomyFile = toml::from_str(text).map_err(|_| fail("not a taxonomy"))?;
    let classes = file
        .class
        .into_iter()
        .map(|entry| class_of(entry).ok_or_else(|| fail("unknown severity")))
        .collect::<Result<Vec<_>, _>>()?;
    let ids: BTreeSet<&str> = classes.iter().map(|c| c.id.as_str()).collect();
    if ids.len() != classes.len() {
        return Err(fail("a class is listed twice"));
    }
    // `Severity` is declared most severe first.
    if !classes.windows(2).all(|w| w[0].severity <= w[1].severity) {
        return Err(fail("the classes are not listed most severe first"));
    }
    Ok(Taxonomy {
        classes,
        origin_note: file.origin_note,
        unknown_terminator_note: file.unknown_terminator_note,
    })
}

fn class_of(entry: ClassEntry) -> Option<TaxonomyClass> {
    Some(TaxonomyClass {
        severity: Severity::parse(&entry.severity)?,
        id: entry.id,
        row: entry.row,
        fix: entry.fix,
        note: entry.note,
        title: entry.title,
        why: entry.why,
        references: entry.references,
    })
}
