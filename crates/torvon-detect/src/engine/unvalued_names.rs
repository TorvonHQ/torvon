//! The names a file binds without an initializer of their own: parameters, destructured names
//! and loop variables. Such a name is not the constant of the same name declared elsewhere.

use tree_sitter::Node;

use super::match_capture::node_text;

/// Longest name read.
const MAX_NAME_BYTES: usize = 256;

/// The nodes that hold bound names.
const BINDERS: [&str; 5] = [
    "formal_parameters",
    "formal_parameter",
    "inferred_parameters",
    "object_pattern",
    "array_pattern",
];

/// Calls `found` for every such name of the file, in one pass over the tree.
pub fn for_each_unvalued_name(root: Node<'_>, source: &[u8], mut found: impl FnMut(&str)) {
    // For each node above the current one, whether names below it are bound.
    let mut above: Vec<(bool, &str)> = Vec::new();
    let mut cursor = root.walk();
    loop {
        let node = cursor.node();
        let (inside, parent) = above.last().copied().unwrap_or((false, ""));
        let inside = match cursor.field_name() {
            // `{ key: local }` binds the name in the value position, and a Java for-each
            // names its variable.
            Some("value") if parent == "pair_pattern" => true,
            Some("name") if parent == "enhanced_for_statement" => true,
            // A default value, and the value or the type after a name, bind nothing.
            Some("right" | "value" | "type") if node.named_child_count() == 0 => false,
            Some("parameter" | "parameters") => true,
            Some("left") if parent == "for_in_statement" => true,
            _ => inside || BINDERS.contains(&node.kind()),
        };
        let is_name = matches!(
            node.kind(),
            "identifier" | "shorthand_property_identifier_pattern"
        );
        if inside && is_name {
            if let Some(name) = node_text(node, source, MAX_NAME_BYTES) {
                found(name);
            }
        }
        above.push((inside, node.kind()));
        if cursor.goto_first_child() {
            continue;
        }
        loop {
            above.pop();
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}
