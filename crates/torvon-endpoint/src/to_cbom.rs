//! Probe results as CBOM content: per target, the TLS component, its certificates and findings.

use torvon_cbom::{
    endpoint_properties as names, AssetKind, CbomContent, Context, ContractError, CryptoAsset,
    EndpointAsset, EndpointRef, Family, Finding, Place, Pqc, Primitive,
};

use crate::finding_text::recommendation;
use crate::groups_load::GroupTable;
use crate::probe_result::{Acceptance, GroupAnswer, ProbeResult};
use crate::target::{SniChoice, Target};
use crate::target_findings::findings_of;
use crate::taxonomy::{CLASSICAL_ONLY, MLKEM_NOT_NEGOTIATED, RSA_KEY_TRANSPORT};
use crate::taxonomy_load::{Taxonomy, TaxonomyClass};
use crate::terminator::Terminator;
use crate::to_cbom_cert::add_certificates;

/// The content of one scan. The same results give the same content.
pub fn to_cbom(
    results: &[ProbeResult],
    table: &GroupTable,
    taxonomy: &Taxonomy,
) -> Result<CbomContent, ContractError> {
    let mut content = CbomContent::default();
    for result in results {
        let endpoint =
            EndpointRef::new(result.target.host_port()).ok_or(ContractError::NoLocation)?;
        let place = Place::Endpoint(endpoint);
        let asset = CryptoAsset::new(
            AssetKind::Protocol,
            "TLS",
            Primitive::Unknown,
            None,
            vec![place.as_location()],
        )?
        .on_endpoint(EndpointAsset {
            bom_ref: format!("{}/kx", reference(&result.target)),
            properties: [properties(result), terminator_properties(result)].concat(),
        });
        let index = content.assets.len();
        content.assets.push(asset);
        let found = findings_of(result, table, taxonomy);
        for class in found.key_exchange {
            let family = match class.id.as_str() {
                CLASSICAL_ONLY | MLKEM_NOT_NEGOTIATED => Some(Family::EllipticCurve),
                RSA_KEY_TRANSPORT => Some(Family::Rsa),
                _ => None,
            };
            content
                .findings
                .push(finding(index, class, place.clone(), family));
        }
        let prefix = reference(&result.target);
        add_certificates(&mut content, result, &found.certificate, &prefix, &place)?;
    }
    content.check()?;
    Ok(content)
}

/// `endpoint:<host>:<port>`, with the server name when one was given for the target.
fn reference(target: &Target) -> String {
    let base = format!("endpoint:{}", target.host_port());
    match target.sni() {
        SniChoice::Name(name) => format!("{base}:{name}"),
        SniChoice::FromHost | SniChoice::None => base,
    }
}

/// The finding of `class` on `asset`; a `family` marks it as vulnerable to a quantum computer.
pub(crate) fn finding(
    asset: usize,
    class: &TaxonomyClass,
    place: Place,
    family: Option<Family>,
) -> Finding {
    Finding {
        name_as_written: None,
        asset,
        rule_id: class.id.clone(),
        track: None,
        severity: class.severity,
        status: None,
        language: "tls".to_string(),
        place,
        recommendation: recommendation(class),
        context: Context::Main,
        pqc: if family.is_some() {
            Pqc::Vulnerable
        } else {
            Pqc::NotFlagged
        },
        family,
    }
}

fn properties(result: &ProbeResult) -> Vec<(String, String)> {
    let target = &result.target;
    let mut list = Vec::new();
    let mut add = |name: String, value: &str| list.push((name, value.to_string()));
    add(names::SOURCE.into(), "network");
    add(names::ENDPOINT.into(), &target.host_port());
    if let Some(address) = result.address {
        add(names::ADDRESS.into(), &address.to_string());
    }
    add(names::SNI.into(), target.effective_sni().unwrap_or("none"));
    add(names::STATUS.into(), result.status.as_str());
    add(names::STATUS_REASON.into(), result.reason);
    for (group, answer) in &result.groups {
        add(
            format!("{}{group}", names::GROUP_PREFIX),
            &answer_text(*answer),
        );
    }
    if result.status.is_measured() {
        let negotiated = result.default_negotiated.as_deref().unwrap_or("none");
        add(names::NEGOTIATED_GROUP.into(), negotiated);
    }
    for (version, acceptance) in &result.versions {
        let number = version.trim_start_matches("TLS ");
        let name = format!("{}{number}", names::VERSION_PREFIX);
        add(name, acceptance_text(*acceptance));
    }
    if result.status.is_measured() {
        let rsa = acceptance_text(result.rsa_key_transport);
        add(names::RSA_KEY_TRANSPORT.into(), rsa);
    }
    if result.client_auth_requested {
        add(names::CLIENT_AUTH_REQUESTED.into(), "true");
    }
    for (index, address) in result.other_addresses.iter().enumerate() {
        let name = format!("{}{index}", names::OTHER_ADDRESS_PREFIX);
        add(name, &address.to_string());
    }
    for (index, check) in result.not_measured.iter().enumerate() {
        add(format!("{}{index}", names::NOT_MEASURED_PREFIX), check);
    }
    list
}

/// What terminated the connection, for a measured target.
fn terminator_properties(result: &ProbeResult) -> Vec<(String, String)> {
    if !result.status.is_measured() {
        return Vec::new();
    }
    let pair = |name: &str, value: &str| (name.to_string(), value.to_string());
    let Terminator::Recognized {
        provider,
        kind,
        evidence,
    } = &result.terminator
    else {
        return vec![pair(names::TERMINATOR, "unknown")];
    };
    let mut list = vec![
        pair(names::TERMINATOR, provider),
        pair(names::TERMINATOR_KIND, kind.as_str()),
    ];
    for (index, rule) in evidence.iter().enumerate() {
        let name = format!("{}{index}", names::TERMINATOR_EVIDENCE_PREFIX);
        list.push(pair(&name, rule));
    }
    if result.terminator.hides_origin() {
        list.push(pair(names::ORIGIN_NOT_MEASURED, "true"));
    }
    list
}

/// `accepted`, `not-accepted:<behaviour>` or `not-measured`.
pub fn answer_text(answer: GroupAnswer) -> String {
    match answer {
        GroupAnswer::Accepted => "accepted".to_string(),
        GroupAnswer::NotAccepted(behaviour) => format!("not-accepted:{}", behaviour.as_str()),
        GroupAnswer::NotMeasured(_) => "not-measured".to_string(),
    }
}

/// `accepted`, `not-accepted` or `not-measured`.
pub fn acceptance_text(acceptance: Acceptance) -> &'static str {
    match acceptance {
        Acceptance::Accepted => "accepted",
        Acceptance::NotAccepted => "not-accepted",
        Acceptance::NotMeasured(_) => "not-measured",
    }
}
