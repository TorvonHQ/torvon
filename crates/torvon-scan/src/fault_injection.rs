//! Test-only: forces an internal failure so the panic hook can be tested end to end.
//!
//! Compiled only with the `fault-injection` feature, which release builds never enable.

/// Forces a failure when the environment variable `TORVON_FAULT` is `panic`.
///
/// # Panics
///
/// Always, when `TORVON_FAULT=panic`; that is its purpose.
pub fn trigger_if_requested() {
    let requested = std::env::var("TORVON_FAULT").is_ok_and(|value| value == "panic");
    assert!(!requested, "forced fault");
}
