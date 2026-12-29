//! Chains with chosen CA curves for tests: a leaf and its intermediate are sent, and the root
//! is what a test trusts. All are made in memory on each run.
#![allow(clippy::expect_used)] // test support fails loudly when setup fails

use std::sync::Arc;

use rcgen::{
    BasicConstraints, CertificateParams, CustomExtension, DnType, IsCa, Issuer, KeyPair,
    SignatureAlgorithm, PKCS_ECDSA_P256_SHA256 as P256, PKCS_ECDSA_P384_SHA384 as P384,
};
use rustls::crypto::aws_lc_rs;
use rustls::pki_types::PrivatePkcs8KeyDer;
use rustls::sign::CertifiedKey;

/// Which CA of the chain has the P-256 key.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    /// A P-256 leaf and intermediate under a P-384 root.
    A,
    /// A P-384 leaf and intermediate under a P-256 root.
    B,
}

/// `certificatePolicies` naming `2.23.140.1.2.1`, the reserved domain validated policy.
const DOMAIN_VALIDATED: [u8; 12] = [
    0x30, 0x0a, 0x30, 0x08, 0x06, 0x06, 0x67, 0x81, 0x0c, 0x01, 0x02, 0x01,
];

fn ca_params(name: &str) -> CertificateParams {
    let mut params = CertificateParams::new(Vec::new()).expect("params");
    params.distinguished_name.push(DnType::CommonName, name);
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.use_authority_key_identifier_extension = true;
    params
}

fn key(algorithm: &'static SignatureAlgorithm) -> KeyPair {
    KeyPair::generate_for(algorithm).expect("a key")
}

fn leaf_params(public: bool) -> CertificateParams {
    let mut params = CertificateParams::new(vec!["localhost".to_string()]).expect("params");
    params.use_authority_key_identifier_extension = true;
    if public {
        let policies =
            CustomExtension::from_oid_content(&[2, 5, 29, 32], DOMAIN_VALIDATED.to_vec());
        params.custom_extensions = vec![policies];
    }
    params
}

/// What the server presents, and the root in PEM. `public` puts the policy on the leaf;
/// `expired` ends the validity of the leaf in the past.
pub(crate) fn chain(shape: Shape, public: bool, expired: bool) -> (Arc<CertifiedKey>, String) {
    let (root_curve, curve) = match shape {
        Shape::A => (&P384, &P256),
        Shape::B => (&P256, &P384),
    };
    let root_key = key(root_curve);
    let root_params = ca_params("test root");
    let root = root_params.self_signed(&root_key).expect("a root");
    let root_issuer = Issuer::new(root_params, root_key);

    let middle_key = key(curve);
    let middle_params = ca_params("test issuing CA");
    let middle = middle_params
        .signed_by(&middle_key, &root_issuer)
        .expect("an intermediate");
    let issuer = Issuer::new(middle_params, middle_key);

    let leaf_key = key(curve);
    let mut params = leaf_params(public);
    if expired {
        params.not_before = rcgen::date_time_ymd(2020, 1, 1);
        params.not_after = rcgen::date_time_ymd(2020, 2, 1);
    }
    let leaf = params.signed_by(&leaf_key, &issuer).expect("a leaf");
    let private = PrivatePkcs8KeyDer::from(leaf_key.serialize_der()).into();
    let signing = aws_lc_rs::sign::any_supported_type(&private).expect("a signing key");
    let sent = vec![leaf.der().clone(), middle.der().clone()];
    (Arc::new(CertifiedKey::new(sent, signing)), root.pem())
}
