//! Loads rule text into a validated, sorted rule set.
//!
//! Boundary: bytes in memory in, rules or problems out. No filesystem, no printing.

use std::collections::HashMap;

use toml::Value;

use crate::library::Library;
use crate::library_loader::{build_library, repeated_packages};
use crate::rule::{Language, Rule};
use crate::rule_fields::build_rule;
use crate::rule_limits::{MAX_FILE_BYTES, MAX_PROBLEMS, MAX_RULES_PER_FILE};
use crate::rule_problem::{echo, ProblemKind, RuleProblem, FILE_LEVEL};
use crate::rule_set::LoadedRuleSet;
use crate::rule_text::{read_document, RawDocument};

const SUPPORTED_SCHEMA: i64 = 1;
const BYTE_ORDER_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];

/// Problems found so far: the first `MAX_PROBLEMS` are kept, the rest only counted.
#[derive(Default)]
struct Problems {
    listed: Vec<RuleProblem>,
    total: usize,
}

impl Problems {
    fn add(&mut self, problems: impl IntoIterator<Item = RuleProblem>) {
        for problem in problems {
            self.total += 1;
            if self.listed.len() < MAX_PROBLEMS {
                self.listed.push(problem);
            }
        }
    }

    fn finish(mut self) -> Vec<RuleProblem> {
        if self.total > self.listed.len() {
            let more = self.total - self.listed.len();
            let note = format!("... and {more} more");
            self.listed
                .push(RuleProblem::new("", "", None, ProblemKind::Truncated, note));
        }
        self.listed
    }
}

/// What one source or one load holds, each entry with the name of its source.
#[derive(Default)]
struct Entries {
    rules: Vec<(String, Rule)>,
    libraries: Vec<(String, Library)>,
}

/// Loads every source, each given as a name and its bytes. Returns the sorted set, or every
/// problem found (up to `MAX_PROBLEMS`, then a count of the rest).
pub fn load_rules(sources: &[(&str, &[u8])]) -> Result<LoadedRuleSet, Vec<RuleProblem>> {
    let mut problems = Problems::default();
    let mut entries = Entries::default();
    for (name, bytes) in sources {
        match load_source(name, bytes) {
            Ok(found) => {
                entries.rules.extend(found.rules);
                entries.libraries.extend(found.libraries);
            }
            Err(found) => problems.add(found),
        }
    }
    problems.add(repeated_ids(&entries));
    problems.add(repeated_packages(&entries.libraries));
    if problems.total > 0 {
        return Err(problems.finish());
    }
    let rules = entries.rules.into_iter().map(|(_, rule)| rule).collect();
    let libraries = entries.libraries.into_iter().map(|(_, found)| found);
    Ok(LoadedRuleSet::new(rules).with_libraries(libraries.collect()))
}

/// One source: the size limit, the text, the schema, then each rule.
fn load_source(name: &str, bytes: &[u8]) -> Result<Entries, Vec<RuleProblem>> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(vec![file_problem(
            name,
            None,
            ProblemKind::OverLimit,
            format!("file size over the limit of {MAX_FILE_BYTES} bytes"),
        )]);
    }
    let bytes = bytes.strip_prefix(BYTE_ORDER_MARK).unwrap_or(bytes);
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Err(vec![file_problem(
            name,
            None,
            ProblemKind::Syntax,
            "not valid UTF-8".to_string(),
        )]);
    };
    let document = read_document(name, text)?;
    check_document(name, &document)?;
    let (rules, libraries) = build_entries(name, &document)?;
    check_file_language(name, &rules)?;
    let named = |name: &str| name.to_string();
    Ok(Entries {
        rules: rules.into_iter().map(|rule| (named(name), rule)).collect(),
        libraries: libraries
            .into_iter()
            .map(|found| (named(name), found))
            .collect(),
    })
}

/// A file named for a language (`java.toml`) holds rules of that language only. A source
/// whose stem is not a language name, such as a test string, is not checked.
fn check_file_language(name: &str, rules: &[Rule]) -> Result<(), Vec<RuleProblem>> {
    let stem = name.strip_suffix(".toml").unwrap_or(name);
    if Language::parse(stem).is_none() {
        return Ok(());
    }
    let problems: Vec<RuleProblem> = rules
        .iter()
        .filter(|rule| rule.language.as_str() != stem)
        .map(|rule| {
            let detail = format!("a rule in {name} must have language {stem}");
            RuleProblem::new(
                name,
                &rule.id,
                Some("language"),
                ProblemKind::BadValue,
                detail,
            )
        })
        .collect();
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

fn check_document(name: &str, document: &RawDocument) -> Result<(), Vec<RuleProblem>> {
    match &document.schema {
        Some(Value::Integer(SUPPORTED_SCHEMA)) => {}
        Some(other) => {
            let shown = echo(&other.to_string());
            let detail = format!("unknown schema {shown} (expected {SUPPORTED_SCHEMA})");
            return Err(vec![file_problem(
                name,
                Some("schema"),
                ProblemKind::UnknownSchema,
                detail,
            )]);
        }
        None => {
            let detail = format!("missing (expected schema = {SUPPORTED_SCHEMA})");
            return Err(vec![file_problem(
                name,
                Some("schema"),
                ProblemKind::UnknownSchema,
                detail,
            )]);
        }
    }
    if document.rules.len() + document.libraries.len() > MAX_RULES_PER_FILE {
        let detail = format!("more than {MAX_RULES_PER_FILE} rules and libraries in one file");
        return Err(vec![file_problem(
            name,
            None,
            ProblemKind::OverLimit,
            detail,
        )]);
    }
    Ok(())
}

type Built = (Vec<Rule>, Vec<Library>);

fn build_entries(name: &str, document: &RawDocument) -> Result<Built, Vec<RuleProblem>> {
    let mut problems: Vec<RuleProblem> = document
        .extra_keys
        .iter()
        .map(|key| {
            file_problem(
                name,
                Some(&echo(key)),
                ProblemKind::UnknownField,
                "unknown field".to_string(),
            )
        })
        .collect();
    let mut rules = Vec::with_capacity(document.rules.len());
    for raw in &document.rules {
        match build_rule(name, raw) {
            Ok(rule) => rules.push(rule),
            Err(found) => problems.extend(found),
        }
    }
    let mut libraries = Vec::with_capacity(document.libraries.len());
    for raw in &document.libraries {
        match build_library(name, raw) {
            Ok(library) => libraries.push(library),
            Err(found) => problems.extend(found),
        }
    }
    if problems.is_empty() {
        Ok((rules, libraries))
    } else {
        Err(problems)
    }
}

/// One problem for each id used again, among rules and libraries, naming where the first was.
fn repeated_ids(entries: &Entries) -> Vec<RuleProblem> {
    let rules = entries
        .rules
        .iter()
        .map(|(source, rule)| (source, &rule.id));
    let libraries = entries
        .libraries
        .iter()
        .map(|(source, found)| (source, &found.id));
    let mut first_seen: HashMap<&str, &str> = HashMap::new();
    let mut problems = Vec::new();
    for (source, id) in rules.chain(libraries) {
        if let Some(first) = first_seen.get(id.as_str()) {
            let detail = format!("duplicated, also in {first}");
            let kind = ProblemKind::DuplicateId;
            problems.push(RuleProblem::new(source, id, Some("id"), kind, detail));
        } else {
            first_seen.insert(id, source);
        }
    }
    problems
}

fn file_problem(name: &str, field: Option<&str>, kind: ProblemKind, detail: String) -> RuleProblem {
    RuleProblem::new(name, FILE_LEVEL, field, kind, detail)
}
