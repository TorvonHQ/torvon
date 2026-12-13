//! `package.json`: the packages of `dependencies`, `devDependencies`, `optionalDependencies`
//! and `peerDependencies`, each with the range as written. An alias (`"jwt": "npm:jsonwebtoken@9"`)
//! declares the package it names, not its key.

use torvon_cbom::Relation;
use tree_sitter::Node;

use super::declaration::Declaration;
use super::json::{document, field, line, pairs, text};
use super::version;

/// The objects that declare the dependencies of a package.
pub(super) const DEPENDENCY_OBJECTS: [&str; 4] = [
    "dependencies",
    "devDependencies",
    "optionalDependencies",
    "peerDependencies",
];

/// One step per entry of the dependency objects of the manifest whose tree has `root`, each
/// a declaration. A dependency object written twice is read once, its last copy, as
/// `JSON.parse` keeps it. Collecting the top-level keys comes first, in time linear in the
/// parsed tree.
pub(super) fn declarations<'t>(
    root: Node<'t>,
    source: &'t [u8],
) -> impl Iterator<Item = Option<Declaration>> + 't {
    let top = document(root)
        .map(|top| pairs(top, source))
        .unwrap_or_default();
    let objects: Vec<Node<'t>> = DEPENDENCY_OBJECTS
        .iter()
        .filter_map(|name| field(&top, name))
        .collect();
    objects
        .into_iter()
        .flat_map(move |object| pairs(object, source))
        .map(move |(key, spec)| {
            let written = text(spec, source).unwrap_or_default();
            let (package, range) = aliased(written).unwrap_or((key, written));
            Some(Declaration {
                package: package.to_string(),
                resolved_version: None,
                version_spec: version::accepted(range),
                relation: Relation::Direct,
                line: line(spec),
            })
        })
}

/// The package and range of an alias spec `npm:<package>@<range>`; a scoped package keeps its
/// leading `@`.
fn aliased(spec: &str) -> Option<(&str, &str)> {
    let rest = spec.strip_prefix("npm:")?;
    Some(match rest.rfind('@').filter(|at| *at > 0) {
        Some(at) => (&rest[..at], &rest[at + 1..]),
        None => (rest, ""),
    })
}
