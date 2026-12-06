//! Text placed in the page: shown safely first, then escaped for HTML.

use crate::display_text::visible;

/// The text with `&`, `<`, `>`, `"` and `'` written as entities.
pub(super) fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// Text from the scanned tree or a rule file as it goes into element content or a double-quoted
/// attribute: control and invisible characters shown as escapes, then markup escaped.
pub(super) fn shown(text: &str) -> String {
    escape_html(&visible(text))
}

#[cfg(test)]
mod tests {
    use super::{escape_html, shown};

    #[test]
    fn the_five_markup_characters_become_entities() {
        assert_eq!(
            escape_html("<a href=\"x\">'&'</a>"),
            "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;"
        );
    }

    #[test]
    fn an_ampersand_is_escaped_once() {
        assert_eq!(escape_html("&amp;"), "&amp;amp;");
    }

    #[test]
    fn shown_text_has_no_raw_control_character_and_no_raw_markup() {
        assert_eq!(shown("a\u{1b}<b>"), "a\\u{001b}&lt;b&gt;");
    }
}
