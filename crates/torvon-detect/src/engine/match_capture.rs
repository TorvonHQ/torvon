//! The node, or the source text, that a capture slot holds in one query match.

use tree_sitter::{Node, QueryMatch};

/// The node a capture slot holds in a match, when the match has that capture.
pub fn capture_node<'tree>(
    found: &QueryMatch<'_, 'tree>,
    slot: Option<u32>,
) -> Option<Node<'tree>> {
    let index = slot?;
    found
        .captures()
        .iter()
        .find(|capture| capture.index == index)
        .map(|capture| capture.node)
}

/// The source text of a capture, when the match has it.
pub fn capture_text(
    found: &QueryMatch<'_, '_>,
    slot: Option<u32>,
    source: &[u8],
) -> Option<String> {
    let node = capture_node(found, slot)?;
    source
        .get(node.byte_range())
        .map(|text| String::from_utf8_lossy(text).into_owned())
}

/// The text of `node`, borrowed from `source`, when it is at most `max` bytes of valid UTF-8.
pub fn node_text<'source>(
    node: Node<'_>,
    source: &'source [u8],
    max: usize,
) -> Option<&'source str> {
    if node.byte_range().len() > max {
        return None;
    }
    source
        .get(node.byte_range())
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
}
