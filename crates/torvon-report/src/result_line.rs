//! The parts of the closing line that both text reports share.

use torvon_cbom::Severity;

/// `1 high, 2 medium`, or `no findings`.
pub(crate) fn counts(of: impl Fn(Severity) -> usize) -> String {
    let counts: Vec<String> = Severity::ALL
        .iter()
        .copied()
        .filter_map(|severity| {
            let count = of(severity);
            (count > 0).then(|| format!("{count} {}", severity.as_str()))
        })
        .collect();
    if counts.is_empty() {
        "no findings".to_string()
    } else {
        counts.join(", ")
    }
}

/// `exit 1 (--fail-on high) · failed by --strict`.
pub(crate) fn exit_note(code: u8, fail_on: &str, strict_failed: bool) -> String {
    let strict = if strict_failed {
        " · failed by --strict"
    } else {
        ""
    };
    format!("exit {code} (--fail-on {fail_on}){strict}")
}
