//! Turns one raw `[[rule]]` table into a validated `Rule`, reporting every defect it finds.
//!
//! This file holds the reader and the field kinds every rule shares. The pattern table is
//! read in `rule_pattern`, the extended fields in `rule_fields_extended`, and the checks that
//! compare fields with each other in `rule_consistency`.

use toml::{Table, Value};
use torvon_cbom::{MaterialType, Pqc};

use crate::rule::{Language, Rule, Severity, Status, Track};
use crate::rule_check::{example_fault, id_fault};
use crate::rule_consistency::faults;
use crate::rule_limits::{
    MAX_ID_CHARS, MAX_LIST_ITEMS, MAX_PATTERN_CHARS, MAX_TEXT_CHARS, MAX_TITLE_CHARS,
};
use crate::rule_problem::{echo, ProblemKind, RuleProblem};
use crate::rule_text::RawRule;
use crate::text_enum::TextValue;

const RULE_FIELDS: [&str; 25] = [
    "id",
    "language",
    "grammar",
    "pattern",
    "severity",
    "recommendation",
    "title",
    "positive",
    "negative",
    "algorithm",
    "algorithm_match",
    "by_algorithm",
    "track",
    "status",
    "pqc",
    "family",
    "references",
    "anti_pattern",
    "asset",
    "primitive",
    "files",
    "search",
    "redact",
    "severity_by_key_size",
    "material",
];

/// Builds the rule, or returns every problem found in it.
pub(crate) fn build_rule(source: &str, raw: &RawRule) -> Result<Rule, Vec<RuleProblem>> {
    let mut reader = Reader {
        source,
        label: label_of(raw, "rule"),
        line: raw.line,
        prefix: "",
        problems: Vec::new(),
    };
    match reader.read_rule(&raw.table) {
        Some(rule) if reader.problems.is_empty() => Ok(rule),
        _ => Err(reader.problems),
    }
}

/// The name used in messages: the id when it is usable, else the position.
pub(crate) fn label_of(raw: &RawRule, kind: &str) -> String {
    match raw.table.get("id") {
        Some(Value::String(id)) if !id.is_empty() => echo(id),
        _ => format!("{kind} #{}", raw.position),
    }
}

/// Whether a field must be present.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Presence {
    Required,
    Optional,
}

pub(crate) struct Reader<'a> {
    pub(crate) source: &'a str,
    pub(crate) label: String,
    pub(crate) line: Option<usize>,
    /// Added in front of every field name in a message (`pattern.` inside the pattern table).
    pub(crate) prefix: &'static str,
    pub(crate) problems: Vec<RuleProblem>,
}

impl Reader<'_> {
    /// Reads every field before giving up, so all problems of the rule are found.
    fn read_rule(&mut self, table: &Table) -> Option<Rule> {
        self.refuse_unknown(table, &RULE_FIELDS);
        let id = self.id(table);
        let language = self.choice::<Language>(table, "language", Presence::Required);
        let severity = self.choice::<Severity>(table, "severity", Presence::Required);
        let pattern_table = self.pattern(table);
        let recommendation = self.recommendation(table);
        let title = self.title(table);
        let positive = self.examples(table, "positive", |_| None);
        let negative = self.examples(table, "negative", |_| None);
        let algorithm = self.text(table, "algorithm", MAX_ID_CHARS, Presence::Optional);
        let algorithm_match = self.algorithm_match(table);
        let track = self.choice::<Track>(table, "track", Presence::Optional);
        let status = self.choice::<Status>(table, "status", Presence::Optional);
        let pqc = self.choice::<Pqc>(table, "pqc", Presence::Required);
        let family = self.family(table);
        let references = self
            .list(table, "references", Presence::Optional)
            .unwrap_or_default();
        let material = self.choice::<MaterialType>(table, "material", Presence::Optional);
        let extended = self.extended(table, language);
        let rule = Rule {
            id: id?,
            language: language?,
            grammar: extended.grammar,
            pattern: pattern_table.pattern?,
            severity: severity?,
            recommendation: recommendation?,
            title,
            positive: positive?,
            negative: negative?,
            algorithm,
            algorithm_match,
            by_algorithm: extended.by_algorithm?,
            track,
            status,
            pqc: pqc?,
            family,
            references,
            anti_pattern: extended.anti_pattern,
            asset: extended.asset?,
            primitive: extended.primitive,
            material,
            files: extended.files?,
            imports: pattern_table.imports?,
            search: extended.search,
            redact: extended.redact,
            severity_by_key_size: extended.severity_by_key_size,
        };
        self.flag_faults(&rule);
        Some(rule)
    }

    /// The optional filter on the names an `@algorithm` capture accepts. It must be a regular
    /// expression that parses; it is matched against the whole name.
    fn algorithm_match(&mut self, table: &Table) -> Option<String> {
        self.regex_text(table, "algorithm_match", Presence::Optional)
    }

    /// The regular expression in `name`: text of at most `MAX_PATTERN_CHARS` that compiles
    /// within the scanner's limits.
    pub(crate) fn regex_text(
        &mut self,
        table: &Table,
        name: &str,
        presence: Presence,
    ) -> Option<String> {
        let text = self.text(table, name, MAX_PATTERN_CHARS, presence)?;
        if let Some(fault) = crate::rule_check::regex_fault(&text) {
            self.flag(name, ProblemKind::BadPattern, fault.message());
            return None;
        }
        Some(text)
    }

    fn flag_faults(&mut self, rule: &Rule) {
        for fault in faults(rule) {
            self.flag(fault.field, fault.kind, fault.detail);
        }
    }

    pub(crate) fn flag(&mut self, name: &str, kind: ProblemKind, detail: impl Into<String>) {
        let field = format!("{}{name}", self.prefix);
        let mut problem = RuleProblem::new(self.source, &self.label, Some(&field), kind, detail);
        problem.line = self.line;
        self.problems.push(problem);
    }

    pub(crate) fn refuse_unknown(&mut self, table: &Table, allowed: &[&str]) {
        for key in table.keys().filter(|key| !allowed.contains(&key.as_str())) {
            self.flag(&echo(key), ProblemKind::UnknownField, "unknown field");
        }
    }

    pub(crate) fn text(
        &mut self,
        table: &Table,
        name: &str,
        max: usize,
        presence: Presence,
    ) -> Option<String> {
        match table.get(name) {
            None if presence == Presence::Required => {
                self.flag(name, ProblemKind::MissingField, "missing");
            }
            None => {}
            Some(Value::String(text)) if text.chars().count() > max => {
                let detail = format!("longer than {max} characters");
                self.flag(name, ProblemKind::OverLimit, detail);
            }
            Some(Value::String(text)) => return Some(text.clone()),
            Some(_) => self.flag(name, ProblemKind::BadValue, "must be text"),
        }
        None
    }

    pub(crate) fn list(
        &mut self,
        table: &Table,
        name: &str,
        presence: Presence,
    ) -> Option<Vec<String>> {
        let items = match table.get(name) {
            None if presence == Presence::Required => {
                self.flag(name, ProblemKind::MissingField, "missing");
                return None;
            }
            None => return Some(Vec::new()),
            Some(Value::Array(items)) => items,
            Some(_) => {
                self.flag(name, ProblemKind::BadValue, "must be a list of text");
                return None;
            }
        };
        if items.len() > MAX_LIST_ITEMS {
            let detail = format!("more than {MAX_LIST_ITEMS} entries");
            self.flag(name, ProblemKind::OverLimit, detail);
            return None;
        }
        self.strings_of(name, items)
    }

    fn strings_of(&mut self, name: &str, items: &[Value]) -> Option<Vec<String>> {
        let mut texts = Vec::with_capacity(items.len());
        for item in items {
            match item {
                Value::String(text) if text.chars().count() <= MAX_TEXT_CHARS => {
                    texts.push(text.clone());
                }
                Value::String(_) => {
                    let detail = format!("an entry is longer than {MAX_TEXT_CHARS} characters");
                    self.flag(name, ProblemKind::OverLimit, detail);
                    return None;
                }
                _ => {
                    self.flag(name, ProblemKind::BadValue, "must be a list of text");
                    return None;
                }
            }
        }
        Some(texts)
    }

    /// A whole number in `min..=max`, or `None` after reporting why not.
    pub(crate) fn integer(&mut self, table: &Table, name: &str, range: (u32, u32)) -> Option<u32> {
        let (min, max) = range;
        match table.get(name) {
            None => {
                self.flag(name, ProblemKind::MissingField, "missing");
                None
            }
            Some(Value::Integer(number)) => {
                let fits = u32::try_from(*number)
                    .ok()
                    .filter(|value| (min..=max).contains(value));
                if fits.is_none() {
                    let detail = format!("must be a whole number from {min} to {max}");
                    self.flag(name, ProblemKind::BadValue, detail);
                }
                fits
            }
            Some(_) => {
                self.flag(name, ProblemKind::BadValue, "must be a whole number");
                None
            }
        }
    }

    /// A true or false value; `false` when absent, `None` after reporting a wrong type.
    pub(crate) fn boolean(&mut self, table: &Table, name: &str) -> Option<bool> {
        match table.get(name) {
            None => Some(false),
            Some(Value::Boolean(value)) => Some(*value),
            Some(_) => {
                self.flag(name, ProblemKind::BadValue, "must be true or false");
                None
            }
        }
    }

    /// A non-empty list of sound example paths; `extra` adds the checks of one kind of table.
    pub(crate) fn examples(
        &mut self,
        table: &Table,
        name: &str,
        extra: impl Fn(&str) -> Option<&'static str>,
    ) -> Option<Vec<String>> {
        let list = self.list(table, name, Presence::Required)?;
        if list.is_empty() {
            self.flag(name, ProblemKind::NoExamples, "needs at least one example");
            return None;
        }
        let mut sound = true;
        for example in &list {
            if let Some(why) = example_fault(example).or_else(|| extra(example)) {
                self.flag(
                    name,
                    ProblemKind::BadValue,
                    format!("example {}: {why}", echo(example)),
                );
                sound = false;
            }
        }
        sound.then_some(list)
    }

    /// The optional title, trimmed; an empty one is a defect, not an absent one.
    fn title(&mut self, table: &Table) -> Option<String> {
        let text = self.text(table, "title", MAX_TITLE_CHARS, Presence::Optional)?;
        if text.trim().is_empty() {
            self.flag("title", ProblemKind::BadValue, "must not be empty");
            return None;
        }
        Some(text.trim().to_string())
    }

    pub(crate) fn recommendation(&mut self, table: &Table) -> Option<String> {
        let text = self.text(table, "recommendation", MAX_TEXT_CHARS, Presence::Required)?;
        if text.trim().is_empty() {
            self.flag("recommendation", ProblemKind::BadValue, "must not be empty");
            return None;
        }
        Some(text.trim().to_string())
    }

    pub(crate) fn choice<T: TextValue>(
        &mut self,
        table: &Table,
        name: &str,
        presence: Presence,
    ) -> Option<T> {
        let text = self.text(table, name, MAX_ID_CHARS, presence)?;
        let value = T::from_text(&text);
        if value.is_none() {
            let expected: Vec<&str> = T::all().iter().map(|v| v.text()).collect();
            let detail = format!(
                "unknown value \"{}\" (expected {})",
                echo(&text),
                expected.join(", ")
            );
            self.flag(name, ProblemKind::BadValue, detail);
        }
        value
    }

    pub(crate) fn id(&mut self, table: &Table) -> Option<String> {
        let id = self.text(table, "id", MAX_TEXT_CHARS, Presence::Required)?;
        if let Some(why) = id_fault(&id) {
            self.flag("id", ProblemKind::BadId, why);
            return None;
        }
        Some(id)
    }
}
