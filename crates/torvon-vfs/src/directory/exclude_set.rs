//! Which paths a walk never enters: default folders, user globs, the output directory.

use std::path::{Path, PathBuf};

use globset::{Glob, GlobSet, GlobSetBuilder};

use super::source_error::SourceError;

const DEFAULT_FOLDERS: [&str; 7] = [
    ".git",
    ".terraform",
    "node_modules",
    "vendor",
    "target",
    "bin",
    "obj",
];

/// The reasons to leave a path alone, checked before a directory is opened.
#[derive(Debug, Clone)]
pub struct ExcludeSet {
    default_folders: bool,
    globs: GlobSet,
    output_dir: Option<PathBuf>,
}

impl ExcludeSet {
    /// Builds the set. `globs` match the path relative to the root, `/` separated.
    /// A malformed glob fails here, before any walking.
    pub fn new(
        default_folders: bool,
        globs: &[String],
        output_dir: Option<&Path>,
    ) -> Result<Self, SourceError> {
        let mut builder = GlobSetBuilder::new();
        for pattern in globs {
            let glob = Glob::new(pattern).map_err(|_| SourceError::BadExcludeGlob)?;
            builder.add(glob);
        }
        let globs = builder.build().map_err(|_| SourceError::BadExcludeGlob)?;
        Ok(Self {
            default_folders,
            globs,
            output_dir: output_dir.map(resolve_absolute),
        })
    }

    /// The first pattern that is not a valid glob, so a caller can name it. Runs only
    /// after `new` failed.
    #[must_use]
    pub fn first_invalid(globs: &[String]) -> Option<&String> {
        globs.iter().find(|glob| Glob::new(glob).is_err())
    }

    /// True when the entry must be skipped without being read or entered.
    pub(crate) fn excludes(&self, relative: &str, absolute: &Path, is_dir: bool) -> bool {
        if is_dir && self.is_default_folder(relative) {
            return true;
        }
        if is_dir && self.output_dir.as_deref() == Some(absolute) {
            return true;
        }
        self.globs.is_match(relative)
    }

    fn is_default_folder(&self, relative: &str) -> bool {
        let name = relative.rsplit('/').next().unwrap_or(relative);
        self.default_folders && DEFAULT_FOLDERS.contains(&name)
    }
}

/// Resolves a path that may not exist yet: the nearest existing parent is made
/// canonical and the missing parts are appended.
fn resolve_absolute(path: &Path) -> PathBuf {
    let mut missing = Vec::new();
    let mut current = path.to_path_buf();
    loop {
        let probe = if current.as_os_str().is_empty() {
            Path::new(".")
        } else {
            current.as_path()
        };
        if let Ok(resolved) = probe.canonicalize() {
            return missing
                .iter()
                .rev()
                .fold(resolved, |acc, part| acc.join(part));
        }
        let Some(name) = current.file_name().map(ToOwned::to_owned) else {
            return path.to_path_buf();
        };
        missing.push(name);
        if !current.pop() {
            return path.to_path_buf();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(defaults: bool, globs: &[&str]) -> ExcludeSet {
        let globs: Vec<String> = globs.iter().map(ToString::to_string).collect();
        ExcludeSet::new(defaults, &globs, None).expect("valid")
    }

    #[test]
    fn a_default_folder_is_excluded_at_any_depth_but_a_file_of_that_name_is_not() {
        let excludes = set(true, &[]);
        let any = Path::new("x");
        assert!(excludes.excludes("node_modules", any, true));
        assert!(excludes.excludes("a/b/vendor", any, true));
        assert!(!excludes.excludes("bin", any, false));
        assert!(!excludes.excludes("binary", any, true));
    }

    #[test]
    fn the_first_invalid_glob_is_named() {
        let globs = ["*.ok".to_string(), "[bad".to_string(), "[worse".to_string()];
        assert_eq!(ExcludeSet::first_invalid(&globs), Some(&globs[1]));
        assert_eq!(ExcludeSet::first_invalid(&globs[..1]), None);
    }

    #[test]
    fn defaults_can_be_turned_off() {
        assert!(!set(false, &[]).excludes("target", Path::new("x"), true));
    }

    #[test]
    fn globs_match_the_relative_path() {
        let excludes = set(false, &["*.pem", "docs/**"]);
        let any = Path::new("x");
        assert!(excludes.excludes("a/b/key.pem", any, false));
        assert!(excludes.excludes("docs/a/b.md", any, false));
        assert!(!excludes.excludes("src/docs.md", any, false));
    }

    #[test]
    fn a_missing_output_directory_resolves_below_its_existing_parent() {
        let dir = std::env::temp_dir();
        let wanted = dir.join("torvon-not-created-yet").join("report");
        let excludes = ExcludeSet::new(false, &[], Some(&wanted)).expect("valid");
        let expected = dir
            .canonicalize()
            .expect("temp dir exists")
            .join("torvon-not-created-yet")
            .join("report");
        assert!(excludes.excludes("report", &expected, true));
        assert!(!excludes.excludes("report", &expected, false));
    }
}
