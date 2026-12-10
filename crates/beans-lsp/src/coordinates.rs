//! Converts between Beans byte offsets and LSP's zero-based UTF-16 coordinates.

use beans_core::ranges::ByteRange;
use lsp_types::{Position, Range};

/// Converts an LSP position to a UTF-8 byte offset from the start of `text`.
///
/// If you give a column beyond the end of an existing line, this method clamps
/// it back to the last column of that line. For example, column 99999 on a line
/// containing `abc` maps to column 3, just after `c` and before the newline.
/// A nonexistent line or a column that splits a UTF-16 surrogate pair returns `None`.
pub(crate) fn to_byte_offset(text: &str, position: Position) -> Option<usize> {
    let mut breaks = line_breaks(text);
    let start = if position.line == 0 {
        0
    } else {
        breaks.nth(position.line as usize - 1)?.1
    };
    let end = breaks.next().map_or(text.len(), |(end, _)| end);
    let target = position.character as usize;
    let mut character = 0;

    for (offset, value) in text[start..end].char_indices() {
        if character == target {
            return Some(start + offset);
        }
        character += value.len_utf16();
        if character > target {
            return None;
        }
    }

    // LSP positions beyond a line's length clamp to its end.
    Some(end)
}

/// Converts a UTF-8 byte offset to a zero-based line and UTF-16 column in `text`.
/// Returns `None` for offsets outside the text, inside a character, or between CR and LF.
pub(crate) fn to_lsp_position(text: &str, offset: usize) -> Option<Position> {
    if !text.is_char_boundary(offset) {
        return None;
    }

    let mut line = 0usize;
    let mut line_start = 0;
    for (end, next_start) in line_breaks(text) {
        if offset <= end {
            break;
        }
        if offset < next_start {
            return None;
        }
        line += 1;
        line_start = next_start;
    }
    let character = text[line_start..offset].encode_utf16().count();
    Some(Position::new(
        line.try_into().ok()?,
        character.try_into().ok()?,
    ))
}

/// Converts both endpoints of an LSP range to a half-open byte range in `text`.
/// Returns `None` if the range is reversed or either endpoint cannot be mapped.
#[allow(
    dead_code,
    reason = "the current LSP handlers receive positions or full-document edits, not ranges"
)]
pub(crate) fn to_byte_range(text: &str, range: Range) -> Option<ByteRange> {
    if range.start > range.end {
        return None;
    }
    Some(ByteRange::new(
        to_byte_offset(text, range.start)?,
        to_byte_offset(text, range.end)?,
    ))
}

/// Converts both endpoints of a half-open byte range using the text it was measured against.
/// Returns `None` if either endpoint cannot be mapped to an LSP position.
pub(crate) fn to_lsp_range(text: &str, range: ByteRange) -> Option<Range> {
    Some(Range::new(
        to_lsp_position(text, range.start())?,
        to_lsp_position(text, range.end())?,
    ))
}

/// The byte offsets of each line's end and the following line's start (LSP 3.17 § Text Documents).
fn line_breaks(text: &str) -> impl Iterator<Item = (usize, usize)> + '_ {
    let bytes = text.as_bytes();
    bytes
        .iter()
        .enumerate()
        .filter_map(|(offset, &byte)| match byte {
            b'\r' => Some((
                offset,
                offset
                    + if bytes.get(offset + 1) == Some(&b'\n') {
                        2
                    } else {
                        1
                    },
            )),
            b'\n' if offset == 0 || bytes[offset - 1] != b'\r' => Some((offset, offset + 1)),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_ranges_round_trip_through_utf16_positions() {
        let text = "first\na😀b\n";
        let bytes = ByteRange::new(7, 11);
        let range = Range::new(Position::new(1, 1), Position::new(1, 3));
        assert_eq!(to_lsp_range(text, bytes), Some(range));
        assert_eq!(to_byte_range(text, range), Some(bytes));
        assert_eq!(to_byte_offset(text, Position::new(2, 0)), Some(13));
        assert_eq!(
            to_byte_range(text, Range::new(range.end, range.start)),
            None
        );
    }

    #[test]
    fn positions_inside_characters_are_rejected() {
        let text = "a😀b";
        assert_eq!(to_byte_offset(text, Position::new(0, 2)), None);
        assert_eq!(to_lsp_position(text, 2), None);
    }

    #[test]
    fn positions_beyond_a_line_clamp_to_its_end() {
        assert_eq!(to_byte_offset("abc\n", Position::new(0, 99)), Some(3));
    }

    #[test]
    fn handles_lf_crlf_and_cr_without_exposing_line_ending_bytes() {
        let text = "ab\r\nc\rd\ne";
        for (offset, position) in [
            (2, Position::new(0, 2)),
            (4, Position::new(1, 0)),
            (5, Position::new(1, 1)),
            (6, Position::new(2, 0)),
            (8, Position::new(3, 0)),
        ] {
            assert_eq!(to_byte_offset(text, position), Some(offset));
            assert_eq!(to_lsp_position(text, offset), Some(position));
        }
        assert_eq!(to_lsp_position(text, 3), None);
    }

    #[test]
    fn coordinates_outside_the_document_are_rejected() {
        assert_eq!(to_byte_offset("abc", Position::new(1, 0)), None);
        assert_eq!(to_lsp_position("abc", 4), None);
    }
}
