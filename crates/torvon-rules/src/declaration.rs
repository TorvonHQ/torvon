//! `[[declaration]]`: one Terraform argument the scan reads, as data of one provider. How it is
//! evaluated is decided by the detectors.

use toml::{Table, Value};

use crate::rule_check::regex_fault;
use crate::rule_fields::{label_of, Presence, Reader};
use crate::rule_limits::{MAX_ID_CHARS, MAX_TEXT_CHARS};
use crate::rule_problem::{ProblemKind, RuleProblem};
use crate::rule_text::RawRule;

const FIELDS: [&str; 13] = [
    "policy_set",
    "forced",
    "id",
    "provider",
    "resources",
    "block",
    "argument",
    "default",
    "source",
    "read",
    "quiet",
    "when_present",
    "when_value",
];
const SIBLING_FIELDS: [&str; 2] = ["argument", "values"];
const FORCED_FIELDS: [&str; 3] = ["argument", "values", "value"];

/// Another argument of the same resource, and the values it may have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sibling {
    /// The argument name.
    pub argument: String,
    /// The values that let the declaration apply.
    pub values: Vec<String>,
}

/// A sibling in the same block that decides the value, whatever is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forced {
    /// The argument name.
    pub argument: String,
    /// The values of it that fix the value.
    pub values: Vec<String>,
    /// The value taken then.
    pub value: String,
}

/// One argument the scan reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    /// Unique name, used by rules.
    pub id: String,
    /// Terraform provider, such as `aws`.
    pub provider: String,
    /// Resource types, aliases included.
    pub resources: Vec<String>,
    /// Nested block that holds the argument.
    pub block: Option<String>,
    /// The argument name.
    pub argument: String,
    /// The documented value of an absent argument.
    pub default: Option<String>,
    /// Values that give no finding: expressions that must match the whole value.
    pub quiet: Vec<String>,
    /// The default applies only when this argument is set.
    pub when_present: Option<String>,
    /// The argument is read only when this sibling has one of these values, or is unresolved.
    pub when_value: Option<Sibling>,
    /// The value is fixed when this sibling has one of its values.
    pub forced: Option<Forced>,
    /// The set of its provider's policies the value is looked up in.
    pub policy_set: Option<String>,
}

/// Builds the declaration, or returns every problem found in it.
pub(crate) fn build_declaration(
    source: &str,
    raw: &RawRule,
) -> Result<Declaration, Vec<RuleProblem>> {
    let mut reader = Reader {
        source,
        label: label_of(raw, "declaration"),
        line: raw.line,
        prefix: "",
        problems: Vec::new(),
    };
    match reader.declaration(&raw.table) {
        Some(found) if reader.problems.is_empty() => Ok(found),
        _ => Err(reader.problems),
    }
}

impl Reader<'_> {
    fn declaration(&mut self, table: &Table) -> Option<Declaration> {
        self.refuse_unknown(table, &FIELDS);
        let id = self.id(table);
        let provider = self.name(table, "provider", Presence::Required);
        let resources = self.names(table, "resources");
        let block = self.name(table, "block", Presence::Optional);
        let argument = self.name(table, "argument", Presence::Required);
        let default = self.sourced_default(table);
        let quiet = self.expressions(table, "quiet");
        let when_present = self.name(table, "when_present", Presence::Optional);
        let when_value = self.sibling(table);
        let forced = self.forced(table);
        let policy_set = self.name(table, "policy_set", Presence::Optional);
        Some(Declaration {
            id: id?,
            provider: provider?,
            resources: resources?,
            block,
            argument: argument?,
            default,
            quiet: quiet?,
            when_present,
            when_value,
            forced,
            policy_set,
        })
    }

    /// A Terraform identifier: lowercase letters, digits and `_`.
    pub(crate) fn name(
        &mut self,
        table: &Table,
        field: &str,
        presence: Presence,
    ) -> Option<String> {
        let text = self.text(table, field, MAX_ID_CHARS, presence)?;
        if is_name(&text) {
            return Some(text);
        }
        let detail = "may only hold lowercase letters, digits and _";
        self.flag(field, ProblemKind::BadValue, detail);
        None
    }

    fn names(&mut self, table: &Table, field: &str) -> Option<Vec<String>> {
        let names = self.list(table, field, Presence::Required)?;
        if names.is_empty() || !names.iter().all(|name| is_name(name)) {
            let detail = "needs at least one resource type";
            self.flag(field, ProblemKind::BadValue, detail);
            return None;
        }
        Some(names)
    }

    /// The `default` of `table`, which needs the page it comes from and the date it was read.
    pub(crate) fn sourced_default(&mut self, table: &Table) -> Option<String> {
        let default = self.text(table, "default", MAX_ID_CHARS, Presence::Optional);
        let presence = if default.is_some() {
            Presence::Required
        } else {
            Presence::Optional
        };
        self.text(table, "source", MAX_TEXT_CHARS, presence);
        self.text(table, "read", MAX_ID_CHARS, presence);
        default
    }

    fn expressions(&mut self, table: &Table, field: &str) -> Option<Vec<String>> {
        let list = self.list(table, field, Presence::Optional)?;
        if let Some(fault) = list.iter().find_map(|text| regex_fault(text)) {
            self.flag(field, ProblemKind::BadPattern, fault.message());
            return None;
        }
        Some(list)
    }

    fn sibling(&mut self, table: &Table) -> Option<Sibling> {
        let Value::Table(inner) = table.get("when_value")? else {
            self.flag("when_value", ProblemKind::BadValue, "must be a table");
            return None;
        };
        self.refuse_unknown(inner, &SIBLING_FIELDS);
        let argument = self.name(inner, "argument", Presence::Required);
        let values = self.list(inner, "values", Presence::Required);
        Some(Sibling {
            argument: argument?,
            values: values?,
        })
    }
}

impl Reader<'_> {
    fn forced(&mut self, table: &Table) -> Option<Forced> {
        let Value::Table(inner) = table.get("forced")? else {
            self.flag("forced", ProblemKind::BadValue, "must be a table");
            return None;
        };
        self.refuse_unknown(inner, &FORCED_FIELDS);
        let argument = self.name(inner, "argument", Presence::Required);
        let values = self.list(inner, "values", Presence::Required);
        let value = self.text(inner, "value", MAX_ID_CHARS, Presence::Required);
        Some(Forced {
            argument: argument?,
            values: values?,
            value: value?,
        })
    }
}

fn is_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
