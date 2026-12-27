//! The `cryptoProperties` object of an asset component.

use crate::contract::{AssetKind, CryptoAsset, Finding, Pqc};
use crate::property_names as names;
use serde_json::{json, Value};

pub(super) fn crypto_properties(asset: &CryptoAsset, findings: &[(usize, &Finding)]) -> Value {
    let asset_type = match asset.kind {
        AssetKind::Algorithm => "algorithm",
        AssetKind::Key | AssetKind::Material => "related-crypto-material",
        AssetKind::Certificate => "certificate",
        AssetKind::Protocol => "protocol",
    };
    let mut crypto = json!({"assetType": asset_type});
    if let Some(material) = asset.material_type {
        crypto["relatedCryptoMaterialProperties"] = json!({"type": material.as_str()});
    }
    if asset.kind == AssetKind::Algorithm {
        let mut algorithm = json!({"primitive": asset.primitive.as_str()});
        if let Some(bits) = asset.key_size {
            algorithm["parameterSetIdentifier"] = json!(bits.to_string());
        }
        if let Some(mode) = asset.mode {
            algorithm["mode"] = json!(mode.as_str());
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
