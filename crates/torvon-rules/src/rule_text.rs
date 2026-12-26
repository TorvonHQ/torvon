//! Reads rule text into raw tables, before any rule field is looked at.
//!
//! Boundary: TOML syntax and the top level of the file. What a rule field means is decided
//! in `rule_fields`.

use toml::{Table, Value};

use crate::rule_problem::{echo, ProblemKind, RuleProblem, FILE_LEVEL};

const RULES_KEY: &str = "rule";
const SCHEMA_KEY: &str = "schema";
const RULE_HEADER: &str = "[[rule]]";
const LIBRARIES_KEY: &str = "library";
const LIBRARY_HEADER: &str = "[[library]]";
const DECLARATIONS_KEY: &str = "declaration";
const DECLARATION_HEADER: &str = "[[declaration]]";
const POLICIES_KEY: &str = "tls_policy";
const POLICY_HEADER: &str = "[[tls_policy]]";

/// One top-level table, such as a `[[rule]]`, as written, with where it starts.
#[derive(Debug)]
pub(crate) struct RawRule {
    pub table: Table,
    /// 1-based position in the file.
    pub position: usize,
    /// Line of the `[[rule]]` header, when it could be found.
    pub line: Option<usize>,
}

/// The top level of a rule file.
#[derive(Debug)]
pub(crate) struct RawDocument {
    pub schema: Option<Value>,
    pub rules: Vec<RawRule>,
    pub libraries: Vec<RawRule>,
    pub declarations: Vec<RawRule>,
    pub tls_policies: Vec<RawRule>,
    pub extra_keys: Vec<String>,
}

/// Parses `text`. A syntax error is returned as one problem with its line.
pub(crate) fn read_document(source: &str, text: &str) -> Result<RawDocument, Vec<RuleProblem>> {
    let mut table = text
        .parse::<Table>()
        .map_err(|error| vec![syntax_problem(source, text, &error)])?;
    let schema = table.remove(SCHEMA_KEY);
    let mut tables = |key: &str, header: &str| match table.remove(key) {
        None => Ok(Vec::new()),
        Some(value) => raw_tables(source, text, value, (key, header)),
    };
    let rules = tables(RULES_KEY, RULE_HEADER)?;
    let libraries = tables(LIBRARIES_KEY, LIBRARY_HEADER)?;
    let declarations = tables(DECLARATIONS_KEY, DECLARATION_HEADER)?;
    let tls_policies = tables(POLICIES_KEY, POLICY_HEADER)?;
    Ok(RawDocument {
        schema,
        rules,
        libraries,
        declarations,
        tls_policies,
        extra_keys: table.keys().cloned().collect(),
    })
}

fn syntax_problem(source: &str, text: &str, error: &toml::de::Error) -> RuleProblem {
    let problem = RuleProblem::new(
        source,
        FILE_LEVEL,
        None,
        ProblemKind::Syntax,
        format!("not valid TOML: {}", echo(error.message())),
    );
    match error.span() {
        Some(span) => problem.at_line(line_of(text, span.start)),
        None => problem,
    }
}

fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.get(..end).unwrap_or(text).matches('\n').count() + 1
}

fn raw_tables(
    source: &str,
    text: &str,
    value: Value,
    (key, header): (&str, &str),
) -> Result<Vec<RawRule>, Vec<RuleProblem>> {
    let Value::Array(items) = value else {
        return Err(vec![not_a_list(source, key, header)]);
    };
    let lines = header_lines(text, header);
    let known_lines = lines.len() == items.len();
    let mut rules = Vec::with_capacity(items.len());
    for (index, item) in items.into_iter().enumerate() {
        let Value::Table(table) = item else {
            return Err(vec![not_a_list(source, key, header)]);
        };
        rules.push(RawRule {
            table,
            position: index + 1,
            line: known_lines.then(|| lines[index]),
        });
    }
    Ok(rules)
}

fn not_a_list(source: &str, key: &str, header: &str) -> RuleProblem {
    RuleProblem::new(
        source,
        FILE_LEVEL,
        Some(key),
        ProblemKind::BadValue,
        format!("must be written as {header} tables"),
    )
}

fn header_lines(text: &str, header: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| line.trim() == header)
        .map(|(index, _)| index + 1)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::read_document;

    #[test]
    fn rules_are_read_with_their_position_and_header_line() {
        let text = "schema = 1\n\n[[rule]]\nid = \"a\"\n\n[[rule]]\nid = \"b\"\n";
        let document = read_document("t", text).expect("valid TOML");
        assert_eq!(document.rules.len(), 2);
        assert_eq!(document.rules[0].position, 1);
        assert_eq!(document.rules[0].line, Some(3));
        assert_eq!(document.rules[1].line, Some(6));
    }

    #[test]
    fn unknown_top_level_keys_are_listed() {
        let document = read_document("t", "schema = 1\nextra = 2\n").expect("valid TOML");
        assert_eq!(document.extra_keys, ["extra"]);
        assert!(document.rules.is_empty());
    }

    #[test]
    fn a_syntax_error_carries_its_line_and_no_source_text() {
        let problems =
            read_document("t", "schema = 1\nid = = \"secret-value\"\n").expect_err("bad TOML");
        assert_eq!(problems[0].line, Some(2));
        assert!(!problems[0].to_string().contains("secret-value"));
    }

    #[test]
    fn rule_must_be_an_array_of_tables() {
        let problems = read_document("t", "schema = 1\nrule = 3\n").expect_err("bad shape");
        assert_eq!(problems[0].field.as_deref(), Some("rule"));
    }
}
