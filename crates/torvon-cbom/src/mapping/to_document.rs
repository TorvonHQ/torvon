//! Contract to `CycloneDX` 1.6 JSON.

use super::library_component::library_components;
use super::ordering::normalize;
use super::property_list::property;
use crate::build_stamp::BuildStamp;
use crate::contract::{
    AssetKind, CbomContent, ContractError, Coverage, CryptoAsset, Finding, Place, Pqc,
    CONTRACT_VERSION,
};
use crate::property_names::{self as names, field, incomplete_field};
use crate::CYCLONEDX_SPEC_VERSION;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fmt::Write;

/// Serializes `content` as a `CycloneDX` 1.6 CBOM: compact JSON and one final newline.
///
/// The same content and stamp always give the same bytes, whatever the input order.
pub fn to_cbom_json(content: &CbomContent, stamp: &BuildStamp) -> Result<String, ContractError> {
    content.check()?;
    let content = normalize(content);
    let mut all = components(&content);
    all.extend(library_components(
        &content.libraries,
        content.findings.len(),
    ));
    let components = Value::Array(all);
    let metadata_properties = Value::Array(metadata_properties(content.coverage.as_ref()));
    let serial = stamp.serial(&format!("{components}{metadata_properties}"));
    let document = json!({
        "bomFormat": "CycloneDX",
        "specVersion": CYCLONEDX_SPEC_VERSION,
        "serialNumber": serial,
        "version": 1,
        "metadata": {
            "timestamp": stamp.timestamp(),
            "tools": {"components": [tool_component(stamp)]},
            "properties": metadata_properties,
        },
        "components": components,
    });
    Ok(format!("{document}\n"))
}

/// The contract version, then the coverage when the scan reports one.
fn metadata_properties(coverage: Option<&Coverage>) -> Vec<Value> {
    let mut properties = vec![property(
        names::CONTRACT_VERSION_PROPERTY,
        &CONTRACT_VERSION.to_string(),
    )];
    let Some(coverage) = coverage else {
        return properties;
    };
    properties.push(property(
        names::FILES_ANALYZED,
        &coverage.files_analyzed.to_string(),
    ));
    properties.push(property(
        names::FILES_WITH_PARSE_ERRORS,
        &coverage.files_with_parse_errors.to_string(),
    ));
    for (index, entry) in coverage.incomplete.iter().enumerate() {
        let name = |f: &str| names::incomplete_property(index, f);
        properties.push(property(&name(incomplete_field::FILE), &entry.file));
        properties.push(property(
            &name(incomplete_field::REASON),
            entry.reason.as_str(),
        ));
    }
    if coverage.incomplete_more > 0 {
        properties.push(property(
            names::INCOMPLETE_MORE,
            &coverage.incomplete_more.to_string(),
        ));
    }
    properties.extend(marker_properties(coverage));
    properties
}

/// What the scan searched and what it never examines.
fn marker_properties(coverage: &Coverage) -> Vec<Value> {
    let mut properties = Vec::new();
    if !coverage.searched_languages.is_empty() {
        properties.push(property(
            names::SEARCHED_LANGUAGES,
            &coverage.searched_languages.join(","),
        ));
    }
    for (index, line) in coverage.not_measured.iter().enumerate() {
        let name = format!("{}{index}", names::NOT_MEASURED_PREFIX);
        properties.push(property(&name, line));
    }
    properties
}

fn tool_component(stamp: &BuildStamp) -> Value {
    json!({
        "type": "application",
        "name": "torvon",
        "version": stamp.tool_version(),
        "properties": [property(names::CYCLONEDX_VERSION, CYCLONEDX_SPEC_VERSION)],
    })
}

fn components(content: &CbomContent) -> Vec<Value> {
    content
        .assets
        .iter()
        .enumerate()
        .map(|(index, asset)| {
            let findings: Vec<(usize, &Finding)> = content
                .findings
                .iter()
                .enumerate()
                .filter(|(_, finding)| finding.asset == index)
                .collect();
            component(asset, &findings)
        })
        .collect()
}

fn component(asset: &CryptoAsset, findings: &[(usize, &Finding)]) -> Value {
    let mut component = json!({
        "type": "cryptographic-asset",
        "bom-ref": asset.endpoint.as_ref().map_or_else(|| bom_ref(asset), |e| e.bom_ref.clone()),
        "name": asset.algorithm,
        "cryptoProperties": crypto_properties(asset, findings),
        "evidence": {"occurrences": occurrences(asset)},
    });
    let properties = asset_properties(asset, findings);
    if !properties.is_empty() {
        component["properties"] = Value::Array(properties);
    }
    component
}

fn crypto_properties(asset: &CryptoAsset, findings: &[(usize, &Finding)]) -> Value {
    let asset_type = match asset.kind {
        AssetKind::Algorithm => "algorithm",
        AssetKind::Key => "related-crypto-material",
        AssetKind::Certificate => "certificate",
        AssetKind::Protocol => "protocol",
    };
    let mut crypto = json!({"assetType": asset_type});
    if asset.kind == AssetKind::Algorithm {
        let mut algorithm = json!({"primitive": asset.primitive.as_str()});
        if let Some(bits) = asset.key_size {
            algorithm["parameterSetIdentifier"] = json!(bits.to_string());
        }
        // One vulnerable finding is enough: level 0 meets no NIST category.
        if findings.iter().any(|(_, f)| f.pqc == Pqc::Vulnerable) {
            algorithm["nistQuantumSecurityLevel"] = json!(0);
        }
        crypto["algorithmProperties"] = algorithm;
    }
    if asset.kind == AssetKind::Protocol && asset.endpoint.is_some() {
        crypto["protocolProperties"] = json!({"type": "tls"});
    }
    if let (AssetKind::Certificate, Some(endpoint)) = (asset.kind, &asset.endpoint) {
        crypto["certificateProperties"] = certificate_properties(&endpoint.properties);
    }
    crypto
}

/// The `CycloneDX` certificate fields, taken from the `torvon:cert:` properties so that a
/// document reads back and writes the same.
fn certificate_properties(properties: &[(String, String)]) -> Value {
    let mut certificate = json!({"certificateFormat": "X.509"});
    for (field, name) in [
        ("subjectName", names::endpoint::CERT_SUBJECT),
        ("issuerName", names::endpoint::CERT_ISSUER),
        ("notValidBefore", names::endpoint::CERT_NOT_BEFORE),
        ("notValidAfter", names::endpoint::CERT_NOT_AFTER),
    ] {
        // A date that could not be read is left out: the schema asks for a date-time.
        let found = properties
            .iter()
            .find(|(n, v)| n == name && v != "unreadable");
        if let Some((_, value)) = found {
            certificate[field] = json!(value);
        }
    }
    certificate
}

fn occurrences(asset: &CryptoAsset) -> Vec<Value> {
    asset
        .locations
        .iter()
        .map(|place| match place.line {
            Some(line) => json!({"location": place.file, "line": line}),
            None => json!({"location": place.file}),
        })
        .collect()
}

fn asset_properties(asset: &CryptoAsset, findings: &[(usize, &Finding)]) -> Vec<Value> {
    let mut properties: Vec<Value> = asset
        .endpoint
        .iter()
        .flat_map(|endpoint| &endpoint.properties)
        .map(|(name, value)| property(name, value))
        .collect();
    if let Some(bits) = asset.key_size {
        properties.push(property(names::KEY_SIZE, &bits.to_string()));
    }
    for (index, finding) in findings {
        properties.extend(finding_properties(*index, finding));
    }
    properties
}

fn finding_properties(index: usize, finding: &Finding) -> Vec<Value> {
    let name = |f: &str| names::finding_property(index, f);
    let mut properties = vec![property(&name(field::RULE_ID), &finding.rule_id)];
    if let Some(track) = finding.track {
        properties.push(property(&name(field::TRACK), track.as_str()));
    }
    properties.push(property(&name(field::SEVERITY), finding.severity.as_str()));
    if let Some(status) = finding.status {
        properties.push(property(&name(field::STATUS), status.as_str()));
    }
    properties.push(property(&name(field::LANGUAGE), &finding.language));
    properties.extend(place_properties(index, &finding.place));
    if !finding.recommendation.is_empty() {
        properties.push(property(
            &name(field::RECOMMENDATION),
            &finding.recommendation,
        ));
    }
    properties.push(property(&name(field::CONTEXT), finding.context.as_str()));
    properties.push(property(&name(field::PQC), finding.pqc.as_str()));
    if let Some(family) = finding.family {
        properties.push(property(&name(field::FAMILY), family.as_str()));
    }
    properties
}

/// The properties that say where a finding is: file and line, or the endpoint.
fn place_properties(index: usize, place: &Place) -> Vec<Value> {
    let name = |f: &str| names::finding_property(index, f);
    match place {
        Place::File(location) => {
            let mut properties = vec![property(&name(field::FILE), &location.file)];
            if let Some(line) = location.line {
                properties.push(property(&name(field::LINE), &line.to_string()));
            }
            properties
        }
        Place::Endpoint(endpoint) => vec![property(&name(field::ENDPOINT), endpoint.as_str())],
    }
}

/// A reference that is stable across runs: a hash of what makes the asset the same asset.
fn bom_ref(asset: &CryptoAsset) -> String {
    let identity = format!(
        "{}|{}|{}|{:?}",
        asset.kind.as_str(),
        asset.algorithm,
        asset.primitive.as_str(),
        asset.key_size
    );
    let digest = Sha256::digest(identity.as_bytes());
    let hex = digest.iter().take(8).fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    });
    format!("torvon-asset-{hex}")
}
