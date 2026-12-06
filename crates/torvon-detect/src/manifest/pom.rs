//! `pom.xml`: `dependency` entries. A version written as `${p}` is resolved once from the
//! `project/properties` of the same file; a property defined with two values, or only in a
//! profile or plugin, is not resolved. An entry of `dependencyManagement` only sets a version,
//! so whether it is direct is not known.

use std::collections::{HashMap, HashSet};

use torvon_cbom::Relation;
use tree_sitter::Node;

use super::declaration::Declaration;
use super::version;
use super::xml::{elements, Element};

/// Property name to its only value; `None` when the file gives two different ones.
type Properties<'t> = HashMap<&'t str, Option<&'t str>>;

fn properties<'t>(root: Node<'t>, source: &'t [u8]) -> Properties<'t> {
    let mut found = Properties::new();
    let project = elements(root, source).next();
    let blocks = project
        .into_iter()
        .flat_map(|project| project.children())
        .filter(|element| element.name() == "properties");
    for property in blocks.flat_map(|block| block.children()) {
        let value = property.text();
        found
            .entry(property.name())
            .and_modify(|kept| *kept = kept.filter(|first| Some(*first) == value))
            .or_insert(value);
    }
    found
}

fn written_version(element: Element<'_>, known: &Properties<'_>) -> Option<String> {
    let written = element.child_text("version")?;
    let property = written
        .strip_prefix("${")
        .and_then(|rest| rest.strip_suffix('}'));
    let resolved = match property {
        Some(name) => known.get(name).copied().flatten()?,
        None => written,
    };
    version::accepted(resolved)
}

/// The ids of the `dependency` elements under a `dependencyManagement`.
fn managed(root: Node<'_>, source: &[u8]) -> HashSet<usize> {
    elements(root, source)
        .filter(|element| element.name() == "dependencyManagement")
        .flat_map(|block| block.children())
        .flat_map(|list| list.children())
        .map(|dependency| dependency.id())
        .collect()
}

fn dependency(
    element: Element<'_>,
    known: &Properties<'_>,
    relation: Relation,
) -> Option<Declaration> {
    if element.name() != "dependency" {
        return None;
    }
    let group = element.child_text("groupId")?;
    let artifact = element.child_text("artifactId")?;
    Some(Declaration {
        package: format!("{group}:{artifact}"),
        resolved_version: None,
        version_spec: written_version(element, known),
        relation,
        line: element.line(),
    })
}

/// One step per element, with the declaration it makes, if any.
pub(super) fn declarations<'t>(
    root: Node<'t>,
    source: &'t [u8],
) -> impl Iterator<Item = Option<Declaration>> + 't {
    let known = properties(root, source);
    let managed = managed(root, source);
    elements(root, source).map(move |element| {
        let relation = if managed.contains(&element.id()) {
            Relation::Unknown
        } else {
            Relation::Direct
        };
        dependency(element, &known, relation)
    })
}
