//! The certificate chain of a target and how it validated.

use torvon_endpoint::CertificateInfo;

use super::table;
use crate::endpoint::model::EndpointView;
use crate::endpoint::overview;
use crate::html::escape::shown;

fn row(certificate: &CertificateInfo) -> Vec<String> {
    let valid = format!("{} to {}", certificate.not_before, certificate.not_after);
    vec![
        certificate.position.to_string(),
        shown(&certificate.subject),
        shown(&certificate.issuer),
        shown(&overview::key_words(certificate)),
        shown(&certificate.signature_algorithm),
        shown(&valid),
        format!("<code>{}</code>", shown(&certificate.sha256)),
    ]
}

fn chain_table(view: &EndpointView) -> String {
    let headings = [
        "#",
        "Subject",
        "Issuer",
        "Key",
        "Signature",
        "Valid",
        "SHA-256",
    ];
    let rows: Vec<Vec<String>> = view.certificates.iter().map(row).collect();
    let (result, reason) = view.validation;
    let reason = reason.map_or_else(String::new, |r| format!(" ({r})"));
    let verdict = shown(&format!("{result}{reason}"));
    let ca_key = view
        .ca
        .as_ref()
        .map(overview::ca_key_words)
        .map_or_else(String::new, |words| {
            format!("<p>CA key: {}</p>\n", shown(&words))
        });
    format!(
        "{}<p>Chain validation: {verdict}</p>\n{ca_key}",
        table(&headings, &rows)
    )
}

pub(super) fn certificates(view: &EndpointView) -> String {
    let mut page = "<h3>Certificates</h3>\n".to_string();
    if overview::certificate_unread(view) {
        page.push_str("<p>Not measured (no completed handshake).</p>\n");
    } else if view.certificates.is_empty() {
        page.push_str("<p>No certificate was sent.</p>\n");
    } else {
        page.push_str(&chain_table(view));
    }
    if view.client_auth_requested {
        page.push_str("<p>The server asked for a client certificate.</p>\n");
    }
    page
}
