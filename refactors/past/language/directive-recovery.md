# Recovery after a directive marker

Upstream reads the name after each `@` with `?` in `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:512–542`. A missing name aborts the enclosing selection at line 449 and the declaration at lines 129, 189 and 287. The i2 editor needs the already parsed names and the children that follow. The parser uses the recovery pattern of `consume_to_target` in `crates/isograph_parser/src/parse_iso_literal.rs:411–425` for each directive.

In `entity Foo @`, `field Foo.bad @ { arg }`, `entrypoint Foo.bar @` and `field Foo.x { bar @, other }`, hover and go to definition still resolve the names. References include the parent, the selection and its siblings. The parser reports an expected identifier at the next item or at the end of the chunk. In `field Foo.x @a @ @b { other }`, both named directives retain their names and spans. The formatter skips the malformed literal through its existing parse-error check in `crates/isograph_cli/src/adapter.rs:405`.

## The syntax tree

Before, a malformed directive aborts the whole list. `next_is_at` tests for the first marker before the loop consumes it.

```rust
// from crates/isograph_parser/src/directives.rs
pub struct IsographFieldDirectiveList(#[resolve_field] pub Vec<WithSpan<IsographFieldDirective>>);

fn next_is_at(cursor: &mut ItemCursor<'_>) -> bool;

pub(crate) fn consume_directives(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<IsographFieldDirectiveList>>, WithSpan<AstError>>;
```

After, the first marker starts a nonempty list. Each marker contributes one result. The successful directive carries its span. A missing name has no span of its own. `cursor.report_error` records the diagnostic, and the enclosing list includes the marker. The existing `#[resolve_field(ok)]` traversal reaches every parsed name. `parse_directive_after_at` leaves the next token available on failure, so the next directive, description or selection set can still parse.

```rust
// from crates/isograph_parser/src/directives.rs
pub struct IsographFieldDirectiveList(
    #[resolve_field(ok)] pub NonEmpty<Result<WithSpan<IsographFieldDirective>, ()>>,
);

pub(crate) fn consume_directives(
    cursor: &mut ItemCursor<'_>,
) -> Option<WithSpan<IsographFieldDirectiveList>> {
    let mut consume = || {
        let at = cursor.consume_token_if(NonBracketTokenKind::At, IsographSemanticToken::At)?;
        let directive = parse_directive_after_at(cursor, at.location)
            .map_err(|error| cursor.report_error(error));
        let span = directive.as_ref().map_or(at.location, |parsed| parsed.location);
        (directive, span).wrap_some()
    };
    let (first, mut span) = consume()?;
    let mut directives = NonEmpty::new(first);
    while let Some((directive, location)) = consume() {
        span.end = location.end;
        directives.push(directive);
    }
    IsographFieldDirectiveList(directives).with_span(span).wrap_some()
}
```

In `parse_entity`, `parse_entrypoint`, `parse_selectable_declaration` and `parse_selection`, the first line becomes the second. The enclosing node still stores `Option<WithSpan<IsographFieldDirectiveList>>`. Only absence of a marker gives `None`.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs and crates/isograph_parser/src/selections.rs
let directive_set = consume_directives(cursor)?;
let directive_set = consume_directives(cursor);
```

## Readers of complete syntax

Before, every list item has a name. `directive_set` and `field_directive_set` pass the entries to `from_directives`.

```rust
// from crates/isograph_compiler/src/directive_set.rs
fn from_directives<'de, T: Deserialize<'de>>(
    directives: impl Iterator<Item = &'de WithSpan<IsographFieldDirective>>,
) -> Result<T, DirectiveSetError>;
```

After, the first missing name fails deserialization. File validation skips a second diagnostic for that failure, as it does for an unparsed directive argument. The field's execution plan still requires a complete directive set.

```rust
// from crates/isograph_compiler/src/directive_set.rs
pub enum DirectiveSetError {
    #[error("A directive name did not parse.")]
    UnparsedDirective,
    #[error("{0}")]
    UnparsedArgument(UnparsedDirectiveArgumentError),
    #[error("{0}")]
    Deserialization(DeserializationError),
    #[from(skip)]
    #[error("{}", ValidationError::IntegerDoesNotFitI64)]
    IntegerDoesNotFitI64(Span),
}

fn from_directives<'de, T: Deserialize<'de>>(
    directives: impl Iterator<Item = &'de Result<WithSpan<IsographFieldDirective>, ()>>,
) -> Result<T, DirectiveSetError>;
```

```rust
// from crates/isograph_compiler/src/validation.rs, before
Ok(_) | Err(DirectiveSetError::UnparsedArgument(_)) => None,
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
Ok(_) | Err(DirectiveSetError::UnparsedDirective | DirectiveSetError::UnparsedArgument(_)) => None,
```

Before, the parser rejected the entire selection slot or entrypoint on a missing directive name. After, `reader_selection_set` still reports `ReaderSelectionSetError::Unparsed` before considering duplicates. `entrypoint_keys` still omits incomplete entrypoints from artifacts. Both checks read just the missing name marker. Entity shapes and batch compilation already reject parser errors in `crates/isograph_compiler/src/declaration.rs:116` and `crates/isograph_cli/src/compile.rs:60–66`.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
if selection.directive_set.as_ref().is_some_and(|list| list.item.0.iter().any(Result::is_err)) {
    return ReaderSelectionSetError::Unparsed.wrap_err();
}
```

```rust
// from crates/isograph_compiler/src/schema.rs, before
IsoLiteralItem::Entrypoint(declaration) => SelectableKey {
    entity: declaration.parent_type.item.0,
    selectable: declaration.name.item.0,
}.wrap_some(),
```

```rust
// from crates/isograph_compiler/src/schema.rs, after
IsoLiteralItem::Entrypoint(declaration) => {
    if declaration.directive_set.as_ref().is_some_and(|list| list.item.0.iter().any(Result::is_err)) {
        return None;
    }
    SelectableKey {
        entity: declaration.parent_type.item.0,
        selectable: declaration.name.item.0,
    }.wrap_some()
}
```
