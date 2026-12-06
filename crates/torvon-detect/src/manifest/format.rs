//! Which file names are dependency manifests. Matched on the last segment of a path.

use torvon_cbom::PackageType;
use torvon_rules::{selects, Language};
use torvon_vfs::NamePattern;

/// A manifest format this build reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestFormat {
    /// `*.csproj`.
    CsharpProject,
    /// `packages.config`.
    PackagesConfig,
    /// `Directory.Packages.props`.
    CentralPackages,
    /// `packages.lock.json`.
    NugetLock,
    /// `pom.xml`.
    MavenPom,
    /// `libs.versions.toml`.
    VersionCatalog,
    /// `build.gradle` and `build.gradle.kts`.
    GradleScript,
}

/// The names of the formats above, for matching and for naming skipped entries.
pub const MANIFEST_NAMES: [(NamePattern, ManifestFormat); 8] = [
    (
        NamePattern::Exact("build.gradle"),
        ManifestFormat::GradleScript,
    ),
    (
        NamePattern::Exact("build.gradle.kts"),
        ManifestFormat::GradleScript,
    ),
    (NamePattern::Exact("pom.xml"), ManifestFormat::MavenPom),
    (
        NamePattern::Exact("libs.versions.toml"),
        ManifestFormat::VersionCatalog,
    ),
    (
        NamePattern::Infix {
            prefix: "",
            suffix: ".csproj",
        },
        ManifestFormat::CsharpProject,
    ),
    (
        NamePattern::Exact("packages.config"),
        ManifestFormat::PackagesConfig,
    ),
    (
        NamePattern::Exact("Directory.Packages.props"),
        ManifestFormat::CentralPackages,
    ),
    (
        NamePattern::Exact("packages.lock.json"),
        ManifestFormat::NugetLock,
    ),
];

impl ManifestFormat {
    /// The format of the file at `path`, or `None`.
    #[must_use]
    pub fn of_path(path: &str) -> Option<Self> {
        let name = path.rsplit('/').next().unwrap_or(path);
        MANIFEST_NAMES
            .iter()
            .find(|(pattern, _)| pattern.matches(name))
            .map(|(_, format)| *format)
    }

    /// The package manager of the identifiers it declares.
    #[must_use]
    pub const fn package_type(self) -> PackageType {
        match self {
            Self::CsharpProject
            | Self::PackagesConfig
            | Self::CentralPackages
            | Self::NugetLock => PackageType::Nuget,
            Self::MavenPom | Self::VersionCatalog | Self::GradleScript => PackageType::Maven,
        }
    }

    /// True when `--lang` (empty means all) selects this format.
    #[must_use]
    pub fn selected_by(self, languages: &[Language]) -> bool {
        selects(languages, self.package_type())
    }
}
