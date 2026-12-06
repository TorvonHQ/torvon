//! Which file names are configuration, and so are read although their extension is not
//! source. The table is data. A name is matched on the last
//! segment of a path, without regard to letter case (`Web.config` is what Visual Studio writes).

use torvon_vfs::NamePattern;

use super::SourceLanguage;

/// The configuration names and the grammar each is read with.
const NAMES: [(NamePattern, SourceLanguage); 5] = [
    (NamePattern::Exact("appsettings.json"), SourceLanguage::Json),
    (
        NamePattern::Infix {
            prefix: "appsettings.",
            suffix: ".json",
        },
        SourceLanguage::Json,
    ),
    (NamePattern::Exact("web.config"), SourceLanguage::Xml),
    (
        NamePattern::Infix {
            prefix: "web.",
            suffix: ".config",
        },
        SourceLanguage::Xml,
    ),
    (NamePattern::Exact("app.config"), SourceLanguage::Xml),
];

/// The configuration language of the file `name` (no folders), or `None`.
#[must_use]
pub(crate) fn language_of(name: &str) -> Option<SourceLanguage> {
    NAMES
        .iter()
        .find(|(pattern, _)| pattern.matches(name))
        .map(|(_, language)| *language)
}

/// The name patterns of the table.
pub(crate) fn patterns() -> impl Iterator<Item = NamePattern> {
    NAMES.iter().map(|(pattern, _)| *pattern)
}

#[cfg(test)]
mod tests {
    use super::{language_of, SourceLanguage};

    #[test]
    fn the_names_of_the_contract_table_are_configuration() {
        for (name, expected) in [
            ("appsettings.json", SourceLanguage::Json),
            ("appsettings.Production.json", SourceLanguage::Json),
            ("appsettings.Development.json", SourceLanguage::Json),
            ("Appsettings.json", SourceLanguage::Json),
            ("web.config", SourceLanguage::Xml),
            ("web.Release.config", SourceLanguage::Xml),
            ("Web.config", SourceLanguage::Xml),
            ("Web.Release.config", SourceLanguage::Xml),
            ("app.config", SourceLanguage::Xml),
            ("App.config", SourceLanguage::Xml),
        ] {
            assert_eq!(language_of(name), Some(expected), "{name}");
        }
    }

    #[test]
    fn other_names_are_not_configuration() {
        for name in [
            "appsettings..json",
            "appsettings.json.bak",
            "appsettings.jsonc",
            "appsettingsX.json",
            "web..config",
            "web.config.bak",
            "webapp.config",
            "myapp.config",
            "nuget.config",
            "package.json",
            "tsconfig.json",
            "",
        ] {
            assert_eq!(language_of(name), None, "{name}");
        }
    }
}
