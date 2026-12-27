//! `CycloneDX` 1.6 JSON back to the contract. Tolerant of unknown fields and names,
//! strict about the fields the contract requires.

use super::property_list::properties_of;
use super::read_coverage::read_coverage;
use super::read_finding::read_findings;
use super::read_library::read_libraries;
use crate::contract::{
    AssetKind, CbomContent, ContractError, CryptoAsset, EndpointAsset, Location, MaterialType,
    Mode, Primitive,
};
use crate::property_names as names;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;

/// Why a document could not be read back. Names fields, never quotes the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadError {
    /// The text is not JSON.
    NotJson,
    /// A required field is missing or has the wrong type.
    MissingField(&'static str),
    /// A field holds a value the contract does not know.
    UnknownValue(&'static str),
    /// A field that must be a whole number is not.
    BadNumber(&'static str),
    /// The data was read but breaks a contract rule.
    Contract(ContractError),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotJson => f.write_str("the text is not JSON"),
            Self::MissingField(name) => write!(f, "required field is missing: {name}"),
            Self::UnknownValue(name) => write!(f, "unknown value in field: {name}"),
            Self::BadNumber(name) => write!(f, "field is not a whole number: {name}"),
            Self::Contract(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ReadError {}

impl From<ContractError> for ReadError {
    fn from(error: ContractError) -> Self {
        Self::Contract(error)
    }
}

/// Reads CBOM text back into assets, findings and libraries.
pub fn from_cbom_json(text: &str) -> Result<CbomContent, ReadError> {
    let document: Value = serde_json::from_str(text).map_err(|_| ReadError::NotJson)?;
    from_document(&document)
}

/// The contract version a document declares, if any.
pub fn contract_version_of(document: &Value) -> Option<u32> {
    let properties = document.pointer("/metadata/properties")?;
    properties_of(properties)
        .into_iter()
        .find(|(name, _)| *name == names::CONTRACT_VERSION_PROPERTY)
        .and_then(|(_, value)| value.parse().ok())
}

/// Reads a parsed document back into assets, findings and coverage.
pub fn from_document(document: &Value) -> Result<CbomContent, ReadError> {
    let components = document
        .get("components")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let mut assets = Vec::new();
    let mut findings = BTreeMap::new();
    let mut libraries = BTreeMap::new();
    for component in components {
        let properties = component
            .get("properties")
            .map(properties_of)
            .unwrap_or_default();
        match component.get("type").and_then(Value::as_str) {
            Some("cryptographic-asset") => {
                insert_all(&mut findings, read_findings(&properties, assets.len())?)?;
                assets.push(read_asset(component, &properties)?);
            }
            Some("library") => {
                insert_all(&mut libraries, read_libraries(component, &properties)?)?;
            }
            _ => {}
        }
    }
    let metadata = document
        .pointer("/metadata/properties")
        .map(properties_of)
        .unwrap_or_default();
    let content = CbomContent {
        assets,
        findings: findings.into_values().collect(),
        libraries: libraries.into_values().collect(),
        coverage: read_coverage(&metadata)?,
    };
    content.check()?;
    Ok(content)
}

/// Adds the entries of one component; a repeated index would silently lose one.
fn insert_all<T>(all: &mut BTreeMap<usize, T>, found: Vec<(usize, T)>) -> Result<(), ReadError> {
    for (index, entry) in found {
        if all.insert(index, entry).is_some() {
            return Err(ReadError::UnknownValue("finding index"));
        }
    }
    Ok(())
}

fn read_asset(component: &Value, properties: &[(&str, &str)]) -> Result<CryptoAsset, ReadError> {
    let algorithm = text_at(component, "/name", "name")?;
    let material = component
        .pointer("/cryptoProperties/relatedCryptoMaterialProperties/type")
        .and_then(Value::as_str)
        .and_then(MaterialType::parse);
    let kind = read_kind(component, material)?;
    let primitive = match component.pointer("/cryptoProperties/algorithmProperties/primitive") {
        Some(value) if kind == AssetKind::Algorithm => value
            .as_str()
            .and_then(Primitive::parse)
            .ok_or(ReadError::UnknownValue("primitive"))?,
        _ => Primitive::Unknown,
    };
    let key_size = properties
        .iter()
        .find(|(name, _)| *name == names::KEY_SIZE)
        .map(|(_, value)| value.parse().map_err(|_| ReadError::BadNumber("key-size")))
        .transpose()?;
    let locations = read_locations(component)?;
    let mut asset = CryptoAsset::new(kind, algorithm, primitive, key_size, locations)?;
    if let Some(value) = component.pointer("/cryptoProperties/algorithmProperties/mode") {
        let mode = value
            .as_str()
            .and_then(Mode::parse)
            .ok_or(ReadError::UnknownValue("mode"))?;
        asset = asset.with_mode(Some(mode));
    }
    asset = asset.with_material(material);
    asset.endpoint = read_endpoint(component, properties)?;
    Ok(asset)
}

/// Related material of a type Torvon writes is material; any other is a key.
fn read_kind(component: &Value, material: Option<MaterialType>) -> Result<AssetKind, ReadError> {
    Ok(
        match text_at(component, "/cryptoProperties/assetType", "assetType")? {
            "algorithm" => AssetKind::Algorithm,
            "related-crypto-material" if material.is_some() => AssetKind::Material,
            "related-crypto-material" => AssetKind::Key,
            "certificate" => AssetKind::Certificate,
            "protocol" => AssetKind::Protocol,
            _ => return Err(ReadError::UnknownValue("assetType")),
        },
    )
}

/// The endpoint data of a component that says it came from the network.
fn read_endpoint(
    component: &Value,
    properties: &[(&str, &str)],
) -> Result<Option<EndpointAsset>, ReadError> {
    if !properties
        .iter()
        .any(|(name, _)| *name == names::endpoint::SOURCE)
    {
        return Ok(None);
    }
    let kept = |name: &str| {
        name.starts_with(names::NAMESPACE)
            && !name.starts_with(names::FINDING_PREFIX)
            && name != names::KEY_SIZE
    };
    Ok(Some(EndpointAsset {
        bom_ref: text_at(component, "/bom-ref", "bom-ref")?.to_string(),
        properties: properties
            .iter()
            .filter(|(name, _)| kept(name))
            .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
            .collect(),
    }))
}

fn read_locations(component: &Value) -> Result<Vec<Location>, ReadError> {
    let occurrences = component
        .pointer("/evidence/occurrences")
        .and_then(Value::as_array)
        .ok_or(ReadError::MissingField("occurrences"))?;
    occurrences
        .iter()
        .map(|occurrence| {
            let file = text_at(occurrence, "/location", "location")?;
            let line = match occurrence.get("line") {
                None => None,
                Some(value) => Some(
                    value
                        .as_u64()
                        .and_then(|n| u32::try_from(n).ok())
                        .ok_or(ReadError::BadNumber("line"))?,
                ),
            };
            Ok(Location::new(file, line))
        })
        .collect()
}

fn text_at<'a>(value: &'a Value, pointer: &str, name: &'static str) -> Result<&'a str, ReadError> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .ok_or(ReadError::MissingField(name))
}
