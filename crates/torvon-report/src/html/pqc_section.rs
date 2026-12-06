//! The first section: what the scan says about the post-quantum migration.

use torvon_cbom::Family;

use super::pqc_mark::family_label;
use super::thousands::thousands;
use crate::model::{PqcSummary, Report, PQC_LIMIT};

fn fact(name: &str, count: u32) -> String {
    format!(
        "<div><small>{name}</small><b>{}</b></div>\n",
        thousands(u64::from(count))
    )
}

fn uses(pqc: &PqcSummary) -> String {
    [
        ("Quantum-vulnerable", pqc.vulnerable()),
        ("Vulnerable: key exchange or encryption", pqc.key_exchange),
        ("Vulnerable: signature", pqc.signature),
        ("Vulnerable: use not determined", pqc.undetermined),
        ("Post-quantum in use", pqc.post_quantum),
        ("Hybrid in use", pqc.hybrid),
        ("Other findings", pqc.not_flagged),
    ]
    .iter()
    .map(|(name, count)| fact(name, *count))
    .collect()
}

fn families(pqc: &PqcSummary) -> String {
    Family::ALL
        .iter()
        .map(|family| fact(family_label(*family), pqc.of_family(*family)))
        .collect()
}

fn limits(pqc: &PqcSummary) -> String {
    let mut text = format!("<p>{PQC_LIMIT}</p>\n");
    if !pqc.no_post_quantum_detection.is_empty() {
        text.push_str(&format!(
            "<p>Torvon has no rule that detects post-quantum use in: {}. \
             A zero there says nothing about these languages.</p>\n",
            pqc.no_post_quantum_detection.join(", ")
        ));
    }
    if pqc.libraries_not_classified > 0 {
        text.push_str(&format!(
            "<p>Declared libraries, not classified for post-quantum risk: {}.</p>\n",
            thousands(u64::from(pqc.libraries_not_classified))
        ));
    }
    text
}

pub(super) fn pqc(report: &Report) -> String {
    format!(
        "<section id=\"section-0\" aria-label=\"Post-quantum\">\n<h2>Post-quantum</h2>\n\
         <div class=\"big\">\n{uses}</div>\n<h3>Quantum-vulnerable by family</h3>\n\
         <div class=\"big\">\n{families}</div>\n{limits}</section>\n",
        uses = uses(&report.pqc),
        families = families(&report.pqc),
        limits = limits(&report.pqc),
    )
}
