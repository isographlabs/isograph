use std::ops::{ControlFlow, Range};

use common_lang_types::{FileOffset, FileSpan};
use prelude::Postfix;
use span::Span;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LineIndex {
    pub breaks: Vec<LineBreak>,
    wide_chars: Vec<WideChar>,
    /// The length of the text in bytes.
    pub len: u32,
}

/// `start` is the offset of the first byte of the line terminator, and `after`
/// is the offset of the first byte of the next line.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct LineBreak {
    pub start: u32,
    pub after: u32,
}

/// A non-ASCII char, whose UTF-8 length is greater than its UTF-16 length.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
struct WideChar {
    start: u32,
    utf8_len: u8,
    utf16_len: u8,
    /// The UTF-8 length minus the UTF-16 length of the text from its start
    /// through this char.
    excess_through: u32,
}

impl LineIndex {
    pub fn new(text: &str) -> Self {
        Self {
            breaks: line_breaks(text),
            wide_chars: text
                .char_indices()
                .filter(|(_, character)| !character.is_ascii())
                .scan(0, |excess, (start, character)| {
                    *excess += (character.len_utf8() - character.len_utf16()) as u32;
                    WideChar {
                        start: start as u32,
                        utf8_len: character.len_utf8() as u8,
                        utf16_len: character.len_utf16() as u8,
                        excess_through: *excess,
                    }
                    .wrap_some()
                })
                .collect(),
            len: text.len() as u32,
        }
    }

    /// Returns the 0-based line of `offset`, and the number of UTF-16 code
    /// units from the start of that line to `offset`.
    pub fn position(&self, FileOffset(offset): FileOffset) -> lsp_types::Position {
        let line = self
            .breaks
            .partition_point(|line_break| line_break.after <= offset);
        let line_start = match line {
            0 => 0,
            n => self.breaks[n - 1].after,
        };
        lsp_types::Position {
            line: line as u32,
            character: self.utf16_len(FileSpan(Span::new(line_start, offset))),
        }
    }

    pub fn range(&self, FileSpan(span): FileSpan) -> lsp_types::Range {
        lsp_types::Range {
            start: self.position(FileOffset(span.start)),
            end: self.position(FileOffset(span.end)),
        }
    }

    /// The byte range of a zero-based line, excluding its terminator.
    pub fn line_range(&self, line: u32) -> Option<Range<u32>> {
        let line = line as usize;
        let line_start = match line {
            0 => 0,
            n => self.breaks.get(n - 1)?.after,
        };
        let line_end = self
            .breaks
            .get(line)
            .map_or(self.len, |line_break| line_break.start);
        (line_start..line_end).wrap_some()
    }

    /// The byte ranges of the lines of the text from a zero-based line on,
    /// excluding their terminators. As in `str::lines`, a line break at the end
    /// of the text does not start another line.
    pub fn lines_from(&self, line: u32) -> impl Iterator<Item = Range<u32>> + '_ {
        (line..)
            .map_while(|line| self.line_range(line))
            .take_while(|range| range.start < self.len)
    }

    /// Returns `None` when the line is past the last line, when the column is
    /// past the end of the line, or when the column falls between the two code
    /// units of a surrogate pair.
    pub fn byte_offset(&self, position: lsp_types::Position) -> Option<FileOffset> {
        let Range {
            start: line_start,
            end: line_end,
        } = self.line_range(position.line)?;
        let first = self
            .wide_chars
            .partition_point(|wide| wide.start < line_start);
        let last = self
            .wide_chars
            .partition_point(|wide| wide.start < line_end);
        let walked = self.wide_chars[first..last].iter().try_fold(
            (line_start, position.character),
            |(offset, remaining), wide| {
                let narrow = wide.start - offset;
                if remaining <= narrow {
                    return ControlFlow::Break((offset + remaining).wrap_some());
                }
                match (remaining - narrow).checked_sub(u32::from(wide.utf16_len)) {
                    Some(rest) => {
                        ControlFlow::Continue((wide.start + u32::from(wide.utf8_len), rest))
                    }
                    None => ControlFlow::Break(None),
                }
            },
        );
        match walked {
            ControlFlow::Break(offset) => offset,
            ControlFlow::Continue((offset, remaining)) => (remaining <= line_end - offset)
                .to_option()
                .map(|()| offset + remaining),
        }
        .map(FileOffset)
    }

    /// Returns the number of UTF-16 code units of the text in `span`.
    pub fn utf16_len(&self, FileSpan(span): FileSpan) -> u32 {
        let first = self
            .wide_chars
            .partition_point(|wide| wide.start < span.start);
        let last = self
            .wide_chars
            .partition_point(|wide| wide.start + u32::from(wide.utf8_len) <= span.end);
        let excess = match self.wide_chars[first..last].last() {
            Some(wide) => wide.excess_through - self.excess_before(first),
            None => 0,
        };
        span.len() - excess
    }

    /// The UTF-8 length minus the UTF-16 length of the text before the char at
    /// `index` in `wide_chars`.
    fn excess_before(&self, index: usize) -> u32 {
        self.wide_chars[..index]
            .last()
            .map_or(0, |wide| wide.excess_through)
    }

    pub fn is_ascii(&self) -> bool {
        self.wide_chars.is_empty()
    }

    /// Returns whether `offset` is the end of the text or the first byte of a
    /// char, as `str::is_char_boundary` does.
    pub fn is_char_boundary(&self, offset: u32) -> bool {
        let before = self.wide_chars.partition_point(|wide| wide.start < offset);
        offset <= self.len
            && self.wide_chars[..before]
                .last()
                .is_none_or(|wide| wide.start + u32::from(wide.utf8_len) <= offset)
    }
}

/// Counts `\n`, `\r` and `\r\n` as one line break each, as
/// `IsographLangTokenKind::LineBreak` does.
fn line_breaks(text: &str) -> Vec<LineBreak> {
    let bytes = text.as_bytes();
    bytes
        .iter()
        .enumerate()
        .filter_map(|(index, byte)| {
            let length = match byte {
                b'\n' if bytes[..index].ends_with(b"\r") => return None,
                b'\r' if bytes[index + 1..].starts_with(b"\n") => 2,
                b'\n' | b'\r' => 1,
                _ => return None,
            };
            LineBreak {
                start: index as u32,
                after: (index + length) as u32,
            }
            .wrap_some()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{FileOffset, FileSpan};
    use lsp_types::Position;
    use prelude::Postfix;
    use span::Span;

    use super::{LineBreak, LineIndex, line_breaks};

    fn at(line: u32, character: u32) -> Position {
        Position { line, character }
    }

    fn byte_offset(text: &str, line: u32, character: u32) -> Option<u32> {
        LineIndex::new(text)
            .byte_offset(at(line, character))
            .map(|FileOffset(offset)| offset)
    }

    #[test]
    fn line_breaks_records_crlf_as_one_break() {
        assert_eq!(
            line_breaks("a\r\nb\nc\rd"),
            vec![
                LineBreak { start: 1, after: 3 },
                LineBreak { start: 4, after: 5 },
                LineBreak { start: 6, after: 7 },
            ],
        );
    }

    #[test]
    fn byte_offset_of_ascii_is_the_column() {
        assert_eq!(byte_offset("abc", 0, 0), 0.wrap_some());
        assert_eq!(byte_offset("abc", 0, 2), 2.wrap_some());
    }

    #[test]
    fn byte_offset_after_e_acute_counts_one_unit_for_two_bytes() {
        let text = "é.x";
        assert_eq!(byte_offset(text, 0, 1), 2.wrap_some());
        assert_eq!(byte_offset(text, 0, 2), 3.wrap_some());
    }

    #[test]
    fn byte_offset_after_an_emoji_counts_two_units_for_four_bytes() {
        let text = "😀.x";
        assert_eq!(byte_offset(text, 0, 2), 4.wrap_some());
        assert_eq!(byte_offset(text, 0, 3), 5.wrap_some());
    }

    #[test]
    fn byte_offset_inside_a_surrogate_pair_is_none() {
        assert_eq!(byte_offset("😀x", 0, 1), None);
    }

    #[test]
    fn byte_offset_at_the_line_length_is_the_line_end() {
        assert_eq!(byte_offset("ab\ncd", 0, 2), 2.wrap_some());
        assert_eq!(byte_offset("ab\ncd", 1, 2), 5.wrap_some());
        assert_eq!(byte_offset("é", 0, 1), 2.wrap_some());
    }

    #[test]
    fn byte_offset_past_the_line_end_is_none() {
        assert_eq!(byte_offset("ab\ncd", 0, 3), None);
        assert_eq!(byte_offset("ab\ncd", 1, 3), None);
        assert_eq!(byte_offset("é", 0, 2), None);
    }

    #[test]
    fn byte_offset_on_a_line_past_the_end_is_none() {
        assert_eq!(byte_offset("ab\ncd", 2, 0), None);
        assert_eq!(byte_offset("ab", 1, 0), None);
    }

    #[test]
    fn byte_offset_after_a_trailing_line_break_is_the_text_end() {
        assert_eq!(byte_offset("ab\n", 1, 0), 3.wrap_some());
    }

    #[test]
    fn byte_offset_after_crlf_and_cr_starts_the_next_line() {
        assert_eq!(byte_offset("ab\r\ncd", 1, 1), 5.wrap_some());
        assert_eq!(byte_offset("ab\r\ncd", 0, 3), None);
        assert_eq!(byte_offset("ab\rcd", 1, 1), 4.wrap_some());
        assert_eq!(byte_offset("ab\rcd", 0, 3), None);
    }

    #[test]
    fn byte_offset_ignores_wide_chars_on_other_lines() {
        assert_eq!(byte_offset("😀\nab\né", 1, 1), 6.wrap_some());
    }

    #[test]
    fn byte_offset_of_empty_text() {
        assert_eq!(byte_offset("", 0, 0), 0.wrap_some());
        assert_eq!(byte_offset("", 0, 1), None);
        assert_eq!(byte_offset("", 1, 0), None);
    }

    #[test]
    fn position_of_empty_text_is_zero_zero() {
        assert_eq!(LineIndex::new("").position(FileOffset(0)), at(0, 0));
    }

    #[test]
    fn position_after_each_line_break_is_the_next_line() {
        assert_eq!(LineIndex::new("a\nb").position(FileOffset(2)), at(1, 0));
        assert_eq!(LineIndex::new("a\r\nb").position(FileOffset(3)), at(1, 0));
        assert_eq!(LineIndex::new("a\rb").position(FileOffset(2)), at(1, 0));
    }

    #[test]
    fn position_between_cr_and_lf_is_on_the_first_line() {
        assert_eq!(LineIndex::new("a\r\nb").position(FileOffset(2)), at(0, 2));
    }

    #[test]
    fn position_counts_utf16_units_of_wide_chars_before_it() {
        assert_eq!(LineIndex::new("é.").position(FileOffset(2)), at(0, 1));
        assert_eq!(
            LineIndex::new("😀.").range(FileSpan(Span::new(0, 4))),
            lsp_types::Range {
                start: at(0, 0),
                end: at(0, 2),
            }
        );
    }

    #[test]
    fn utf16_len_counts_only_the_chars_in_the_span() {
        let index = LineIndex::new("😀é.€x");
        let utf16_len = |start, end| index.utf16_len(FileSpan(Span::new(start, end)));
        assert_eq!(utf16_len(0, 11), 6);
        assert_eq!(utf16_len(4, 7), 2);
        assert_eq!(utf16_len(6, 7), 1);
        assert_eq!(utf16_len(7, 10), 1);
        assert_eq!(utf16_len(0, 3), 3);
    }

    #[test]
    fn position_ignores_wide_chars_on_earlier_lines() {
        assert_eq!(LineIndex::new("😀\nab").position(FileOffset(6)), at(1, 1));
    }

    #[test]
    fn range_across_a_line_break() {
        assert_eq!(
            LineIndex::new("ab\ncd").range(FileSpan(Span::new(1, 4))),
            lsp_types::Range {
                start: at(0, 1),
                end: at(1, 1),
            }
        );
    }

    #[test]
    fn byte_offset_inverts_position_at_every_char_boundary_outside_crlf() {
        let text = "a😀b\r\nécd\re";
        let between_cr_and_lf = 7;
        let index = LineIndex::new(text);
        text.char_indices()
            .map(|(offset, _)| offset as u32)
            .chain(std::iter::once(text.len() as u32))
            .filter(|offset| *offset != between_cr_and_lf)
            .for_each(|offset| {
                assert_eq!(
                    index.byte_offset(index.position(FileOffset(offset))),
                    FileOffset(offset).wrap_some(),
                    "offset {offset}"
                );
            });
    }
}
