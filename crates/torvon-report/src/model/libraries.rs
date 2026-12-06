//! A declared library as a report lists it, and the order of the list.

use torvon_cbom::{CbomContent, Context, LibraryFinding, PackageType, Relation};

/// One declared library at one place. Holds no source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryView {
    /// Identifier of the catalogue entry.
    pub rule: String,
    /// Package manager of the identifier.
    pub package_type: PackageType,
    /// Package identifier.
    pub package: String,
    /// Exact version, when a lock file or pinned list resolves it.
    pub version: Option<String>,
    /// Version text as a manifest wrote it.
    pub version_spec: Option<String>,
    /// Direct, transitive or not known.
    pub relation: Relation,
    /// Production code or test code.
    pub context: Context,
    /// Path relative to the scanned root, `/` separated.
    pub file: String,
    /// Line, 1-based, when known.
    pub line: Option<u32>,
    /// What to do, in the catalogue's words.
    pub recommendation: String,
}

fn view(found: &LibraryFinding) -> LibraryView {
    LibraryView {
        rule: found.rule_id.clone(),
        package_type: found.package_type,
        package: found.package.clone(),
        version: found.resolved_version.clone(),
        version_spec: found.version_spec.clone(),
        relation: found.relation,
        context: found.context,
        file: found.location.file.clone(),
        line: found.location.line,
        recommendation: found.recommendation.clone(),
    }
}

/// The first `limit` libraries by file, line, rule, package and the other fields shown, and
/// how many were left out.
pub(super) fn sorted(content: &CbomContent, limit: usize) -> (Vec<LibraryView>, usize) {
    let mut found: Vec<&LibraryFinding> = content.libraries.iter().collect();
    found.sort_by_key(|library| {
        (
            &library.location,
            &library.rule_id,
            library.package_type.as_str(),
            &library.package,
            &library.resolved_version,
            &library.version_spec,
            library.relation.as_str(),
            library.context,
            &library.recommendation,
        )
    });
    let left_out = found.len().saturating_sub(limit);
    found.truncate(limit);
    (found.into_iter().map(view).collect(), left_out)
}
