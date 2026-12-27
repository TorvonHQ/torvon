//! The name a finding is listed under.

use torvon_cbom::{Pqc, Primitive};

use crate::display_text::visible;
use crate::model::FindingView;

/// Beginnings of the names of hash functions.
const DIGESTS: [&str; 5] = ["SHA", "MD2", "MD4", "MD5", "RIPEMD"];

/// A signature that names only its digest says so, the curve of a hybrid KEM says that, and a
/// name `unspecified` says its kind.
pub(super) fn of(finding: &FindingView) -> String {
    let name = visible(&finding.algorithm);
    let upper = finding.algorithm.to_ascii_uppercase();
    let digest_only = finding.primitive == Primitive::Signature
        && !upper.contains("WITH")
        && DIGESTS.iter().any(|start| upper.starts_with(start));
    if digest_only {
        format!("signature with {name}")
    } else if finding.pqc == Pqc::Hybrid && finding.rule.starts_with("elliptic-curve-") {
        // The curve alone is not hybrid: it is the classical half of one.
        format!("{name} in a hybrid KEM")
    } else if finding.algorithm == "unspecified" {
        format!("{} (unspecified)", finding.asset.as_str())
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use torvon_cbom::{AssetKind, Context, Pqc, Primitive, Severity};

    use super::of;
    use crate::model::FindingView;

    fn finding(algorithm: &str, primitive: Primitive, asset: AssetKind) -> FindingView {
        FindingView {
            rule: "rule".to_string(),
            asset,
            primitive,
            algorithm: algorithm.to_string(),
            mode: None,
            name_as_written: None,
            key_size: None,
            severity: Severity::High,
            context: Context::Main,
            language: "ts".to_string(),
            file: "a.ts".to_string(),
            line: None,
            recommendation: String::new(),
            pqc: Pqc::NotFlagged,
            family: None,
            track: None,
            status: None,
        }
    }

    #[test]
    fn a_digest_only_signature_and_an_unspecified_name_say_what_they_are() {
        use AssetKind::{Algorithm, Certificate, Key, Protocol};
        for (algorithm, primitive, asset, shown) in [
            (
                "SHA-256",
                Primitive::Signature,
                Algorithm,
                "signature with SHA-256",
            ),
            ("MD5", Primitive::Signature, Algorithm, "signature with MD5"),
            (
                "SHA256withRSA",
                Primitive::Signature,
                Algorithm,
                "SHA256withRSA",
            ),
            ("SHA-256", Primitive::Hash, Algorithm, "SHA-256"),
            ("RS256", Primitive::Signature, Algorithm, "RS256"),
            (
                "unspecified",
                Primitive::Unknown,
                Protocol,
                "protocol (unspecified)",
            ),
            ("unspecified", Primitive::Unknown, Key, "key (unspecified)"),
            (
                "unspecified",
                Primitive::Unknown,
                Certificate,
                "certificate (unspecified)",
            ),
        ] {
            let finding = finding(algorithm, primitive, asset);
            assert_eq!(of(&finding), shown);
        }
    }
}
