//! What is kept of a certificate: metadata and a hash, never its bytes or its key (FR-014).

use std::fmt::Write;

use sha2::{Digest, Sha256};
use x509_parser::der_parser::asn1_rs::Tag;
use x509_parser::prelude::{ASN1Time, FromDer, GeneralName, X509Certificate, X509Name};
use x509_parser::public_key::PublicKey;

use crate::oid_table;
use crate::sanitise::sanitise;

/// The word for a field of bytes that could not be read as a certificate.
const UNREADABLE: &str = "unreadable";

/// The metadata of one certificate of a chain. Text from the server is sanitised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificateInfo {
    /// Position in the chain; `0` is the leaf.
    pub position: usize,
    /// The subject name.
    pub subject: String,
    /// The issuer name.
    pub issuer: String,
    /// The organization and common name of the issuer, for people to read.
    pub issuer_name: String,
    /// The key algorithm, or `unknown:<oid>`.
    pub key_algorithm: String,
    /// The size of an RSA key in bits.
    pub key_bits: Option<u32>,
    /// The curve of an ECDSA key.
    pub curve: Option<String>,
    /// The DNS names of the certificate. Read as evidence of the terminator; not written out.
    pub dns_names: Vec<String>,
    /// The algorithm the certificate is signed with.
    pub signature_algorithm: String,
    /// Start of validity, UTC.
    pub not_before: String,
    /// End of validity, UTC.
    pub not_after: String,
    /// SHA-256 of the certificate, in hexadecimal.
    pub sha256: String,
}

/// Reads the certificate at `position`. Bytes that are not one are still listed, as unreadable.
pub fn certificate_info(position: usize, der: &[u8]) -> CertificateInfo {
    let sha256 = fingerprint(der);
    let Ok((_, certificate)) = X509Certificate::from_der(der) else {
        return unreadable(position, sha256);
    };
    let key = certificate.public_key();
    let key_algorithm = oid_table::key_algorithm(&key.algorithm.algorithm.to_id_string());
    let key_bits = match key.parsed() {
        Ok(PublicKey::RSA(rsa)) => u32::try_from(rsa.key_size()).ok().filter(|bits| *bits > 0),
        _ => None,
    };
    // A curve that is spelled out has a sequence here, not an identifier.
    let named = key
        .algorithm
        .parameters
        .as_ref()
        .filter(|p| p.tag() == Tag::Oid);
    let curve = (key_algorithm == "ecdsa")
        .then(|| named?.as_oid().ok())
        .flatten()
        .map(|oid| oid_table::curve(&oid.to_id_string()));
    let signature = certificate.signature_algorithm.algorithm.to_id_string();
    CertificateInfo {
        position,
        subject: sanitise(&certificate.subject().to_string()),
        issuer: sanitise(&certificate.issuer().to_string()),
        issuer_name: issuer_name(certificate.issuer()),
        key_algorithm,
        key_bits,
        curve,
        dns_names: dns_names(&certificate),
        signature_algorithm: oid_table::signature_algorithm(&signature),
        not_before: utc(certificate.validity().not_before),
        not_after: utc(certificate.validity().not_after),
        sha256,
    }
}

/// The organization and common name, either alone, or the whole name without both.
fn issuer_name(issuer: &X509Name<'_>) -> String {
    let organization = issuer.iter_organization().next();
    let common_name = issuer.iter_common_name().next();
    let parts: Vec<&str> = organization
        .into_iter()
        .chain(common_name)
        .filter_map(|attribute| attribute.as_str().ok())
        .collect();
    if parts.is_empty() {
        return sanitise(&issuer.to_string());
    }
    sanitise(&parts.join(" "))
}

fn dns_names(certificate: &X509Certificate<'_>) -> Vec<String> {
    let Ok(Some(extension)) = certificate.subject_alternative_name() else {
        return Vec::new();
    };
    extension
        .value
        .general_names
        .iter()
        .filter_map(|name| match name {
            GeneralName::DNSName(dns) => Some(sanitise(dns)),
            _ => None,
        })
        .collect()
}

fn unreadable(position: usize, sha256: String) -> CertificateInfo {
    let word = || UNREADABLE.to_string();
    CertificateInfo {
        position,
        subject: word(),
        issuer: word(),
        issuer_name: word(),
        key_algorithm: word(),
        key_bits: None,
        curve: None,
        dns_names: Vec::new(),
        signature_algorithm: word(),
        not_before: word(),
        not_after: word(),
        sha256,
    }
}

fn fingerprint(der: &[u8]) -> String {
    Sha256::digest(der)
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// `YYYY-MM-DDTHH:MM:SSZ`.
fn utc(time: ASN1Time) -> String {
    let at = time.to_datetime();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        at.year(),
        u8::from(at.month()),
        at.day(),
        at.hour(),
        at.minute(),
        at.second()
    )
}
