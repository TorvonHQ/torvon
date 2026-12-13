//! The resolver over the TypeScript and JavaScript grammars.

use super::{resolve_number, resolve_text, Constants};
use crate::language::{grammar, SourceLanguage};
use tree_sitter::{Node, Parser};

fn text_of(node: Node<'_>, source: &str) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.byte_range()]).into_owned()
}

/// Collects declarations and assignments like the engine does, then resolves the first
/// argument of the call `use(...)`.
fn resolved(language: SourceLanguage, source: &str, number: bool) -> Option<String> {
    resolved_in(language, source, number, |argument| Some(argument))
}

/// Resolves the object before the dot of the first argument of `use(...)`, as a rule that
/// captures `object: (identifier) @algorithm` does.
fn resolved_object(language: SourceLanguage, source: &str) -> Option<String> {
    resolved_in(language, source, false, |argument| {
        (argument.kind() == "member_expression")
            .then(|| argument.child_by_field_name("object"))
            .flatten()
    })
}

fn resolved_in(
    language: SourceLanguage,
    source: &str,
    number: bool,
    pick: fn(Node<'_>) -> Option<Node<'_>>,
) -> Option<String> {
    let mut parser = Parser::new();
    parser.set_language(&grammar(language)).expect("language");
    let tree = parser.parse(source, None).expect("parse");
    let mut constants = Constants::default();
    let mut call = None;
    let mut stack: Vec<Node<'_>> = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        match node.kind() {
            "variable_declarator" => {
                let name = node.child_by_field_name("name")?;
                if let Some(value) = node.child_by_field_name("value") {
                    constants.declare(text_of(name, source), value);
                }
            }
            "assignment_expression" | "augmented_assignment_expression" => {
                let left = node.child_by_field_name("left")?;
                constants.assign(text_of(left, source));
            }
            "update_expression" => {
                constants.assign(text_of(node.child_by_field_name("argument")?, source));
            }
            "call_expression"
                if node
                    .child_by_field_name("function")
                    .is_some_and(|f| text_of(f, source) == "use") =>
            {
                call = node.child_by_field_name("arguments")?.named_child(0);
            }
            _ => {}
        }
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
    }
    let argument = pick(call?)?;
    if number {
        resolve_number(argument, source.as_bytes(), &constants)
    } else {
        resolve_text(argument, source.as_bytes(), &constants)
    }
}

const GRAMMARS: [SourceLanguage; 3] = [SourceLanguage::Ts, SourceLanguage::Tsx, SourceLanguage::Js];

#[test]
fn quoted_literals_resolve_without_quotes_with_either_quote() {
    for language in GRAMMARS {
        assert_eq!(
            resolved(language, "use('sha1');", false).as_deref(),
            Some("sha1")
        );
        assert_eq!(
            resolved(language, "use(\"sha1\");", false).as_deref(),
            Some("sha1")
        );
    }
}

#[test]
fn a_concatenation_and_a_constant_are_followed() {
    for language in GRAMMARS {
        let source = "const A = 'sha'; const B = A + '1'; use(B);";
        assert_eq!(resolved(language, source, false).as_deref(), Some("sha1"));
        assert_eq!(
            resolved(language, "use('sha' + '1');", false).as_deref(),
            Some("sha1")
        );
    }
}

#[test]
fn a_name_assigned_again_declared_twice_or_unknown_is_not_resolved() {
    for language in GRAMMARS {
        for source in [
            "let a = 'md5'; a = other(); use(a);",
            "let a = 'md5'; a += 'x'; use(a);",
            "let n = 1; n++; use(n);",
            "function f() { const a = 'md5'; } function g() { const a = 'sha1'; } use(a);",
            "use(unknown);",
            "use(obj.member);",
            "use(make());",
        ] {
            assert_eq!(resolved(language, source, false), None, "{source}");
        }
    }
}

#[test]
fn a_template_string_is_never_resolved() {
    for language in GRAMMARS {
        assert_eq!(resolved(language, "use(`sha1`);", false), None);
        assert_eq!(
            resolved(language, "const a = 'x'; use(`${a}`);", false),
            None
        );
    }
}

#[test]
fn type_wrappers_are_looked_through_in_typescript() {
    for language in [SourceLanguage::Ts, SourceLanguage::Tsx] {
        for source in [
            "use('md5' as const);",
            "use(('md5'));",
            "const a = 'md5'; use(a!);",
            "use('md5' satisfies string);",
            "const a = 'md5' as string; use(a);",
        ] {
            assert_eq!(
                resolved(language, source, false).as_deref(),
                Some("md5"),
                "{source}"
            );
        }
    }
}

#[test]
fn numbers_are_read_from_literals_and_constants() {
    for language in GRAMMARS {
        assert_eq!(
            resolved(language, "use(2048);", true).as_deref(),
            Some("2048")
        );
        assert_eq!(
            resolved(language, "const BITS = 3072; use(BITS);", true).as_deref(),
            Some("3072")
        );
        assert_eq!(resolved(language, "let n = 1; n = 2; use(n);", true), None);
    }
    assert_eq!(
        resolved(SourceLanguage::Ts, "use(4096 as number);", true).as_deref(),
        Some("4096")
    );
}

#[test]
fn a_type_assertion_is_not_unwrapped() {
    // `<string>x` has the type as its first named child; unwrapping it would read the type.
    assert_eq!(
        resolved(SourceLanguage::Ts, "use(<string>'md5');", false),
        None
    );
}

#[test]
fn an_object_before_the_dot_stands_for_its_own_name() {
    for language in GRAMMARS {
        assert_eq!(
            resolved_object(language, "use(ml_kem768.keygen);").as_deref(),
            Some("ml_kem768")
        );
    }
}

#[test]
fn an_object_the_file_declares_or_assigns_or_wraps_is_not_its_own_name() {
    for language in GRAMMARS {
        for source in [
            "const ml_kem768 = make(); use(ml_kem768.keygen);",
            "let ml_kem768 = make(); ml_kem768 = other(); use(ml_kem768.keygen);",
            "use((ml_kem768).keygen);",
            "use(lib.ml_kem768.keygen);",
        ] {
            assert_eq!(resolved_object(language, source), None, "{source}");
        }
    }
}
