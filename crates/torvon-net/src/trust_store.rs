//! The trust anchors a chain is checked against, and the verdict (FR-013). The verdict is only
//! recorded: the handshake that fetched the chain has already finished.

use std::sync::Arc;

use rustls::client::danger::ServerCertVerifier;
use rustls::client::WebPkiServerVerifier;
use rustls::crypto::aws_lc_rs;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, Error, RootCertStore};
use torvon_endpoint::{ChainValidation, TrustSource, ValidationFailure};

/// The sentence for a signature the provider cannot check.
const UNSUPPORTED_ALGORITHM: &str = "unsupported-signature-algorithm";
/// The sentence for a store that holds no anchor.
const NO_ANCHORS: &str = "no-trust-anchors";

/// A set of trust anchors, ready to check chains.
#[derive(Debug)]
pub struct TrustAnchors {
    source: TrustSource,
    verifier: Option<Arc<WebPkiServerVerifier>>,
}

impl TrustAnchors {
    /// Where the anchors come from.
    pub fn source(&self) -> TrustSource {
        self.source
    }

    /// The operating system's trust store, which `SSL_CERT_FILE` and `SSL_CERT_DIR` replace. Entries that cannot be read are left out.
    pub fn system() -> Self {
        let mut roots = RootCertStore::empty();
        roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
        Self::of(TrustSource::System, roots)
    }

    /// The certificates of a PEM text; `None` when it holds none or one cannot be used.
    pub fn from_pem(pem: &[u8]) -> Option<Self> {
        let mut roots = RootCertStore::empty();
        for certificate in CertificateDer::pem_slice_iter(pem) {
            roots.add(certificate.ok()?).ok()?;
        }
        (!roots.is_empty()).then(|| Self::of(TrustSource::File, roots))
    }

    fn of(source: TrustSource, roots: RootCertStore) -> Self {
        let provider = Arc::new(aws_lc_rs::default_provider());
        let verifier = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider)
            .build()
            .ok();
        Self { source, verifier }
    }

    /// The verdict on `chain`, leaf first, for the server called `name`.
    pub(crate) fn validate(
        &self,
        chain: &[CertificateDer<'_>],
        name: &ServerName<'_>,
    ) -> ChainValidation {
        let Some(verifier) = &self.verifier else {
            return ChainValidation::NotVerifiable(NO_ANCHORS);
        };
        let Some((leaf, intermediates)) = chain.split_first() else {
            return ChainValidation::NotRun;
        };
        match verifier.verify_server_cert(leaf, intermediates, name, &[], UnixTime::now()) {
            Ok(_) => ChainValidation::Valid,
            Err(error) => verdict_of(&error),
        }
    }
}

fn verdict_of(error: &Error) -> ChainValidation {
    let Error::InvalidCertificate(reason) = error else {
        return ChainValidation::Invalid(ValidationFailure::Other);
    };
    let failure = match reason {
        CertificateError::Expired
        | CertificateError::ExpiredContext { .. }
        | CertificateError::NotValidYet
        | CertificateError::NotValidYetContext { .. } => ValidationFailure::Expired,
        CertificateError::UnknownIssuer => ValidationFailure::UntrustedIssuer,
        CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. } => {
            ValidationFailure::NameMismatch
        }
        CertificateError::BadSignature => ValidationFailure::BadSignature,
        CertificateError::UnsupportedSignatureAlgorithmContext { .. }
        | CertificateError::UnsupportedSignatureAlgorithmForPublicKeyContext { .. } => {
            return ChainValidation::NotVerifiable(UNSUPPORTED_ALGORITHM)
        }
        _ => ValidationFailure::Other,
    };
    ChainValidation::Invalid(failure)
}
