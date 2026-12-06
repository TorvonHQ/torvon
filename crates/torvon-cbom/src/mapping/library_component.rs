//! Library findings to `CycloneDX` `library` components, one per package and
//! resolved version.

use super::property_list::property;
use crate::contract::{LibraryFinding, Location, PackageType, Severity};
use crate::property_names::{self as names, field};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// The value of the language property of a library finding.
const MANIFEST_LANGUAGE: &str = "manifest";

/// What makes two findings share a component.
type ComponentKey<'a> = (&'static str, &'a str, Option<&'a str>);

/// The library components. Finding `n` of `libraries` gets the property index
/// `first_index + n`, after the asset findings.
pub(super) fn library_components(libraries: &[LibraryFinding], first_index: usize) -> Vec<Value> {
    let mut grouped: BTreeMap<ComponentKey, Vec<(usize, &LibraryFinding)>> = BTreeMap::new();
    for (position, library) in libraries.iter().enumerate() {
        let key = (
            library.package_type.as_str(),
            library.package.as_str(),
            library.resolved_version.as_deref(),
        );
        grouped
            .entry(key)
            .or_default()
            .push((first_index + position, library));
    }
    grouped
        .into_iter()
        .filter_map(|(key, findings)| Some(component(key, findings.first()?.1, &findings)))
        .collect()
}

fn component(
    key: ComponentKey,
    first: &LibraryFinding,
    findings: &[(usize, &LibraryFinding)],
) -> Value {
    let (group, name) = first.group_and_name();
    let properties: Vec<Value> = findings
        .iter()
        .flat_map(|(index, library)| finding_properties(*index, library))
        .collect();
    let mut component = json!({
        "type": "library",
        "bom-ref": bom_ref(key),
        "name": name,
        "purl": purl(first),
        "evidence": {"occurrences": occurrences(findings)},
        "properties": properties,
    });
    if let Some(group) = group {
        component["group"] = json!(group);
    }
    if let Some(version) = &first.resolved_version {
        component["version"] = json!(version);
    }
    component
}

fn occurrences(findings: &[(usize, &LibraryFinding)]) -> Vec<Value> {
    let places: BTreeSet<&Location> = findings.iter().map(|(_, found)| &found.location).collect();
    places
        .into_iter()
        .map(|place| match place.line {
            Some(line) => json!({"location": place.file, "line": line}),
            None => json!({"location": place.file}),
        })
        .collect()
}

fn finding_properties(index: usize, library: &LibraryFinding) -> Vec<Value> {
    let line = library.location.line.map(|line| line.to_string());
    let recommendation = Some(library.recommendation.as_str()).filter(|text| !text.is_empty());
    let fields = [
        (field::RULE_ID, Some(library.rule_id.as_str())),
        (field::SEVERITY, Some(Severity::Informational.as_str())),
        (field::LANGUAGE, Some(MANIFEST_LANGUAGE)),
        (field::FILE, Some(library.location.file.as_str())),
        (field::LINE, line.as_deref()),
        (field::RECOMMENDATION, recommendation),
        (field::CONTEXT, Some(library.context.as_str())),
        (field::PACKAGE_TYPE, Some(library.package_type.as_str())),
        (field::RELATION, Some(library.relation.as_str())),
        (field::VERSION_SPEC, library.version_spec.as_deref()),
    ];
    fields
        .into_iter()
        .filter_map(|(name, value)| Some(property(&names::finding_property(index, name), value?)))
        .collect()
}

/// The package URL of the library.
fn purl(library: &LibraryFinding) -> String {
    let (group, name) = library.group_and_name();
    let kind = match library.package_type {
        PackageType::Maven => "maven",
        PackageType::Npm => "npm",
        PackageType::Nuget => "nuget",
    };
    let mut url = format!("pkg:{kind}/");
    if let Some(group) = group {
        url.push_str(&encoded(group));
        url.push('/');
    }
    url.push_str(&encoded(name));
    if let Some(version) = &library.resolved_version {
        url.push('@');
        url.push_str(&encoded(version));
    }
    url
}

/// Percent-encodes everything outside the unreserved characters.
fn encoded(text: &str) -> String {
    text.bytes().fold(String::new(), |mut out, byte| {
        if byte.is_ascii_alphanumeric() || b".-_~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
        out
    })
}

fn bom_ref((package_type, package, version): ComponentKey) -> String {
    let identity = format!("{package_type}|{package}|{version:?}");
    let digest = Sha256::digest(identity.as_bytes());
    let hex = digest.iter().take(8).fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    });
    format!("torvon-library-{hex}")
}
