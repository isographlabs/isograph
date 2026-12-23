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
        let line_text = |line| {
            let range = index.line_range(line)?;
            text.get(range.start as usize..range.end as usize)
                .map(str::to_owned)
        };
        let spanned_line = |line| {
            let range = index.line_range(line)?;
            let start = span.start.clamp(range.start, range.end) as usize;
            let end = span.end.clamp(range.start, range.end) as usize;
            SpannedLine {
                before: text.get(range.start as usize..start)?.to_owned(),
                highlight: text.get(start..end)?.to_owned(),
                after: text.get(end..range.end as usize)?.to_owned(),
            }
            .wrap_some()
        };
        Self {
            lines_before: (first.saturating_sub(CONTEXT_LINES)..first)
                .filter_map(line_text)
                .collect(),
            spanned_lines: NonEmpty {
                head: spanned_line(first)?,
                tail: (first..last)
                    .map(|line| spanned_line(line + 1))
                    .collect::<Option<Vec<_>>>()?,
            },
            lines_after: (last..last.saturating_add(CONTEXT_LINES))
                .map_while(|line| line_text(line + 1))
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
}
