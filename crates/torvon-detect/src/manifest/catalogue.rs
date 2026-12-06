//! The known libraries, looked up by exact package identifier.

use std::collections::HashMap;
use std::sync::Arc;

use torvon_cbom::{PackageType, Relation};
use torvon_rules::Library;

use super::declaration::Declaration;

/// A declaration of a known library.
#[derive(Debug, Clone)]
pub struct LibraryMatch {
    /// The catalogue entry.
    pub library: Arc<Library>,
    /// The identifier as the catalogue spells it.
    pub package: String,
    /// Exact version, when the file resolves it.
    pub resolved_version: Option<String>,
    /// Version text as written.
    pub version_spec: Option<String>,
    /// Direct, transitive or not known.
    pub relation: Relation,
    /// 1-based line.
    pub line: u32,
}

/// Package identifiers to catalogue entries. `NuGet` identifiers ignore letter case.
#[derive(Debug, Default)]
pub struct LibraryCatalogue {
    entries: HashMap<(&'static str, String), (Arc<Library>, String)>,
}

fn key(package_type: PackageType, package: &str) -> (&'static str, String) {
    let package = match package_type {
        PackageType::Nuget => package.to_ascii_lowercase(),
        PackageType::Maven | PackageType::Npm => package.to_string(),
    };
    (package_type.as_str(), package)
}

impl LibraryCatalogue {
    /// Indexes `libraries`; the loader has already refused a package listed twice.
    #[must_use]
    pub fn new(libraries: &[Library]) -> Self {
        let mut entries = HashMap::new();
        for library in libraries {
            let shared = Arc::new(library.clone());
            for package in &library.packages {
                entries.insert(
                    key(library.package_type, package),
                    (Arc::clone(&shared), package.clone()),
                );
            }
        }
        Self { entries }
    }

    /// True when some library of this package type is known; otherwise no manifest of it is
    /// read.
    #[must_use]
    pub fn knows(&self, package_type: PackageType) -> bool {
        self.entries
            .keys()
            .any(|(kind, _)| *kind == package_type.as_str())
    }

    pub(super) fn find(
        &self,
        package_type: PackageType,
        declared: Declaration,
    ) -> Option<LibraryMatch> {
        let (library, package) = self.entries.get(&key(package_type, &declared.package))?;
        Some(LibraryMatch {
            library: Arc::clone(library),
            package: package.clone(),
            resolved_version: declared.resolved_version,
            version_spec: declared.version_spec,
            relation: declared.relation,
            line: declared.line,
        })
    }
}
