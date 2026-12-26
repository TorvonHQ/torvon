//! Which Terraform files are too costly to parse. The grammar makes one token for each character
//! of a string, and each one copies a state that grows with template nesting.

use torvon_cbom::IncompleteReason;

/// Largest file parsed, in bytes.
const MAX_PARSED_BYTES: usize = 512 * 1024;

/// Deepest nesting of `${` and `%{` parsed.
const MAX_TEMPLATE_DEPTH: usize = 16;

/// Why `source` is not parsed, when it is not.
pub fn refusal(source: &[u8]) -> Option<IncompleteReason> {
    if source.len() > MAX_PARSED_BYTES {
        return Some(IncompleteReason::TooLarge);
    }
    (template_depth(source) > MAX_TEMPLATE_DEPTH).then_some(IncompleteReason::TooDeep)
}

/// What an open brace or quote started.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    Text,
    Template,
    Brace,
}

/// The most templates open at once, reading strings and comments far enough that a brace or a
/// quote inside them does not close a template.
fn template_depth(source: &[u8]) -> usize {
    let (mut open, mut depth, mut deepest, mut at) = (Vec::new(), 0_usize, 0, 0);
    while let Some(&byte) = source.get(at) {
        let next = source.get(at + 1).copied();
        let text = open.last() == Some(&Open::Text);
        match byte {
            b'$' | b'%' if next == Some(byte) && source.get(at + 2) == Some(&b'{') => at += 2,
            b'$' | b'%' if next == Some(b'{') => {
                open.push(Open::Template);
                depth += 1;
                deepest = deepest.max(depth);
                at += 1;
            }
            b'\\' if text => at += 1,
            b'"' if text => {
                open.pop();
            }
            _ if text => {}
            b'"' => open.push(Open::Text),
            b'{' => open.push(Open::Brace),
            b'}' => depth -= usize::from(open.pop() == Some(Open::Template)),
            b'#' => at += comment(&source[at..], b"\n"),
            b'/' if next == Some(b'/') => at += comment(&source[at..], b"\n"),
            b'/' if next == Some(b'*') => at += comment(&source[at..], b"*/"),
            _ => {}
        }
        at += 1;
    }
    deepest
}

/// The bytes from the start of a comment to its end mark.
fn comment(rest: &[u8], end: &[u8]) -> usize {
    rest.windows(end.len())
        .position(|window| window == end)
        .map_or(rest.len(), |found| found + end.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::template_depth;

    #[test]
    fn only_open_templates_count() {
        for (source, depth) in [
            (r#"a = "${b}-${c}""#, 1),
            (r#"a = "${b("}")}${c("{")}""#, 1),
            (r#"a = "${"${"${x}"}"}""#, 3),
            (r#"a = "${"}"}${"${x}"}""#, 2),
            ("# ${ ${\n// \"\na = \"$${x} %%{y}\"", 0),
            ("/* ${ */ a = {}", 0),
        ] {
            assert_eq!(template_depth(source.as_bytes()), depth, "{source}");
        }
    }
}
