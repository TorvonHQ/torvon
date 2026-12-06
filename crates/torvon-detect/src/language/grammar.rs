//! The tree-sitter grammar of each language, and the helper patterns the engine runs in the
//! same pass as the rules.

use super::SourceLanguage;

/// The grammar for `language`.
#[must_use]
pub fn grammar(language: SourceLanguage) -> tree_sitter::Language {
    match language {
        SourceLanguage::Java => tree_sitter_java::LANGUAGE.into(),
        SourceLanguage::Go => tree_sitter_go::LANGUAGE.into(),
        SourceLanguage::Ts => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        SourceLanguage::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
        SourceLanguage::Js => tree_sitter_javascript::LANGUAGE.into(),
        SourceLanguage::Csharp => tree_sitter_c_sharp::LANGUAGE.into(),
        SourceLanguage::Json => tree_sitter_json::LANGUAGE.into(),
        SourceLanguage::Xml => tree_sitter_xml::LANGUAGE_XML.into(),
    }
}

/// The helper patterns of the three grammars of TypeScript and JavaScript. They use only node
/// kinds that the three share. Class constants (`static readonly ALG`) are different kinds in
/// TypeScript and JavaScript and are not resolved.
const SCRIPT_HELPER_PATTERNS: &str = "(comment) @comment\n\
     (variable_declarator name: (identifier) @const_name value: (_) @const_value)\n\
     (assignment_expression left: (identifier) @assigned)\n\
     (augmented_assignment_expression left: (identifier) @assigned)\n\
     (update_expression argument: (identifier) @assigned)\n";

/// The helper patterns of C#. The initializer of a variable is an unnamed child, so `@const_value`
/// is taken as the node after the name, restricted to the kinds the resolver reads (this is
/// 12% faster than `(_)`). `@declared` counts every
/// declaration, so a name declared again with another kind of initializer is not a constant.
const CSHARP_HELPER_PATTERNS: &str = "(comment) @comment
     (variable_declarator name: (identifier) @declared)
     (variable_declarator name: (identifier) @const_name . [(string_literal) (verbatim_string_literal) (integer_literal) (binary_expression) (parenthesized_expression) (member_access_expression) (identifier)] @const_value)
     (assignment_expression left: (identifier) @assigned)
     (postfix_unary_expression (identifier) @assigned)
     (prefix_unary_expression (identifier) @assigned)
";

/// Query patterns that the engine places before the rules of a language. They capture, by
/// name: `@comment` (every comment, so the text can be masked), `@const_name` with
/// `@const_value` (a declaration with an initializer) and `@assigned` (a name that is assigned
/// again). The rules never see these captures; the engine reads them to resolve constants.
#[must_use]
pub const fn helper_patterns(language: SourceLanguage) -> &'static str {
    match language {
        SourceLanguage::Java => {
            "(line_comment) @comment\n\
             (block_comment) @comment\n\
             (variable_declarator name: (identifier) @const_name value: (_) @const_value)\n\
             (assignment_expression left: (identifier) @assigned)\n\
             (update_expression (identifier) @assigned)\n"
        }
        SourceLanguage::Go => {
            "(comment) @comment\n\
             (const_spec name: (identifier) @const_name value: (expression_list . (_) @const_value .))\n\
             (var_spec name: (identifier) @const_name value: (expression_list . (_) @const_value .))\n\
             (short_var_declaration left: (expression_list . (identifier) @const_name .) right: (expression_list . (_) @const_value .))\n\
             (assignment_statement left: (expression_list (identifier) @assigned))\n\
             (inc_statement (identifier) @assigned)\n\
             (dec_statement (identifier) @assigned)\n"
        }
        SourceLanguage::Ts | SourceLanguage::Tsx | SourceLanguage::Js => SCRIPT_HELPER_PATTERNS,
        SourceLanguage::Csharp => CSHARP_HELPER_PATTERNS,
        SourceLanguage::Json => "(comment) @comment
",
        SourceLanguage::Xml => "(Comment) @comment
",
    }
}

#[cfg(test)]
mod tests {
    use super::{grammar, helper_patterns};
    use crate::language::SourceLanguage;
    use tree_sitter::Query;

    #[test]
    fn the_helper_patterns_compile_against_each_grammar_and_name_their_captures() {
        for language in SourceLanguage::ALL {
            let query = Query::new(&grammar(language), helper_patterns(language))
                .expect("the helper patterns compile");
            let names = query.capture_names();
            assert!(names.contains(&"comment"), "{}: comment", language.name());
            if language.config_grammar().is_none() {
                for wanted in ["const_name", "const_value", "assigned"] {
                    assert!(names.contains(&wanted), "{}: {wanted}", language.name());
                }
            } else {
                assert_eq!(names, ["comment"], "{}", language.name());
            }
        }
    }
}
