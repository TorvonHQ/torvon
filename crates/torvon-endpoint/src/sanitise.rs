//! Text that came from a server is made safe before it is written anywhere.

/// The most characters of server text that any output keeps.
pub const MAX_TEXT_CHARS: usize = 256;

/// The character that stands for one that was removed.
const REPLACEMENT: char = '?';

/// `text` with control characters and bidirectional overrides replaced, cut at
/// [`MAX_TEXT_CHARS`] characters. A multi-byte character is never split.
pub fn sanitise(text: &str) -> String {
    text.chars()
        .take(MAX_TEXT_CHARS)
        .map(|c| if is_unsafe(c) { REPLACEMENT } else { c })
        .collect()
}

/// Control characters (C0, DEL, C1) and the characters that reorder or hide text when shown.
fn is_unsafe(c: char) -> bool {
    c.is_control()
        || matches!(c,
            '\u{00ad}' | '\u{061c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}')
}

#[cfg(test)]
mod tests {
    use super::sanitise;

    #[test]
    fn line_separators_and_invisible_characters_are_replaced() {
        let hidden = "a\u{2028}b\u{2029}c\u{200b}d\u{feff}e\u{e0041}";
        assert_eq!(sanitise(hidden), "a?b?c?d?e?");
    }
}
