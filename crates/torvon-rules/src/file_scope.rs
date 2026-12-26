//! Which files a rule runs on: a list of file names, `*.extension` entries and `prefix*suffix`
//! entries, matched against the last segment of a path.

use crate::config_grammar::ConfigGrammar;
use crate::rule::{Language, LetterCase};
use crate::scope_entry::ScopeEntry;

/// The most entries a scope may hold.
pub(crate) const MAX_SCOPE_ENTRIES: usize = 16;

impl Language {
    /// The file name extensions of the language.
    #[must_use]
    pub const fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Java => &["java"],
            Self::Go => &["go"],
            Self::Csharp => &["cs"],
            Self::Ts => &["ts", "tsx", "mts", "cts"],
            Self::Js => &["js", "jsx", "mjs", "cjs"],
            Self::Terraform => &["tf", "tofu", "tfvars"],
            Self::Python => &["py"],
        }
    }
}

/// What a scope must be able to match: the files of a language, or the files of a
/// configuration grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScopeTarget {
    /// A rule for the code grammars of a language.
    Language(Language),
    /// A rule for a configuration grammar.
    Grammar(ConfigGrammar),
}

impl ScopeTarget {
    const fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Language(language) => language.extensions(),
            Self::Grammar(grammar) => grammar.extensions(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScopeFault {
    TooMany,
    Entry(&'static str),
    WrongLanguage,
}

/// The files a rule runs on.
#[derive(Clone, PartialEq, Eq)]
pub struct FileScope {
    entries: Vec<String>,
    parsed: Vec<ScopeEntry>,
    case: LetterCase,
}

// Shows the entries as written, not their parsed form, so a listing of a rule stays readable.
#[allow(clippy::missing_fields_in_debug)] // `parsed` and `case` are derived from `entries` and the target
impl std::fmt::Debug for FileScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileScope")
            .field("entries", &self.entries)
            .finish()
    }
}

impl FileScope {
    /// The scope of a rule that writes none: every file with an extension of the language.
    #[must_use]
    pub fn default_for(language: Language) -> Self {
        let entries: Vec<String> = language
            .extensions()
            .iter()
            .map(|extension| format!("*.{extension}"))
            .collect();
        let parsed = entries
            .iter()
            .filter_map(|entry| ScopeEntry::parse(entry).ok())
            .collect();
        Self {
            entries,
            parsed,
            case: LetterCase::Exact,
        }
    }

    pub(crate) fn parse(entries: Vec<String>, target: ScopeTarget) -> Result<Self, ScopeFault> {
        if entries.len() > MAX_SCOPE_ENTRIES {
            return Err(ScopeFault::TooMany);
        }
        let mut parsed = Vec::with_capacity(entries.len());
        for entry in &entries {
            parsed.push(ScopeEntry::parse(entry).map_err(ScopeFault::Entry)?);
        }
        let can_match = parsed.iter().any(|entry| {
            entry
                .extension()
                .is_some_and(|e| target.extensions().contains(&e))
        });
        if !can_match {
            return Err(ScopeFault::WrongLanguage);
        }
        // Configuration names are read without regard to case (`Web.config`); code names keep it.
        let case = match target {
            ScopeTarget::Grammar(_) => LetterCase::Folded,
            ScopeTarget::Language(_) => LetterCase::Exact,
        };
        Ok(Self {
            entries,
            parsed,
            case,
        })
    }

    /// The entries, as written.
    #[must_use]
    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    /// True when the file at `path` (the last component is the file name) is in scope.
    #[must_use]
    pub fn matches(&self, path: &str) -> bool {
        let name = path.rsplit('/').next().unwrap_or(path);
        self.parsed
            .iter()
            .any(|entry| entry.matches(name, self.case))
    }
}

#[cfg(test)]
mod tests {
    use super::{FileScope, ScopeFault, ScopeTarget};
    use crate::config_grammar::ConfigGrammar;
    use crate::rule::Language;

    fn scope(entries: &[&str], language: Language) -> Result<FileScope, ScopeFault> {
        FileScope::parse(
            entries.iter().map(ToString::to_string).collect(),
            ScopeTarget::Language(language),
        )
    }

    #[test]
    fn the_default_scope_is_the_extensions_of_the_language() {
        let scope = FileScope::default_for(Language::Go);
        assert!(scope.matches("cmd/main.go"));
        assert!(!scope.matches("cmd/main.java"));
        assert!(FileScope::default_for(Language::Ts).matches("web/app.tsx"));
    }

    #[test]
    fn typescript_and_javascript_have_their_own_extensions() {
        assert_eq!(Language::Ts.extensions(), ["ts", "tsx", "mts", "cts"]);
        assert_eq!(Language::Js.extensions(), ["js", "jsx", "mjs", "cjs"]);
        let ts = FileScope::default_for(Language::Ts);
        assert!(ts.matches("a.ts") && ts.matches("a.mts") && ts.matches("a.cts"));
        assert!(!ts.matches("a.js") && !ts.matches("a.jsx"));
        let js = FileScope::default_for(Language::Js);
        assert!(js.matches("a.js") && js.matches("a.mjs") && js.matches("a.cjs"));
        assert!(!js.matches("a.ts") && !js.matches("a.tsx"));
    }

    #[test]
    fn a_wildcard_needs_a_name_before_the_extension() {
        let scope = scope(&["*.java"], Language::Java).expect("valid");
        assert!(scope.matches("A.java"));
        assert!(scope.matches("src/deep/A.java"));
        assert!(!scope.matches(".java"));
        assert!(!scope.matches("A.javax"));
    }

    #[test]
    fn an_exact_name_matches_only_that_file() {
        let scope = scope(&["Keys.java"], Language::Java).expect("valid");
        assert!(scope.matches("x/Keys.java"));
        assert!(!scope.matches("x/MyKeys.java"));
    }

    #[test]
    fn bad_entries_are_refused() {
        for entry in ["", " a.java", "src/a.java", "a\\b.java", "*", "*.", "*.j*"] {
            assert!(
                matches!(scope(&[entry], Language::Java), Err(ScopeFault::Entry(_))),
                "{entry:?}"
            );
        }
    }

    #[test]
    fn a_scope_for_another_language_is_refused() {
        assert_eq!(
            scope(&["*.py"], Language::Java),
            Err(ScopeFault::WrongLanguage)
        );
        assert_eq!(
            scope(&["Makefile"], Language::Go),
            Err(ScopeFault::WrongLanguage)
        );
    }

    #[test]
    fn too_many_entries_are_refused() {
        let many: Vec<String> = (0..17).map(|n| format!("A{n}.java")).collect();
        assert_eq!(
            FileScope::parse(many, ScopeTarget::Language(Language::Java)),
            Err(ScopeFault::TooMany)
        );
    }

    #[test]
    fn a_grammar_scope_needs_an_entry_that_can_match_its_files() {
        let json = ScopeTarget::Grammar(ConfigGrammar::Json);
        let xml = ScopeTarget::Grammar(ConfigGrammar::Xml);
        let entries = |list: &[&str]| list.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert!(
            FileScope::parse(entries(&["appsettings.json", "appsettings.*.json"]), json).is_ok()
        );
        assert!(
            FileScope::parse(entries(&["web.config", "web.*.config", "app.config"]), xml).is_ok()
        );
        assert_eq!(
            FileScope::parse(entries(&["Directory.build.xml"]), xml),
            Err(ScopeFault::WrongLanguage)
        );
        assert_eq!(
            FileScope::parse(entries(&["web.config"]), json),
            Err(ScopeFault::WrongLanguage)
        );
        assert_eq!(
            FileScope::parse(entries(&["appsettings.*.json"]), xml),
            Err(ScopeFault::WrongLanguage)
        );
        assert_eq!(
            FileScope::parse(entries(&["*.cs"]), json),
            Err(ScopeFault::WrongLanguage)
        );
    }

    #[test]
    fn a_configuration_scope_folds_letter_case_and_a_code_scope_does_not() {
        let xml = ScopeTarget::Grammar(ConfigGrammar::Xml);
        let config = FileScope::parse(vec!["web.config".to_string()], xml).expect("valid");
        assert!(config.matches("site/Web.config"));
        let code = scope(&["Keys.java"], Language::Java).expect("valid");
        assert!(code.matches("src/Keys.java"));
        assert!(!code.matches("src/keys.java"));
    }

    #[test]
    fn an_infix_entry_matches_environment_variants_and_the_exact_name_is_listed_beside_it() {
        let json = ScopeTarget::Grammar(ConfigGrammar::Json);
        let list = vec![
            "appsettings.json".to_string(),
            "appsettings.*.json".to_string(),
        ];
        let scope = FileScope::parse(list, json).expect("valid");
        assert!(scope.matches("appsettings.json"));
        assert!(scope.matches("src/Api/appsettings.Production.json"));
        assert!(!scope.matches("src/Api/appsettings.json.bak"));
        assert!(!scope.matches("package.json"));
    }
}
