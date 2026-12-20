//! The order of the targets.

use torvon_cbom::Severity;

use crate::endpoint::model::EndpointView;

/// Whether the target was measured.
pub fn is_measured(view: &EndpointView) -> bool {
    view.measured
}

/// The severity of the most severe finding.
pub fn worst(view: &EndpointView) -> Option<Severity> {
    view.findings.first().map(|finding| finding.severity)
}

/// The targets from worst to best and then by target: measured ones without findings after
/// those with, failed ones last.
pub fn ordered(views: &[EndpointView]) -> Vec<&EndpointView> {
    let mut ordered: Vec<&EndpointView> = views.iter().collect();
    ordered.sort_by_key(|view| {
        let rank = match (is_measured(view), worst(view)) {
            (true, Some(_)) => 0,
            (true, None) => 1,
            (false, _) => 2,
        };
        (rank, worst(view), &view.endpoint, &view.sni)
    });
    ordered
}
