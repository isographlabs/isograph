# Field completion details

Upstream collects selectable names and descriptions in one pass over a parent's selectables in `isograph/crates/isograph_lsp/src/completion.rs:50–91`. Its insertion text looks up the target at lines 92–106. In i2, a known parent name suffices even when the parent declaration is missing. A completion item shows the field name, description and a target detail when the field has a target name. The detail is the full type for a valid application and the written outer name for an incomplete or invalid application. The same rule applies to a local declaration outside the project.

## One source traversal

At `846144750`, completion is the only production reader of `selectables_for_entity`. Before, the memo returns each field's location, parent and role. Completion requests `field_target` on each remaining field with a target. A cold request walks the source literals again for every such field.

```rust
// from crates/isograph_compiler/src/schema.rs, before
#[memo]
pub fn selectables_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Vec<Selectable>;
```

After, the memo extracts only what the editor displays. The first declaration in source order supplies all three values, including the errors used to choose the detail. The sorted map retains the existing name order. The memo includes all first definitions for the given parent, so changing which siblings are selected does not invalidate the list. The editor excludes siblings and the memo never retains the AST, its location or a second copy of the target name. Navigation continues to use `Selectable`.

```rust
// from crates/isograph_compiler/src/schema.rs, after
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionCandidate {
    pub name: SelectableName,
    pub description: Option<DescriptionValue>,
    pub detail: Option<String>,
}

/// The first definition of each selectable name, in name order.
#[memo]
pub fn selectables_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Vec<CompletionCandidate> {
    let mut candidates = BTreeMap::new();
    source_iso_literal_items(db, client).for_each(|source| {
        let IsoLiteralItem::Selectable(declaration) = source.item else {
            return;
        };
        if declaration.parent_type.item.0 != entity_name {
            return;
        }
        let name = declaration.name.item.0;
        candidates.entry(name).or_insert_with(|| CompletionCandidate {
            name,
            description: declaration.description.map(|description| description.item.0),
            detail: target_detail_of_declaration(
                db,
                client,
                declaration,
                source.parsed.errors.as_slice(),
            ),
        });
    });
    candidates.into_values().collect()
}
```

## The target detail

Before, the resolver checks for a `to` clause, then reads its annotation.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
pub fn target_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
) -> Result<Option<EntityType>, TargetTypeError>;
```

After, a bare name supplies its own detail. Only a parsed argument list can give a more informative result. `target_type` keeps the annotation check and the resolution from the previous function. The outer option and the failed clause now belong to `field_target`. The compiler exports `CompletionCandidate` and `target_detail_of_declaration` to the editor. It keeps `target_type` private and `selectable_kind_of_declaration` internal.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub fn target_detail_of_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
) -> Option<String> {
    let target = declaration.target_type.as_ref()?.as_ref().ok()?;
    if let Some(Ok(_)) = target.item.arguments.as_ref()
        && let Ok(resolved) = target_type(db, client, target, errors)
    {
        return resolved.to_string().wrap_some();
    }
    target.item.name.item.0.to_string().wrap_some()
}

fn target_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    annotation: &WithSpan<TypeAnnotation>,
    errors: &[WithSpan<ParseError>],
) -> Result<EntityType, TargetTypeError> {
    if annotation_is_unparsed(annotation, errors).is_some() {
        return TargetTypeError::Unparsed.wrap_err();
    }
    resolve_type(db, client, annotation, &mut |_| {}).map_err(|error| match error {
        TypeResolutionError::Unparsed => TargetTypeError::Unparsed,
        TypeResolutionError::Invalid => TargetTypeError::Invalid,
    })
}
```

The end of `field_target` changes from

```rust
// from crates/isograph_compiler/src/field_declaration.rs
    target_type(db, client, literal.item, literal.parsed.errors.as_slice())
        .map_err(Diagnostic::from)
```

to

```rust
// from crates/isograph_compiler/src/field_declaration.rs
    let Some(target) = literal.item.target_type.as_ref() else {
        return None.wrap_ok();
    };
    let annotation = target.as_ref().map_err(|()| TargetTypeError::Unparsed)?;
    target_type(db, client, annotation, literal.parsed.errors.as_slice())
        .map(Some)
        .map_err(Diagnostic::from)
```

## The editor

Before, the completion mapping calls `completion_item(db, client, selectable)` with the following signature.

```rust
// from crates/isograph_lsp/src/completion.rs, before
fn completion_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selectable: &Selectable,
) -> lsp_types::CompletionItem;
```

After, the filtered iterator uses `.map(completion_item)`. The test of the first definition compares the detail to `"Pet"` instead of inspecting the target entity.

```rust
// from crates/isograph_lsp/src/completion.rs, after
fn completion_item(selectable: &CompletionCandidate) -> lsp_types::CompletionItem {
    lsp_types::CompletionItem {
        label: selectable.name.to_string(),
        kind: lsp_types::CompletionItemKind::FIELD.wrap_some(),
        detail: selectable.detail.clone(),
        documentation: selectable
            .description
            .map(|description| lsp_types::Documentation::String(description.to_string())),
        ..Default::default()
    }
}
```

Local hover previously called `target_type` and fell back to the syntax name on failure. After, the same argument of `selectable_hover_markdown` comes from the shared projection.

```rust
// from crates/isograph_lsp/src/hover.rs, after
target_detail_of_declaration(
    db,
    client,
    field,
    parsed_iso_literal_by_id(db, literal_id)?.errors.as_slice(),
)
```

Hover on a selection still asks for the target of one field. The signature of `target_detail` stays the same and its visibility changes from `pub(crate)` to private.
