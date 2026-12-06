//! A copy of the source with the comments blanked out, so offsets and lines do not move.

use std::ops::Range;

/// Returns `source` with every byte inside `comments` replaced by a space, newlines and
/// carriage returns kept. The result has the same length, so a byte offset or a line number
/// found in it is the same in the original.
#[must_use]
pub fn mask(source: &[u8], comments: &[Range<usize>]) -> Vec<u8> {
    let mut masked = source.to_vec();
    for range in comments {
        let end = range.end.min(masked.len());
        let start = range.start.min(end);
        for byte in &mut masked[start..end] {
            if *byte != b'\n' && *byte != b'\r' {
                *byte = b' ';
            }
        }
    }
    masked
}

#[cfg(test)]
mod tests {
    use super::mask;

    #[test]
    fn comment_bytes_become_spaces_and_the_length_is_kept() {
        let source = b"a // note\nb";
        let masked = mask(source, std::slice::from_ref(&(2..9)));
        assert_eq!(masked.len(), source.len());
        assert_eq!(masked, b"a        \nb");
    }

    #[test]
    fn newlines_inside_a_comment_are_kept_so_lines_do_not_move() {
        let source = b"x /* one\ntwo */ y";
        let masked = mask(source, std::slice::from_ref(&(2..15)));
        assert_eq!(masked.split(|b| *b == b'\n').count(), 2);
        assert_eq!(masked[0], b'x');
        assert_eq!(*masked.last().expect("not empty"), b'y');
    }

    #[test]
    fn ranges_past_the_end_are_clipped() {
        assert_eq!(mask(b"abc", std::slice::from_ref(&(1..99))), b"a  ");
        assert_eq!(mask(b"abc", std::slice::from_ref(&(7..9))), b"abc");
    }

    #[test]
    fn multi_byte_text_in_a_comment_is_blanked_byte_for_byte() {
        let source = "// é\n".as_bytes();
        let masked = mask(source, std::slice::from_ref(&(0..5)));
        assert_eq!(masked.len(), source.len());
        assert!(masked[..5].iter().all(|b| *b == b' '));
    }
}
