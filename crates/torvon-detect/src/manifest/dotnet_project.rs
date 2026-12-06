//! The XML files of `NuGet`: project files, `packages.config` and `Directory.Packages.props`.
//! A version written as a property (`$(X)`) is not resolved: it is unknown.

use torvon_cbom::Relation;

use super::declaration::Declaration;
use super::version;
use super::xml::Element;

/// `<package id="..." version="..." />`: the exact version; direct or not is not said.
pub(super) fn pinned(element: Element<'_>) -> Option<Declaration> {
    if element.name() != "package" {
        return None;
    }
    Some(Declaration {
        package: element.attribute("id")?.to_string(),
        resolved_version: element.attribute("version").and_then(version::accepted),
        version_spec: None,
        relation: Relation::Unknown,
        line: element.line(),
    })
}

/// An element of `Directory.Packages.props`.
pub(super) fn central(element: Element<'_>) -> Option<Declaration> {
    match element.name() {
        "PackageVersion" => named(element, Relation::Unknown),
        "GlobalPackageReference" => named(element, Relation::Direct),
        _ => reference(element),
    }
}

/// A `PackageReference` of a project file.
pub(super) fn reference(element: Element<'_>) -> Option<Declaration> {
    (element.name() == "PackageReference")
        .then(|| named(element, Relation::Direct))
        .flatten()
}

/// An item with `Include` and a version in an attribute or a child element.
fn named(element: Element<'_>, relation: Relation) -> Option<Declaration> {
    let written = ["Version", "VersionOverride"]
        .iter()
        .find_map(|name| element.attribute(name).or_else(|| element.child_text(name)));
    Some(Declaration {
        package: element.attribute("Include")?.to_string(),
        resolved_version: None,
        version_spec: written.and_then(version::accepted),
        relation,
        line: element.line(),
    })
}
