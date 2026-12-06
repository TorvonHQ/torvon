//! Embeds the short source revision in the binary, for `--version`.
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-env-changed=TORVON_GIT_SHA");
    let revision = std::env::var("TORVON_GIT_SHA")
        .ok()
        .filter(|sha| is_revision(sha))
        .or_else(git_short_revision)
        .filter(|sha| is_revision(sha))
        .unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=TORVON_GIT_SHA={revision}");
}

/// Accepts only a lowercase hexadecimal revision of 7 to 40 characters.
fn is_revision(value: &str) -> bool {
    (7..=40).contains(&value.len())
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn git_short_revision() -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8(output.stdout).ok()?.trim().to_string())
}
