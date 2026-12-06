//! Gradle `libs.versions.toml`: the entries of `[libraries]`. `version.ref` is resolved from
//! `[versions]` of the same file; a rich version is not read and stays unknown. Linear in the
//! size of the file: referenced versions and line starts are each worked out once.

use std::collections::HashMap;

use toml::de::{DeTable, DeValue};
use toml::Spanned;
use torvon_cbom::Relation;

use super::declaration::Declaration;
use super::version;

/// `[versions]` names to the version text that may be kept.
type Versions<'a> = HashMap<&'a str, Option<String>>;

fn string<'a>(table: &'a DeTable<'_>, key: &str) -> Option<&'a str> {
    table.get(key)?.get_ref().as_str()
}

fn table<'a, 'i>(table: &'a DeTable<'i>, key: &str) -> Option<&'a DeTable<'i>> {
    table.get(key)?.get_ref().as_table()
}

fn versions<'a>(root: &'a DeTable<'_>) -> Versions<'a> {
    let Some(written) = table(root, "versions") else {
        return Versions::new();
    };
    written
        .iter()
        .map(|(name, value)| {
            let accepted = value.get_ref().as_str().and_then(version::accepted);
            (name.get_ref().as_ref(), accepted)
        })
        .collect()
}

/// The module and the version of one entry.
fn entry(value: &DeValue<'_>, known: &Versions<'_>) -> Option<(String, Option<String>)> {
    if let Some(short) = value.as_str() {
        let mut parts = short.splitn(3, ':');
        let (group, name) = (parts.next()?, parts.next()?);
        let written = parts.next().and_then(version::accepted);
        return Some((format!("{group}:{name}"), written));
    }
    let fields = value.as_table()?;
    let module = match string(fields, "module") {
        Some(module) => module.to_string(),
        None => format!("{}:{}", string(fields, "group")?, string(fields, "name")?),
    };
    let written = match string(fields, "version") {
        Some(text) => version::accepted(text),
        None => table(fields, "version")
            .and_then(|version| string(version, "ref"))
            .and_then(|name| known.get(name).cloned().flatten()),
    };
    Some((module, written))
}

/// The declarations of a catalogue, or `None` when it is not valid TOML.
pub(super) fn declarations(text: &str) -> Option<Vec<Declaration>> {
    let document: Spanned<DeTable<'_>> = DeTable::parse(text).ok()?;
    let root = document.get_ref();
    let known = versions(root);
    let Some(libraries) = table(root, "libraries") else {
        return Some(Vec::new());
    };
    let breaks: Vec<usize> = text.match_indices('\n').map(|(at, _)| at).collect();
    let mut found = Vec::new();
    for (_, value) in libraries {
        let Some((package, version_spec)) = entry(value.get_ref(), &known) else {
            continue;
        };
        let before = breaks.partition_point(|at| *at < value.span().start);
        found.push(Declaration {
            package,
            resolved_version: None,
            version_spec,
            relation: Relation::Direct,
            line: u32::try_from(before).map_or(u32::MAX, |line| line.saturating_add(1)),
        });
    }
    // Entries come out sorted by name; the first line of a repeated one is the one kept.
    found.sort_by_key(|declaration| declaration.line);
    Some(found)
}
