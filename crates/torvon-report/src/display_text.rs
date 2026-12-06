//! Text from the scanned tree or a rule file, made safe to show.
//!
//! One function serves every format, so a path that hides a terminal escape or reverses
//! the reading order is written the same way everywhere.

use std::fmt::Write;

/// The text with every control character, line or paragraph separator, bidirectional mark and
/// other invisible format character (Unicode category Cf) replaced by a visible `\u{..}`
/// escape, and every backslash doubled, so that two different names never show the same.
/// Other characters pass unchanged.
#[must_use]
pub fn visible(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for character in text.chars() {
        if character == '\\' {
            shown.push_str("\\\\");
        } else if hides_meaning(character) {
            // Writing to a String cannot fail.
            let _ = write!(shown, "\\u{{{:04x}}}", u32::from(character));
        } else {
            shown.push(character);
        }
    }
    shown
}

fn hides_meaning(character: char) -> bool {
    character.is_control() || is_invisible_format(u32::from(character))
}

/// The characters of Unicode category Cf, plus the line and paragraph separators, as of
/// Unicode 15.1. A character added later passes until this list is extended.
fn is_invisible_format(code: u32) -> bool {
    matches!(
        code,
        0x00AD
            | 0x0600..=0x0605
            | 0x061C
            | 0x06DD
            | 0x070F
            | 0x0890..=0x0891
            | 0x08E2
            | 0x180E
            | 0x200B..=0x200F
            | 0x2028..=0x202E
            | 0x2060..=0x2064
            | 0x2066..=0x206F
            | 0xFEFF
            | 0xFFF9..=0xFFFB
            | 0x110BD
            | 0x110CD
            | 0x13430..=0x1343F
            | 0x1BCA0..=0x1BCA3
            | 0x1D173..=0x1D17A
            | 0xE0001
            | 0xE0020..=0xE007F
    )
}

#[cfg(test)]
mod tests {
    use super::visible;

    #[test]
    fn plain_text_and_non_latin_letters_pass_unchanged() {
        assert_eq!(visible("src/main/Chave.java"), "src/main/Chave.java");
        assert_eq!(visible("açúcar/信.go"), "açúcar/信.go");
    }

    #[test]
    fn control_characters_and_escape_are_shown() {
        assert_eq!(visible("a\nb"), "a\\u{000a}b");
        assert_eq!(visible("a\u{1b}[31m"), "a\\u{001b}[31m");
        assert_eq!(visible("a\u{85}b"), "a\\u{0085}b");
    }

    #[test]
    fn bidirectional_and_separator_marks_are_shown() {
        assert_eq!(visible("a\u{202e}b"), "a\\u{202e}b");
        assert_eq!(visible("\u{2066}x\u{2069}"), "\\u{2066}x\\u{2069}");
        assert_eq!(visible("a\u{2028}b\u{2029}"), "a\\u{2028}b\\u{2029}");
        assert_eq!(visible("\u{200f}\u{061c}"), "\\u{200f}\\u{061c}");
    }

    #[test]
    fn invisible_format_characters_are_shown() {
        assert_eq!(visible("a\u{200b}b"), "a\\u{200b}b");
        assert_eq!(visible("\u{feff}x\u{ad}"), "\\u{feff}x\\u{00ad}");
        assert_eq!(visible("a\u{2060}\u{e0041}"), "a\\u{2060}\\u{e0041}");
        assert_eq!(visible("\u{200d}"), "\\u{200d}");
    }

    #[test]
    fn a_backslash_is_doubled_so_a_literal_escape_differs_from_the_real_character() {
        assert_eq!(visible("a\\b"), "a\\\\b");
        let literal = visible("a\\u{202e}b");
        let real = visible("a\u{202e}b");
        assert_eq!(literal, "a\\\\u{202e}b");
        assert_ne!(literal, real);
    }

    #[test]
    fn markup_is_left_for_the_format_to_escape() {
        assert_eq!(visible("<script>&\"'"), "<script>&\"'");
    }
}
