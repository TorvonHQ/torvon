//! Reads the text of a rule's query for what the compiled query does not tell: which captures
//! a text predicate tests, and which sit inside an optional or repeated node.
//!
//! The compiled quantifiers do not tell an optional node from a capture that only some
//! alternatives have, so the text is read, with strings and comments blanked first.

use std::collections::BTreeSet;

/// The first capture that a text predicate tests and that sits inside a node quantified with
/// `?`, `*` or `+`, or is the capture of such a node. When such a node is present but the
/// predicate fails, tree-sitter drops the whole match, not the capture.
#[must_use]
pub fn predicate_on_quantified_capture(expression: &str) -> Option<String> {
    let code = syntax_only(expression);
    let optional = quantified_captures(&code);
    tested_captures(&code)
        .into_iter()
        .find(|name| optional.contains(name))
}

/// `expression` with string contents and comments blanked, so brackets and `@` inside them are
/// not read as query syntax. Byte positions are kept.
pub fn syntax_only(expression: &str) -> Vec<u8> {
    let mut code = expression.as_bytes().to_vec();
    let mut index = 0;
    while index < code.len() {
        match code[index] {
            b'"' => {
                index += 1;
                while index < code.len() && code[index] != b'"' {
                    let skip = if code[index] == b'\\' { 2 } else { 1 };
                    for byte in code.iter_mut().skip(index).take(skip) {
                        *byte = b' ';
                    }
                    index += skip;
                }
            }
            b';' => {
                while index < code.len() && code[index] != b'\n' {
                    code[index] = b' ';
                    index += 1;
                }
            }
            _ => {}
        }
        index += 1;
    }
    code
}

/// Every capture inside a quantified node, and the captures written right after it.
fn quantified_captures(code: &[u8]) -> BTreeSet<String> {
    let mut open = Vec::new();
    let mut found = BTreeSet::new();
    for (index, byte) in code.iter().enumerate() {
        match byte {
            b'(' | b'[' => open.push(index),
            b')' | b']' => {
                let Some(start) = open.pop() else { continue };
                if matches!(code.get(index + 1), Some(b'?' | b'*' | b'+')) {
                    let end = captures_after(code, index + 2);
                    found.extend(capture_names(code.get(start..end).unwrap_or_default()));
                }
            }
            _ => {}
        }
    }
    found
}

/// The end of the captures written after a node: spaces and `@name` words from `from` on.
fn captures_after(code: &[u8], from: usize) -> usize {
    let mut index = from;
    loop {
        while code.get(index).is_some_and(u8::is_ascii_whitespace) {
            index += 1;
        }
        if code.get(index) != Some(&b'@') {
            return index;
        }
        index += 1;
        while code.get(index).is_some_and(|byte| is_name_byte(*byte)) {
            index += 1;
        }
    }
}

/// The captures a text predicate (`#eq?`, `#not-eq?`, `#match?`, `#any-of?` and the like) names,
/// in `code` as [`syntax_only`] gives it.
pub fn tested_captures(code: &[u8]) -> Vec<String> {
    predicates(code)
        .into_iter()
        .flat_map(capture_names)
        .collect()
}

/// The captures that a predicate keeping only written text names: `#eq?`, `#match?` or
/// `#any-of?` with a string argument. A negated predicate or one that compares two captures
/// does not limit what is captured. `code` is as [`syntax_only`] gives it.
pub fn bounding_captures(code: &[u8]) -> Vec<String> {
    predicates(code)
        .into_iter()
        .filter(|predicate| {
            let bounding = [&b"(#eq? "[..], b"(#match? ", b"(#any-of? "];
            bounding.iter().any(|name| predicate.starts_with(name)) && predicate.contains(&b'"')
        })
        .flat_map(capture_names)
        .collect()
}

/// The text of each predicate in `code`, from `(#` to its closing bracket.
fn predicates(code: &[u8]) -> Vec<&[u8]> {
    let mut found = Vec::new();
    let mut index = 0;
    while let Some(offset) = code.get(index..).and_then(|rest| find(rest, b"(#")) {
        let start = index + offset;
        let end = code
            .get(start..)
            .and_then(|rest| rest.iter().position(|byte| *byte == b')'))
            .map_or(code.len(), |close| start + close);
        found.push(code.get(start..end).unwrap_or_default());
        index = end;
    }
    found
}

/// Every `@name` in `code`, in order.
fn capture_names(code: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut index = 0;
    while index < code.len() {
        if code[index] == b'@' {
            let start = index + 1;
            let mut end = start;
            while code.get(end).is_some_and(|byte| is_name_byte(*byte)) {
                end += 1;
            }
            names.push(String::from_utf8_lossy(&code[start..end]).into_owned());
            index = end;
        } else {
            index += 1;
        }
    }
    names
}

/// The offset of the first `needle` in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// True for a byte a capture name may hold.
fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.')
}

#[cfg(test)]
mod tests {
    use super::{bounding_captures, predicate_on_quantified_capture, syntax_only, tested_captures};

    #[test]
    fn only_a_positive_predicate_with_written_text_bounds_a_capture() {
        let query =
            r#"(x) @a @b @c @d @e (#eq? @a "x") (#match? @b "^y$") (#not-eq? @c "z") (#eq? @d @e)"#;
        assert_eq!(bounding_captures(&syntax_only(query)), ["a", "b"]);
    }

    #[test]
    fn a_predicate_on_a_capture_in_an_optional_node_is_found() {
        let query = r#"(object (pair key: (_) @size value: (_) @n)? (#eq? @size "modulusLength")) @finding"#;
        assert_eq!(predicate_on_quantified_capture(query), Some("size".into()));
        let starred = r#"(arguments (string)* @s (#eq? @s "x")) @finding"#;
        assert_eq!(predicate_on_quantified_capture(starred), Some("s".into()));
    }

    #[test]
    fn alternatives_and_plain_nodes_are_allowed() {
        let query = r#"([(pair key: (_) @a) (call (_) @b)] @finding (#eq? @a "x") (#eq? @b "y"))"#;
        assert_eq!(predicate_on_quantified_capture(query), None);
        let optional_untested = r#"(call (args)? @rest name: (_) @m (#eq? @m "f")) @finding"#;
        assert_eq!(predicate_on_quantified_capture(optional_untested), None);
    }

    #[test]
    fn the_tested_captures_are_read_outside_strings_and_comments() {
        let query = "(x) @algorithm ; (#eq? @hidden \"a\")\n (#match? @algorithm \"@other\")";
        assert_eq!(tested_captures(&syntax_only(query)), ["algorithm"]);
    }

    #[test]
    fn brackets_and_captures_in_strings_and_comments_are_not_syntax() {
        let query = "(call name: (_) @m ; (x)? @m\n (#any-of? @m \"(a)?\" \"@m\")) @finding";
        assert_eq!(predicate_on_quantified_capture(query), None);
    }
}
