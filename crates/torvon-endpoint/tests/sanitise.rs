//! Nothing from a server reaches an output as it came: control characters are replaced and the
//! text is cut (research R9).

use torvon_endpoint::{sanitise, MAX_TEXT_CHARS};

#[test]
fn plain_text_is_unchanged() {
    assert_eq!(
        sanitise("CN=api.example.com, O=Example Inc."),
        "CN=api.example.com, O=Example Inc."
    );
}

#[test]
fn control_characters_are_replaced() {
    assert_eq!(sanitise("a\nb\tc\r\0d"), "a?b?c??d");
}

#[test]
fn an_ansi_escape_sequence_loses_its_escape() {
    let cleaned = sanitise("\u{1b}[31mred\u{1b}[0m");
    assert!(!cleaned.contains('\u{1b}'));
    assert_eq!(cleaned, "?[31mred?[0m");
}

#[test]
fn c1_controls_and_bidirectional_overrides_are_replaced() {
    assert_eq!(sanitise("a\u{85}b\u{202e}c\u{2066}d"), "a?b?c?d");
}

#[test]
fn long_text_is_cut_at_the_limit_in_characters() {
    let long = "x".repeat(MAX_TEXT_CHARS + 50);
    assert_eq!(sanitise(&long).chars().count(), MAX_TEXT_CHARS);
}

#[test]
fn a_multi_byte_character_is_never_split() {
    let long = "é".repeat(MAX_TEXT_CHARS + 1);
    let cut = sanitise(&long);
    assert_eq!(cut.chars().count(), MAX_TEXT_CHARS);
    assert!(cut.chars().all(|c| c == 'é'));
}

#[test]
fn the_limit_is_256() {
    assert_eq!(MAX_TEXT_CHARS, 256);
}
