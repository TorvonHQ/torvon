//! `packages.lock.json`: `dependencies` → target framework → package → `type`, `requested`,
//! `resolved`.

use torvon_cbom::Relation;
use tree_sitter::Node;

use super::declaration::Declaration;
use super::json::{document, field, line, pairs, text};
use super::version;

fn declaration(name: &str, entry: Node<'_>, source: &[u8]) -> Option<Declaration> {
    let fields = pairs(entry, source);
    let string_field = |wanted: &str| field(&fields, wanted).and_then(|value| text(value, source));
    let relation = match string_field("type")? {
        "Direct" => Relation::Direct,
        "Transitive" | "CentralTransitive" => Relation::Transitive,
        "Project" => return None,
        _ => Relation::Unknown,
    };
    Some(Declaration {
        package: name.to_string(),
        resolved_version: string_field("resolved").and_then(version::accepted),
        version_spec: string_field("requested").and_then(version::accepted),
        relation,
        line: line(entry),
    })
}

/// The declarations of a lock file whose tree has `root`.
pub(super) fn declarations(root: Node<'_>, source: &[u8]) -> Vec<Declaration> {
    let Some(document) = document(root) else {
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
