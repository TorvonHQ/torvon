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
        SourceLanguage::Terraform => tree_sitter_hcl::LANGUAGE.into(),
        SourceLanguage::Json => tree_sitter_json::LANGUAGE.into(),
        SourceLanguage::Xml => tree_sitter_xml::LANGUAGE_XML.into(),
    }
}

/// The helper patterns the three grammars of TypeScript and JavaScript share, using only node
/// kinds the three have. `@import_source` is the module an import names, `@import_binding` the
/// local name it binds when it binds one, and `@import_call` the `require` callee. Class
/// constants (`static readonly ALG`) are different kinds in TypeScript and JavaScript and are
/// not resolved.
macro_rules! script_helper_patterns {
    () => {
        "(comment) @comment
     (variable_declarator name: (identifier) @const_name value: (_) @const_value)
     (assignment_expression left: (identifier) @assigned)
     (augmented_assignment_expression left: (identifier) @assigned)
     (update_expression argument: (identifier) @assigned)
     (import_statement source: (string (string_fragment) @import_source))
     (import_statement (import_clause (identifier) @import_binding) source: (string (string_fragment) @import_source))
     (import_statement (import_clause (namespace_import (identifier) @import_binding)) source: (string (string_fragment) @import_source))
     (import_statement (import_clause (named_imports (import_specifier name: (identifier) @import_binding !alias))) source: (string (string_fragment) @import_source))
     (import_statement (import_clause (named_imports (import_specifier alias: (identifier) @import_binding))) source: (string (string_fragment) @import_source))
     (export_statement source: (string (string_fragment) @import_source))
     (call_expression function: (import) arguments: (arguments . (string (string_fragment) @import_source)))
     (call_expression function: (identifier) @import_call arguments: (arguments . (string (string_fragment) @import_source)) (#eq? @import_call \"require\"))
     (variable_declarator name: (identifier) @import_binding value: (call_expression function: (identifier) @import_call arguments: (arguments . (string (string_fragment) @import_source))) (#eq? @import_call \"require\"))
     (variable_declarator name: (object_pattern [(shorthand_property_identifier_pattern) @import_binding (pair_pattern value: (identifier) @import_binding)]) value: (call_expression function: (identifier) @import_call arguments: (arguments . (string (string_fragment) @import_source))) (#eq? @import_call \"require\"))
"
    };
}

/// The helper patterns of JavaScript.
const JAVASCRIPT_HELPER_PATTERNS: &str = script_helper_patterns!();

/// The helper patterns of TypeScript: JavaScript's, and `import x = require("p")`.
const TYPESCRIPT_HELPER_PATTERNS: &str = concat!(
    script_helper_patterns!(),
    "(import_statement (import_require_clause (identifier) @import_binding source: (string (string_fragment) @import_source)))\n"
);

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
/// `@const_value` (a declaration with an initializer), `@assigned` (a name that is assigned
/// again) and, in TypeScript and JavaScript, `@import_source` with `@import_binding` (what a
/// file imports). The rules never see these captures; the engine reads them to resolve
/// constants and to collect the imports of a file.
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
        SourceLanguage::Ts | SourceLanguage::Tsx => TYPESCRIPT_HELPER_PATTERNS,
        SourceLanguage::Js => JAVASCRIPT_HELPER_PATTERNS,
        SourceLanguage::Csharp => CSHARP_HELPER_PATTERNS,
        // Terraform has no constants for the query to resolve: the declaration reader does.
        SourceLanguage::Json | SourceLanguage::Terraform => "(comment) @comment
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
            let comments_only =
                language.config_grammar().is_some() || language == SourceLanguage::Terraform;
            if comments_only {
                assert_eq!(names, ["comment"], "{}", language.name());
            } else {
                for wanted in ["const_name", "const_value", "assigned"] {
                    assert!(names.contains(&wanted), "{}: {wanted}", language.name());
                }
                let script = matches!(
                    language,
                    SourceLanguage::Ts | SourceLanguage::Tsx | SourceLanguage::Js
                );
                for wanted in ["import_source", "import_binding"] {
                    assert_eq!(
                        names.contains(&wanted),
                        script,
                        "{}: {wanted}",
                        language.name()
                    );
                }
            }
        }
    }
}
