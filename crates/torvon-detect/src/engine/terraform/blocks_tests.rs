//! Tests of the block reader.

use super::{attribute, nested, read, Module};
use crate::engine::{FileClock, Limits};

fn tree(source: &str) -> tree_sitter::Tree {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_hcl::LANGUAGE.into())
        .expect("the grammar loads");
    parser.parse(source, None).expect("a tree")
}

fn module<'t, 's>(tree: &'t tree_sitter::Tree, source: &'s str) -> Module<'t, 's> {
    let clock = FileClock::start(&Limits::default());
    read(tree.root_node(), source.as_bytes(), &clock).expect("in time")
}

const SAMPLE: &str = r#"# a comment
resource "aws_kms_key" "a" {
  spec = "RSA_2048"
  nested {
    inner = 1
  }
}
locals {
  one = "a"
  two = "b"
}
locals { two = "c" }
data "aws_kms_key" "b" { spec = "x" }
"#;

#[test]
fn resources_carry_their_type_line_attributes_and_nested_blocks() {
    let tree = tree(SAMPLE);
    let module = module(&tree, SAMPLE);
    assert_eq!(module.resources.len(), 1);
    let resource = &module.resources[0];
    assert_eq!((resource.kind, resource.line), ("aws_kms_key", 2));
    let body = resource.body.expect("a body");
    assert!(attribute(body, module.source, "spec").is_some());
    assert!(attribute(body, module.source, "inner").is_none());
    let inner = nested(body, module.source, "nested").expect("a block");
    assert!(attribute(inner, module.source, "inner").is_some());
}

#[test]
fn a_local_defined_twice_has_no_value() {
    let tree = tree(SAMPLE);
    let module = module(&tree, SAMPLE);
    assert!(module.locals["one"].is_some());
    assert!(module.locals["two"].is_none());
}

#[test]
fn what_parsed_before_a_syntax_error_is_read() {
    let source = "resource \"aws_kms_key\" \"a\" {\n  spec = \"x\"\n}\nresource \"b\" {\n a = = \n";
    let tree = tree(source);
    assert!(tree.root_node().has_error());
    assert_eq!(module(&tree, source).resources[0].kind, "aws_kms_key");
}

#[test]
fn deeply_nested_blocks_do_not_overflow_the_stack() {
    let source = format!(
        "resource \"a\" \"b\" {{\n{}{}}}\n",
        "x {\n".repeat(100_000),
        "}\n".repeat(100_000)
    );
    let tree = tree(&source);
    let clock = FileClock::start(&Limits::default());
    let found = read(tree.root_node(), source.as_bytes(), &clock);
    assert!(found.is_none_or(|module| module.resources.len() <= 1));
}

#[test]
fn an_expired_clock_stops_the_read() {
    let tree = tree(SAMPLE);
    let none = Limits {
        time: std::time::Duration::ZERO,
        ..Limits::default()
    };
    let clock = FileClock::start(&none);
    std::thread::sleep(std::time::Duration::from_millis(5));
    assert!(read(tree.root_node(), SAMPLE.as_bytes(), &clock).is_none());
}
