//! Byte offset to line number, with the newlines located once per file.

/// The positions of the line starts of one file. Building it is one pass; asking for a line
/// is a binary search, so ten thousand matches in a large file cost no more than the file.
#[derive(Debug)]
pub struct LineIndex {
    starts: Vec<usize>,
}

impl LineIndex {
    /// Indexes `source`. Lines end at `\n`; a `\r` before it belongs to the line it ends.
    #[must_use]
    pub fn new(source: &[u8]) -> Self {
        let mut starts = vec![0];
        starts.extend(
            source
                .iter()
                .enumerate()
                .filter(|(_, byte)| **byte == b'\n')
                .map(|(at, _)| at + 1),
        );
        Self { starts }
    }

    /// The 1-based line that holds the byte at `offset`, saturating at `u32::MAX`.
    #[must_use]
    pub fn line_of(&self, offset: usize) -> u32 {
        let line = self.starts.partition_point(|start| *start <= offset);
        u32::try_from(line).unwrap_or(u32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::LineIndex;

    #[test]
    fn lines_are_one_based_and_start_after_each_newline() {
        let index = LineIndex::new(b"ab\ncd\n\nef");
        assert_eq!(index.line_of(0), 1);
        assert_eq!(index.line_of(2), 1);
        assert_eq!(index.line_of(3), 2);
        assert_eq!(index.line_of(6), 3);
        assert_eq!(index.line_of(7), 4);
    }

    #[test]
    fn crlf_files_count_each_pair_as_one_line_break() {
        let index = LineIndex::new(b"a\r\nb\r\nc");
        assert_eq!(index.line_of(0), 1);
        assert_eq!(index.line_of(3), 2);
        assert_eq!(index.line_of(6), 3);
    }

    #[test]
    fn an_empty_file_and_an_offset_past_the_end_are_safe() {
        let index = LineIndex::new(b"");
        assert_eq!(index.line_of(0), 1);
        assert_eq!(index.line_of(99), 1);
    }
}
