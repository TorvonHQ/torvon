//! The certificate lines of a target in the text report.

use torvon_endpoint::CertificateInfo;

use super::model::EndpointView;

/// The chain, how it validated and the finding about the leaf key. Nothing without a chain.
pub(super) fn certificate_lines(target: &EndpointView) -> Vec<String> {
    let mut lines: Vec<String> = target.certificates.iter().flat_map(one).collect();
    if lines.is_empty() {
        return lines;
    }
    let (result, reason) = target.validation;
    let reason = reason.map_or_else(String::new, |r| format!(" ({r})"));
    lines.push(format!("  chain validation: {result}{reason}"));
    if let Some(finding) = &target.certificate_finding {
        lines.push(format!("  also: {} ({})", finding.class, finding.severity));
        lines.push(format!("  fix: {}", finding.fix));
    }
    lines
}

fn one(certificate: &CertificateInfo) -> [String; 4] {
    let size = certificate.key_bits.map(|bits| bits.to_string());
    let detail = size
        .or_else(|| certificate.curve.clone())
        .map_or_else(String::new, |d| format!(" {d}"));
    [
        format!(
            "  certificate {}: {}{detail} key, signed with {}, valid {} to {}",
            certificate.position,
            certificate.key_algorithm,
            certificate.signature_algorithm,
            certificate.not_before,
            certificate.not_after
        ),
        format!("    subject: {}", certificate.subject),
        format!("    issuer: {}", certificate.issuer),
        format!("    sha256: {}", certificate.sha256),
    ]
}
