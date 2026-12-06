//! Elements of an XML tree: name, attributes, child text and line. The walk keeps its own
//! stack, so deep nesting cannot overflow, and entities are never expanded.

use tree_sitter::Node;

/// One element of a parsed XML file.
#[derive(Clone, Copy)]
pub(super) struct Element<'t> {
    node: Node<'t>,
    tag: Node<'t>,
    source: &'t [u8],
}

fn child_of_kind<'t>(node: Node<'t>, kinds: &[&str]) -> Option<Node<'t>> {
    let mut cursor = node.walk();
    let found = node
        .children(&mut cursor)
        .find(|child| kinds.contains(&child.kind()));
    found
}

impl<'t> Element<'t> {
    fn of(node: Node<'t>, source: &'t [u8]) -> Option<Self> {
        if node.kind() != "element" {
            return None;
        }
        let tag = child_of_kind(node, &["STag", "EmptyElemTag"])?;
        Some(Self { node, tag, source })
    }

    fn text_of(&self, node: Node<'t>) -> &'t str {
        node.utf8_text(self.source).unwrap_or_default()
    }

    pub(super) fn name(&self) -> &'t str {
        child_of_kind(self.tag, &["Name"]).map_or("", |name| self.text_of(name))
    }

    /// Distinct for each element of one tree.
    pub(super) fn id(&self) -> usize {
        self.node.id()
    }

    pub(super) fn line(&self) -> u32 {
        u32::try_from(self.node.start_position().row)
            .unwrap_or(u32::MAX)
            .saturating_add(1)
    }

    /// The value of the attribute, without its quotes.
    pub(super) fn attribute(&self, wanted: &str) -> Option<&'t str> {
        let mut cursor = self.tag.walk();
        let value = self.tag.children(&mut cursor).find_map(|attribute| {
            let name = child_of_kind(attribute, &["Name"])?;
            (self.text_of(name) == wanted)
                .then(|| child_of_kind(attribute, &["AttValue"]))
                .flatten()
        })?;
        let quoted = self.text_of(value);
        quoted.get(1..quoted.len().checked_sub(1)?)
    }

    /// The child elements.
    pub(super) fn children(&self) -> impl Iterator<Item = Element<'t>> + 't {
        let source = self.source;
        let nodes: Vec<Node<'t>> = child_of_kind(self.node, &["content"])
            .map(|content| {
                let mut cursor = content.walk();
                content.children(&mut cursor).collect()
            })
            .unwrap_or_default();
        nodes
            .into_iter()
            .filter_map(move |node| Element::of(node, source))
    }

    /// The trimmed text inside the element.
    pub(super) fn text(&self) -> Option<&'t str> {
        let content = child_of_kind(self.node, &["content"])?;
        Some(self.text_of(content).trim())
    }

    /// The text of the first child element with this name.
    pub(super) fn child_text(&self, wanted: &str) -> Option<&'t str> {
        self.children()
            .find(|element| element.name() == wanted)?
            .text()
    }
}

/// Every element under `root`, in document order.
pub(super) fn elements<'t>(root: Node<'t>, source: &'t [u8]) -> impl Iterator<Item = Element<'t>> {
    let mut pending = vec![root];
    std::iter::from_fn(move || {
        while let Some(node) = pending.pop() {
            let mut cursor = node.walk();
            let children: Vec<Node<'t>> = node.named_children(&mut cursor).collect();
            pending.extend(children.into_iter().rev());
            if let Some(element) = Element::of(node, source) {
                return Some(element);
            }
        }
        None
    })
}
