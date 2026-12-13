//! `package-lock.json` and `npm-shrinkwrap.json`, lock file versions 2 and 3: the `packages`
//! map. A version 1 lock file has no such map and gives nothing.

use std::collections::HashSet;

use torvon_cbom::Relation;
use tree_sitter::Node;

use super::declaration::Declaration;
use super::json::{document, field, line, pairs, text};
use super::npm_manifest::DEPENDENCY_OBJECTS;
use super::version;

/// The segment before each installed package name in a `packages` key.
const INSTALLED: &str = "node_modules/";

/// The package a `packages` key installs: the name after its last `node_modules/`. A key
/// without one is the root (`""`) or a workspace folder, not an installed package.
fn installed_name(key: &str) -> Option<&str> {
    let (_, name) = key.rsplit_once(INSTALLED)?;
    (!name.is_empty()).then_some(name)
}

/// The names the root entry and the workspace folders declare, which are the direct
/// dependencies.
fn direct_names<'t>(packages: &[(&'t str, Node<'t>)], source: &'t [u8]) -> HashSet<&'t str> {
    packages
        .iter()
        .filter(|(key, _)| installed_name(key).is_none())
        .flat_map(|(_, entry)| pairs(*entry, source))
        .filter(|(key, _)| DEPENDENCY_OBJECTS.contains(key))
        .flat_map(|(_, object)| pairs(object, source))
        .map(|(name, _)| name)
        .collect()
}

/// True for a value written `true`.
fn is_set(fields: &[(&str, Node<'_>)], name: &str) -> bool {
    field(fields, name).is_some_and(|value| value.kind() == "true")
}

/// The entry installed at `name`. A link to a workspace folder and a package outside the tree
/// (`extraneous`) give nothing; an aliased install names its package in `name`.
fn declaration(name: &str, entry: Node<'_>, direct: bool, source: &[u8]) -> Option<Declaration> {
    let fields = pairs(entry, source);
    if is_set(&fields, "link") || is_set(&fields, "extraneous") {
        return None;
    }
    let package = field(&fields, "name")
        .and_then(|value| text(value, source))
        .unwrap_or(name);
    Some(Declaration {
        package: package.to_string(),
        resolved_version: field(&fields, "version")
            .and_then(|value| text(value, source))
            .and_then(version::accepted),
        version_spec: None,
        relation: if direct {
            Relation::Direct
        } else {
            Relation::Transitive
        },
        line: line(entry),
    })
}

/// One step per entry of the `packages` map of the lock file whose tree has `root`. Collecting
/// the map and the direct names comes first, in time linear in the parsed tree.
pub(super) fn declarations<'t>(
    root: Node<'t>,
    source: &'t [u8],
) -> impl Iterator<Item = Option<Declaration>> + 't {
    let top = document(root)
        .map(|top| pairs(top, source))
        .unwrap_or_default();
    let packages = field(&top, "packages")
        .map(|map| pairs(map, source))
        .unwrap_or_default();
    let direct = direct_names(&packages, source);
    packages.into_iter().map(move |(key, entry)| {
        let name = installed_name(key)?;
        // Installed for the root or a workspace folder, not inside another package.
        let top_level = key.matches(INSTALLED).count() == 1;
        declaration(name, entry, top_level && direct.contains(name), source)
    })
}
