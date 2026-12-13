//! Fixed limits for rule text, so no input can exhaust memory or time.
//!
//! Rules are trusted build input today, but the loader is built as if they were not.

/// Largest rule file accepted, in bytes. A real file is a few tens of KiB.
pub const MAX_FILE_BYTES: usize = 1024 * 1024;

/// Most rules in one file. The built-in catalogue is far smaller.
pub const MAX_RULES_PER_FILE: usize = 500;

/// Longest rule id, in characters.
pub(crate) const MAX_ID_CHARS: usize = 80;

/// Longest free-text field (recommendation, one reference, one context word), in characters.
pub const MAX_TEXT_CHARS: usize = 4096;

/// Longest rule title, in characters: a list of alerts shows it on one line.
pub(crate) const MAX_TITLE_CHARS: usize = 80;

/// Longest pattern expression, in characters. A rule that names many classes or algorithms
/// in one regular expression needs room; rule files are build input, not user input.
pub(crate) const MAX_PATTERN_CHARS: usize = 16_384;

/// Longest context word, in characters.
pub(crate) const MAX_CONTEXT_WORD_CHARS: usize = 80;

/// Largest key size, in bits, a size band may name.
pub(crate) const MAX_KEY_SIZE_BITS: u32 = 65_536;

/// Most `[[rule.by_algorithm]]` entries in one rule.
pub(crate) const MAX_VARIANTS: usize = 32;

/// Most entries in one list (examples, references, context words).
pub const MAX_LIST_ITEMS: usize = 32;

/// Most problems reported for one load; the rest are only counted.
pub const MAX_PROBLEMS: usize = 50;

/// Largest compiled size, in bytes, of one regular expression. The loader does not compile;
/// the catalogue tests and the scanner use this same value, so a rule that loads can run.
pub const SCANNER_REGEX_SIZE_LIMIT: usize = 1024 * 1024;

/// Deepest nesting a regular expression may have, so parsing cannot run away.
pub const REGEX_NEST_LIMIT: u32 = 64;
