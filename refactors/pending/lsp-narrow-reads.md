# Editor queries read only the inputs they need

The editor returns the same locations, argument signatures and errors after an edit. Each change narrows one dependency or one traversal.

## References request a line index only for files with matching uses

Upstream has no reference handler in `../isograph/crates/isograph_lsp/src`. In i2, `references_to` calls this function for each source path. A peek at the filtered iterator establishes that at least one occurrence needs UTF-16 conversion. It retains the first occurrence and preserves the source order of all ranges. A file with no occurrences or no line index still contributes no entry.

### Before

```rust
// from crates/isograph_lsp/src/references.rs
fn references_in_file_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    target: ReferenceTarget,
) -> Option<Vec<lsp_types::Range>> {
    let references = references_in_file(db, client, path).as_ref()?;
    let line_index = iso_literal_line_index(db, client, path).as_ref()?;
    let ranges = references
        .iter()
        .filter(|reference| reference.item == target)
        .map(|reference| line_index.range(reference.location))
        .collect::<Vec<_>>();
    (!ranges.is_empty()).to_option().map(|()| ranges)
}
```

### After

```rust
// from crates/isograph_lsp/src/references.rs
fn references_in_file_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    target: ReferenceTarget,
) -> Option<Vec<lsp_types::Range>> {
    let mut references = references_in_file(db, client, path)
        .as_ref()?
        .iter()
        .filter(|reference| reference.item == target)
        .peekable();
    references.peek()?;
    let line_index = iso_literal_line_index(db, client, path).as_ref()?;
    references
        .map(|reference| line_index.range(reference.location))
        .collect::<Vec<_>>()
        .wrap_some()
}
```

## Nested references depend on the selected field target

Upstream resolves the parent and field together in `../isograph/crates/isograph_lsp/src/goto_definition.rs:76`. In i2, `selection_references` needs only the target name to descend. The existing `selection_set_target` memo in `crates/isograph_compiler/src/schema.rs:172` keeps changes to a field description or definition location out of that dependency. The walk still stops when the field or its target cannot be resolved.

### Before

```rust
// from crates/isograph_compiler/src/references.rs
fn nested_selection_set_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<EntityName> {
    let selectable = selectable_named(db, client, key.entity, key.selectable)
        .as_ref()
        .ok()?;
    let target = selectable_target(selectable).ok()?;
    entity_named(db, client, target)
        .as_ref()
        .ok()
        .map(|entity| entity.name)
}
```

### After

```rust
// from crates/isograph_compiler/src/references.rs
fn nested_selection_set_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<EntityName> {
    let target = selection_set_target(db, client, key.entity, key.selectable)
        .as_ref()
        .ok()?;
    entity_named(db, client, target.dereference())
        .as_ref()
        .ok()
        .map(|entity| entity.name)
}
```

## A field lookup stops at the first matching declaration

Upstream uses a map keyed by parent and field in `../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:90`. In i2, `field_argument_definitions` and other readers of the first declaration need the earliest match from the ordered source iterator. The lookup clones only that declaration and its context. Readers that list duplicates keep the entire list.

### Before

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> Option<FieldDeclaration<LiteralContextOf<TProfile>>> {
    let EntityNameAndSelectableName {
        parent_entity_name,
        selectable_name,
    } = field;
    let declarations =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => (declaration.parent_type.item.0
                == parent_entity_name
                && declaration.name.item.0 == selectable_name)
                .to_option()
                .map(|()| FieldDeclaration {
                    path: source_item.path,
                    literal_start: source_item.literal_start,
                    context: source_item.context.clone(),
                    declaration: declaration.clone(),
                }),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        });
    Definitions::of(declarations).map(|definitions| definitions.first)
}
```

### After

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> Option<FieldDeclaration<LiteralContextOf<TProfile>>> {
    let EntityNameAndSelectableName {
        parent_entity_name,
        selectable_name,
    } = field;
    source_iso_literal_items(db, client).find_map(|source_item| match source_item.item {
        IsoLiteralItem::Selectable(declaration) => (declaration.parent_type.item.0
            == parent_entity_name
            && declaration.name.item.0 == selectable_name)
            .to_option()
            .map(|()| FieldDeclaration {
                path: source_item.path,
                literal_start: source_item.literal_start,
                context: source_item.context.clone(),
                declaration: declaration.clone(),
            }),
        IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
    })
}
```

## The parser records only unconsumed tokens during recovery

Upstream propagates a parse error in `../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:449`. In i2, `parse_stream` retains a failed slot for cursor resolution. The root parser and each chunk supply the original contents when a failed parse exhausts the stream. Those contents already have their semantic tokens. The fallback supplies the recovery span and token tree only.

`ItemCursor::consume_token_if` records the consumed token. `ItemCursor::consume_group_if` records both delimiters and the grammar visits each child chunk. The only skipped items are line breaks, which have no semantic role. `ChunkStream::remaining_contents` yields a disjoint suffix, so each token there needs one visit. A malformed suffix of length n takes n token visits without searching previously recorded spans. A failed parse still retains both the original semantic roles and the source ranges for cursor resolution.

### Before

```rust
// from crates/isograph_parser/src/chunk.rs
fn record_leftover_span(
    tokens: &mut Vec<WithOptionalSpan<IsographSemanticToken>>,
    role: Option<IsographSemanticToken>,
    span: Span,
) {
    if let Some(role) = role
        && tokens
            .iter()
            .all(|recorded| recorded.location != span.wrap_some())
    {
        tokens.push(WithGenericLocation::new(role, span.wrap_some()));
    }
}

pub(crate) fn parse_stream<'a, P>(
    stream: &mut ChunkStream<'a>,
    leftover: Expectation,
    parse: impl FnOnce(&mut ItemCursor<'_>) -> Result<P, WithSpan<AstError>>,
    failed_extra: impl FnOnce() -> NonEmpty<WithSpan<ChunkContentItem>>,
) -> WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>> {
    match stream.cursor().spanning(parse) {
        Ok(item) => {
            let extra = match stream.remaining_contents() {
                None => None,
                Some(remaining) => {
                    stream.cursor().report_error(
                        AstError::expected(
                            leftover,
                            Found::from(remaining.first().item.reference()),
                        )
                        .with_span(remaining.first().location),
                    );
                    let leftover_span =
                        Span::join(remaining.first().location, remaining.last().location);
                    let extra = UnparsedChunkItems(remaining);
                    record_leftover_extra(stream.tokens(), extra.reference());
                    extra.with_span(leftover_span).wrap_some()
                }
            };
            let location = match extra.as_ref() {
                None => item.location,
                Some(extra) => Span::join(item.location, extra.location),
            };
            Slot { item, extra }.wrap_ok().with_span(location)
        }
        Err(reason) => {
            stream.cursor().report_error(reason);
            let unparsed = UnparsedChunkItems(match stream.remaining_contents() {
                Some(remaining) => remaining,
                None => failed_extra(),
            });
            let location = Span::join(unparsed.0.first().location, unparsed.0.last().location);
            record_leftover_extra(stream.tokens(), unparsed.reference());
            unparsed.wrap_err().with_span(location)
        }
    }
}
```

### After

```rust
// from crates/isograph_parser/src/chunk.rs
fn record_leftover_span(
    tokens: &mut Vec<WithOptionalSpan<IsographSemanticToken>>,
    role: Option<IsographSemanticToken>,
    span: Span,
) {
    if let Some(role) = role {
        tokens.push(WithGenericLocation::new(role, span.wrap_some()));
    }
}

pub(crate) fn parse_stream<'a, P>(
    stream: &mut ChunkStream<'a>,
    leftover: Expectation,
    parse: impl FnOnce(&mut ItemCursor<'_>) -> Result<P, WithSpan<AstError>>,
    failed_extra: impl FnOnce() -> NonEmpty<WithSpan<ChunkContentItem>>,
) -> WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>> {
    match stream.cursor().spanning(parse) {
        Ok(item) => {
            let extra = match stream.remaining_contents() {
                None => None,
                Some(remaining) => {
                    stream.cursor().report_error(
                        AstError::expected(
                            leftover,
                            Found::from(remaining.first().item.reference()),
                        )
                        .with_span(remaining.first().location),
                    );
                    let leftover_span =
                        Span::join(remaining.first().location, remaining.last().location);
                    let extra = UnparsedChunkItems(remaining);
                    record_leftover_extra(stream.tokens(), extra.reference());
                    extra.with_span(leftover_span).wrap_some()
                }
            };
            let location = match extra.as_ref() {
                None => item.location,
                Some(extra) => Span::join(item.location, extra.location),
            };
            Slot { item, extra }.wrap_ok().with_span(location)
        }
        Err(reason) => {
            stream.cursor().report_error(reason);
            let unparsed = match stream.remaining_contents() {
                Some(remaining) => {
                    let extra = UnparsedChunkItems(remaining);
                    record_leftover_extra(stream.tokens(), extra.reference());
                    extra
                }
                None => UnparsedChunkItems(failed_extra()),
            };
            let location = Span::join(unparsed.0.first().location, unparsed.0.last().location);
            unparsed.wrap_err().with_span(location)
        }
    }
}
```
