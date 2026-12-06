//! The node kinds that stand for a literal in each grammar, and how a verbatim string is read.

/// True for a string literal that has quotes at both ends (Java, Go, scripts, C#, JSON and the
/// value of an XML attribute).
pub fn is_string_kind(kind: &str) -> bool {
    matches!(
        kind,
        "string_literal"
            | "interpreted_string_literal"
            | "raw_string_literal"
            | "string"
            | "AttValue"
    )
}

/// True for an integer literal in any grammar.
pub fn is_number_kind(kind: &str) -> bool {
    matches!(
        kind,
        "decimal_integer_literal"
            | "hex_integer_literal"
            | "int_literal"
            | "number"
            | "integer_literal"
    )
}

/// The text of a C# verbatim string `@"..."` between its quotes. Doubled quotes inside are
/// left as written; such a value is not a name or a size.
pub fn verbatim_inner(text: &str) -> Option<String> {
    text.strip_prefix("@\"")
        .and_then(|rest| rest.strip_suffix('"'))
        .map(str::to_string)
}
