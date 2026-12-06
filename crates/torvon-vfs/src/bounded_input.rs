//! Bounded reads of one input: a file or standard input.
//!
//! Boundary: bytes in, bytes out. No parsing, no printing. A read stops one byte
//! past the limit, so an oversized or endless input never fills memory.

use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// Why an input could not be read. Carries the kind only, never operating system text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputError {
    /// The path does not exist.
    NotFound,
    /// The path exists but is not a regular file (for example a directory).
    NotAFile,
    /// The input exists but reading it failed.
    Unreadable,
    /// The input is larger than the limit.
    TooLarge {
        /// The limit in bytes.
        limit: usize,
    },
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("not found"),
            Self::NotAFile => f.write_str("is not a file"),
            Self::Unreadable => f.write_str("cannot be read"),
            Self::TooLarge { limit } => write!(f, "larger than {limit} bytes"),
        }
    }
}

impl std::error::Error for InputError {}

/// Reads a whole file, failing if it is larger than `limit` bytes.
pub fn read_file(path: &Path, limit: usize) -> Result<Vec<u8>, InputError> {
    let metadata = std::fs::metadata(path).map_err(|error| classify(&error))?;
    if !metadata.is_file() {
        return Err(InputError::NotAFile);
    }
    let file = File::open(path).map_err(|error| classify(&error))?;
    read_bounded(file, limit)
}

/// Reads standard input to the end, failing if it is larger than `limit` bytes.
pub fn read_stdin(limit: usize) -> Result<Vec<u8>, InputError> {
    read_bounded(io::stdin().lock(), limit)
}

/// Reads `reader` to the end, failing if it holds more than `limit` bytes.
pub fn read_bounded(reader: impl Read, limit: usize) -> Result<Vec<u8>, InputError> {
    let cap = u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1);
    let mut bytes = Vec::new();
    reader
        .take(cap)
        .read_to_end(&mut bytes)
        .map_err(|_| InputError::Unreadable)?;
    if bytes.len() > limit {
        return Err(InputError::TooLarge { limit });
    }
    Ok(bytes)
}

fn classify(error: &io::Error) -> InputError {
    match error.kind() {
        io::ErrorKind::NotFound => InputError::NotFound,
        _ => InputError::Unreadable,
    }
}

#[cfg(test)]
mod tests {
    use super::{read_bounded, read_file, InputError};
    use std::io::Cursor;
    use std::path::PathBuf;

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("torvon-vfs-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        dir
    }

    #[test]
    fn a_file_under_the_limit_is_read() {
        let dir = scratch_dir("under");
        let path = dir.join("a.json");
        std::fs::write(&path, b"{}").expect("write");
        assert_eq!(read_file(&path, 10), Ok(b"{}".to_vec()));
    }

    #[test]
    fn a_missing_path_is_not_found() {
        let dir = scratch_dir("missing");
        assert_eq!(
            read_file(&dir.join("nope.json"), 10),
            Err(InputError::NotFound)
        );
    }

    #[test]
    fn a_directory_is_not_a_file() {
        let dir = scratch_dir("dir");
        assert_eq!(read_file(&dir, 10), Err(InputError::NotAFile));
    }

    #[test]
    fn a_file_of_limit_plus_one_is_too_large() {
        let dir = scratch_dir("large");
        let path = dir.join("big.json");
        std::fs::write(&path, [b'x'; 11]).expect("write");
        assert_eq!(
            read_file(&path, 10),
            Err(InputError::TooLarge { limit: 10 })
        );
    }

    #[test]
    fn a_file_of_exactly_the_limit_is_read() {
        let dir = scratch_dir("exact");
        let path = dir.join("ok.json");
        std::fs::write(&path, [b'x'; 10]).expect("write");
        assert_eq!(read_file(&path, 10).map(|b| b.len()), Ok(10));
    }

    #[test]
    fn a_reader_stops_one_byte_past_the_limit() {
        let endless = std::io::repeat(b'x');
        assert_eq!(
            read_bounded(endless, 16),
            Err(InputError::TooLarge { limit: 16 })
        );
    }

    #[test]
    fn a_short_reader_is_read_whole() {
        assert_eq!(
            read_bounded(Cursor::new(b"abc".to_vec()), 16),
            Ok(b"abc".to_vec())
        );
    }

    #[test]
    fn messages_name_the_kind_only() {
        assert_eq!(InputError::NotFound.to_string(), "not found");
        assert_eq!(InputError::NotAFile.to_string(), "is not a file");
        assert_eq!(InputError::Unreadable.to_string(), "cannot be read");
    }
}
