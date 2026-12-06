//! Library matches to the contract: one library finding per match.

use torvon_cbom::{LibraryFinding, Location};

use crate::analysis::ReadManifest;

/// The library findings of `manifests`, which must be in the order the source listed them.
#[must_use]
pub fn libraries(manifests: &[ReadManifest]) -> Vec<LibraryFinding> {
    let mut found = Vec::new();
    for manifest in manifests {
        for matched in &manifest.reading.libraries {
            found.push(LibraryFinding {
                rule_id: matched.library.id.clone(),
                package_type: matched.library.package_type,
                package: matched.package.clone(),
                resolved_version: matched.resolved_version.clone(),
                version_spec: matched.version_spec.clone(),
                relation: matched.relation,
                location: Location::new(manifest.path.as_str(), Some(matched.line)),
                recommendation: matched.library.recommendation.clone(),
                context: manifest.context,
            });
        }
    }
    found
}
