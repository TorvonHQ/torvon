//! Tests of the value reader.

use torvon_rules::{Declaration, Sibling};

use super::{declared, literal, Argument};
use crate::engine::terraform::blocks::{attribute, read};
use crate::engine::{FileClock, Limits};

fn tree(source: &str) -> tree_sitter::Tree {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_hcl::LANGUAGE.into())
        .expect("the grammar loads");
    parser.parse(source, None).expect("a tree")
}

/// The value of the argument `a` of the first resource, with `locals` before it.
fn value(expression: &str) -> Argument {
    let source = format!(
        "locals {{\n  l = \"LOCAL\"\n  chain = local.l\n}}\nresource \"t\" \"n\" {{\n  a = {expression}\n}}\n"
    );
    let tree = tree(&source);
    let clock = FileClock::start(&Limits::default());
    let module = read(tree.root_node(), source.as_bytes(), &clock).expect("in time");
    let body = module.resources[0].body.expect("a body");
    literal(attribute(body, module.source, "a"), &module)
}

fn text(expression: &str) -> Option<String> {
    match value(expression) {
        Argument::Literal { text, .. } => Some(text),
        _ => None,
    }
}

#[test]
fn literals_are_read() {
    assert_eq!(text("\"RSA_2048\"").as_deref(), Some("RSA_2048"));
    assert_eq!(text("\"\"").as_deref(), Some(""));
    assert_eq!(text("2048").as_deref(), Some("2048"));
    assert_eq!(
        text("<<-EOT\n    RSA_2048\n  EOT").as_deref(),
        Some("RSA_2048")
    );
    assert_eq!(text("local.l").as_deref(), Some("LOCAL"));
}

#[test]
fn everything_else_is_unresolved() {
    for expression in [
        "var.x",
        "local.missing",
        "local.chain",
        "var.x ? \"a\" : \"b\"",
        "file(\"x\")",
        "\"a-${var.x}\"",
        "(\"a\")",
        "[\"a\"]",
        "module.m.out",
    ] {
        assert_eq!(value(expression), Argument::Unresolved(6), "{expression}");
    }
}

#[test]
fn null_is_absent() {
    assert_eq!(value("null"), Argument::Absent);
}

fn declaration() -> Declaration {
    Declaration {
        id: "d".to_string(),
        provider: "p".to_string(),
        resources: vec!["t".to_string()],
        block: None,
        argument: "policy".to_string(),
        default: Some("OLD".to_string()),
        quiet: Vec::new(),
        when_present: None,
        when_value: Some(Sibling {
            argument: "protocol".to_string(),
            values: vec!["HTTPS".to_string()],
        }),
        forced: None,
        policy_set: None,
    }
}

fn resolved(arguments: &str, declaration: &Declaration) -> Option<Argument> {
    let source = format!("resource \"t\" \"n\" {{\n{arguments}\n}}\n");
    let tree = tree(&source);
    let clock = FileClock::start(&Limits::default());
    let module = read(tree.root_node(), source.as_bytes(), &clock).expect("in time");
    declared(&module, &module.resources[0], declaration)
}

#[test]
fn an_absent_argument_takes_the_default_when_its_conditions_hold() {
    let rule = declaration();
    let default = Some(Argument::Default("OLD".to_string()));
    assert_eq!(resolved("protocol = \"HTTPS\"", &rule), default);
    assert_eq!(resolved("protocol = \"HTTP\"", &rule), None);
    assert_eq!(resolved("", &rule), None);
}

#[test]
fn an_absent_argument_beside_an_unresolved_sibling_is_unresolved() {
    let found = resolved("protocol = var.p", &declaration());
    assert_eq!(found, Some(Argument::Unresolved(1)));
}

#[test]
fn a_written_value_is_read_beside_an_unresolved_sibling() {
    let found = resolved("protocol = var.p\npolicy = \"NEW\"", &declaration());
    let written = Argument::Literal {
        text: "NEW".to_string(),
        line: 3,
    };
    assert_eq!(found, Some(written));
}

#[test]
fn a_default_that_needs_another_argument_waits_for_it() {
    let rule = Declaration {
        when_value: None,
        forced: None,
        when_present: Some("domain".to_string()),
        ..declaration()
    };
    assert_eq!(resolved("", &rule), Some(Argument::Absent));
    let default = Some(Argument::Default("OLD".to_string()));
    assert_eq!(resolved("domain = var.d", &rule), default);
}

#[test]
fn an_argument_of_a_nested_block_is_read_there() {
    let rule = Declaration {
        when_value: None,
        forced: None,
        default: None,
        block: Some("settings".to_string()),
        ..declaration()
    };
    let written = Argument::Literal {
        text: "X".to_string(),
        line: 3,
    };
    assert_eq!(
        resolved("settings {\n  policy = \"X\"\n}", &rule),
        Some(written)
    );
    assert_eq!(resolved("policy = \"X\"", &rule), Some(Argument::Absent));
}
