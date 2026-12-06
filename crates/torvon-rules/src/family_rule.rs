//! The `family` field of a vulnerable rule: how the algorithm family of its findings is
//! decided. Data only; the detectors compile and apply the name patterns.

use toml::{Table, Value};
use torvon_cbom::Family;

use crate::rule_check::regex_fault;
use crate::rule_fields::{Presence, Reader};
use crate::rule_limits::MAX_PATTERN_CHARS;
use crate::rule_problem::{echo, ProblemKind};

/// How a rule states the family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FamilyRule {
    /// Every finding of the rule has this family.
    Fixed(Family),
    /// The family whose pattern matches the whole algorithm name, without regard to case.
    /// No match, or more than one, means `unknown`.
    ByName(Vec<(Family, String)>),
}

impl Reader<'_> {
    /// Reads the optional `family`: one value, or a table from family to name pattern.
    pub(crate) fn family(&mut self, table: &Table) -> Option<FamilyRule> {
        match table.get("family")? {
            Value::String(_) => self
                .choice::<Family>(table, "family", Presence::Optional)
                .map(FamilyRule::Fixed),
            Value::Table(names) if !names.is_empty() => self.family_table(names),
            _ => {
                let detail = "must be a family or a table from family to name pattern";
                self.flag("family", ProblemKind::BadValue, detail);
                None
            }
        }
    }

    fn family_table(&mut self, names: &Table) -> Option<FamilyRule> {
        let entries: Vec<_> = names
            .iter()
            .filter_map(|(key, value)| self.family_entry(key, value))
            .collect();
        (entries.len() == names.len()).then_some(FamilyRule::ByName(entries))
    }

    fn family_entry(&mut self, key: &str, value: &Value) -> Option<(Family, String)> {
        // `unknown` is what no match means, so it has no pattern of its own.
        let Some(family) = Family::parse(key).filter(|family| *family != Family::Unknown) else {
            let detail = format!("unknown family \"{}\"", echo(key));
            self.flag("family", ProblemKind::BadValue, detail);
            return None;
        };
        let Value::String(pattern) = value else {
            self.flag("family", ProblemKind::BadValue, "a pattern must be text");
            return None;
        };
        if pattern.chars().count() > MAX_PATTERN_CHARS {
            self.flag("family", ProblemKind::OverLimit, "a pattern is too long");
            return None;
        }
        if let Some(fault) = regex_fault(pattern) {
            self.flag("family", ProblemKind::BadPattern, fault.message());
            return None;
        }
        Some((family, pattern.clone()))
    }
}
