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

Upstream requires a closing token for the complete list at `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:551–569`. The i2 parser recovers the full extent of an incomplete application and keeps its opening token separate, as it does for other groups. In `field Query.f(y: String, x: Option<Array<Number)` both unclosed angles belong to the type of `x`. The parameter list has a real closing parenthesis. The compiler can still read `y` and the positions of both parameters.

Before, the marker covered only the opening character.

```rust
// from crates/isograph_parser/src/matched_brackets.rs
items.push(BracketItem::UnclosedAngle.with_span(opening.location));
```

After, the outer location extends through the recovered group. The payload records the opening character's location. The parser uses the outer location for the type annotation and the token location for highlighting.

```rust
// from crates/isograph_parser/src/matched_brackets.rs
SplitToken::Bracket(BracketToken::Open(kind)) => {
    let token = peek.commit();
    let opening = OpenBracket(kind).with_span(token.location);
    let group = parse_bracketed(tokens, enclosing_stack, emit, opening, literal_length);
    if kind == BracketKind::Angle && group.item.closing.is_none() {
        items.push(BracketItem::UnclosedAngle(opening.location).with_span(group.location));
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

## The opening angle token

Before, the marker had no payload. The cursor and the leftover token reader used the whole item location for highlighting.

```rust
// from crates/isograph_parser/src/chunk.rs
pub struct UnclosedAngle;
```

After, `to_content` carries the opening location from the matched item to the chunk. Both `record_leftover_extra` and the cursor use this location for the token.

```rust
// from crates/isograph_parser/src/chunk.rs
pub struct UnclosedAngle(pub Span);

BracketItem::UnclosedAngle(opening) => {
    ChunkContentItem::UnclosedAngle(UnclosedAngle(opening.dereference()))
}
```

```rust
// from crates/isograph_parser/src/chunk_stream.rs
ChunkContentItem::UnclosedAngle(opening) => opening.0,
```

## Complete lists in compiler reads

Upstream requests complete arguments at `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:551–569` and complete selections at lines 349–357. The i2 editor retains both incomplete lists. A request for the arguments, selections or directives of a field checks the brackets of that part only. For example, in `field Query.Foo(x: Number) { bar`, the field and parameter readers still get the name and the argument, while a plan for the field receives an error on the incomplete selection set. In `field Query.Foo(x: Option<Number)`, the enclosing parentheses match. The existing parameter type error stays with `x` while its position is available.

### Error locations

Before, `SourceIsoLiteralItem` holds the borrowed parse, with its original errors. After, the same view also provides an iterator over the bracket errors in one group. The ranges are literal-relative. The iterator uses the existing error span to distinguish errors in an individual parameter type from errors in the enclosing list. No error list is copied into the declaration memo.

```rust
// from crates/isograph_compiler/src/schema.rs
impl<THost: HostLanguage, TItem> SourceIsoLiteralItem<'_, THost, TItem> {
    pub(crate) fn bracket_errors_in(&self, span: Span) -> impl Iterator<Item = WithSpan<&BracketError>> {
        self.parsed.errors.iter().filter_map(move |error| {
            let ParseError::Bracket(bracket) = error.item.reference() else {
                return None;
            };
            span.contains(error.location).to_option().map(|()| bracket.with_span(error.location))
        })
    }
}
```

### Argument positions

Before, `field_argument_names` and `field_argument_definitions` pass the entire declaration into `first_arguments`.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
fn first_arguments(
    key: SelectableKey,
    declaration: &SelectableDeclaration,
) -> impl Iterator<Item = DiagnosticResult<&Slot<VariableDeclaration, UnparsedChunkItems>>>;
```

After, both pass `argument_list(literal.reference())?` instead of `literal.item`. The first occurrence of each name still determines its position. The only change inside `first_arguments` replaces `declaration.variable_definitions.iter().flat_map(|list| list.item.0.iter())` with `definitions.into_iter().flat_map(|list| list.0.iter())`.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
fn argument_list<'a>(
    literal: &SourceIsoLiteralItem<'a, impl HostLanguage, SelectableDeclaration>,
) -> DiagnosticResult<Option<&'a VariableDeclarationList>> {
    let Some(list) = literal.item.variable_definitions.as_ref() else {
        return None.wrap_ok();
    };
    if let Some(error) = literal.bracket_errors_in(list.location).find(|error| {
        !items_that_parsed(list.item.0.reference())
            .any(|definition| definition.item.type_.location.contains(error.location))
    }) {
        return Diagnostic::new(error.item.to_string(), None).wrap_err();
    }
    list.item.reference().wrap_some().wrap_ok()
}

fn first_arguments(
    key: SelectableKey,
    definitions: Option<&VariableDeclarationList>,
) -> impl Iterator<Item = DiagnosticResult<&Slot<VariableDeclaration, UnparsedChunkItems>>>;
```

### Selection and directive sets

Before, `selectable_reader_selection_set` and `field_directive_set` read the owned `field_declaration`. The borrowed lookup below is private.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
fn field_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>>;
```

After, `field_literal` has crate visibility and the same signature. Both readers retain their existing keys, return types and missing-field diagnostic. The selection reader checks the outer selection span once, which includes the nested groups. The directive reader limits the check to the directive list. Both use the first declaration's own errors.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
let literal = field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
let Some(selection_set) = literal.item.selection_set.as_ref() else {
    return None.wrap_ok();
};
if let Some(error) = literal.bracket_errors_in(selection_set.location).next() {
    return Diagnostic::new(error.item.to_string(), None).wrap_err();
}
reader_selection_set(selection_set.item.reference()).map(Postfix::wrap_some)
```

```rust
// from crates/isograph_compiler/src/directive_set.rs
let literal = field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
let directives = literal.item.directive_set.as_ref();
if let Some(list) = directives
    && let Some(error) = literal.bracket_errors_in(list.location).next()
{
    return Diagnostic::new(error.item.to_string(), None).wrap_err();
}
from_directives(directives.into_iter().flat_map(|list| list.item.0.iter()))
    .map_err(|error| Diagnostic::new(error.to_string(), None))
```

Before, `entrypoint_keys` skips an entrypoint whose directive list has a failed name. After, the same guard covers a broken argument group in the list. The declaration remains available to the editor.

```rust
// from crates/isograph_compiler/src/schema.rs
if declaration.directive_set.as_ref().is_some_and(|list| {
    list.item.0.iter().any(Result::is_err)
        || source_item.bracket_errors_in(list.location).next().is_some()
}) {
    return None;
}
```
