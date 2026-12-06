//! The parallel walk: prune excluded directories, decide each entry, collect the files.
//!
//! Every entry that is not excluded ends in exactly one place: offered as a file,
//! counted as skipped under one reason, or a directory that is walked into.

use std::fs;
use std::path::Path;
use std::sync::mpsc;

use ignore::{DirEntry, WalkBuilder, WalkState};

use super::exclude_set::ExcludeSet;
use super::order::sort_by_path;
use super::skip_counters::{SharedCounters, SkipReason};
use super::skipped_entries::{SharedEntries, SkipNaming};
use super::source::SourceFile;
use super::walk_options::WalkLimits;

/// Where a walk records what it skips: a count for every skip, a name when asked for.
pub(crate) struct Skips<'a> {
    counters: &'a SharedCounters,
    entries: &'a SharedEntries,
    naming: &'a SkipNaming,
}

impl<'a> Skips<'a> {
    pub(crate) fn new(
        counters: &'a SharedCounters,
        entries: &'a SharedEntries,
        naming: &'a SkipNaming,
    ) -> Self {
        Self {
            counters,
            entries,
            naming,
        }
    }

    fn record(&self, relative: &str, is_dir: bool, reason: SkipReason) {
        self.counters.record(reason);
        if self.naming.names(relative, is_dir) {
            self.entries.push(relative, reason);
        }
    }
}

/// What a walk knows while it decides about each entry.
struct WalkContext<'a> {
    root: &'a Path,
    limits: &'a WalkLimits,
    excludes: &'a ExcludeSet,
    skips: &'a Skips<'a>,
}

/// Walks `root` (already canonical) and returns its files sorted by relative path.
pub(crate) fn walk(
    root: &Path,
    limits: &WalkLimits,
    excludes: &ExcludeSet,
    skips: &Skips<'_>,
) -> Vec<SourceFile> {
    let context = WalkContext {
        root,
        limits,
        excludes,
        skips,
    };
    let (sender, receiver) = mpsc::channel();
    // Git-aware and hidden-file filters are off: a scanned repository must not hide
    // its own files, and files such as `.env` matter to a cryptographic scan.
    let walker = WalkBuilder::new(root)
        .standard_filters(false)
        .follow_links(false)
        .build_parallel();
    walker.run(|| {
        let sender = sender.clone();
        let context = &context;
        Box::new(move |result| match result {
            Err(error) => {
                // A walk error is a directory that could not be listed; the path is named
                // when the error carries one, because sources may lie below it.
                let relative = error_path(&error)
                    .map(|path| relative_path(context.root, &path))
                    .unwrap_or_default();
                context
                    .skips
                    .record(&relative, true, SkipReason::Unreadable);
                WalkState::Continue
            }
            Ok(entry) => match decide(context, &entry) {
                Decision::Prune => WalkState::Skip,
                Decision::Offer(file) => {
                    // A send fails only if the receiver is gone, and it outlives the walk.
                    let _ = sender.send(file);
                    WalkState::Continue
                }
                Decision::Pass => WalkState::Continue,
            },
        })
    });
    drop(sender);
    let mut files: Vec<SourceFile> = receiver.into_iter().collect();
    sort_by_path(&mut files);
    files
}

enum Decision {
    /// Do not enter this directory.
    Prune,
    /// This entry is a file to analyze.
    Offer(SourceFile),
    /// Nothing to offer; keep walking.
    Pass,
}

fn decide(context: &WalkContext<'_>, entry: &DirEntry) -> Decision {
    if entry.depth() == 0 {
        return Decision::Pass;
    }
    let relative = relative_path(context.root, entry.path());
    let is_dir = entry.file_type().is_some_and(|kind| kind.is_dir());
    if context.excludes.excludes(&relative, entry.path(), is_dir) {
        return prune_if(is_dir);
    }
    let size = match classify(context, entry, is_dir) {
        Ok(size) => size,
        Err(reason) => {
            context.skips.record(&relative, is_dir, reason);
            return prune_if(is_dir);
        }
    };
    if is_dir {
        return Decision::Pass;
    }
    Decision::Offer(SourceFile {
        path: relative,
        size,
        absolute: entry.path().to_path_buf(),
    })
}

fn prune_if(is_dir: bool) -> Decision {
    if is_dir {
        Decision::Prune
    } else {
        Decision::Pass
    }
}

/// The size of an entry to keep (0 for a directory), or the one reason to skip it,
/// checked in the order of the data model: special, symlink, too deep, then too large
/// or unreadable. The size comes from one metadata call, made only for files.
fn classify(context: &WalkContext<'_>, entry: &DirEntry, is_dir: bool) -> Result<u64, SkipReason> {
    let Some(kind) = entry.file_type() else {
        return Ok(0);
    };
    if kind.is_symlink() {
        return Err(symlink_reason(context.root, entry.path()));
    }
    if !kind.is_dir() && !kind.is_file() {
        return Err(SkipReason::Special);
    }
    if entry.depth() > context.limits.max_depth {
        return Err(SkipReason::TooDeep);
    }
    if is_dir {
        return Ok(0);
    }
    match entry.metadata() {
        Err(_) => Err(SkipReason::Unreadable),
        Ok(metadata) if metadata.len() > context.limits.max_file_size => Err(SkipReason::TooLarge),
        Ok(metadata) => Ok(metadata.len()),
    }
}

/// A symlink is never followed; its target is resolved only to say where it points.
fn symlink_reason(root: &Path, link: &Path) -> SkipReason {
    match fs::canonicalize(link) {
        Ok(target) if target.starts_with(root) => SkipReason::Symlink,
        Ok(_) => SkipReason::SymlinkOutsideRoot,
        Err(_) => SkipReason::Unreadable,
    }
}

/// The path an error names, looking through the wrappers that add depth or line context.
fn error_path(error: &ignore::Error) -> Option<std::path::PathBuf> {
    match error {
        ignore::Error::WithPath { path, .. } => Some(path.clone()),
        ignore::Error::WithDepth { err, .. } | ignore::Error::WithLineNumber { err, .. } => {
            error_path(err)
        }
        ignore::Error::Partial(errors) => errors.iter().find_map(error_path),
        _ => None,
    }
}

fn relative_path(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}
