//! Checks on single values of a library that the shape alone cannot make.

use torvon_cbom::PackageType;

/// Longest package identifier, in characters.
const MAX_PACKAGE_CHARS: usize = 200;
/// Top folder of library examples, relative to the corpus root.
const EXAMPLE_FOLDER: &str = "libraries";

/// Whether `file` is a manifest or lock file of this package type.
fn is_manifest_name(file: &str, package_type: PackageType) -> bool {
    let names: &[&str] = match package_type {
        PackageType::Maven => &[
            "pom.xml",
            "build.gradle",
            "build.gradle.kts",
            "libs.versions.toml",
        ],
        PackageType::Npm => &[
            "package.json",
            "package-lock.json",
            "yarn.lock",
            "pnpm-lock.yaml",
        ],
        PackageType::Nuget => &[
            "packages.config",
            "packages.lock.json",
            "Directory.Packages.props",
        ],
    };
    names.contains(&file) || (package_type == PackageType::Nuget && file.ends_with(".csproj"))
}

/// Why a package identifier was refused, or `None` when it has the shape of its type.
pub(crate) fn package_fault(package: &str, package_type: PackageType) -> Option<&'static str> {
    if package.is_empty() || package.chars().count() > MAX_PACKAGE_CHARS {
        return Some("is empty or too long");
    }
    if package.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Some("must not hold spaces");
    }
    let well_formed = match package_type {
        PackageType::Maven => package
            .split_once(':')
            .is_some_and(|(group, name)| is_part(group) && is_part(name)),
        PackageType::Npm => match package.strip_prefix('@') {
            Some(scoped) => scoped
                .split_once('/')
                .is_some_and(|(scope, name)| is_part(scope) && is_part(name)),
            None => is_part(package),
        },
        PackageType::Nuget => is_part(package),
    };
    (!well_formed).then_some("does not have the shape of its package type")
}

fn is_part(text: &str) -> bool {
    !text.is_empty() && !text.contains([':', '/', '\\', '@'])
}

/// Why an example path of a library was refused. It is
/// `libraries/<id>/(positive|negative)-NN/<manifest file name>`.
pub(crate) fn library_example_fault(
    path: &str,
    (id, package_type): (&str, PackageType),
    list: &str,
) -> Option<&'static str> {
    let parts: Vec<&str> = path.split('/').collect();
    let [folder, library, case, file] = parts.as_slice() else {
        return Some("must be libraries/<id>/<case>/<file>");
    };
    if *folder != EXAMPLE_FOLDER || *library != id {
        return Some("must sit in libraries/ under a folder named for the library");
    }
    let numbered = case
        .strip_prefix(list)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|n| n.len() == 2 && n.bytes().all(|b| b.is_ascii_digit()));
    if !numbered {
        return Some("must be numbered positive-NN or negative-NN to match its list");
    }
    (!is_manifest_name(file, package_type)).then_some("is not a manifest of its package type")
}
