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

## Field lookup with a missing parent declaration

Upstream resolves the enclosing entity before completion in `../isograph/crates/isograph_lsp/src/completion.rs:50-57` and before navigating a selection in `../isograph/crates/isograph_lsp/src/goto_definition.rs:76-84`. The i2 field key already holds both names. The editor can look up `Ghost.item` while the user edits the declaration of `Ghost`. The compiler still diagnoses the missing entity. The change applies to the current nominal lookup. Generic field matching still needs the actual parent type and target substitution as described in `docs-website/docs/design-docs/mental-model.md:257-259`.

With `field Ghost.item` and `field Ghost.page { item }`, the selection shows the field signature, goes to the field declaration and contributes a reference. Completion offers visible fields of `Ghost` even in the absence of `entity Ghost`. A nested selection set needs a known target. A field with `to Ghost` supplies the name. A missing field, a field without a target or an incomplete target stops the nested lookup. The same client scope, duplicate order, alias handling and selected sibling filtering apply.

The path lookup returns a parent name or the existing target error. The reference walk reads that name directly for a declaration and the target memo for a nested set. The target memo replaces the separate `nested_selection_set_entity` lookup. The completion memo returns the ordered fields for one name. An empty result represents a name with no visible fields.

### Before in `selectable_for_path.rs`

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs
pub fn entity_for_selection_set_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection_set_path: &SelectionSetPath<'_>,
) -> DiagnosticResult<EntityName> {
    let entity_name = match selection_set_path.parent.reference() {
        SelectionSetParent::SelectableDeclaration(selectable_declaration_path) => {
            selectable_declaration_path.inner.parent_type.item.0
        }
        SelectionSetParent::Selection(selection_path) => selectable_target(
            selectable_for_selection_path(db, client, selection_path)?.reference(),
        )?,
    };
    entity_named(db, client, entity_name)
        .clone_err()
        .map(|entity| entity.name)
}
```

### After in `selectable_for_path.rs`

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs
pub fn entity_for_selection_set_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection_set_path: &SelectionSetPath<'_>,
) -> DiagnosticResult<EntityName> {
    match selection_set_path.parent.reference() {
        SelectionSetParent::SelectableDeclaration(declaration) => {
            declaration.inner.parent_type.item.0.wrap_ok()
        }
        SelectionSetParent::Selection(selection) => {
            selectable_target(selectable_for_selection_path(db, client, selection)?.reference())
        }
    }
}
```

### Before in `references.rs`

```rust
// from crates/isograph_compiler/src/references.rs
fn selectable_declaration_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    declaration: &'a SelectableDeclaration,
) -> ReferenceIter<'a> {
    let variables = declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .flat_map(|variable| type_references(variable.item.type_.item.reference()))
        .map(entity_reference);
    let target = declaration
        .target_type
        .iter()
        .flatten()
        .flat_map(|target| type_references(target.item.reference()))
        .map(entity_reference);
    let selections = declaration
        .selection_set
        .iter()
        .filter_map(move |selection_set| {
            let entity = entity_named(db, client, declaration.parent_type.item.0)
                .as_ref()
                .ok()?;
            selection_set_references(db, client, entity.name, selection_set.item.reference())
                .wrap_some()
        })
        .flatten();
    std::iter::once(entity_reference(declaration.parent_type))
        .chain(variables)
        .chain(target)
        .chain(selections)
        .boxed()
}

fn selection_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection: &'a Selection,
) -> ReferenceIter<'a> {
    let key = SelectableKey {
        entity: parent,
        selectable: selection.name.item.0.unchecked_conversion(),
    };
    let nested = selection
        .selection_set
        .iter()
        .filter_map(move |nested| {
            selection_set_references(
                db,
                client,
                nested_selection_set_entity(db, client, key)?,
                nested.item.reference(),
            )
            .wrap_some()
        })
        .flatten();
    std::iter::once(ReferenceTarget::Selectable(key).with_span(selection.name.location))
        .chain(nested)
        .boxed()
}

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

### After in `references.rs`

```rust
// from crates/isograph_compiler/src/references.rs
fn selectable_declaration_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    declaration: &'a SelectableDeclaration,
) -> ReferenceIter<'a> {
    let variables = declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .flat_map(|variable| type_references(variable.item.type_.item.reference()))
        .map(entity_reference);
    let target = declaration
        .target_type
        .iter()
        .flatten()
        .flat_map(|target| type_references(target.item.reference()))
        .map(entity_reference);
    let selections = declaration.selection_set.iter().flat_map(move |set| {
        selection_set_references(
            db,
            client,
            declaration.parent_type.item.0,
            set.item.reference(),
        )
    });
    std::iter::once(entity_reference(declaration.parent_type))
        .chain(variables)
        .chain(target)
        .chain(selections)
        .boxed()
}

fn selection_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection: &'a Selection,
) -> ReferenceIter<'a> {
    let key = SelectableKey {
        entity: parent,
        selectable: selection.name.item.0.unchecked_conversion(),
    };
    let nested = selection.selection_set.iter().flat_map(move |set| {
        selection_set_target(db, client, key.entity, key.selectable)
            .iter()
            .flat_map(move |target| {
                selection_set_references(db, client, target.dereference(), set.item.reference())
            })
    });
    std::iter::once(ReferenceTarget::Selectable(key).with_span(selection.name.location))
        .chain(nested)
        .boxed()
}
```

### Before in `schema.rs`

```rust
// from crates/isograph_compiler/src/schema.rs
#[memo]
pub fn selectables_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<Vec<Selectable>> {
    entity_named(db, client, entity_name).clone_err()?;
    let source =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => (declaration.parent_type.item.0
                == entity_name)
                .to_option()
                .map(|()| {
                    selectable_of_declaration(
                        source_item.path,
                        source_item.extraction.iso_literal_start_index,
                        declaration,
                    )
                }),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        });
    source
        .fold(
            BTreeMap::<SelectableName, Selectable>::new(),
            |mut by_name, selectable| {
                by_name.entry(selectable.name).or_insert(selectable);
                by_name
            },
        )
        .into_values()
        .collect::<Vec<_>>()
        .wrap_ok()
}
```

### After in `schema.rs`

```rust
// from crates/isograph_compiler/src/schema.rs
#[memo]
pub fn selectables_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Vec<Selectable> {
    let source =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => (declaration.parent_type.item.0
                == entity_name)
                .to_option()
                .map(|()| {
                    selectable_of_declaration(
                        source_item.path,
                        source_item.extraction.iso_literal_start_index,
                        declaration,
                    )
                }),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        });
    source
        .fold(
            BTreeMap::<SelectableName, Selectable>::new(),
            |mut by_name, selectable| {
                by_name.entry(selectable.name).or_insert(selectable);
                by_name
            },
        )
        .into_values()
        .collect()
}
```

### Before in `completion.rs`

```rust
// from crates/isograph_lsp/src/completion.rs
    selectables_for_entity(db, client, entity)
        .as_ref()
        .ok()?
        .iter()
        .filter(|selectable| !selected.contains(&selectable.name))
        .map(completion_item)
        .collect::<Vec<_>>()
        .wrap_some()
```

### After in `completion.rs`

```rust
// from crates/isograph_lsp/src/completion.rs
    selectables_for_entity(db, client, entity)
        .iter()
        .filter(|selectable| !selected.contains(&selectable.name))
        .map(completion_item)
        .collect::<Vec<_>>()
        .wrap_some()
```

## Field diagnostics with a missing parent declaration

Upstream resolves the parent before it checks a pointer target in `isograph/crates/isograph_schema/src/process_client_field_declaration.rs:91-126`. The i2 compiler collects independent errors for each field. The [selectable key](../../docs-website/docs/design-docs/mental-model.md#selectable) already identifies a field by its written parent and field names. A missing parent declaration leaves both names available. Duplicate parameters and literal parameter names depend only on the field's parameter list. A target has its own name and lookup.

For `field Ghost.item` followed by `field Ghost.item(true: Number, true: String) to Missing { x }`, the first declaration reports the unknown parent. The second reports the unknown parent, duplicate field, duplicate argument definition, both literal argument names and unknown target, in that order. The TypeScript host also reports each use of the reserved word `true` as an argument label. The editor lists the host errors first. The CLI collects the same diagnostics and sorts them by file and start position. Selection validation still requires the parent declaration, so `x` gives no additional error until `Ghost` resolves.

### Before

`item_validation_errors` chains the result of `selectable_declaration_errors` between the syntax checks and the field's directive checks. The missing parent arm returns only one error.

```rust
// from crates/isograph_compiler/src/validation.rs
fn selectable_declaration_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    declaration: &'a SelectableDeclaration,
) -> ValidationErrors<'a>;

Err(_) => std::iter::once(
    ValidationError::UnknownEntity(UnknownEntityError(entity))
        .with_span(declaration.parent_type.location),
)
.boxed(),
```

### After

The lookup result gives the parent error or permits the selection walk. The field key, location, duplicate and target bindings move unchanged from the success arm at `validation.rs:387-414`. One iterator chain covers both cases. Neither case needs its own boxed iterator.

```rust
// from crates/isograph_compiler/src/validation.rs
fn selectable_declaration_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    declaration: &'a SelectableDeclaration,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a;

let parent = entity_named(db, client, entity).as_ref();
let selections = parent.ok().and(declaration.selection_set.as_ref());
parent
    .err()
    .map(|_| {
        ValidationError::UnknownEntity(UnknownEntityError(entity))
            .with_span(declaration.parent_type.location)
    })
    .into_iter()
    .chain(duplicate)
    .chain(duplicate_argument_definition_errors(
        key,
        declaration.variable_definitions.as_ref(),
    ))
    .chain(literal_argument_name_errors(
        declaration.variable_definitions.as_ref(),
    ))
    .chain(targets)
    .chain(selections.into_iter().flat_map(move |selection_set| {
        validate_selection_set(db, client, entity, selection_set.item.reference())
    }))
```
