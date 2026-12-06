//! What the walker names when it skips an entry: every source extension, every directory,
//! every configuration file name and every manifest name.

use torvon_vfs::{NamePattern, SkipNaming};

use crate::language::{config_name_patterns, SourceLanguage};
use crate::manifest::MANIFEST_NAMES;

/// The naming the command line gives the walker.
#[must_use]
pub fn skip_naming() -> SkipNaming {
    let patterns: Vec<NamePattern> = config_name_patterns()
        .chain(MANIFEST_NAMES.iter().map(|(pattern, _)| *pattern))
        .collect();
    SkipNaming::sources(&SourceLanguage::all_extensions()).with_names(&patterns)
}
