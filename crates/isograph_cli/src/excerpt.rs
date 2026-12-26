use std::ops::Range;

use isograph_compiler::{FileOffset, FileSpan};
use isograph_lsp::LineIndex;
use nonempty::NonEmpty;
use prelude::Postfix;
use serde::{Deserialize, Serialize};

const CONTEXT_LINES: u32 = 2;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Excerpt {
    pub lines_before: Vec<String>,
    pub spanned_lines: NonEmpty<SpannedLine>,
    pub lines_after: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SpannedLine {
    pub before: String,
    pub highlight: String,
    pub after: String,
}

impl Excerpt {
    pub(crate) fn new(text: &str, index: &LineIndex, FileSpan(span): FileSpan) -> Option<Self> {
        text.get(span.as_usize_range())?;
        let first = index.position(FileOffset(span.start)).line;
        // A span ending at the next line's start excludes that line.
        let last = index
            .position(FileOffset(span.end.saturating_sub(1).max(span.start)))
            .line;
        let line_text = |line: Range<u32>| text[line.start as usize..line.end as usize].to_owned();
        let line_range = |line| {
            index
                .line_range(line)
                .expect("the index is of this text, and the line is not after the span")
        };
        let spanned_line = |line| {
            let line = line_range(line);
            let start = span.start.clamp(line.start, line.end);
            let end = span.end.clamp(line.start, line.end);
            SpannedLine {
                before: line_text(line.start..start),
                highlight: line_text(start..end),
                after: line_text(end..line.end),
            }
        };
        Self {
            lines_before: (first.saturating_sub(CONTEXT_LINES)..first)
                .map(|line| line_text(line_range(line)))
                .collect(),
            spanned_lines: NonEmpty {
                head: spanned_line(first),
                tail: (first..last).map(|line| spanned_line(line + 1)).collect(),
            },
            lines_after: index
                .lines_from(last + 1)
                .take(CONTEXT_LINES as usize)
                .map(line_text)
                .collect(),
        }
        .wrap_some()
    }
}

#[cfg(test)]
mod tests {
    use isograph_compiler::FileSpan;
    use isograph_lsp::LineIndex;
    use prelude::Postfix;
    use span::Span;

    use super::Excerpt;

    #[test]
    fn a_span_ending_at_column_zero_leaves_that_line_in_the_context() {
        let text = "one\ntwo\nthree";
        let span = FileSpan(Span::from_usize(0, "one\ntwo\n".len()));
        let excerpt = Excerpt::new(text, LineIndex::new(text).reference(), span)
            .expect("the span covers the first two complete lines");
        assert!(
            excerpt
                .spanned_lines
                .iter()
                .map(|line| line.highlight.as_str())
                .eq(["one", "two"])
        );
        assert_eq!(excerpt.lines_after, ["three"]);
    }

    #[test]
    fn a_line_break_at_the_end_starts_no_line_and_an_empty_line_stays() {
        let lines_after = |text| {
            let span = FileSpan(Span::from_usize(0, 1));
            Excerpt::new(text, LineIndex::new(text).reference(), span)
                .expect("the span is in the text")
                .lines_after
        };
        assert!(lines_after("a\n").is_empty());
        assert_eq!(lines_after("a\n\n"), [""]);
    }
}
