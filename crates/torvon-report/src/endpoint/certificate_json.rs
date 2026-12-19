//! The certificates of a target in the JSON report.

use serde_json::{json, Value};
use torvon_endpoint::CertificateInfo;

use super::model::EndpointView;

/// The chain, leaf first.
pub(super) fn certificates(view: &EndpointView) -> Vec<Value> {
    view.certificates.iter().map(certificate).collect()
}

fn certificate(info: &CertificateInfo) -> Value {
    json!({
        "position": info.position,
        "subject": info.subject,
        "issuer": info.issuer,
        "keyAlgorithm": info.key_algorithm,
        "keyBits": info.key_bits,
        "curve": info.curve,
        "signatureAlgorithm": info.signature_algorithm,
        "notBefore": info.not_before,
        "notAfter": info.not_after,
        "sha256": info.sha256,
    })
}
