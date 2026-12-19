//! What the pinned TLS provider can do, kept as a test so an upgrade that loses a capability fails
//! here and not in a scan. Answers the build-gate questions of research R1, R2 and R3.

use std::sync::Arc;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::aws_lc_rs::{self, kx_group};
use rustls::crypto::{CryptoProvider, SupportedKxGroup};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, Error, SignatureScheme};

/// The five ML-KEM groups of the spec, each by the name the probe table uses.
fn mlkem_groups() -> Vec<(&'static str, &'static dyn SupportedKxGroup)> {
    vec![
        ("X25519MLKEM768", kx_group::X25519MLKEM768),
        ("SecP256r1MLKEM768", kx_group::SECP256R1MLKEM768),
        ("SecP384r1MLKEM1024", kx_group::SECP384R1MLKEM1024),
        ("MLKEM768", kx_group::MLKEM768),
        ("MLKEM1024", kx_group::MLKEM1024),
    ]
}

fn provider_offering_only(group: &'static dyn SupportedKxGroup) -> CryptoProvider {
    CryptoProvider {
        kx_groups: vec![group],
        ..aws_lc_rs::default_provider()
    }
}

#[test]
fn each_mlkem_group_can_be_offered_alone_in_tls_13() {
    for (name, group) in mlkem_groups() {
        let config = ClientConfig::builder_with_provider(Arc::new(provider_offering_only(group)))
            .with_protocol_versions(&[&rustls::version::TLS13]);
        assert!(config.is_ok(), "{name} cannot be offered alone: {config:?}");
    }
}

#[test]
fn the_classical_groups_can_be_offered_alone() {
    for group in [kx_group::X25519, kx_group::SECP256R1, kx_group::SECP384R1] {
        let config = ClientConfig::builder_with_provider(Arc::new(provider_offering_only(group)))
            .with_safe_default_protocol_versions();
        assert!(config.is_ok(), "{:?} cannot be offered alone", group.name());
    }
}

#[test]
fn the_provider_can_verify_ml_dsa_signatures() {
    let schemes = aws_lc_rs::default_provider()
        .signature_verification_algorithms
        .supported_schemes();
    for scheme in [
        SignatureScheme::ML_DSA_44,
        SignatureScheme::ML_DSA_65,
        SignatureScheme::ML_DSA_87,
    ] {
        assert!(schemes.contains(&scheme), "{scheme:?} is not supported");
    }
}

/// A verifier that records nothing and accepts everything: enough to show that a custom verifier
/// can decide the verdict itself and list the schemes it wants offered.
#[derive(Debug)]
struct AcceptingVerifier;

impl ServerCertVerifier for AcceptingVerifier {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        aws_lc_rs::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[test]
fn a_custom_verifier_can_list_ml_dsa_among_the_offered_schemes() {
    let verifier = AcceptingVerifier;
    let offered = verifier.supported_verify_schemes();
    assert!(offered.contains(&SignatureScheme::ML_DSA_44));
    let config = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .map(|builder| {
            builder
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(AcceptingVerifier))
                .with_no_client_auth()
        });
    assert!(config.is_ok());
}
