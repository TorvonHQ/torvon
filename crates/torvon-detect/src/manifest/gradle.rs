//! `build.gradle` and `build.gradle.kts`: coordinates written literally inside a
//! `dependencies { }` block, as one string or as `group`, `name` and `version` in that order.
//! Computed declarations are not read; the text of `because`, `module` and `exclude` is not a
//! declaration. A version with interpolation is unknown.

use torvon_cbom::Relation;

use super::declaration::Declaration;
use super::gradle_lexer::{Kind, Token};
use super::version;

/// The declarations of a script, and false when a `dependencies` block never closes.
pub(super) fn declarations(tokens: &[Token<'_>]) -> (Vec<Declaration>, bool) {
    let mut found = Vec::new();
    // Open braces since the outermost `dependencies {`; 0 means outside.
    let mut depth = 0_usize;
    // The two tokens before this one.
    let (mut earlier, mut previous) = (None, None);
    for (index, token) in tokens.iter().enumerate() {
        match token.kind {
            Kind::Mark('{') if depth > 0 || previous == Some(Kind::Word("dependencies")) => {
                depth += 1;
            }
            Kind::Mark('}') => depth = depth.saturating_sub(1),
            Kind::Quoted(text) if depth > 0 && !is_remark(earlier, previous) => {
                found.extend(coordinate(text, token.line));
            }
            Kind::Word("group") if depth > 0 => {
                found.extend(named(tokens.get(index..).unwrap_or_default(), token.line));
            }
            _ => {}
        }
        (earlier, previous) = (previous, Some(token.kind));
    }
    (found, depth == 0)
}

/// True when a string is the argument of `because`, `module` or `exclude`, with or without
/// a parenthesis.
fn is_remark(earlier: Option<Kind<'_>>, previous: Option<Kind<'_>>) -> bool {
    let word = if previous == Some(Kind::Mark('(')) {
        earlier
    } else {
        previous
    };
    matches!(word, Some(Kind::Word("because" | "module" | "exclude")))
}

fn declaration(group: &str, name: &str, written: Option<&str>, line: u32) -> Declaration {
    Declaration {
        package: format!("{group}:{name}"),
        resolved_version: None,
        version_spec: written.and_then(version::accepted),
        relation: Relation::Direct,
        line,
    }
}

/// `group:name[:version[:classifier]][@extension]`.
fn coordinate(text: &str, line: u32) -> Option<Declaration> {
    let text = text.split('@').next()?;
    let mut parts = text.split(':');
    let (group, name) = (parts.next()?, parts.next()?);
    let plain = |part: &str| !part.is_empty() && !part.contains(char::is_whitespace);
    if !(plain(group) && plain(name)) {
        return None;
    }
    Some(declaration(group, name, parts.next(), line))
}

/// The value of `key: "x"` or `key = "x"` at the start of `tokens`.
fn argument<'t>(tokens: &[Token<'t>], key: &str) -> Option<&'t str> {
    match tokens {
        [first, mark, value, ..] if first.kind == Kind::Word(key) => {
            let separated = matches!(mark.kind, Kind::Mark(':' | '='));
            match value.kind {
                Kind::Quoted(text) if separated => Some(text),
                _ => None,
            }
        }
        _ => None,
    }
}

/// `group: "g", name: "a", version: "v"`, the version optional.
fn named(tokens: &[Token<'_>], line: u32) -> Option<Declaration> {
    // Each argument is four tokens: key, separator, value and comma.
    let group = argument(tokens, "group")?;
    let name = argument(tokens.get(4..)?, "name")?;
    let written = tokens.get(8..).and_then(|rest| argument(rest, "version"));
    Some(declaration(group, name, written, line))
}
