//! The finding of a P-256 CA key under a publicly trusted leaf.

use torvon_cbom::Family;

use crate::certificate_finding::{About, CertificateFinding};
use crate::p256_ca::P256Result;
use crate::probe_result::ProbeResult;
use crate::public_trust::PublicTrust;
use crate::taxonomy_load::Taxonomy;

/// Rule id of a public leaf whose issuer has a P-256 key.
const P256_ISSUER: &str = "cert-p256-issuer";
/// Rule id of a public leaf with a P-256 key only above its issuer.
const P256_UPPER_CA: &str = "cert-p256-upper-ca";

/// The finding of a P-256 CA key, on the leaf: it is what gets replaced.
pub(crate) fn p256_finding<'a>(
    result: &ProbeResult,
    taxonomy: &'a Taxonomy,
) -> Option<CertificateFinding<'a>> {
    let public = result.public_trust == PublicTrust::Indicated;
    let id = match result.p256_ca.result {
        P256Result::Issuer => P256_ISSUER,
        P256Result::UpperCa => P256_UPPER_CA,
        P256Result::NotFound | P256Result::NotMeasured => return None,
    };
    Some(CertificateFinding {
        class: taxonomy.class(id).filter(|_| public)?,
        position: 0,
        family: Some(Family::EllipticCurve),
        about: About::CaKey,
    })
}
