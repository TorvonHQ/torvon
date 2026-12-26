//! The top-level blocks of a Terraform file: resources and local values. Nothing is read by
//! recursion, so a deeply nested file cannot exhaust the stack.

use std::collections::BTreeMap;

use tree_sitter::Node;

use crate::engine::FileClock;

/// One `resource` block.
#[derive(Debug, Clone, Copy)]
pub struct Resource<'t, 's> {
    /// The resource type, such as `aws_kms_key`.
    pub kind: &'s str,
    /// 1-based line of the block.
    pub line: u32,
    /// The block holds a syntax error, so an argument of it may not have been read.
    pub broken: bool,
    /// What is between the braces.
    pub body: Option<Node<'t>>,
}

/// What one file declares.
#[derive(Debug)]
pub struct Module<'t, 's> {
    /// The bytes of the file.
    pub source: &'s [u8],
    /// The resources, in no particular order.
    pub resources: Vec<Resource<'t, 's>>,
    /// An override file sets only what it changes, so an absent argument says nothing.
    pub partial: bool,
    /// Local values by name; `None` for a name defined twice.
    pub locals: BTreeMap<&'s str, Option<Node<'t>>>,
}

/// Reads the blocks under `root`, including those next to a syntax error. `None` when the
/// clock of the file runs out.
pub fn read<'t, 's>(root: Node<'t>, source: &'s [u8], clock: &FileClock) -> Option<Module<'t, 's>> {
    let mut module = Module {
        source,
        resources: Vec::new(),
        partial: false,
        locals: BTreeMap::new(),
    };
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if clock.expired() {
            return None;
        }
        match node.kind() {
            "config_file" | "body" | "ERROR" => {
                let mut cursor = node.walk();
                stack.extend(node.named_children(&mut cursor));
            }
            "block" => take(&mut module, node),
            _ => {}
        }
    }
    Some(module)
}

fn take<'t>(module: &mut Module<'t, '_>, block: Node<'t>) {
    let source = module.source;
    match name_of(block, source) {
        Some("resource") => {
            let Some(kind) = label(block, source) else {
                return;
            };
            module.resources.push(Resource {
                kind,
                line: line_of(block),
                broken: block.has_error(),
                body: child(block, "body"),
            });
        }
        Some("locals") => {
            let Some(body) = child(block, "body") else {
                return;
            };
            let mut cursor = body.walk();
            for attribute in body.named_children(&mut cursor) {
                let Some(name) = name_of(attribute, source) else {
                    continue;
                };
                let value = child(attribute, "expression");
                module
                    .locals
                    .entry(name)
                    .and_modify(|found| *found = None)
                    .or_insert(value);
            }
        }
        _ => {}
    }
}

/// The expression of the argument `name` of a body.
pub fn attribute<'t>(body: Node<'t>, source: &[u8], name: &str) -> Option<Node<'t>> {
    let mut cursor = body.walk();
    let found = body
        .named_children(&mut cursor)
        .filter(|node| node.kind() == "attribute")
        .find(|node| name_of(*node, source) == Some(name))?;
    child(found, "expression")
}

/// The body of the nested block `name` of a body.
pub fn nested<'t>(body: Node<'t>, source: &[u8], name: &str) -> Option<Node<'t>> {
    let mut cursor = body.walk();
    let found = body
        .named_children(&mut cursor)
        .filter(|node| node.kind() == "block")
        .find(|node| name_of(*node, source) == Some(name))?;
    child(found, "body")
}

/// Whether a body builds its blocks `name` at run time, with `dynamic`.
pub fn dynamic(body: Node<'_>, source: &[u8], name: &str) -> bool {
    let mut cursor = body.walk();
    let found = body
        .named_children(&mut cursor)
        .filter(|node| node.kind() == "block" && name_of(*node, source) == Some("dynamic"))
        .any(|node| label(node, source) == Some(name));
    found
}

/// The first named child of a kind.
pub fn child<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    let mut cursor = node.walk();
    let found = node
        .named_children(&mut cursor)
        .find(|child| child.kind() == kind);
    found
}

/// The text of a string literal without its quotes, when it is one plain piece.
pub fn inner<'s>(string: Node<'_>, source: &'s [u8]) -> Option<&'s str> {
    child(string, "template_literal").and_then(|piece| text_of(piece, source))
}

pub fn text_of<'s>(node: Node<'_>, source: &'s [u8]) -> Option<&'s str> {
    std::str::from_utf8(source.get(node.byte_range())?).ok()
}

pub fn line_of(node: Node<'_>) -> u32 {
    u32::try_from(node.start_position().row + 1).unwrap_or(u32::MAX)
}

/// The first label of a block, quoted or not.
fn label<'s>(block: Node<'_>, source: &'s [u8]) -> Option<&'s str> {
    let label = block.named_child(1)?;
    match label.kind() {
        "string_lit" => inner(label, source),
        "identifier" => text_of(label, source),
        _ => None,
    }
}

/// Whether Terraform merges the file at `path` over the others of its folder.
pub fn overrides(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    stem == "override" || stem.ends_with("_override")
}

/// The identifier that starts a block or an attribute.
fn name_of<'s>(node: Node<'_>, source: &'s [u8]) -> Option<&'s str> {
    child(node, "identifier").and_then(|name| text_of(name, source))
}

#[cfg(test)]
#[path = "blocks_tests.rs"]
mod tests;
