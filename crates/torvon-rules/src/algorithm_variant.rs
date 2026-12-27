//! The `[[rule.by_algorithm]]` entries of a rule: the track, status or primitive of the
//! findings whose algorithm name matches. Data only; the detectors compile and apply the
//! patterns. Whether an entry agrees with its rule is checked in `rule_consistency`.

use toml::{Table, Value};
use torvon_cbom::{AssetKind, MaterialType, Primitive};

use crate::rule::{Status, Track};
use crate::rule_fields::{Presence, Reader};
use crate::rule_limits::{MAX_ID_CHARS, MAX_VARIANTS};
use crate::rule_problem::ProblemKind;

const FIELD: &str = "by_algorithm";
const ENTRY_PREFIX: &str = "by_algorithm.";
const ENTRY_KEYS: [&str; 7] = [
    "match",
    "track",
    "status",
    "primitive",
    "name",
    "asset",
    "material",
];

/// One entry. The first entry whose pattern matches a finding's algorithm applies to it; a
/// value the entry leaves unset keeps the rule's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlgorithmVariant {
    /// A regular expression over the whole algorithm name, letter case ignored.
    pub pattern: String,
    /// The track for matching names.
    pub track: Option<Track>,
    /// The status for matching names.
    pub status: Option<Status>,
    /// The primitive for matching names.
    pub primitive: Option<Primitive>,
    /// The name of the asset, when the matched text is not the algorithm name.
    pub name: Option<String>,
    /// The kind of asset, when it is not the rule's.
    pub asset: Option<AssetKind>,
    /// The kind of material; present exactly when the asset is material.
    pub material: Option<MaterialType>,
}

impl Reader<'_> {
    /// Reads the optional list of entries; empty when the rule has none.
    pub(crate) fn by_algorithm(&mut self, table: &Table) -> Option<Vec<AlgorithmVariant>> {
        let entries = match table.get(FIELD) {
            None => return Some(Vec::new()),
            Some(Value::Array(entries)) => entries,
            Some(_) => {
                self.flag(FIELD, ProblemKind::BadValue, "must be a list of tables");
                return None;
            }
        };
        if entries.len() > MAX_VARIANTS {
            let detail = format!("more than {MAX_VARIANTS} entries");
            self.flag(FIELD, ProblemKind::OverLimit, detail);
            return None;
        }
        let read: Vec<_> = entries
            .iter()
            .filter_map(|entry| self.variant(entry))
            .collect();
        (read.len() == entries.len()).then_some(read)
    }

    fn variant(&mut self, entry: &Value) -> Option<AlgorithmVariant> {
        let Value::Table(entry) = entry else {
            self.flag(FIELD, ProblemKind::BadValue, "each entry must be a table");
            return None;
        };
        let before = self.problems.len();
        self.prefix = ENTRY_PREFIX;
        self.refuse_unknown(entry, &ENTRY_KEYS);
        let pattern = self.variant_pattern(entry);
        let variant = AlgorithmVariant {
            pattern: pattern.unwrap_or_default(),
            track: self.choice::<Track>(entry, "track", Presence::Optional),
            status: self.choice::<Status>(entry, "status", Presence::Optional),
            primitive: self.choice::<Primitive>(entry, "primitive", Presence::Optional),
            name: self.text(entry, "name", MAX_ID_CHARS, Presence::Optional),
            asset: self.choice::<AssetKind>(entry, "asset", Presence::Optional),
            material: self.choice::<MaterialType>(entry, "material", Presence::Optional),
        };
        self.prefix = "";
        let sets_nothing = !ENTRY_KEYS[1..].iter().any(|key| entry.contains_key(*key));
        if sets_nothing && self.problems.len() == before {
            let detail = "an entry sets at least one value besides match";
            self.flag(FIELD, ProblemKind::MissingField, detail);
        }
        (self.problems.len() == before).then_some(variant)
    }

    fn variant_pattern(&mut self, entry: &Table) -> Option<String> {
        self.regex_text(entry, "match", Presence::Required)
    }
}
