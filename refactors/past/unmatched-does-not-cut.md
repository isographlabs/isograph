# Stray closers preserve later items

Upstream consumes a closing brace in the selection loop at `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:349–357` and requires the matching close for arguments at lines 551–569. The i2 matcher runs before grammar consumption. It can keep a later sibling while reporting an unexpected closer at its own token. For example, `field Query.Foo { a ) b }` has two selection names and an error on `)`. Newlines before or after the closer have the same effect. In `field Query.Foo { bar(a: }` the brace still belongs to the selection set. The unclosed parenthesis keeps its interior under [unclosed group recovery](unclosed-group-recovery.md).

## Matching

Before, both a stray closer and an unclosed opening move a level from `Emitting` to `Cut`. The matcher suppresses the rest of the level. It also reports every bracket error in source order.

```rust
// from crates/isograph_parser/src/matched_brackets.rs
enum Emission {
    Emitting,
    Cut,
}
```

After, a stray closer contributes a boundary. The existing error owns the closer's kind for the diagnostic, and chunking needs only the boundary. The matcher retains the existing ordered error list. An unclosed opening already exhausts this level because the matcher stops only at EOF or at a closer belonging to an enclosing group. The first change keeps the existing behavior for incomplete angles and other unclosed groups until the separate group change.

```rust
// from crates/isograph_parser/src/matched_brackets.rs
#[derive(Debug, PartialEq, Eq)]
pub enum BracketItem {
    Raw(NonBracketToken),
    Bracketed(Bracketed),
    UnclosedAngle,
    UnmatchedClose,
}
```

```rust
// from crates/isograph_parser/src/matched_brackets.rs
fn parse_bracket_items(
    tokens: &mut SafePeekable<impl Iterator<Item = WithSpan<IsographLangTokenKind>>>,
    enclosing_stack: &mut Stack<BracketKind>,
    emit: &mut impl FnMut(BracketError),
) -> Vec<WithSpan<BracketItem>> {
    let mut items = Vec::new();
    while let Some(peek) = tokens.peek() {
        match SplitToken::from(peek.view().item) {
            SplitToken::NonBracket(kind) => {
                let token = peek.commit();
                items.push(BracketItem::Raw(NonBracketToken(kind)).with_span(token.location));
            }
            SplitToken::Bracket(BracketToken::Open(kind)) => {
                let token = peek.commit();
                let opening = OpenBracket(kind).with_span(token.location);
                match parse_bracketed(tokens, enclosing_stack, emit, opening) {
                    ParsedGroup::Closed(group) => {
                        let span = Span::join(group.opening.location, group.closing.location);
                        items.push(BracketItem::Bracketed(group).with_span(span));
                    }
                    ParsedGroup::Unclosed => {
                        if kind == BracketKind::Angle {
                            items.push(BracketItem::UnclosedAngle.with_span(opening.location));
                        }
                    }
                }
            }
            SplitToken::Bracket(BracketToken::Close(kind)) => {
                if enclosing_stack.all().contains(kind.reference()) {
                    break;
                }
                let token = peek.commit();
                emit(BracketError::UnmatchedClose(
                    CloseBracket(kind).with_span(token.location),
                ));
                items.push(BracketItem::UnmatchedClose.with_span(token.location));
            }
        }
    }
    items
}
```

## Chunk boundaries

Before, every matched item becomes content at the root. In an interior level, the first item after any leading separators always gives content.

```rust
// from crates/isograph_parser/src/chunk.rs
fn to_content(
    item: &WithSpan<BracketItem>,
    errors: &mut Vec<CommaWithoutItem>,
) -> ChunkContentItem;
.map(|item| to_content(item, &mut errors).with_span(item.location))
```

After, `chunk` uses `.filter_map(|item| to_content(item, &mut errors).map(|content| content.with_span(item.location)))`. In `as_content` the arm `None => to_content(item, errors).wrap_some()` becomes `None => to_content(item, errors)`. A stray closer ends the current run of contents. The separator loop skips the closer, so the comma in `{ a ], b }` still separates the two items. A second comma still gets the existing leading comma error. At the beginning of a level `absorb_chunk` skips stray closers and line breaks until a first content item, a leading comma or the end. A boundary itself never stands for a selection, a comma or a failed argument slot.

```rust
// from crates/isograph_parser/src/chunk.rs
fn to_content(
    item: &WithSpan<BracketItem>,
    errors: &mut Vec<CommaWithoutItem>,
) -> Option<ChunkContentItem> {
    match item.item.reference() {
        BracketItem::Raw(token) => ChunkContentItem::NonBracket(token.dereference()),
        BracketItem::UnclosedAngle => ChunkContentItem::UnclosedAngle(UnclosedAngle),
        BracketItem::Bracketed(group) => ChunkContentItem::Group(chunk_group(group, errors)),
        BracketItem::UnmatchedClose => return None,
    }
    .wrap_some()
}
```

The signature of `absorb_chunk` stays unchanged. Before, its initial loop ends with `None => break peek` and the first call to `to_content` follows the loop. After, the loop commits each boundary once, stopping at the first actual item. The remaining content loop stays unchanged. The trailing separator loop used to stop at any item outside the separator set. It now skips the closer before calling `separator_of`.

```rust
// from crates/isograph_parser/src/chunk.rs
let first = loop {
    let peek = items.peek()?;
    match separator_of(peek.view()) {
        Some(SeparatorToken::Comma) => {
            let comma = peek.commit().location;
            drain_dropped_boundary(items);
            return Absorbed::CommaWithoutItem(comma).wrap_some();
        }
        Some(SeparatorToken::LineBreak) => {
            peek.commit();
        }
        None => {
            let item = peek.commit();
            if let Some(content) = to_content(item, errors) {
                break content.with_span(item.location);
            }
        }
    }
};
let mut span = first.location;
let mut contents = NonEmpty::new(first);
```

```rust
// from crates/isograph_parser/src/chunk.rs
if matches!(peek.view().item, BracketItem::UnmatchedClose) {
    peek.commit();
    continue;
}
```

## Semantic tokens

Before, `parse_iso_literal` returns the tokens from `parse_chunked_iso_literal` directly. The chunker drops stray closers. After, `parse_iso_literal` calls `record_unmatched_closes(&mut tokens, bracket_errors.as_slice())` before converting errors into `ParseError`. The grammar records a spanless comma after each parsed item in `chunk.rs:155–159`. A sort by optional span would move these commas away from their items. The merge leaves them in place. A literal with no stray closer keeps the original token buffer.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
fn record_unmatched_closes(
    tokens: &mut Vec<WithOptionalSpan<IsographSemanticToken>>,
    errors: &[BracketError],
) {
    let mut closes = errors.iter().filter_map(|error| match error {
        BracketError::UnmatchedClose(close) => close.location.wrap_some(),
        BracketError::UnmatchedOpen(_) => None,
    }).peekable();
    if closes.peek().is_none() {
        return;
    }
    let token = |span: Span| WithGenericLocation::new(IsographSemanticToken::Bracket, span.wrap_some());
    let mut merged = Vec::with_capacity(tokens.len() + errors.len());
    tokens.drain(..).for_each(|recorded| {
        if let Some(location) = recorded.location {
            while let Some(close) = closes.next_if(|close| close.start < location.start) {
                merged.push(token(close));
            }
        }
        merged.push(recorded);
    });
    merged.extend(closes.map(token));
    *tokens = merged;
}
```

The matcher tests check the boundary where they previously asserted a cut. The root chunk tests check both surviving names and resolution at the second name. The existing stray closer fixture checks both selection names, the closer token and the single diagnostic when the closer precedes a comma. The diagnostic remains `UnmatchedClose` at the original range.

## Empty input

Before, both paths that return `UnparsedIsoLiteral::Empty` from `parse_chunked_iso_literal` also push the empty literal diagnostic. A literal containing only a stray closer has no root content after chunking but already has its bracket diagnostic.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
errors.push(AstError::EmptyLiteral.with_span(location));
return UnparsedIsoLiteral::Empty.wrap_err();
```

After, both paths only return the same error variant, which denotes a root without grammar content. The diagnostic moves to `parse_iso_literal`, where both results are available. A literal containing just `]` has one unexpected closer diagnostic on that token. Whitespace alone retains the existing empty literal error on the whole input.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
let location = tree.location;
let item = parse_chunked_iso_literal(text, tree, &mut ast_errors, &mut tokens);
if matches!(item, Err(UnparsedIsoLiteral::Empty)) && bracket_errors.is_empty() {
    ast_errors.push(AstError::EmptyLiteral.with_span(location));
}
```
