# Unclosed groups retain their children

Upstream requires the closing brace before the selection loop can finish in `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:349–357`. It requires the closing parenthesis of an argument list at lines 551–569. The i2 editor needs the names inside those groups during typing. The matcher keeps each opening token, its children and the existing `UnmatchedOpen` error at the opening. A closer belongs to the nearest opener of its kind. A different enclosing closer stays available to its own group. A [stray closer](unmatched-does-not-cut.md) separates items within the current group.

For example, in `field Query.Foo { bar`, the editor recognizes `bar` as a selection and reports the unclosed brace. In `field Query.Foo { bar(a: }`, the parenthesis extends to the start of `}`. Its children are the argument text `a:`. In `struct Cursor(String`, the wrapper has a payload and the diagnostic points to `(`. In `field Root.t(x: Option<Number)`, the existing unclosed-angle marker still gives an unparsed argument list. The opening angle cannot turn a partially written application into a bare reference.

## Matching

Before, `Bracketed::closing` and `ChunkedGroup::closing` both hold `WithSpan<CloseBracket>`. A group without that token loses its children. The two function signatures below precede this change.

```rust
// from crates/isograph_parser/src/matched_brackets.rs
enum ParsedGroup {
    Closed(Bracketed),
    Unclosed,
}

fn parse_bracket_items(
    tokens: &mut SafePeekable<impl Iterator<Item = WithSpan<IsographLangTokenKind>>>,
    enclosing_stack: &mut Stack<BracketKind>,
    emit: &mut impl FnMut(BracketError),
) -> Vec<WithSpan<BracketItem>>;

fn parse_bracketed(
    tokens: &mut SafePeekable<impl Iterator<Item = WithSpan<IsographLangTokenKind>>>,
    enclosing_stack: &mut Stack<BracketKind>,
    emit: &mut impl FnMut(BracketError),
    opening: WithSpan<OpenBracket>,
) -> ParsedGroup;
```

After, `match_brackets` passes its existing `literal_length` through recursive calls. An unclosed group's interior ends at the next enclosing closer or at that length, including trailing whitespace. Only a real close extends the group past the interior. `ParsedGroup` disappears.

```rust
// from crates/isograph_parser/src/matched_brackets.rs
#[derive(Debug, PartialEq, Eq)]
pub struct Bracketed {
    pub opening: WithSpan<OpenBracket>,
    pub children: WithSpan<MatchedBrackets>,
    pub closing: Option<WithSpan<CloseBracket>>,
}
```

```rust
// from crates/isograph_parser/src/matched_brackets.rs
fn parse_bracket_items(
    tokens: &mut SafePeekable<impl Iterator<Item = WithSpan<IsographLangTokenKind>>>,
    enclosing_stack: &mut Stack<BracketKind>,
    emit: &mut impl FnMut(BracketError),
    literal_length: u32,
) -> Vec<WithSpan<BracketItem>>;
```

Only the open arm changes in `parse_bracket_items`. The marker keeps the angle's own span.

```rust
// from crates/isograph_parser/src/matched_brackets.rs
SplitToken::Bracket(BracketToken::Open(kind)) => {
    let token = peek.commit();
    let opening = OpenBracket(kind).with_span(token.location);
    let group = parse_bracketed(tokens, enclosing_stack, emit, opening, literal_length);
    if kind == BracketKind::Angle && group.item.closing.is_none() {
        items.push(BracketItem::UnclosedAngle.with_span(opening.location));
    } else {
        items.push(group.map(BracketItem::Bracketed));
    }
}
```

```rust
// from crates/isograph_parser/src/matched_brackets.rs
fn parse_bracketed(
    tokens: &mut SafePeekable<impl Iterator<Item = WithSpan<IsographLangTokenKind>>>,
    enclosing_stack: &mut Stack<BracketKind>,
    emit: &mut impl FnMut(BracketError),
    opening: WithSpan<OpenBracket>,
    literal_length: u32,
) -> WithSpan<Bracketed> {
    let mut children = enclosing_stack.with_pushed(opening.item.0, |enclosing_stack| {
        parse_bracket_items(tokens, enclosing_stack, emit, literal_length)
    });
    let (interior_end, closing) = match tokens.peek() {
        Some(peek)
            if SplitToken::from(peek.view().item)
                == SplitToken::Bracket(BracketToken::Close(opening.item.0)) =>
        {
            let token = peek.commit();
            let closing = CloseBracket(opening.item.0).with_span(token.location);
            (token.location.start, closing.wrap_some())
        }
        Some(peek) => (peek.view().location.start, None),
        None => (literal_length, None),
    };
    if closing.is_none() {
        emit(BracketError::UnmatchedOpen(opening));
    }
    strip_captured_line_breaks(&mut children);
    let interior = Span::new(opening.location.end, interior_end);
    let end = closing.map_or(interior_end, |close| close.location.end);
    Bracketed {
        opening,
        children: MatchedBrackets(children).with_span(interior),
        closing,
    }
    .with_span(Span::new(opening.location.start, end))
}
```

## Chunking and grammar

Before, `chunk_group` copies the required closing token. After, it copies the optional closing token without changing its signature. Derived position resolution skips an absent close.

```rust
// from crates/isograph_parser/src/chunk.rs
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ChunkContentItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ChunkedGroup {
    #[resolve_field]
    pub opening: WithSpan<OpenBracket>,
    #[resolve_field]
    pub children: WithSpan<ChunkedLevel>,
    #[resolve_field]
    pub closing: Option<WithSpan<CloseBracket>>,
}
```

Before, `ItemCursor::consume_group_if` records `self.record(token, group.closing.location)` after the interior parse. After, it retains the same generic result and group span and records a closer only when present.

```rust
// from crates/isograph_parser/src/chunk_stream.rs
if let Some(closing) = group.closing {
    self.record(token, closing.location);
}
```

Before, `record_leftover_item` records a closing token for every leftover group. After, it uses the same presence check.

```rust
// from crates/isograph_parser/src/chunk.rs
if let Some(closing) = group.closing {
    record_leftover_span(
        tokens,
        leftover_token(SplitToken::Bracket(BracketToken::Close(closing.item.0))),
        closing.location,
    );
}
```

Before, `parse_stream` reports the first leftover item and keeps all remaining items. After, a leftover unclosed group already has an opening diagnostic. For example, `entrypoint Query.foo (` keeps its single bracket error and the actual extra group. All leftover items still become `extra`.

```rust
// from crates/isograph_parser/src/chunk.rs
if !matches!(
    remaining.first().item,
    ChunkContentItem::Group(ChunkedGroup { closing: None, .. })
) {
    stream.cursor().report_error(
        AstError::expected(
            leftover,
            Found::from(remaining.first().item.reference()),
        )
        .with_span(remaining.first().location),
    );
}
```

The existing bracket tests check the matching closer where it exists and the retained children and absent close where the opener is unmatched. The existing wrapper test checks just the unclosed opening. The existing declaration test records the actual leftover opening as a bracket token. The CLI already skips formatting after a parse error in `crates/isograph_cli/src/adapter.rs:416–419` and skips artifact generation in `crates/isograph_cli/src/compile.rs:56–67`. The compiler rejects declarations with parser errors in `crates/isograph_compiler/src/declaration.rs:119–122`.
