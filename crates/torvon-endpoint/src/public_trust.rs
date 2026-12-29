//! Whether the leaf says it is publicly trusted (FR-002), from its certificate policies. The
//! leaf alone decides: a private CA that copies an identifier is taken as public.

use x509_parser::prelude::{FromDer, ParsedExtension, X509Certificate};

use crate::probe::CertificateBytes;

/// The CA/Browser Forum reserved policy identifiers of TLS certificates.
const RESERVED_TLS_POLICIES: [&str; 4] = [
    "2.23.140.1.2.1", // domain validated
    "2.23.140.1.2.2", // organization validated
    "2.23.140.1.2.3", // individual validated
    "2.23.140.1.1",   // extended validation
];

/// What the policies of the leaf indicate.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PublicTrust {
    /// The leaf names a reserved TLS policy.
    Indicated,
    /// It names none, or could not be read.
    #[default]
    NotIndicated,
}

impl PublicTrust {
    /// The fixed word written in outputs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Indicated => "indicated",
            Self::NotIndicated => "not-indicated",
        }
    }
}

/// Reads the policies of the first certificate of `chain`.
pub fn public_trust(chain: &[CertificateBytes]) -> PublicTrust {
    let leaf = chain.first().map(CertificateBytes::as_slice);
    let Some(Ok((_, certificate))) = leaf.map(X509Certificate::from_der) else {
        return PublicTrust::NotIndicated;
    };
    let reserved = certificate.iter_extensions().any(|extension| {
        let ParsedExtension::CertificatePolicies(policies) = extension.parsed_extension() else {
            return false;
        };
        policies
            .iter()
            .any(|policy| RESERVED_TLS_POLICIES.contains(&policy.policy_id.to_id_string().as_str()))
    });
    if reserved {
        PublicTrust::Indicated
    } else {
        PublicTrust::NotIndicated
    }
}
