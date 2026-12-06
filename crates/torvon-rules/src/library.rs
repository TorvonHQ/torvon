//! A known library of dependency manifests, as data. It has no severity, track, status or
//! algorithm: finding one says only that it is declared.

use torvon_cbom::PackageType;

use crate::rule::Language;
use crate::text_enum::TextValue;

/// One validated `[[library]]` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    /// Unique among rules and libraries.
    pub id: String,
    /// Package manager of the identifiers.
    pub package_type: PackageType,
    /// Name shown to a person.
    pub name: String,
    /// Package identifiers that mean this library, matched whole.
    pub packages: Vec<String>,
    /// What to do about it.
    pub recommendation: String,
    /// Example files that declare it, relative to the corpus root.
    pub positive: Vec<String>,
    /// Example files that must not match, relative to the corpus root.
    pub negative: Vec<String>,
}

impl Library {
    /// True when a filter on `languages` (empty means all) keeps this library.
    #[must_use]
    pub fn selected_by(&self, languages: &[Language]) -> bool {
        selects(languages, self.package_type)
    }
}

/// True when `--lang` (empty means all) selects the manifests and libraries of `package_type`.
#[must_use]
pub fn selects(languages: &[Language], package_type: PackageType) -> bool {
    let served: &[Language] = match package_type {
        PackageType::Maven => &[Language::Java],
        PackageType::Npm => &[Language::Ts, Language::Js],
        PackageType::Nuget => &[Language::Csharp],
    };
    languages.is_empty() || served.iter().any(|language| languages.contains(language))
}

impl TextValue for PackageType {
    fn from_text(text: &str) -> Option<Self> {
        PackageType::parse(text)
    }

    fn text(self) -> &'static str {
        self.as_str()
    }

    fn all() -> &'static [Self] {
        PackageType::ALL
    }
}
