//! Where something was seen: a file and, when known, a line.

/// A place in the scanned target. Never holds file content.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Location {
    /// Path relative to the scan root, with `/` separators.
    pub file: String,
    /// 1-based line; absent when the place is known only at file level.
    pub line: Option<u32>,
}

impl Location {
    /// A location in `file`, at `line` when known.
    pub fn new(file: impl Into<String>, line: Option<u32>) -> Self {
        Self {
            file: file.into(),
            line,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Location;

    #[test]
    fn a_location_without_a_line_sorts_first_in_its_file() {
        let mut places = [
            Location::new("b.go", Some(1)),
            Location::new("a.go", Some(9)),
            Location::new("a.go", None),
        ];
        places.sort();
        assert_eq!(places[0], Location::new("a.go", None));
        assert_eq!(places[1], Location::new("a.go", Some(9)));
        assert_eq!(places[2], Location::new("b.go", Some(1)));
    }
}
