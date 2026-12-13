//! Strings and objects of a JSON tree, as the lock and package readers walk it.

use tree_sitter::Node;

/// The string without its quotes; escapes are left as written, so they match nothing.
pub(super) fn text<'t>(node: Node<'t>, source: &'t [u8]) -> Option<&'t str> {
    if node.kind() != "string" {
        return None;
    }
    let quoted = node.utf8_text(source).ok()?;
    quoted.get(1..quoted.len().checked_sub(1)?)
}

/// The `key: value` pairs of an object; nothing for any other node.
pub(super) fn pairs<'t>(object: Node<'t>, source: &'t [u8]) -> Vec<(&'t str, Node<'t>)> {
    if object.kind() != "object" {
        return Vec::new();
    }
    let mut cursor = object.walk();
    object
        .named_children(&mut cursor)
        .filter_map(|pair| {
            let key = text(pair.child_by_field_name("key")?, source)?;
            Some((key, pair.child_by_field_name("value")?))
        })
        .collect()
}

/// The value of the last pair named `wanted`: a repeated key takes its last value, as
/// `JSON.parse` does.
pub(super) fn field<'t>(fields: &[(&'t str, Node<'t>)], wanted: &str) -> Option<Node<'t>> {
    fields
        .iter()
        .rfind(|(key, _)| *key == wanted)
        .map(|(_, value)| *value)
}

/// The top-level object of a document whose tree has `root`.
pub(super) fn document(root: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = root.walk();
    let found = root
        .named_children(&mut cursor)
        .find(|node| node.kind() == "object");
    found
}

/// 1-based line of `node`.
pub(super) fn line(node: Node<'_>) -> u32 {
    u32::try_from(node.start_position().row)
        .unwrap_or(u32::MAX)
        .saturating_add(1)
}
