//! Turns raw `[[library]]` tables into validated libraries, and refuses a package that
//! two entries claim.

use std::collections::HashMap;

use toml::Table;
use torvon_cbom::PackageType;

use crate::library::Library;
use crate::library_check::{library_example_fault, package_fault};
use crate::rule_fields::{label_of, Presence, Reader};
use crate::rule_limits::MAX_ID_CHARS;
use crate::rule_problem::{echo, ProblemKind, RuleProblem};
use crate::rule_text::RawRule;

const LIBRARY_FIELDS: [&str; 7] = [
    "id",
    "package-type",
    "name",
    "packages",
    "recommendation",
    "positive",
    "negative",
];

/// Builds the library, or returns every problem found in it.
pub(crate) fn build_library(source: &str, raw: &RawRule) -> Result<Library, Vec<RuleProblem>> {
    let mut reader = Reader {
        source,
        label: label_of(raw, "library"),
        line: raw.line,
        prefix: "",
        problems: Vec::new(),
    };
    match read_library(&mut reader, &raw.table) {
        Some(library) if reader.problems.is_empty() => Ok(library),
        _ => Err(reader.problems),
    }
}

/// Reads every field before giving up, so all problems of the library are found.
fn read_library(reader: &mut Reader, table: &Table) -> Option<Library> {
    reader.refuse_unknown(table, &LIBRARY_FIELDS);
    let id = reader.id(table);
    let package_type = reader.choice::<PackageType>(table, "package-type", Presence::Required);
    let name = name(reader, table);
    let packages = packages(reader, table, package_type);
    let recommendation = reader.recommendation(table);
    let mut examples = |list: &str| {
        let owner = id.as_deref()?;
        let kind = package_type?;
        reader.examples(table, list, |path| {
            library_example_fault(path, (owner, kind), list)
        })
    };
    let positive = examples("positive");
    let negative = examples("negative");
    Some(Library {
        id: id?,
        package_type: package_type?,
        name: name?,
        packages: packages?,
        recommendation: recommendation?,
        positive: positive?,
        negative: negative?,
    })
}

/// The name shown to a person: not blank and free of control characters.
fn name(reader: &mut Reader, table: &Table) -> Option<String> {
    let text = reader.text(table, "name", MAX_ID_CHARS, Presence::Required)?;
    if text.trim().is_empty() || text.chars().any(char::is_control) {
        reader.flag("name", ProblemKind::BadValue, "must be printable text");
        return None;
    }
    Some(text.trim().to_string())
}

fn packages(
    reader: &mut Reader,
    table: &Table,
    package_type: Option<PackageType>,
) -> Option<Vec<String>> {
    let list = reader.list(table, "packages", Presence::Required)?;
    if list.is_empty() {
        reader.flag(
            "packages",
            ProblemKind::BadValue,
            "needs at least one package",
        );
        return None;
    }
    let package_type = package_type?;
    let mut sound = true;
    for package in &list {
        if let Some(why) = package_fault(package, package_type) {
            let detail = format!("package {}: {why}", echo(package));
            reader.flag("packages", ProblemKind::BadValue, detail);
            sound = false;
        }
    }
    sound.then_some(list)
}

/// One problem for each package listed again. `NuGet` ids ignore letter case.
pub(crate) fn repeated_packages(libraries: &[(String, Library)]) -> Vec<RuleProblem> {
    let mut first_seen: HashMap<(&str, String), &str> = HashMap::new();
    let mut problems = Vec::new();
    for (source, library) in libraries {
        let kind = library.package_type.as_str();
        for package in &library.packages {
            let key = match library.package_type {
                PackageType::Nuget => package.to_ascii_lowercase(),
                PackageType::Maven | PackageType::Npm => package.clone(),
            };
            if let Some(first) = first_seen.insert((kind, key), &library.id) {
                let detail = format!("package {} is also listed by {first}", echo(package));
                problems.push(RuleProblem::new(
                    source,
                    &library.id,
                    Some("packages"),
                    ProblemKind::DuplicateId,
                    detail,
                ));
            }
        }
    }
    problems
}
