//! The post-quantum counts as a JSON value.

use serde_json::{json, Map, Value};
use torvon_cbom::Family;

use crate::model::{PqcSummary, PQC_LIMIT};

/// Every family as a key, zero when there is none.
fn by_family(pqc: &PqcSummary) -> Value {
    let map: Map<String, Value> = Family::ALL
        .iter()
        .map(|family| {
            let key = family.as_str().replace('-', "_");
            (key, json!(pqc.of_family(*family)))
        })
        .collect();
    Value::Object(map)
}

pub(super) fn pqc(pqc: &PqcSummary) -> Value {
    json!({
        "limit": PQC_LIMIT,
        "vulnerable": {
            "key_exchange": pqc.key_exchange,
            "signature": pqc.signature,
            "undetermined": pqc.undetermined,
        },
        "vulnerable_by_family": by_family(pqc),
        "post_quantum": pqc.post_quantum,
        "hybrid": pqc.hybrid,
        "not_flagged": pqc.not_flagged,
        "libraries_not_classified": pqc.libraries_not_classified,
    })
}
