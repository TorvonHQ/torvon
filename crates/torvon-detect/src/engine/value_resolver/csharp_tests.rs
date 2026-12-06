//! The resolver over the C# grammar.

use super::{resolve_number, resolve_text, Constants};
use crate::language::{grammar, SourceLanguage};
use tree_sitter::{Node, Parser};

fn text_of(node: Node<'_>, source: &str) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.byte_range()]).into_owned()
}

/// Collects declarations and assignments like the engine does, then resolves the first
/// argument of the call `Use(...)`.
fn resolved(source: &str, number: bool) -> Option<String> {
    let mut parser = Parser::new();
    parser
        .set_language(&grammar(SourceLanguage::Csharp))
        .expect("language");
    let tree = parser.parse(source, None).expect("parse");
    let mut constants = Constants::default();
    let mut call = None;
    let mut stack: Vec<Node<'_>> = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        match node.kind() {
            "variable_declarator" => {
                let name = node.child_by_field_name("name")?;
                constants.count_declaration(text_of(name, source));
                let count = node.named_child_count();
                if count >= 2 {
                    constants.declare(
                        text_of(name, source),
                        node.named_child(u32::try_from(count - 1).ok()?)?,
                    );
                }
            }
            "assignment_expression" => {
                constants.assign(text_of(node.child_by_field_name("left")?, source));
            }
            "postfix_unary_expression" | "prefix_unary_expression" => {
                constants.assign(text_of(node.named_child(0)?, source));
            }
            "invocation_expression"
                if node
                    .child_by_field_name("function")
                    .is_some_and(|f| text_of(f, source) == "Use") =>
            {
                call = node
                    .child_by_field_name("arguments")?
                    .named_child(0)?
                    .named_child(0);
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

fn class(body: &str) -> String {
    format!("class A {{ {body} }}")
}

#[test]
fn plain_verbatim_and_concatenated_strings_resolve() {
    for (source, expected) in [
        ("void F() { Use(\"SHA1\"); }", "SHA1"),
        ("void F() { Use(@\"SHA1\"); }", "SHA1"),
        ("void F() { Use(\"SHA\" + \"1\"); }", "SHA1"),
    ] {
        assert_eq!(
            resolved(&class(source), false).as_deref(),
            Some(expected),
            "{source}"
        );
    }
}

#[test]
fn const_and_static_readonly_names_resolve() {
    for source in [
        "const string Alg = \"SHA1\"; void F() { Use(Alg); }",
        "static readonly string Alg = \"SHA1\"; void F() { Use(Alg); }",
    ] {
        assert_eq!(
            resolved(&class(source), false).as_deref(),
            Some("SHA1"),
            "{source}"
        );
    }
}

#[test]
fn an_enum_member_resolves_to_its_name_and_a_literal_to_a_number() {
    assert_eq!(
        resolved(&class("void F() { Use(SslProtocols.Tls11); }"), false).as_deref(),
        Some("Tls11")
    );
    assert_eq!(
        resolved(&class("void F() { Use(2048); }"), true).as_deref(),
        Some("2048")
    );
}

#[test]
fn a_flags_combination_is_not_text() {
    let source = class("void F() { Use(SslProtocols.Tls11 | SslProtocols.Tls12); }");
    assert_eq!(resolved(&source, false), None);
}

#[test]
fn a_reassigned_or_incremented_name_does_not_resolve() {
    for source in [
        "void F() { var a = \"SHA1\"; a += \"x\"; Use(a); }",
        "void F() { var n = 1024; n++; Use(n); }",
        "void F() { var a = \"SHA1\"; a = G(); Use(a); }",
    ] {
        assert_eq!(resolved(&class(source), false), None, "{source}");
    }
}

#[test]
fn an_interpolated_and_a_raw_string_do_not_resolve() {
    for source in [
        "void F() { Use($\"SHA{1}\"); }",
        "void F() { Use(\"\"\"SHA1\"\"\"); }",
    ] {
        assert_eq!(resolved(&class(source), false), None, "{source}");
    }
}

#[test]
fn a_name_declared_with_a_call_elsewhere_does_not_resolve() {
    let source =
        class("void F() { var alg = \"SHA1\"; Use(alg); } void G() { var alg = GetAlg(); }");
    assert_eq!(resolved(&source, false), None);
}
