//! The certificate components of a target and their findings.

use torvon_cbom::{
    endpoint_properties as names, AssetKind, CbomContent, ContractError, CryptoAsset,
    EndpointAsset, Place, Primitive,
};

use crate::certificate_finding::CertificateFinding;
use crate::certificate_info::CertificateInfo;
use crate::probe_result::{ChainValidation, ProbeResult};
use crate::to_cbom::finding;

/// Adds one component per certificate, leaf first. `reference` is the target's prefix.
pub(crate) fn add_certificates(
    content: &mut CbomContent,
    result: &ProbeResult,
    findings: &[CertificateFinding<'_>],
    reference: &str,
    place: &Place,
) -> Result<(), ContractError> {
    for certificate in &result.chain {
        let asset = CryptoAsset::new(
            AssetKind::Certificate,
            certificate.key_algorithm.clone(),
            Primitive::Unknown,
            certificate.key_bits,
            vec![place.as_location()],
        )?
        .on_endpoint(EndpointAsset {
            bom_ref: format!("{reference}/cert/{}", certificate.position),
            properties: properties(result, certificate),
        });
        let index = content.assets.len();
        content.assets.push(asset);
        let own = findings
            .iter()
            .filter(|f| f.position == certificate.position);
        for found in own {
            let added = finding(index, found.class, place.clone(), found.family);
            content.findings.push(added);
        }
    }
    Ok(())
}

fn properties(result: &ProbeResult, certificate: &CertificateInfo) -> Vec<(String, String)> {
    let target = &result.target;
    let endpoint = target.host_port();
    let position = certificate.position.to_string();
    let address = result.address.map(|a| a.to_string());
    let mut list: Vec<(&str, &str)> =
        vec![(names::SOURCE, "network"), (names::ENDPOINT, &endpoint)];
    list.extend(address.as_deref().map(|a| (names::ADDRESS, a)));
    list.extend([
        (names::SNI, target.effective_sni().unwrap_or("none")),
        (names::CHAIN_POSITION, &position),
        (names::CERT_SUBJECT, &certificate.subject),
        (names::CERT_ISSUER, &certificate.issuer),
        (names::CERT_KEY_ALGORITHM, &certificate.key_algorithm),
        (
            names::CERT_SIGNATURE_ALGORITHM,
            &certificate.signature_algorithm,
        ),
        (names::CERT_NOT_BEFORE, &certificate.not_before),
        (names::CERT_NOT_AFTER, &certificate.not_after),
        (names::CERT_SHA256, &certificate.sha256),
    ]);
    list.extend(certificate.curve.as_deref().map(|c| (names::CERT_CURVE, c)));
    if certificate.position == 0 {
        list.extend(validation(result.validation));
        list.extend(ca_key(result));
    }
    list.into_iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

/// Public trust, the P-256 result and, when a key was found, its evidence.
fn ca_key(result: &ProbeResult) -> Vec<(&'static str, &'static str)> {
    let mut list = vec![
        (names::PUBLIC_TRUST, result.public_trust.as_str()),
        (names::P256_CA, result.p256_ca.result.as_str()),
    ];
    let evidence = result.p256_ca.evidence;
    list.extend(evidence.map(|e| (names::P256_CA_EVIDENCE, e.as_str())));
    list
}

/// The verdict and, when it is not simply valid or not run, why.
fn validation(verdict: ChainValidation) -> Vec<(&'static str, &'static str)> {
    let mut list = vec![(names::VALIDATION, verdict.as_str())];
    list.extend(verdict.reason().map(|r| (names::VALIDATION_REASON, r)));
    list
}
