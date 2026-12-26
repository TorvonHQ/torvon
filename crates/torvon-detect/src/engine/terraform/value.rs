//! The value of an argument as far as the file alone decides it: a literal, a literal local of
//! the same file, a documented default, or not determined. The text of an expression is never
//! kept.

use torvon_rules::Declaration;
use tree_sitter::Node;

use super::blocks::{attribute, child, dynamic, line_of, nested, text_of, Module, Resource};

/// Longest literal read, in bytes; no value a rule knows comes near it.
const MAX_LITERAL_BYTES: usize = 256;

/// What the scan knows of one argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Argument {
    /// Written in the file, or a literal local of the same file.
    Literal {
        /// The value without quotes.
        text: String,
        /// Line of the argument.
        line: u32,
    },
    /// The argument is absent and has a documented default.
    Default(String),
    /// Another argument fixes the value.
    Forced(String),
    /// Anything else.
    Unresolved(u32),
    /// No argument and no default.
    Absent,
}

/// The value of an argument expression; `None` is an argument that is not written.
pub fn literal(expression: Option<Node<'_>>, module: &Module<'_, '_>) -> Argument {
    let Some(expression) = expression else {
        return Argument::Absent;
    };
    let line = line_of(expression);
    let unresolved = Argument::Unresolved(line);
    if expression.has_error() {
        return unresolved;
    }
    if is_null(expression) {
        return Argument::Absent;
    }
    let text = plain(expression, module.source)
        .or_else(|| local(expression, module))
        .filter(|text| text.len() <= MAX_LITERAL_BYTES);
    text.map_or(unresolved, |text| Argument::Literal { text, line })
}

fn is_null(expression: Node<'_>) -> bool {
    child(expression, "literal_value").is_some_and(|value| child(value, "null_lit").is_some())
}

/// The text of an expression that is a literal as written.
fn plain(expression: Node<'_>, source: &[u8]) -> Option<String> {
    // More than one node is an operator or a traversal, not a literal.
    if expression.named_child_count() != 1 {
        return None;
    }
    let only = expression.named_child(0)?;
    match only.kind() {
        "literal_value" => scalar(only.named_child(0)?, source),
        "template_expr" => heredoc(only.named_child(0)?, source),
        _ => None,
    }
}

fn scalar(value: Node<'_>, source: &[u8]) -> Option<String> {
    match value.kind() {
        "string_lit" => pieces(value, source),
        "numeric_lit" | "bool_lit" => text_of(value, source).map(str::to_string),
        _ => None,
    }
}

fn heredoc(template: Node<'_>, source: &[u8]) -> Option<String> {
    if template.kind() != "heredoc_template" {
        return None;
    }
    pieces(template, source).map(|text| text.trim().to_string())
}

/// The literal pieces of a string or heredoc; `None` when it holds an interpolation or a
/// directive.
fn pieces(node: Node<'_>, source: &[u8]) -> Option<String> {
    let mut text = String::new();
    let mut cursor = node.walk();
    for part in node.named_children(&mut cursor) {
        match part.kind() {
            "template_literal" if text.len() + part.byte_range().len() <= MAX_LITERAL_BYTES => {
                text.push_str(text_of(part, source)?);
            }
            "template_literal" | "template_interpolation" | "template_directive" => return None,
            _ => {}
        }
    }
    Some(text)
}

/// `local.name`, when `name` is defined once in this file with a literal.
fn local(expression: Node<'_>, module: &Module<'_, '_>) -> Option<String> {
    if expression.named_child_count() != 2 {
        return None;
    }
    let root = expression.named_child(0)?;
    let step = expression.named_child(1)?;
    let is_local = root.kind() == "variable_expr"
        && text_of(root, module.source) == Some("local")
        && step.kind() == "get_attr";
    if !is_local {
        return None;
    }
    let name = text_of(child(step, "identifier")?, module.source)?;
    plain((*module.locals.get(name)?)?, module.source)
}

/// The value of an argument of `body`.
fn read(module: &Module<'_, '_>, body: Option<Node<'_>>, name: &str) -> Argument {
    let written = body.and_then(|body| attribute(body, module.source, name));
    literal(written, module)
}

/// Whether the condition on a sibling leaves the declaration uncertain; `None` when it is not
/// met. Sibling values are compared ignoring letter case, as the providers accept them.
fn condition(
    module: &Module<'_, '_>,
    resource: &Resource<'_, '_>,
    declaration: &Declaration,
) -> Option<bool> {
    let Some(sibling) = &declaration.when_value else {
        return Some(false);
    };
    match read(module, resource.body, &sibling.argument) {
        Argument::Literal { text, .. } => sibling
            .values
            .iter()
            .any(|value| value.eq_ignore_ascii_case(&text))
            .then_some(false),
        Argument::Unresolved(_) => Some(true),
        _ => (module.partial || resource.broken).then_some(true),
    }
}

/// The value of an argument that is not written.
fn missing(
    module: &Module<'_, '_>,
    resource: &Resource<'_, '_>,
    declaration: &Declaration,
    uncertain: bool,
) -> Argument {
    if module.partial {
        return Argument::Absent;
    }
    if uncertain || resource.broken {
        return Argument::Unresolved(resource.line);
    }
    let applies = declaration
        .when_present
        .as_ref()
        .is_none_or(|sibling| read(module, resource.body, sibling) != Argument::Absent);
    match &declaration.default {
        Some(default) if applies => Argument::Default(default.clone()),
        _ => Argument::Absent,
    }
}

/// The value of the argument a declaration names; `None` when its condition on a sibling is
/// not met.
pub fn declared(
    module: &Module<'_, '_>,
    resource: &Resource<'_, '_>,
    declaration: &Declaration,
) -> Option<Argument> {
    let uncertain = condition(module, resource, declaration)?;
    let body = match &declaration.block {
        Some(block) => {
            let outer = resource.body;
            if outer.is_some_and(|outer| dynamic(outer, module.source, block)) {
                return Some(Argument::Unresolved(resource.line));
            }
            outer.and_then(|outer| nested(outer, module.source, block))
        }
        None => resource.body,
    };
    if let Some(forced) = &declaration.forced {
        let sibling = read(module, body, &forced.argument);
        if matches!(sibling, Argument::Literal { text, .. } if forced.values.contains(&text)) {
            return Some(Argument::Forced(forced.value.clone()));
        }
    }
    let found = read(module, body, &declaration.argument);
    if found != Argument::Absent {
        return Some(found);
    }
    Some(missing(module, resource, declaration, uncertain))
}

#[cfg(test)]
#[path = "value_tests.rs"]
mod tests;
