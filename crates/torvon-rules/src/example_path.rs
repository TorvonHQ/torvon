//! The naming convention of the examples of a rule:
//! `<language>/<rule-id>/(positive|negative)-NN.<extension>`, relative to the corpus root.

use crate::config_grammar::ConfigGrammar;
use crate::rule::Language;

/// Which list an example sits in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExampleKind {
    /// Must trigger the rule.
    Positive,
    /// Must not trigger the rule.
    Negative,
}

impl ExampleKind {
    const fn prefix(self) -> &'static str {
        match self {
            Self::Positive => "positive-",
            Self::Negative => "negative-",
        }
    }
}

/// Why `path` does not follow the convention for this rule and list, or `None` when it does.
pub(crate) fn convention_fault(
    path: &str,
    language: Language,
    rule_id: &str,
    kind: ExampleKind,
    grammar: Option<ConfigGrammar>,
) -> Option<&'static str> {
    let parts: Vec<&str> = path.split('/').collect();
    let [folder, rule, file] = parts.as_slice() else {
        return Some("must be <language>/<rule-id>/<file>");
    };
    if *folder != language.as_str() {
        return Some("must start with the rule's language");
    }
    if *rule != rule_id {
        return Some("must sit in a folder named for the rule");
    }
    let Some(rest) = file.strip_prefix(kind.prefix()) else {
        return Some("must be named positive-NN or negative-NN to match its list");
    };
    let Some((number, extension)) = rest.split_once('.') else {
        return Some("must have an extension");
    };
    if number.len() != 2 || !number.bytes().all(|b| b.is_ascii_digit()) {
        return Some("must be numbered with two digits");
    }
    let extensions = grammar.map_or(language.extensions(), ConfigGrammar::extensions);
    if !extensions.contains(&extension) {
        return Some("must have an extension of the rule's language");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{convention_fault, ExampleKind};
    use crate::config_grammar::ConfigGrammar;
    use crate::rule::Language;

    fn fault(path: &str, kind: ExampleKind) -> Option<&'static str> {
        convention_fault(path, Language::Java, "weak-key-java", kind, None)
    }

    #[test]
    fn a_conforming_path_passes() {
        let ok = "java/weak-key-java/positive-01.java";
        assert_eq!(fault(ok, ExampleKind::Positive), None);
        let ok = "java/weak-key-java/negative-12.java";
        assert_eq!(fault(ok, ExampleKind::Negative), None);
    }

    #[test]
    fn typescript_and_javascript_examples_follow_their_own_extensions() {
        let check = |path: &str, language: Language| {
            convention_fault(path, language, "x-ts", ExampleKind::Positive, None)
        };
        assert_eq!(check("ts/x-ts/positive-01.tsx", Language::Ts), None);
        assert_eq!(check("ts/x-ts/positive-01.mts", Language::Ts), None);
        assert!(check("ts/x-ts/positive-01.js", Language::Ts).is_some());
        assert!(check("js/x-ts/positive-01.ts", Language::Js).is_some());
        assert_eq!(
            convention_fault(
                "js/x-js/positive-01.jsx",
                Language::Js,
                "x-js",
                ExampleKind::Positive,
                None
            ),
            None
        );
    }

    #[test]
    fn each_part_is_checked() {
        for path in [
            "go/weak-key-java/positive-01.java",
            "java/other/positive-01.java",
            "java/weak-key-java/negative-01.java",
            "java/weak-key-java/positive-1.java",
            "java/weak-key-java/positive-001.java",
            "java/weak-key-java/positive-01.go",
            "java/weak-key-java/positive-01",
            "weak-key-java/positive-01.java",
            "java/weak-key-java/sub/positive-01.java",
        ] {
            assert!(fault(path, ExampleKind::Positive).is_some(), "{path}");
        }
    }

    #[test]
    fn a_configuration_rule_takes_the_extensions_of_its_grammar() {
        let check = |path: &str, grammar: ConfigGrammar| {
            convention_fault(
                path,
                Language::Csharp,
                "x-config-csharp",
                ExampleKind::Positive,
                Some(grammar),
            )
        };
        let json = "csharp/x-config-csharp/positive-01.json";
        let config = "csharp/x-config-csharp/positive-01.config";
        let code = "csharp/x-config-csharp/positive-01.cs";
        assert_eq!(check(json, ConfigGrammar::Json), None);
        assert_eq!(check(config, ConfigGrammar::Xml), None);
        assert!(check(code, ConfigGrammar::Json).is_some());
        assert!(check(config, ConfigGrammar::Json).is_some());
        assert!(check(json, ConfigGrammar::Xml).is_some());
    }
}
