//! Tells text from binary by content, never by file name.

const FIRST_BLOCK: usize = 8192;

/// True when the first block of `content` holds a NUL byte.
pub(crate) fn is_binary(content: &[u8]) -> bool {
    content.iter().take(FIRST_BLOCK).any(|byte| *byte == 0)
}

#[cfg(test)]
mod tests {
    use super::{is_binary, FIRST_BLOCK};

    #[test]
    fn text_is_not_binary() {
        assert!(!is_binary(b"fn main() {}\n"));
    }

    #[test]
    fn a_nul_byte_makes_it_binary() {
        assert!(is_binary(b"abc\0def"));
    }

    #[test]
    fn an_empty_file_is_not_binary() {
        assert!(!is_binary(b""));
    }

    #[test]
    fn only_the_first_block_counts() {
        let mut inside = vec![b'a'; FIRST_BLOCK];
        inside[FIRST_BLOCK - 1] = 0;
        assert!(is_binary(&inside));
        let mut outside = vec![b'a'; FIRST_BLOCK + 1];
        outside[FIRST_BLOCK] = 0;
        assert!(!is_binary(&outside));
    }
}
