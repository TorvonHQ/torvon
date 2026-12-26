//! The languages the engine can parse, and how a path says which one it is.

use torvon_rules::{ConfigGrammar, Language, Rule};

use super::config_names;

/// A language with a grammar in this build. Several grammars can serve one rule language:
/// TypeScript and TSX are two grammars of the rule language `ts`, because a query is bound to
/// one grammar and the TypeScript grammar does not read JSX.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SourceLanguage {
    /// Java, `.java`.
    Java,
    /// Go, `.go`.
    Go,
    /// TypeScript without JSX, `.ts`, `.mts`, `.cts`.
    Ts,
    /// TypeScript with JSX, `.tsx`.
    Tsx,
    /// JavaScript with JSX, `.js`, `.jsx`, `.mjs`, `.cjs`.
    Js,
    /// C#, `.cs`.
    Csharp,
    /// Terraform and `OpenTofu`, `.tf`, `.tofu`, `.tfvars`.
    Terraform,
    /// A JSON configuration file, known by name (`appsettings*.json`); no extension of its own.
    Json,
    /// An XML configuration file, known by name (`web.config`, `app.config`); no extension of its own.
    Xml,
}

/// What a path is to the scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    /// A source file in a language with a grammar.
    Source(SourceLanguage),
    /// A TypeScript declaration file: types only, never read or searched.
    Declaration,
    /// Anything else.
    Other,
}

/// File name endings of TypeScript declaration files.
const DECLARATION_ENDINGS: [&str; 3] = [".d.ts", ".d.mts", ".d.cts"];

impl SourceLanguage {
    /// Every language, in a fixed order.
    pub const ALL: [Self; 9] = [
        Self::Java,
        Self::Go,
        Self::Ts,
        Self::Tsx,
        Self::Js,
        Self::Csharp,
        Self::Terraform,
        Self::Json,
        Self::Xml,
    ];

    /// What the file at `path` is, decided by its name alone. Case-sensitive: `A.JAVA` is not
    /// Java. File content is never consulted.
    #[must_use]
    pub fn classify(path: &str) -> PathKind {
        let name = file_name(path);
        if DECLARATION_ENDINGS
            .iter()
            .any(|ending| name.ends_with(ending))
        {
            return PathKind::Declaration;
        }
        Self::of_name(name).map_or(PathKind::Other, PathKind::Source)
    }

    /// The language of the file at `path`; `None` for a declaration file and for any other
    /// kind of file.
    #[must_use]
    pub fn from_path(path: &str) -> Option<Self> {
        match Self::classify(path) {
            PathKind::Source(language) => Some(language),
            PathKind::Declaration | PathKind::Other => None,
        }
    }

    /// The grammar a path's extension names, even for a declaration file (`x.d.ts` gives
    /// `Ts`). This is what the `--lang` filter uses, so a file a run excludes is excluded
    /// whether or not it is a declaration file.
    #[must_use]
    pub fn grammar_of_name(path: &str) -> Option<Self> {
        Self::of_name(file_name(path))
    }

    /// A configuration name decides first; every other file is decided by its extension.
    fn of_name(name: &str) -> Option<Self> {
        config_names::language_of(name).or_else(|| Self::by_extension(name))
    }

    fn by_extension(name: &str) -> Option<Self> {
        let (_, extension) = name.rsplit_once('.')?;
        Self::ALL
            .into_iter()
            .find(|language| language.extensions().contains(&extension))
    }

    /// File extensions (without the dot) that this grammar reads.
    #[must_use]
    pub const fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Java => &["java"],
            Self::Go => &["go"],
            Self::Ts => &["ts", "mts", "cts"],
            Self::Tsx => &["tsx"],
            Self::Js => &["js", "jsx", "mjs", "cjs"],
            Self::Csharp => &["cs"],
            Self::Terraform => &["tf", "tofu", "tfvars"],
            Self::Json | Self::Xml => &[],
        }
    }

    /// Every extension that any grammar reads, in the order of [`Self::ALL`]. The command line
    /// names the entries the walker skipped by these.
    #[must_use]
    pub fn all_extensions() -> Vec<&'static str> {
        Self::ALL
            .into_iter()
            .flat_map(|language| language.extensions().iter().copied())
            .collect()
    }

    /// The language the rule files and `--lang` name for this grammar.
    #[must_use]
    pub const fn rules_language(self) -> Language {
        match self {
            Self::Java => Language::Java,
            Self::Go => Language::Go,
            Self::Ts | Self::Tsx => Language::Ts,
            Self::Js => Language::Js,
            Self::Terraform => Language::Terraform,
            Self::Csharp | Self::Json | Self::Xml => Language::Csharp,
        }
    }

    /// Every grammar that serves a rule language; empty when this build cannot parse it (Python).
    #[must_use]
    pub const fn grammars_of(language: Language) -> &'static [Self] {
        match language {
            Language::Java => &[Self::Java],
            Language::Go => &[Self::Go],
            Language::Ts => &[Self::Ts, Self::Tsx],
            Language::Js => &[Self::Js],
            Language::Csharp => &[Self::Csharp, Self::Json, Self::Xml],
            Language::Terraform => &[Self::Terraform],
            Language::Python => &[],
        }
    }

    /// The configuration grammar of a configuration language; `None` for code.
    #[must_use]
    pub const fn config_grammar(self) -> Option<ConfigGrammar> {
        match self {
            Self::Json => Some(ConfigGrammar::Json),
            Self::Xml => Some(ConfigGrammar::Xml),
            Self::Java
            | Self::Go
            | Self::Ts
            | Self::Tsx
            | Self::Js
            | Self::Csharp
            | Self::Terraform => None,
        }
    }

    /// True when `rule` is compiled into the engine of this language: same rule language, and
    /// the same configuration grammar (none for a code grammar).
    #[must_use]
    pub fn takes(self, rule: &Rule) -> bool {
        rule.language == self.rules_language() && rule.grammar == self.config_grammar()
    }

    /// The text used in the CBOM and in messages: `java`, `go`, `ts`, `js`, `csharp` or
    /// `terraform`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.rules_language().as_str()
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

#[cfg(test)]
#[path = "source_language_tests.rs"]
mod tests;
