//! A known library declared in a dependency manifest. No cryptographic asset was
//! observed, so it is not a `Finding` about one.

use super::contract_error::ContractError;
use super::finding::Context;
use super::location::Location;
use super::string_enum::string_enum;

string_enum! {
    /// Which package manager the identifier belongs to.
    PackageType {
        /// Maven coordinates, `group:artifact`.
        Maven => "maven",
        /// An npm package name, with its scope when it has one.
        Npm => "npm",
        /// A `NuGet` package id.
        Nuget => "nuget",
    }
}

string_enum! {
    /// How the project comes to depend on the library.
    Relation {
        /// Declared by the project.
        Direct => "direct",
        /// Brought in by another dependency.
        Transitive => "transitive",
        /// The file does not say.
        Unknown => "unknown",
    }
}

/// Longest package identifier or version text, in bytes.
const MAX_TEXT_BYTES: usize = 1024;
/// Characters of registry addresses and credentials, never part of a version.
const ADDRESS_MARKS: [char; 4] = [':', '/', '\\', '@'];

/// A library declared at one file and line. Its severity is always informational.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryFinding {
    /// Stable identifier of the library entry that matched.
    pub rule_id: String,
    /// Package manager of the identifier.
    pub package_type: PackageType,
    /// Package identifier as the catalogue spells it.
    pub package: String,
    /// Exact version, only when a lock file or a pinned list resolves it.
    pub resolved_version: Option<String>,
    /// Version text as a manifest wrote it.
    pub version_spec: Option<String>,
    /// Direct, transitive or not known.
    pub relation: Relation,
    /// Where it is declared.
    pub location: Location,
    /// Catalogue text on what to do; may be empty.
    pub recommendation: String,
    /// Production code or test code.
    pub context: Context,
}

impl LibraryFinding {
    /// Checks the rules a library finding must meet by itself.
    pub fn check(&self) -> Result<(), ContractError> {
        if self.rule_id.trim().is_empty() {
            return Err(ContractError::EmptyRuleId);
        }
        self.check_package()?;
        let versions = [&self.resolved_version, &self.version_spec];
        let bad = |text: &String| {
            text.is_empty() || text.len() > MAX_TEXT_BYTES || text.contains(ADDRESS_MARKS)
        };
        if versions.into_iter().flatten().any(bad) {
            return Err(ContractError::BadVersionText);
        }
        Ok(())
    }

    fn check_package(&self) -> Result<(), ContractError> {
        let (group, name) = self.group_and_name();
        let group_missing = match self.package_type {
            PackageType::Maven => group.is_none(),
            PackageType::Npm => self.package.starts_with('@') && group.is_none(),
            PackageType::Nuget => false,
        };
        let empty_group = matches!(group, Some("" | "@"));
        let too_long = self.package.len() > MAX_TEXT_BYTES;
        if name.is_empty() || empty_group || group_missing || too_long {
            return Err(ContractError::BadPackageName);
        }
        Ok(())
    }

    /// The identifier split into its namespace, when it has one, and its name.
    pub fn group_and_name(&self) -> (Option<&str>, &str) {
        let separator = match self.package_type {
            PackageType::Maven => Some(':'),
            PackageType::Npm if self.package.starts_with('@') => Some('/'),
            PackageType::Npm | PackageType::Nuget => None,
        };
        match separator.and_then(|mark| self.package.split_once(mark)) {
            Some((group, name)) => (Some(group), name),
            None => (None, &self.package),
        }
    }
}
