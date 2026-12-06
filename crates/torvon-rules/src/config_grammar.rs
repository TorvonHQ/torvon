//! The grammar a configuration rule is written for. A rule without one runs on the code
//! grammars of its language.

use crate::text_enum::text_enum;

text_enum! {
    /// The grammar of a configuration file. The text forms are the values of the `grammar`
    /// field of a rule.
    ConfigGrammar {
        /// JSON: `appsettings.json` and its environment variants.
        Json => "json",
        /// XML: `web.config`, `app.config` and their transforms.
        Xml => "xml",
    }
}

impl ConfigGrammar {
    /// The file name extensions a rule for this grammar can match and its examples can use.
    #[must_use]
    pub const fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Json => &["json"],
            Self::Xml => &["config"],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ConfigGrammar;

    #[test]
    fn the_text_forms_are_json_and_xml() {
        let forms: Vec<_> = ConfigGrammar::ALL.iter().map(|g| g.as_str()).collect();
        assert_eq!(forms, ["json", "xml"]);
        for grammar in ConfigGrammar::ALL {
            assert_eq!(ConfigGrammar::parse(grammar.as_str()), Some(*grammar));
        }
    }

    #[test]
    fn any_other_text_is_not_a_grammar() {
        for text in ["", "JSON", "yaml", "json ", "toml"] {
            assert_eq!(ConfigGrammar::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn each_grammar_names_its_extensions() {
        assert_eq!(ConfigGrammar::Json.extensions(), ["json"]);
        assert_eq!(ConfigGrammar::Xml.extensions(), ["config"]);
    }
}
