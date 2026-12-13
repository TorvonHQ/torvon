//! Reads one manifest: parse, take the declarations, keep the known libraries, within the
//! limits of a file.

use std::collections::HashSet;

use torvon_cbom::{IncompleteReason, PackageType};
use tree_sitter::Node;

use super::catalogue::{LibraryCatalogue, LibraryMatch};
use super::declaration::Declaration;
use super::format::ManifestFormat;
use super::xml::{elements, Element};
use super::{
    dotnet_project, gradle, gradle_lexer, npm_lock, npm_manifest, nuget_lock, pom, version_catalog,
};
use crate::engine::{parse_within, FileClock, Limits};
use crate::language::{grammar, SourceLanguage};

const BYTE_ORDER_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];

/// The declaration an XML element makes, if any.
type XmlDeclaration = for<'t> fn(Element<'t>) -> Option<Declaration>;

/// What the declarations of a file are checked against.
struct Wanted<'a> {
    catalogue: &'a LibraryCatalogue,
    package_type: PackageType,
    limits: &'a Limits,
    clock: &'a FileClock,
}

/// What one manifest gave.
#[derive(Debug, Default)]
pub struct ManifestReading {
    /// One per package, version and relation, at the first line.
    pub libraries: Vec<LibraryMatch>,
    /// Why the file was not read completely, when it was not.
    pub stopped: Option<IncompleteReason>,
}

impl ManifestReading {
    /// Reads `bytes` as a manifest of `format`. Never panics on hostile input.
    #[must_use]
    pub fn of(
        format: ManifestFormat,
        bytes: &[u8],
        catalogue: &LibraryCatalogue,
        limits: &Limits,
    ) -> Self {
        let source = bytes.strip_prefix(BYTE_ORDER_MARK).unwrap_or(bytes);
        let clock = FileClock::start(limits);
        let wanted = Wanted {
            catalogue,
            package_type: format.package_type(),
            limits,
            clock: &clock,
        };
        // One arm per format: how its declarations are found.
        match format {
            ManifestFormat::VersionCatalog => Self::of_catalog(source, &wanted),
            ManifestFormat::GradleScript => Self::of_script(source, &wanted),
            ManifestFormat::NugetLock => {
                Self::of_tree(SourceLanguage::Json, source, &wanted, |reading, root| {
                    let found = nuget_lock::declarations(root, source);
                    reading.keep(found.into_iter().map(Some), &wanted);
                })
            }
            ManifestFormat::NpmManifest => {
                Self::of_tree(SourceLanguage::Json, source, &wanted, |reading, root| {
                    reading.keep(npm_manifest::declarations(root, source), &wanted);
                })
            }
            ManifestFormat::NpmLock => {
                Self::of_tree(SourceLanguage::Json, source, &wanted, |reading, root| {
                    reading.keep(npm_lock::declarations(root, source), &wanted);
                })
            }
            ManifestFormat::MavenPom => {
                Self::of_tree(SourceLanguage::Xml, source, &wanted, |reading, root| {
                    reading.keep(pom::declarations(root, source), &wanted);
                })
            }
            ManifestFormat::CsharpProject => {
                Self::of_elements(source, &wanted, dotnet_project::reference)
            }
            ManifestFormat::PackagesConfig => {
                Self::of_elements(source, &wanted, dotnet_project::pinned)
            }
            ManifestFormat::CentralPackages => {
                Self::of_elements(source, &wanted, dotnet_project::central)
            }
        }
    }

    /// An XML file whose declarations are single elements.
    fn of_elements(source: &[u8], wanted: &Wanted<'_>, declared: XmlDeclaration) -> Self {
        Self::of_tree(SourceLanguage::Xml, source, wanted, |reading, root| {
            reading.keep(elements(root, source).map(declared), wanted);
        })
    }

    /// Parses with a grammar, lets `read` take the declarations and notes parse errors.
    fn of_tree(
        language: SourceLanguage,
        source: &[u8],
        wanted: &Wanted<'_>,
        read: impl FnOnce(&mut Self, Node<'_>),
    ) -> Self {
        let Some(tree) = parse_within(&grammar(language), source, wanted.clock) else {
            return Self::unparsed(wanted.clock);
        };
        let root = tree.root_node();
        let mut reading = Self::default();
        read(&mut reading, root);
        if root.has_error() {
            reading
                .stopped
                .get_or_insert(IncompleteReason::ParseUnfinished);
        }
        reading
    }

    fn of_catalog(source: &[u8], wanted: &Wanted<'_>) -> Self {
        let parsed = std::str::from_utf8(source)
            .ok()
            .and_then(version_catalog::declarations);
        let Some(found) = parsed else {
            return Self::unparsed(wanted.clock);
        };
        let mut reading = Self::default();
        reading.keep(found.into_iter().map(Some), wanted);
        reading.out_of_time(wanted.clock);
        reading
    }

    /// A Gradle script. One that is not text, or leaves something open, is unfinished.
    fn of_script(source: &[u8], wanted: &Wanted<'_>) -> Self {
        let Ok(text) = std::str::from_utf8(source) else {
            return Self::unparsed(wanted.clock);
        };
        let (tokens, closed) = gradle_lexer::tokens(text);
        let (found, balanced) = gradle::declarations(&tokens);
        let mut reading = Self::default();
        reading.keep(found.into_iter().map(Some), wanted);
        reading.out_of_time(wanted.clock);
        if !(closed && balanced) {
            reading
                .stopped
                .get_or_insert(IncompleteReason::ParseUnfinished);
        }
        reading
    }

    /// Readers without their own clock checks are named here, even with nothing found.
    fn out_of_time(&mut self, clock: &FileClock) {
        if clock.expired() {
            self.stopped.get_or_insert(IncompleteReason::TimeLimit);
        }
    }

    fn unparsed(clock: &FileClock) -> Self {
        let reason = if clock.expired() {
            IncompleteReason::TimeLimit
        } else {
            IncompleteReason::ParseUnfinished
        };
        Self {
            libraries: Vec::new(),
            stopped: Some(reason),
        }
    }

    /// Takes one step per element or entry, so the clock also bounds what is not listed.
    fn keep(&mut self, steps: impl Iterator<Item = Option<Declaration>>, wanted: &Wanted<'_>) {
        let mut seen = HashSet::new();
        for step in steps {
            if wanted.clock.expired() {
                self.stopped = Some(IncompleteReason::TimeLimit);
                break;
            }
            let Some(found) =
                step.and_then(|declared| wanted.catalogue.find(wanted.package_type, declared))
            else {
                continue;
            };
            let identity = (
                found.package.clone(),
                found.resolved_version.clone(),
                found.version_spec.clone(),
                found.relation.as_str(),
            );
            if !seen.insert(identity) {
                continue;
            }
            if self.libraries.len() >= wanted.limits.matches {
                self.stopped = Some(IncompleteReason::MatchLimit);
                break;
            }
            self.libraries.push(found);
        }
    }
}
