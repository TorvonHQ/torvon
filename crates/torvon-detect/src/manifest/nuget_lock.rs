//! `packages.lock.json`: `dependencies` → target framework → package → `type`, `requested`,
//! `resolved`.

use torvon_cbom::Relation;
use tree_sitter::Node;

use super::declaration::Declaration;
use super::version;

/// The string without its quotes; escapes are left as written, so they match nothing.
fn text<'t>(node: Node<'t>, source: &'t [u8]) -> Option<&'t str> {
    if node.kind() != "string" {
        return None;
    }
    let quoted = node.utf8_text(source).ok()?;
    quoted.get(1..quoted.len().checked_sub(1)?)
}

/// The `key: value` pairs of an object; nothing for any other node.
fn pairs<'t>(object: Node<'t>, source: &'t [u8]) -> Vec<(&'t str, Node<'t>)> {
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

fn declaration(name: &str, entry: Node<'_>, source: &[u8]) -> Option<Declaration> {
    let fields = pairs(entry, source);
    let field = |wanted: &str| {
        fields
            .iter()
            .find(|(key, _)| *key == wanted)
            .and_then(|(_, value)| text(*value, source))
    };
    let relation = match field("type")? {
        "Direct" => Relation::Direct,
        "Transitive" | "CentralTransitive" => Relation::Transitive,
        "Project" => return None,
        _ => Relation::Unknown,
    };
    let line = u32::try_from(entry.start_position().row).unwrap_or(u32::MAX);
    Some(Declaration {
        package: name.to_string(),
        resolved_version: field("resolved").and_then(version::accepted),
        version_spec: field("requested").and_then(version::accepted),
        relation,
        line: line.saturating_add(1),
    })
}

/// The declarations of a lock file whose tree has `root`.
pub(super) fn declarations(root: Node<'_>, source: &[u8]) -> Vec<Declaration> {
    let mut cursor = root.walk();
    let Some(document) = root
        .named_children(&mut cursor)
        .find(|node| node.kind() == "object")
    else {
        return Vec::new();
    };
    pairs(document, source)
        .into_iter()
        .filter(|(key, _)| *key == "dependencies")
        .flat_map(|(_, frameworks)| pairs(frameworks, source))
        .flat_map(|(_, packages)| pairs(packages, source))
        .filter_map(|(name, entry)| declaration(name, entry, source))
        .collect()
}
