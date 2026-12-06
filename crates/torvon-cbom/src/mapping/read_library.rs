//! Rebuilds library findings from a `library` component. A component without Torvon
//! finding groups belongs to another tool and yields nothing.

use super::from_document::ReadError;
use super::read_finding::{finding_groups, optional};
use crate::contract::{Context, LibraryFinding, Location, PackageType, Relation};
use crate::property_names::field;
use serde_json::Value;
use std::collections::BTreeMap;

/// Longest `group` and `name` together.
const MAX_PACKAGE_BYTES: usize = 1023;

fn takes_group(package_type: PackageType, group: &str) -> bool {
    match package_type {
        PackageType::Maven => true,
        PackageType::Npm => group.starts_with('@'),
        PackageType::Nuget => false,
    }
}

/// The library findings of one component, with their property index.
pub(super) fn read_libraries(
    component: &Value,
    properties: &[(&str, &str)],
) -> Result<Vec<(usize, LibraryFinding)>, ReadError> {
    finding_groups(properties)?
        .into_iter()
        .map(|(index, fields)| Ok((index, read_library(component, &fields)?)))
        .collect()
}

fn read_library(
    component: &Value,
    fields: &BTreeMap<&str, &str>,
) -> Result<LibraryFinding, ReadError> {
    let get = |name: &'static str| {
        fields
            .get(name)
            .copied()
            .filter(|value| !value.is_empty())
            .ok_or(ReadError::MissingField(name))
    };
    let package_type = PackageType::parse(get(field::PACKAGE_TYPE)?)
        .ok_or(ReadError::UnknownValue(field::PACKAGE_TYPE))?;
    let line = fields
        .get(field::LINE)
        .map(|value| value.parse().map_err(|_| ReadError::BadNumber(field::LINE)))
        .transpose()?;
    let library = LibraryFinding {
        rule_id: get(field::RULE_ID)?.to_string(),
        package_type,
        package: package_of(component, package_type)?,
        resolved_version: version_of(component)?,
        version_spec: fields.get(field::VERSION_SPEC).map(|v| (*v).to_string()),
        relation: Relation::parse(get(field::RELATION)?)
            .ok_or(ReadError::UnknownValue(field::RELATION))?,
        location: Location::new(get(field::FILE)?, line),
        recommendation: fields
            .get(field::RECOMMENDATION)
            .copied()
            .unwrap_or("")
            .to_string(),
        context: optional(fields, field::CONTEXT, Context::parse)?.unwrap_or(Context::Main),
    };
    library.check()?;
    Ok(library)
}

fn text_of<'a>(component: &'a Value, key: &str) -> Option<&'a str> {
    component.get(key).and_then(Value::as_str)
}

fn version_of(component: &Value) -> Result<Option<String>, ReadError> {
    component
        .get("version")
        .map(|value| value.as_str().map(str::to_string))
        .map(|text| text.ok_or(ReadError::UnknownValue("version")))
        .transpose()
}

/// The identifier from `group` and `name`. The length is checked before joining, so a
/// huge component name is not copied once per finding group.
fn package_of(component: &Value, package_type: PackageType) -> Result<String, ReadError> {
    let name = text_of(component, "name").ok_or(ReadError::MissingField("name"))?;
    let group = text_of(component, "group");
    if name.len() + group.map_or(0, str::len) > MAX_PACKAGE_BYTES {
        return Err(ReadError::UnknownValue("name"));
    }
    if group.is_some_and(|group| !takes_group(package_type, group)) {
        return Err(ReadError::UnknownValue("group"));
    }
    let separator = if package_type == PackageType::Maven {
        ':'
    } else {
        '/'
    };
    Ok(match group {
        Some(group) => format!("{group}{separator}{name}"),
        None => name.to_string(),
    })
}
