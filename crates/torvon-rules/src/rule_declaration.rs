//! The pattern of a `declaration` rule: which declarations it reads and what it reports for
//! them. Data only; the detectors compile and apply it.

use toml::{Table, Value};
use torvon_cbom::Primitive;

use crate::rule::{Status, Track};
use crate::rule_fields::{Presence, Reader};
use crate::rule_limits::MAX_ID_CHARS;
use crate::rule_problem::ProblemKind;
use crate::text_enum::text_enum;

const PATTERN_FIELDS: [&str; 5] = ["kind", "mapping", "policy", "declarations", "on"];

text_enum! {
    /// What a listener rule asks of a TLS policy.
    PolicyClass {
        /// The policy permits RSA key exchange.
        RsaKeyExchange => "rsa-key-exchange",
        /// The policy permits no ML-KEM group.
        ClassicalOnly => "classical-only",
        /// The policy permits TLS 1.0 or 1.1.
        LegacyProtocol => "legacy-protocol",
        /// The policy permits a hybrid ML-KEM group.
        HybridMlKem => "hybrid-mlkem",
        /// The policy permits ML-KEM and no hybrid group.
        PureMlKem => "pure-mlkem",
    }
}

/// The argument whose value decides how a value is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Usage {
    /// The argument name.
    pub argument: String,
    /// The documented value of an absent argument.
    pub default: Option<String>,
}

/// Where a key size comes from when the value itself does not hold it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SizeFrom {
    /// The argument name.
    pub argument: String,
    /// The documented value of an absent argument.
    pub default: Option<String>,
    /// An expression over the whole value, with a group named `size`.
    pub pattern: String,
}

/// What a value means for one usage. A part left unset keeps the value entry's, then the rule's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageOutcome {
    /// The value of the usage argument.
    pub usage: String,
    /// The algorithm name for this usage.
    pub algorithm: Option<String>,
    /// Quantum threat track.
    pub track: Option<Track>,
    /// Collectable or forgeable.
    pub status: Option<Status>,
    /// What the algorithm is for.
    pub primitive: Option<Primitive>,
}

/// One family of values a rule reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueEntry {
    /// An expression over the whole value; a group named `size` gives the key size.
    pub pattern: String,
    /// The algorithm name reported.
    pub algorithm: String,
    /// The sibling that gives the size, when the value does not.
    pub size: Option<SizeFrom>,
    /// Quantum threat track, whatever the usage.
    pub track: Option<Track>,
    /// Collectable or forgeable, whatever the usage.
    pub status: Option<Status>,
    /// What the algorithm is for, whatever the usage.
    pub primitive: Option<Primitive>,
    /// Per usage, over the entry's own values.
    pub on_usage: Vec<UsageOutcome>,
}

/// The declarations of one provider and the values a rule reports for them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mapping {
    /// Declaration ids.
    pub declarations: Vec<String>,
    /// The sibling that decides track and status.
    pub usage: Option<Usage>,
    /// The values reported.
    pub values: Vec<ValueEntry>,
}

/// What a declaration rule reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclarationPattern {
    /// Values of arguments.
    Values(Vec<Mapping>),
    /// Named TLS policies of a class.
    Policy {
        /// Declaration ids.
        declarations: Vec<String>,
        /// The class of policy.
        class: PolicyClass,
    },
    /// Any value of any declaration that could not be determined.
    Unresolved,
}

impl Reader<'_> {
    /// Reads a `[rule.pattern]` of kind `declaration`: exactly one of `mapping`, `policy`, `on`.
    pub(crate) fn declaration_pattern(&mut self, inner: &Table) -> Option<DeclarationPattern> {
        self.refuse_unknown(inner, &PATTERN_FIELDS);
        let named = ["mapping", "policy", "on"];
        if named.iter().filter(|key| inner.contains_key(**key)).count() != 1 {
            let detail = "needs exactly one of mapping, policy and on";
            self.flag("kind", ProblemKind::Inconsistent, detail);
            return None;
        }
        if inner.contains_key("mapping") {
            return self.mappings(inner).map(DeclarationPattern::Values);
        }
        if inner.contains_key("policy") {
            let class = self.choice::<PolicyClass>(inner, "policy", Presence::Required);
            let declarations = self.references(inner);
            return Some(DeclarationPattern::Policy {
                declarations: declarations?,
                class: class?,
            });
        }
        let on = self.text(inner, "on", MAX_ID_CHARS, Presence::Required)?;
        if on != "unresolved" {
            self.flag("on", ProblemKind::BadValue, "only unresolved is known");
            return None;
        }
        Some(DeclarationPattern::Unresolved)
    }

    /// A non-empty `declarations` list.
    pub(crate) fn references(&mut self, table: &Table) -> Option<Vec<String>> {
        let ids = self.list(table, "declarations", Presence::Required)?;
        if ids.is_empty() {
            let detail = "needs at least one declaration";
            self.flag("declarations", ProblemKind::BadValue, detail);
            return None;
        }
        Some(ids)
    }

    /// A non-empty list of tables, each read by `read`.
    pub(crate) fn tables<T>(
        &mut self,
        table: &Table,
        name: &str,
        read: impl Fn(&mut Self, &Table) -> Option<T>,
    ) -> Option<Vec<T>> {
        let entries = match table.get(name) {
            Some(Value::Array(entries)) if !entries.is_empty() => entries,
            _ => {
                let detail = "must be a non-empty list of tables";
                self.flag(name, ProblemKind::BadValue, detail);
                return None;
            }
        };
        let found: Vec<T> = entries
            .iter()
            .filter_map(|entry| {
                if let Value::Table(entry) = entry {
                    return read(self, entry);
                }
                self.flag(name, ProblemKind::BadValue, "each entry must be a table");
                None
            })
            .collect();
        (found.len() == entries.len()).then_some(found)
    }
}
