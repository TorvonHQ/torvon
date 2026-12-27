//! What a named TLS policy permits, and the finding of each class a rule asks for. The name
//! reported is the one in the table, never text from the file.

use torvon_cbom::AssetKind;
use torvon_rules::{MlKem, PolicyClass, TlsPolicy, TlsVersion};

use crate::engine::found::RawFinding;
use crate::engine::language_engine::CompiledRule;

/// What the finding of an unresolved listener value adds, since the file cannot answer it.
pub const MEASURE_NOTE: &str = "To measure what is served, run `torvon scan endpoint`.";

/// Whether `policy` is of `class`.
pub fn permits(policy: &TlsPolicy, class: PolicyClass) -> bool {
    match class {
        PolicyClass::RsaKeyExchange => policy.rsa_key_exchange,
        PolicyClass::ClassicalOnly => policy.mlkem == MlKem::None,
        PolicyClass::LegacyProtocol => {
            matches!(policy.min_version, TlsVersion::V1_0 | TlsVersion::V1_1)
        }
        PolicyClass::HybridMlKem => policy.mlkem == MlKem::Hybrid,
        PolicyClass::PureMlKem => policy.mlkem == MlKem::Pure,
    }
}

/// The finding of a listener rule for `policy` on `line`.
pub fn finding(
    compiled: &CompiledRule,
    policy: &TlsPolicy,
    line: u32,
    note: Option<&str>,
) -> RawFinding {
    let rule = &compiled.rule;
    RawFinding {
        rule: rule.clone(),
        line,
        key_size: None,
        asset: rule.asset,
        material: rule.material,
        name_as_written: None,
        size_is_own: true,
        key_family: None,
        family: compiled.family_resolver.resolve(&policy.name),
        algorithm: policy.name.clone(),
        track: rule.track,
        status: rule.status,
        primitive: (rule.asset == AssetKind::Algorithm)
            .then_some(rule.primitive)
            .flatten(),
        note: note.map(str::to_string),
    }
}
