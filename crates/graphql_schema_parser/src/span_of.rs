use span::Span;

/// Returns the span of `pattern` in `text`. Panics unless `pattern` occurs
/// exactly once in `text`.
pub(crate) fn span_of(text: &str, pattern: &str) -> Span {
    let mut occurrences = text.match_indices(pattern);
    let (offset, _) = occurrences
        .next()
        .expect("the pattern the test anchors on occurs in the literal");
    assert!(
        occurrences.next().is_none(),
        "the pattern the test anchors on occurs exactly once in the literal"
    );
    Span::from_usize(offset, offset + pattern.len())
}
