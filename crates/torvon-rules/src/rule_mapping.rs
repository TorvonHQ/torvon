//! Reads the `[[rule.pattern.mapping]]` tables of a declaration rule.

use toml::{Table, Value};
use torvon_cbom::Primitive;

use crate::rule::{Status, Track};
use crate::rule_declaration::{Mapping, SizeFrom, Usage, UsageOutcome, ValueEntry};
use crate::rule_fields::{Presence, Reader};
use crate::rule_limits::MAX_ID_CHARS;
use crate::rule_problem::{echo, ProblemKind};

const MAPPING_FIELDS: [&str; 3] = ["declarations", "usage", "value"];
const USAGE_FIELDS: [&str; 4] = ["argument", "default", "source", "read"];
const SIZE_FIELDS: [&str; 5] = ["argument", "default", "source", "read", "match"];
const VALUE_FIELDS: [&str; 7] = [
    "match",
    "algorithm",
    "size",
    "track",
    "status",
    "primitive",
    "on_usage",
];
const OUTCOME_FIELDS: [&str; 4] = ["algorithm", "track", "status", "primitive"];

impl Reader<'_> {
    pub(crate) fn mappings(&mut self, inner: &Table) -> Option<Vec<Mapping>> {
        self.tables(inner, "mapping", Self::mapping)
    }

    fn mapping(&mut self, table: &Table) -> Option<Mapping> {
        self.refuse_unknown(table, &MAPPING_FIELDS);
        let declarations = self.references(table);
        let usage = match self.sub_table(table, "usage", &USAGE_FIELDS) {
            Some(usage) => Some(self.usage(usage)?),
            None => None,
        };
        let values = self.tables(table, "value", Self::value_entry);
        Some(Mapping {
            declarations: declarations?,
            usage,
            values: values?,
        })
    }

    /// The table in `name`, when it is there, with no key outside `allowed`.
    fn sub_table<'t>(
        &mut self,
        table: &'t Table,
        name: &str,
        allowed: &[&str],
    ) -> Option<&'t Table> {
        let Value::Table(inner) = table.get(name)? else {
            self.flag(name, ProblemKind::BadValue, "must be a table");
            return None;
        };
        self.refuse_unknown(inner, allowed);
        Some(inner)
    }

    fn usage(&mut self, table: &Table) -> Option<Usage> {
        let argument = self.name(table, "argument", Presence::Required);
        let default = self.sourced_default(table);
        Some(Usage {
            argument: argument?,
            default,
        })
    }

    fn size_from(&mut self, table: &Table) -> Option<SizeFrom> {
        let argument = self.name(table, "argument", Presence::Required);
        let default = self.sourced_default(table);
        let pattern = self.regex_text(table, "match", Presence::Required);
        Some(SizeFrom {
            argument: argument?,
            default,
            pattern: pattern?,
        })
    }

    fn value_entry(&mut self, table: &Table) -> Option<ValueEntry> {
        self.refuse_unknown(table, &VALUE_FIELDS);
        let pattern = self.regex_text(table, "match", Presence::Required);
        let algorithm = self.text(table, "algorithm", MAX_ID_CHARS, Presence::Required);
        let size = match self.sub_table(table, "size", &SIZE_FIELDS) {
            Some(size) => Some(self.size_from(size)?),
            None => None,
        };
        let on_usage = self.outcomes(table);
        Some(ValueEntry {
            pattern: pattern?,
            algorithm: algorithm?,
            size,
            track: self.choice::<Track>(table, "track", Presence::Optional),
            status: self.choice::<Status>(table, "status", Presence::Optional),
            primitive: self.choice::<Primitive>(table, "primitive", Presence::Optional),
            on_usage: on_usage?,
        })
    }

    fn outcomes(&mut self, table: &Table) -> Option<Vec<UsageOutcome>> {
        let entries = match table.get("on_usage") {
            None => return Some(Vec::new()),
            Some(Value::Table(entries)) => entries,
            Some(_) => {
                self.flag("on_usage", ProblemKind::BadValue, "must be a table");
                return None;
            }
        };
        let found: Vec<_> = entries
            .iter()
            .filter_map(|(usage, entry)| self.outcome(usage, entry))
            .collect();
        (found.len() == entries.len()).then_some(found)
    }

    fn outcome(&mut self, usage: &str, entry: &Value) -> Option<UsageOutcome> {
        let Value::Table(entry) = entry else {
            let detail = format!("{} must be a table", echo(usage));
            self.flag("on_usage", ProblemKind::BadValue, detail);
            return None;
        };
        self.refuse_unknown(entry, &OUTCOME_FIELDS);
        Some(UsageOutcome {
            usage: usage.to_string(),
            algorithm: self.text(entry, "algorithm", MAX_ID_CHARS, Presence::Optional),
            track: self.choice::<Track>(entry, "track", Presence::Optional),
            status: self.choice::<Status>(entry, "status", Presence::Optional),
            primitive: self.choice::<Primitive>(entry, "primitive", Presence::Optional),
        })
    }
}
