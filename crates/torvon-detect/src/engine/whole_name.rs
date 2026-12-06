//! A pattern that must match a whole name, in any letter case: `algorithm_match` and the family
//! patterns share this meaning.

use regex::bytes::{Regex, RegexBuilder};
use torvon_rules::SCANNER_REGEX_SIZE_LIMIT;

/// `None` when `expression` does not compile within the size limit.
pub(super) fn whole_name_regex(expression: &str) -> Option<Regex> {
    RegexBuilder::new(&format!("^(?:{expression})$"))
        .case_insensitive(true)
        .size_limit(SCANNER_REGEX_SIZE_LIMIT)
        .build()
        .ok()
}
