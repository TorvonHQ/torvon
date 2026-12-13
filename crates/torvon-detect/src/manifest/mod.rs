//! Dependency manifests: which files they are, what they declare and which declarations are
//! known libraries.
//!
//! Boundary: one file's name and bytes in, library declarations out. No filesystem, no
//! threads, no CBOM. Nothing is executed, resolved or downloaded, and no text of a file is
//! kept except a listed package name and a version that passes `version`.

mod catalogue;
mod declaration;
mod dotnet_project;
mod format;
mod gradle;
mod gradle_lexer;
mod json;
mod npm_lock;
mod npm_manifest;
mod nuget_lock;
mod pom;
mod reading;
mod version;
mod version_catalog;
mod xml;

pub use catalogue::LibraryCatalogue;
pub use format::{ManifestFormat, MANIFEST_NAMES};
pub use reading::ManifestReading;
