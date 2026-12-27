//! Resolves the value of an argument written as a literal, as a constant of the same file, or
//! as a concatenation of such parts. This is what lets a rule see `Cipher.getInstance(ALG)`
//! when `ALG` is a `static final String` written once in the file.
//!
//! A name counts as a constant only when it is declared once with an initializer and is never
//! assigned again in the file. Anything else (a parameter, a name declared twice, a name
//! reassigned) stays unresolved, and a finding that needs its value is not reported.

use std::collections::{BTreeMap, BTreeSet};

use tree_sitter::Node;

use super::literal_kinds::{is_number_kind, is_string_kind, verbatim_inner};

/// How deep a chain of constants and concatenations is followed.
const MAX_DEPTH: u8 = 6;

/// Longest resolved text, in bytes. A longer value is not a name or a size.
const MAX_RESOLVED_BYTES: usize = 256;

/// The initializers of the names declared in a file, and the names assigned after their
/// declaration.
#[derive(Debug, Default)]
pub struct Constants<'tree> {
    declared: BTreeMap<String, Vec<Node<'tree>>>,
    assigned: BTreeSet<String>,
    /// Names also bound without a value, as a parameter is.
    unvalued: BTreeSet<String>,
    /// How many times each name is declared, counted when the grammar reports every
    /// declaration (C#); empty for the grammars that report only declarations with a value.
    declarations: BTreeMap<String, u32>,
}

impl<'tree> Constants<'tree> {
    /// Records a declaration `name = value`.
    pub fn declare(&mut self, name: String, value: Node<'tree>) {
        self.declared.entry(name).or_default().push(value);
    }

    /// Records one more declaration of `name`, whatever its initializer is.
    pub fn count_declaration(&mut self, name: String) {
        *self.declarations.entry(name).or_default() += 1;
    }

    /// True when the file declares or assigns `name` as a variable.
    fn is_variable(&self, name: &str) -> bool {
        self.declared.contains_key(name)
            || self.declarations.contains_key(name)
            || self.assigned.contains(name)
    }

    /// Records that `name` is assigned somewhere.
    pub fn assign(&mut self, name: String) {
        self.assigned.insert(name);
    }

    /// Records that `name` is also bound without a value somewhere. Such a name is not read as
    /// a number: a size a caller passes is not the size of the constant with its name.
    pub fn bind_without_value(&mut self, name: &str) {
        self.unvalued.insert(name.to_string());
    }

    /// The initializer of `name`, when it is declared exactly once and never assigned.
    fn lookup(&self, name: &str) -> Option<Node<'tree>> {
        if self.assigned.contains(name) || self.declarations.get(name).is_some_and(|n| *n > 1) {
            return None;
        }
        match self.declared.get(name)?.as_slice() {
            [only] => Some(*only),
            _ => None,
        }
    }
}

/// The text a node stands for: a string literal without its quotes, a constant, a
/// parenthesized part, or a concatenation with `+`.
#[must_use]
pub fn resolve_text(node: Node<'_>, source: &[u8], constants: &Constants<'_>) -> Option<String> {
    text_at(node, source, constants, 0)
}

/// The number a node stands for, as the text of an integer literal.
#[must_use]
pub fn resolve_number(node: Node<'_>, source: &[u8], constants: &Constants<'_>) -> Option<String> {
    number_at(node, source, constants, 0)
}

fn text_at(node: Node<'_>, source: &[u8], constants: &Constants<'_>, depth: u8) -> Option<String> {
    if depth > MAX_DEPTH {
        return None;
    }
    let value = match node.kind() {
        kind if is_string_kind(kind) => quoted_inner(&owned_text(node, source)?),
        "verbatim_string_literal" => verbatim_inner(&owned_text(node, source)?),
        "type_identifier" | "property_identifier" => owned_text(node, source),
        "member_access_expression" => text_at(
            node.child_by_field_name("name")?,
            source,
            constants,
            depth + 1,
        ),
        "identifier" if is_member_name(node, source, constants) => owned_text(node, source),
        "identifier" => {
            let target = constants.lookup(&owned_text(node, source)?)?;
            text_at(target, source, constants, depth + 1)
        }
        "parenthesized_expression"
        | "as_expression"
        | "satisfies_expression"
        | "non_null_expression" => text_at(node.named_child(0)?, source, constants, depth + 1),
        "binary_expression" if operator_is_plus(node, source) => {
            let left = text_at(
                node.child_by_field_name("left")?,
                source,
                constants,
                depth + 1,
            )?;
            let right = text_at(
                node.child_by_field_name("right")?,
                source,
                constants,
                depth + 1,
            )?;
            Some(format!("{left}{right}"))
        }
        _ => None,
    }?;
    (value.len() <= MAX_RESOLVED_BYTES).then_some(value)
}

fn number_at(
    node: Node<'_>,
    source: &[u8],
    constants: &Constants<'_>,
    depth: u8,
) -> Option<String> {
    if depth > MAX_DEPTH {
        return None;
    }
    match node.kind() {
        kind if is_number_kind(kind) => owned_text(node, source),
        "identifier" => {
            let name = owned_text(node, source)?;
            let shadowed = constants.unvalued.contains(&name);
            let target = constants.lookup(&name).filter(|_| !shadowed)?;
            number_at(target, source, constants, depth + 1)
        }
        "parenthesized_expression"
        | "as_expression"
        | "satisfies_expression"
        | "non_null_expression" => number_at(node.named_child(0)?, source, constants, depth + 1),
        _ => None,
    }
}

/// True for a name that stands for itself and not for a variable of this file: the name after
/// the dot in `Type.NAME` (an enum constant or a field of another type), in C# a type written
/// before the dot in `SHA1.Create()` or after `new` in `new SHA1Managed()`, and in TypeScript
/// and JavaScript an object written before the dot in `ml_kem768.keygen()` (an imported name).
/// A name that the file declares with a value or assigns is never read as itself; in TypeScript
/// and JavaScript a declaration without a value or a parameter is not seen, so a rule reading
/// such a name keeps a whole-name `algorithm_match`.
fn is_member_name(node: Node<'_>, source: &[u8], constants: &Constants<'_>) -> bool {
    node.parent().is_some_and(|parent| {
        let field_name = match parent.kind() {
            "field_access" => "field",
            "member_access_expression" => {
                return is_member_access_name(parent, node)
                    || (is_member_access_receiver(parent, node)
                        && !owned_text(node, source).is_some_and(|n| constants.is_variable(&n)));
            }
            "object_creation_expression" => "type",
            "member_expression" => {
                return parent
                    .child_by_field_name("object")
                    .is_some_and(|object| object.id() == node.id())
                    && !owned_text(node, source).is_some_and(|n| constants.is_variable(&n));
            }
            _ => return false,
        };
        parent
            .child_by_field_name(field_name)
            .is_some_and(|field| field.id() == node.id())
    })
}

fn is_member_access_name(access: Node<'_>, node: Node<'_>) -> bool {
    access
        .child_by_field_name("name")
        .is_some_and(|child| child.id() == node.id())
}

fn is_member_access_receiver(access: Node<'_>, node: Node<'_>) -> bool {
    access
        .child_by_field_name("expression")
        .is_some_and(|child| child.id() == node.id())
}

fn operator_is_plus(node: Node<'_>, source: &[u8]) -> bool {
    node.child_by_field_name("operator")
        .and_then(|operator| owned_text(operator, source))
        .is_some_and(|text| text == "+")
}

fn owned_text(node: Node<'_>, source: &[u8]) -> Option<String> {
    let bytes = source.get(node.byte_range())?;
    (bytes.len() <= MAX_RESOLVED_BYTES * 4).then(|| String::from_utf8_lossy(bytes).into_owned())
}

/// The text between the quotes of a double-quoted, single-quoted or backquoted literal. A Java text block
/// (three quotes) is not resolved.
fn quoted_inner(text: &str) -> Option<String> {
    if text.starts_with("\"\"\"") {
        return None;
    }
    for quote in ['"', '`', '\''] {
        if let Some(inner) = text
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return Some(inner.to_string());
        }
    }
    None
}

#[cfg(test)]
mod csharp_tests;
#[cfg(test)]
mod script_tests;

#[cfg(test)]
mod tests {
    use super::{quoted_inner, resolve_number, resolve_text, Constants};
    use crate::language::{grammar, SourceLanguage};
    use tree_sitter::{Node, Parser, Tree};

    fn parse(source: &str) -> Tree {
        let mut parser = Parser::new();
        parser
            .set_language(&grammar(SourceLanguage::Java))
            .expect("language");
        parser.parse(source, None).expect("parse")
    }

    /// Collects declarations like the engine does, then resolves the first argument of the
    /// call `use(...)` in the source.
    fn resolved(source: &str, number: bool) -> Option<String> {
        let tree = parse(source);
        let mut constants = Constants::default();
        let mut call = None;
        let mut stack: Vec<Node<'_>> = vec![tree.root_node()];
        while let Some(node) = stack.pop() {
            match node.kind() {
                "variable_declarator" => {
                    let name = node.child_by_field_name("name")?;
                    if let Some(value) = node.child_by_field_name("value") {
                        constants.declare(
                            String::from_utf8_lossy(&source.as_bytes()[name.byte_range()])
                                .into_owned(),
                            value,
                        );
                    }
                }
                "assignment_expression" => {
                    let left = node.child_by_field_name("left")?;
                    constants.assign(
                        String::from_utf8_lossy(&source.as_bytes()[left.byte_range()]).into_owned(),
                    );
                }
                "method_invocation"
                    if node
                        .child_by_field_name("name")
                        .is_some_and(|n| &source.as_bytes()[n.byte_range()] == b"use") =>
                {
                    call = node.child_by_field_name("arguments")?.named_child(0);
                }
                _ => {}
            }
            let mut cursor = node.walk();
            stack.extend(node.children(&mut cursor));
        }
        let argument = call?;
        if number {
            resolve_number(argument, source.as_bytes(), &constants)
        } else {
            resolve_text(argument, source.as_bytes(), &constants)
        }
    }

    #[test]
    fn a_literal_is_resolved_without_its_quotes() {
        assert_eq!(
            resolved("class A { void f() { use(\"AES\"); } }", false).as_deref(),
            Some("AES")
        );
    }

    #[test]
    fn a_constant_declared_once_is_followed_wherever_it_is_declared() {
        let source = "class A { void f() { use(ALG); } static final String ALG = \"RSA\"; }";
        assert_eq!(resolved(source, false).as_deref(), Some("RSA"));
    }

    #[test]
    fn a_chain_and_a_concatenation_are_followed() {
        let source = "class A { static final String B = \"CBC\"; static final String ALG = \"AES/\" + B; void f() { use(ALG + \"/PKCS5Padding\"); } }";
        assert_eq!(
            resolved(source, false).as_deref(),
            Some("AES/CBC/PKCS5Padding")
        );
    }

    #[test]
    fn a_name_declared_twice_or_assigned_or_unknown_is_not_resolved() {
        let twice = "class A { void f() { String alg = \"RSA\"; use(alg); } void g() { String alg = \"DES\"; } }";
        assert_eq!(resolved(twice, false), None);
        let assigned = "class A { void f() { String alg = \"RSA\"; alg = other(); use(alg); } }";
        assert_eq!(resolved(assigned, false), None);
        assert_eq!(
            resolved("class A { void f(String p) { use(p); } }", false),
            None
        );
        assert_eq!(
            resolved("class A { void f() { use(a.b()); } }", false),
            None
        );
    }

    #[test]
    fn the_name_after_a_dot_is_the_name_itself() {
        let source = "class A { Object o = SignatureAlgorithm.RS256; }";
        let tree = parse(source);
        let mut stack: Vec<Node<'_>> = vec![tree.root_node()];
        let mut field = None;
        while let Some(node) = stack.pop() {
            if node.kind() == "field_access" {
                field = node.child_by_field_name("field");
            }
            let mut cursor = node.walk();
            stack.extend(node.children(&mut cursor));
        }
        let field = field.expect("a field access");
        let resolved = resolve_text(field, source.as_bytes(), &Constants::default());
        assert_eq!(resolved.as_deref(), Some("RS256"));
    }

    #[test]
    fn a_cycle_ends() {
        let source = "class A { static final String A1 = B1; static final String B1 = A1; void f() { use(A1); } }";
        assert_eq!(resolved(source, false), None);
    }

    #[test]
    fn numbers_are_read_from_literals_and_constants() {
        let literal = "class A { void f() { use(2048); } }";
        assert_eq!(resolved(literal, true).as_deref(), Some("2048"));
        let constant = "class A { static final int BITS = 3072; void f() { use(BITS); } }";
        assert_eq!(resolved(constant, true).as_deref(), Some("3072"));
        assert_eq!(
            resolved("class A { void f(int n) { use(n); } }", true),
            None
        );
    }

    #[test]
    fn a_text_block_and_a_bare_word_have_no_inner_text() {
        assert_eq!(quoted_inner("\"\"\"x\"\"\""), None);
        assert_eq!(quoted_inner("word"), None);
        assert_eq!(quoted_inner("`raw`").as_deref(), Some("raw"));
    }
}
