//! Which file names are dependency manifests. Matched on the last segment of a path; never a
//! path under `node_modules`.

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
    /// `package.json`.
    NpmManifest,
    /// `package-lock.json` and `npm-shrinkwrap.json`.
    NpmLock,
}

/// The names of the formats above, for matching and for naming skipped entries.
pub const MANIFEST_NAMES: [(NamePattern, ManifestFormat); 11] = [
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
    (
        NamePattern::Exact("package.json"),
        ManifestFormat::NpmManifest,
    ),
    (
        NamePattern::Exact("package-lock.json"),
        ManifestFormat::NpmLock,
    ),
    (
        NamePattern::Exact("npm-shrinkwrap.json"),
        ManifestFormat::NpmLock,
    ),
];

/// A folder whose manifests belong to installed packages, never to the scanned project.
const INSTALLED_PACKAGES: &str = "node_modules";

/// True when a folder of `path` (not its file name) is `node_modules`, in any letter case.
fn is_installed_package_path(path: &str) -> bool {
    path.rsplit('/')
        .skip(1)
        .any(|segment| segment.eq_ignore_ascii_case(INSTALLED_PACKAGES))
}

impl ManifestFormat {
    /// The format of the file at `path`, or `None`. A file under a `node_modules` folder is
    /// never a manifest of the project, whatever the excludes.
    #[must_use]
    pub fn of_path(path: &str) -> Option<Self> {
        if is_installed_package_path(path) {
            return None;
        }
        Self::of_name(path)
    }

    /// True for a file with a manifest name under a `node_modules` folder: it belongs to an
    /// installed package, so it is neither read nor named when the walker skips it.
    #[must_use]
    pub fn is_installed_package_manifest(path: &str) -> bool {
        is_installed_package_path(path) && Self::of_name(path).is_some()
    }

    fn of_name(path: &str) -> Option<Self> {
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
            Self::NpmManifest | Self::NpmLock => PackageType::Npm,
        }
    }

    /// True when `--lang` (empty means all) selects this format.
    #[must_use]
    pub fn selected_by(self, languages: &[Language]) -> bool {
        selects(languages, self.package_type())
    }
}
