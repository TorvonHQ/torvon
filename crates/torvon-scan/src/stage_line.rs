//! The text of the stage lines `--verbose` prints. Plain ASCII, built from counts and fixed
//! file names only; deciding when and where to print is `stderr_progress`.

/// The rule set is loaded.
#[must_use]
pub fn rules_loaded(count: usize) -> String {
    format!("loaded {count} rules")
}

/// The walk of the tree starts.
#[must_use]
pub fn walk_started() -> String {
    "walking the tree".to_string()
}

/// The tree is walked.
#[must_use]
pub fn files_found(count: usize) -> String {
    format!("found {count} files")
}

/// Files processed so far.
#[must_use]
pub fn files_analyzed(done: usize, total: usize) -> String {
    format!("analyzed {done} of {total} files")
}

/// An output file is written.
#[must_use]
pub fn output_written(name: &str) -> String {
    format!("wrote {name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stage_has_one_plain_line() {
        assert_eq!(rules_loaded(142), "loaded 142 rules");
        assert_eq!(walk_started(), "walking the tree");
        assert_eq!(files_found(1234), "found 1234 files");
        assert_eq!(files_analyzed(1000, 1234), "analyzed 1000 of 1234 files");
        assert_eq!(output_written("torvon.cbom.json"), "wrote torvon.cbom.json");
    }
}
