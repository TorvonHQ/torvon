//! Tokens of a Gradle script, Groovy or Kotlin: words, quoted strings and single marks.
//! Comments are dropped. Slashy and dollar-slashy Groovy strings are not recognized; a
//! comment sign right after a backslash is the sign of one, and the script is unfinished.

/// What one token is. Text borrows from the script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind<'t> {
    Word(&'t str),
    /// The text between the quotes, escapes left as written.
    Quoted(&'t str),
    Mark(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Token<'t> {
    pub(super) kind: Kind<'t>,
    /// 1-based line where it starts.
    pub(super) line: u32,
}

/// The tokens of a script, and false when a string or comment never ends.
pub(super) fn tokens(text: &str) -> (Vec<Token<'_>>, bool) {
    let mut found = Vec::new();
    let mut line = 1_u32;
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let escaped = text.len() > rest.len() && text[..text.len() - rest.len()].ends_with('\\');
        if escaped && (rest.starts_with("/*") || rest.starts_with("//")) {
            return (found, false);
        }
        let Some((kind, length)) = next(rest, first) else {
            return (found, false);
        };
        if let Some(kind) = kind {
            found.push(Token { kind, line });
        }
        let (taken, left) = rest.split_at(length);
        let breaks = taken.split('\n').count().saturating_sub(1);
        line = line.saturating_add(u32::try_from(breaks).unwrap_or(u32::MAX));
        rest = left;
    }
    (found, true)
}

/// The token at the start of `rest` (none for space and comments) and its length in bytes.
/// `None` when it is not closed.
fn next(rest: &str, first: char) -> Option<(Option<Kind<'_>>, usize)> {
    if rest.starts_with("//") {
        return Some((None, rest.find('\n').unwrap_or(rest.len())));
    }
    if let Some(body) = rest.strip_prefix("/*") {
        return Some((None, body.find("*/")? + 4));
    }
    if first == '"' || first == '\'' {
        let (text, length) = quoted(rest, first)?;
        return Some((Some(Kind::Quoted(text)), length));
    }
    if is_word(first) {
        let end = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
        return Some((rest.get(..end).map(Kind::Word), end));
    }
    let mark = (!first.is_whitespace()).then_some(Kind::Mark(first));
    Some((mark, first.len_utf8()))
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// A single or triple quoted string: its content and its length with the quotes.
fn quoted(rest: &str, quote: char) -> Option<(&str, usize)> {
    let triple: String = [quote; 3].iter().collect();
    if let Some(body) = rest.strip_prefix(triple.as_str()) {
        let end = body.find(triple.as_str())?;
        return Some((body.get(..end)?, end + 6));
    }
    let body = rest.get(1..)?;
    let mut escaped = false;
    for (at, c) in body.char_indices() {
        match c {
            '\n' => return None,
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            _ if c == quote => return Some((body.get(..at)?, at + 2)),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{tokens, Kind};

    fn kinds(text: &str) -> Vec<Kind<'_>> {
        tokens(text).0.into_iter().map(|token| token.kind).collect()
    }

    #[test]
    fn comments_are_dropped_and_braces_inside_strings_are_text() {
        let found = kinds("a /* { */ 'x}' // }\n{");
        assert_eq!(
            found,
            [Kind::Word("a"), Kind::Quoted("x}"), Kind::Mark('{')]
        );
    }

    #[test]
    fn lines_are_counted_through_comments_and_long_strings() {
        let (found, closed) = tokens("/*\n\n*/ a\n\"\"\"x\ny\"\"\" b");
        let lines: Vec<u32> = found.iter().map(|token| token.line).collect();
        assert!(closed);
        assert_eq!(lines, [3, 4, 5]);
    }

    #[test]
    fn an_open_string_or_comment_is_reported() {
        for text in ["'abc", "\"abc\n\"", "/* x", "'''x'"] {
            assert!(!tokens(text).1, "{text}");
        }
    }
}
