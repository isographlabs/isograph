# Step 3: validation accepts what the construction demo writes

Overview: [overview.md](overview.md), decisions 4, 6 and 10.

The demo's literals have three things validation rejects or ignores today. After this step:

1. `entrypoint Query.HomePage`, where `Query` is declared by `` iso(`entity Query`) ``, has no error. Today it is `EntrypointNotFetchable`: "`Query` is declared in source files, so the network protocol cannot fetch it."
2. A selection without braces of a field declared with `to` has no error: `name` in `field Query.HomePage { user { name } }`, where `name` is `field User.name to Name`. Today it is `MissingSelectionSet`.
3. `` iso(`entity User`)<T>() `` that is not assigned to an exported const is an error, as a `field` literal is today. The generated files import the const.

An entrypoint that names a field declared with `to` becomes an error, as upstream (`../isograph/crates/isograph_schema/src/memoized/entrypoint_access.rs:62-104` accepts only a client field).

No query is generated for an entrypoint on a source entity, and that needs no change: `query_for_entrypoint` keeps returning `NotFetchable(Entity(SourceEntity))`, which `iso_literal_generation_errors_in_file` already drops (`crates/isograph_compiler/src/generation_errors.rs:103-108`).

## What the user sees

| Source | Before | After |
| --- | --- | --- |
| `entity Query`, `field Query.HomePage`, `entrypoint Query.HomePage` | `EntrypointNotFetchable` on `Query` | no error |
| `field Query.user to User`, `entrypoint Query.user` | `EntrypointNotFetchable` on `Query` | ``"`Query.user` is declared with `to`; an entrypoint names a field declared without `to`."`` on `user` |
| an entrypoint on a GraphQL `Query` type | no error | no error |
| `field User.name to Name`, `field Query.X { user { name } }` | `MissingSelectionSet` on `name` | no error |
| `pets` from a GraphQL schema returning an object type, `field Query.X { pets }` | `MissingSelectionSet` on `pets` | `MissingSelectionSet` on `pets` |
| `` const User = iso(`entity User`)<T>(); `` | no error | ``"This isograph entity literal must be exported as a named export, for example as `export const User`"`` on `User` |
| `` export const StringEntity = iso(`entity String`)<string>(); `` | no error | no error. The const's name is free. |

## 1. The entrypoint's root

Upstream has no source entities. i2's `entrypoint_fetch_plan` rejects them. This step replaces it with `entrypoint_root`, which returns which of the two an entrypoint's entity is. Step 4 reads the `Source` variant to decide that an entrypoint gets an execution plan.

### Existing properties this step alters

- `entrypoint_fetch_plan` is removed. Its two callers call `entrypoint_root`.
- `EntrypointNotFetchableError` gains the variant `ClientPointer`.
- `entity_fetch_plan` keeps its signature. Its `Protocol` arm becomes the new function `protocol_entity_fetch_plan`, so that a caller that has already matched `EntityOrigin::Protocol` does not pass the whole entity again.

```rust
// from crates/isograph_compiler/src/entrypoint.rs, before
/// The protocol's plan for fetching `entity` by itself.
pub fn entity_fetch_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: &ProfileEntity<TProfile>,
) -> Result<ProfileFetchPlan<TProfile>, ProfileEntityNotFetchableError<TProfile>> {
    let data = match entity.origin.reference() {
        EntityOrigin::Source => {
            return EntityNotFetchableError::SourceEntity(entity.name).wrap_err();
        }
        EntityOrigin::Protocol(data) => data,
    };
    match TProfile::NetworkProtocol::entity_shape(data) {
        EntityShape::Composite(_) => {}
        EntityShape::Leaf | EntityShape::Input => {
            return EntityNotFetchableError::NotComposite(entity.name).wrap_err();
        }
    }
    TProfile::NetworkProtocol::fetch_plan(db, client, entity.name)
        .map_err(EntityNotFetchableError::Protocol)
}
```

```rust
// from crates/isograph_compiler/src/entrypoint.rs, after
/// The protocol's plan for fetching `entity` by itself.
pub fn entity_fetch_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: &ProfileEntity<TProfile>,
) -> Result<ProfileFetchPlan<TProfile>, ProfileEntityNotFetchableError<TProfile>> {
    match entity.origin.reference() {
        EntityOrigin::Source => EntityNotFetchableError::SourceEntity(entity.name).wrap_err(),
        EntityOrigin::Protocol(data) => protocol_entity_fetch_plan(db, client, entity.name, data),
    }
}

/// The protocol's plan for fetching by itself the entity named `name`, which the protocol
/// defines with `data`.
fn protocol_entity_fetch_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
    data: &<TProfile::NetworkProtocol as NetworkProtocol>::EntityData,
) -> Result<ProfileFetchPlan<TProfile>, ProfileEntityNotFetchableError<TProfile>> {
    match TProfile::NetworkProtocol::entity_shape(data) {
        EntityShape::Composite(_) => {}
        EntityShape::Leaf | EntityShape::Input => {
            return EntityNotFetchableError::NotComposite(name).wrap_err();
        }
    }
    TProfile::NetworkProtocol::fetch_plan(db, client, name)
        .map_err(EntityNotFetchableError::Protocol)
}
```

```rust
// from crates/isograph_compiler/src/entrypoint.rs, before
/// The protocol's plan for fetching `entity` as the parent of the entrypoint `selectable`.
pub fn entrypoint_fetch_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: &ProfileEntity<TProfile>,
    selectable: &ProfileSelectable<TProfile>,
) -> Result<ProfileEntrypointFetch<TProfile>, ProfileEntrypointNotFetchableError<TProfile>> {
    if let SelectableKind::Server(_) = selectable.kind {
        return EntrypointNotFetchableError::ProtocolSelectable(SelectableKey {
            entity: selectable.parent_entity,
            selectable: selectable.name,
        })
        .wrap_err();
    }
    let plan =
        entity_fetch_plan(db, client, entity).map_err(EntrypointNotFetchableError::Entity)?;
    match TProfile::NetworkProtocol::entrypoint_wrapper(plan.reference()) {
        EntrypointWrapper::Unwrapped(roots) => EntrypointFetch { plan, roots }.wrap_ok(),
        EntrypointWrapper::Wrapped => {
            EntrypointNotFetchableError::WrappedNotSupported(entity.name).wrap_err()
        }
    }
}
```

```rust
// from crates/isograph_compiler/src/entrypoint.rs, after
/// Where the record an entrypoint's selections are on comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntrypointRoot<TFetchPlan> {
    /// The entity is declared in source files. The caller of the entrypoint passes the record,
    /// and nothing is requested.
    Source,
    Protocol(EntrypointFetch<TFetchPlan>),
}

pub type ProfileEntrypointRoot<TProfile> = EntrypointRoot<ProfileFetchPlan<TProfile>>;

/// The root of the entrypoint `selectable` on `entity`. An entrypoint names a `field`
/// declaration without `to`.
pub fn entrypoint_root<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: &ProfileEntity<TProfile>,
    selectable: &ProfileSelectable<TProfile>,
) -> Result<ProfileEntrypointRoot<TProfile>, ProfileEntrypointNotFetchableError<TProfile>> {
    let key = SelectableKey {
        entity: selectable.parent_entity,
        selectable: selectable.name,
    };
    match selectable.kind.reference() {
        SelectableKind::Server(_) => {
            return EntrypointNotFetchableError::ProtocolSelectable(key).wrap_err();
        }
        SelectableKind::ClientPointer(_) => {
            return EntrypointNotFetchableError::ClientPointer(key).wrap_err();
        }
        SelectableKind::ClientField => {}
    }
    let data = match entity.origin.reference() {
        EntityOrigin::Source => return EntrypointRoot::Source.wrap_ok(),
        EntityOrigin::Protocol(data) => data,
    };
    let plan = protocol_entity_fetch_plan(db, client, entity.name, data)
        .map_err(EntrypointNotFetchableError::Entity)?;
    match TProfile::NetworkProtocol::entrypoint_wrapper(plan.reference()) {
        EntrypointWrapper::Unwrapped(roots) => {
            EntrypointRoot::Protocol(EntrypointFetch { plan, roots }).wrap_ok()
        }
        EntrypointWrapper::Wrapped => {
            EntrypointNotFetchableError::WrappedNotSupported(entity.name).wrap_err()
        }
    }
}
```

`crates/isograph_compiler/src/lib.rs:33-34` exports `entrypoint_root`, `EntrypointRoot` and `ProfileEntrypointRoot` where it exports `entrypoint_fetch_plan` today.

```rust
// from crates/isograph_compiler/src/validation.rs, EntrypointNotFetchableError, added after ProtocolSelectable
    #[error("`{}.{}` is declared with `to`; an entrypoint names a field declared without `to`.", .0.entity, .0.selectable)]
    ClientPointer(SelectableKey),
```

The two callers:

```rust
// from crates/isograph_compiler/src/validation.rs, entrypoint_declaration_error, before
    let location = |error: &EntrypointNotFetchableError<_>| match error {
        EntrypointNotFetchableError::ProtocolSelectable(_) => declaration.name.location,
        EntrypointNotFetchableError::Entity(_)
        | EntrypointNotFetchableError::WrappedNotSupported(_) => declaration.parent_type.location,
    };
    entrypoint_fetch_plan(db, client, entity, selectable)
        .err()
```

```rust
// from crates/isograph_compiler/src/validation.rs, entrypoint_declaration_error, after
    let location = |error: &EntrypointNotFetchableError<_>| match error {
        EntrypointNotFetchableError::ProtocolSelectable(_)
        | EntrypointNotFetchableError::ClientPointer(_) => declaration.name.location,
        EntrypointNotFetchableError::Entity(_)
        | EntrypointNotFetchableError::WrappedNotSupported(_) => declaration.parent_type.location,
    };
    entrypoint_root(db, client, entity, selectable)
        .err()
```

The doc comment of `entrypoint_declaration_error` becomes: ``/// `entrypoint E.f`: `E` and `E.f` are defined, `E.f` is a `field` declaration without `to`, and `E` is declared in source files or the protocol can fetch it.``

```rust
// from crates/isograph_compiler/src/query.rs, query_for_entrypoint, before
    let EntrypointFetch { plan, roots } = entrypoint_fetch_plan(
        db,
        client,
        entity_value.reference(),
        selectable_value.reference(),
    )
    .map_err(EntrypointQueryError::NotFetchable)?;
```

```rust
// from crates/isograph_compiler/src/query.rs, query_for_entrypoint, after
    let EntrypointFetch { plan, roots } = match entrypoint_root(
        db,
        client,
        entity_value.reference(),
        selectable_value.reference(),
    )
    .map_err(EntrypointQueryError::NotFetchable)?
    {
        EntrypointRoot::Protocol(fetch) => fetch,
        EntrypointRoot::Source => {
            return EntrypointQueryError::NotFetchable(EntrypointNotFetchableError::Entity(
                EntityNotFetchableError::SourceEntity(entity),
            ))
            .wrap_err();
        }
    };
```

Every other exhaustive match on `EntrypointNotFetchableError` gets `ClientPointer` beside `ProtocolSelectable`. `cargo check --workspace` names each one.

## 2. A selection without braces of a field declared with `to`

Upstream requires a selection set on a selection of an object. Decision 6 of the overview holds that a field declared with `to` is selected with or without braces, because its `noSelectionSet` function exists for the reader without braces. A selection of a protocol selectable keeps today's rule.

### Existing properties this step alters

- `target_errors` is replaced by two functions, one per case of its `selection_set: Option<_>` parameter: `selection_set_errors` and `protocol_selection_without_selection_set_error`.
- A selection without braces of a field declared with `to` whose target is an input type no longer reports `InputTarget` on the selection. The declaration already reports `InvalidEntity(InputTarget)` on its `to` clause (`pointer_target_error`).

```rust
// from crates/isograph_compiler/src/validation.rs, validate_selection, before
            let nested: ValidationErrors<'a, TProfile> =
                match (selection.selection_set.as_ref(), selectable.target_entity()) {
                    (None, None) => std::iter::empty().boxed(),
                    (Some(nested), None) => std::iter::once(
                        ValidationError::SelectionSetOnFieldWithoutTarget(
                            SelectionSetOnFieldWithoutTargetError(key),
                        )
                        .with_span(nested.location),
                    )
                    .boxed(),
                    (selection_set, Some(target)) => {
                        target_errors(db, client, variables, key, selection, selection_set, target)
                    }
                };
```

```rust
// from crates/isograph_compiler/src/validation.rs, validate_selection, after
            let nested: ValidationErrors<'a, TProfile> = match selection.selection_set.as_ref() {
                Some(nested) => match selectable.target_entity() {
                    None => std::iter::once(
                        ValidationError::SelectionSetOnFieldWithoutTarget(
                            SelectionSetOnFieldWithoutTargetError(key),
                        )
                        .with_span(nested.location),
                    )
                    .boxed(),
                    Some(target) => {
                        selection_set_errors(db, client, variables, key, selection, nested, target)
                    }
                },
                None => match selectable.kind.reference() {
                    SelectableKind::ClientField | SelectableKind::ClientPointer(_) => {
                        std::iter::empty().boxed()
                    }
                    SelectableKind::Server(server) => server
                        .target
                        .inner_values()
                        .next()
                        .copied()
                        .and_then(|target| {
                            protocol_selection_without_selection_set_error(
                                db, client, key, selection, target,
                            )
                        })
                        .into_iter()
                        .boxed(),
                },
            };
```

```rust
// from crates/isograph_compiler/src/validation.rs, before
fn target_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
    key: SelectableKey,
    selection: &'a Selection,
    selection_set: Option<&'a WithSpan<SelectionSet>>,
    target: EntityName,
) -> ValidationErrors<'a, TProfile> {
    let Ok(entity) = entity_named(db, client, target) else {
        return match (selection_set, entity_definedness(db, client, target)) {
            (Some(nested), EntityDefinedness::Defined) => {
                validate_selection_set(db, client, variables, target, nested.item.reference())
                    .boxed()
            }
            (None, _) | (Some(_), EntityDefinedness::Undefined) => std::iter::empty().boxed(),
        };
    };
    match (target_shape::<TProfile>(entity), selection_set) {
        (TargetShape::Input, _) => {
            std::iter::once(ValidationError::InputTarget(target).with_span(selection.name.location))
                .boxed()
        }
        (TargetShape::Leaf, None) => std::iter::empty().boxed(),
        (TargetShape::Leaf, Some(nested)) => {
            std::iter::once(ValidationError::SelectionSetOnLeaf(key).with_span(nested.location))
                .boxed()
        }
        (TargetShape::Composite, None) => std::iter::once(
            ValidationError::MissingSelectionSet(key).with_span(selection.name.location),
        )
        .boxed(),
        (TargetShape::Composite, Some(nested)) => {
            validate_selection_set(db, client, variables, target, nested.item.reference()).boxed()
        }
    }
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// The errors of `nested`, the selection set under `selection`, a selection of `key` whose
/// target entity is `target`: the target's shape decides whether it takes one.
fn selection_set_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
    key: SelectableKey,
    selection: &'a Selection,
    nested: &'a WithSpan<SelectionSet>,
    target: EntityName,
) -> ValidationErrors<'a, TProfile> {
    let Ok(entity) = entity_named(db, client, target) else {
        return match entity_definedness(db, client, target) {
            EntityDefinedness::Defined => {
                validate_selection_set(db, client, variables, target, nested.item.reference())
                    .boxed()
            }
            EntityDefinedness::Undefined => std::iter::empty().boxed(),
        };
    };
    match target_shape::<TProfile>(entity) {
        TargetShape::Input => {
            std::iter::once(ValidationError::InputTarget(target).with_span(selection.name.location))
                .boxed()
        }
        TargetShape::Leaf => {
            std::iter::once(ValidationError::SelectionSetOnLeaf(key).with_span(nested.location))
                .boxed()
        }
        TargetShape::Composite => {
            validate_selection_set(db, client, variables, target, nested.item.reference()).boxed()
        }
    }
}

/// The error of `selection`, a selection without a selection set of the protocol selectable
/// `key`, whose target entity is `target`.
fn protocol_selection_without_selection_set_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
    selection: &Selection,
    target: EntityName,
) -> Option<WithSpan<ProfileValidationError<TProfile>>> {
    let entity = entity_named(db, client, target).as_ref().ok()?;
    match target_shape::<TProfile>(entity) {
        TargetShape::Input => ValidationError::InputTarget(target)
            .with_span(selection.name.location)
            .wrap_some(),
        TargetShape::Leaf => None,
        TargetShape::Composite => ValidationError::MissingSelectionSet(key)
            .with_span(selection.name.location)
            .wrap_some(),
    }
}
```

The doc comment of `TargetShape::Composite` becomes `/// Selected through a selection set, or, by a field declared with `to`, without one.`

## 3. An entity literal needs an export

Upstream requires a `field` literal to be `export const <name> = iso(...)` and imports that name in generated files (`../isograph/crates/artifact_content/src/eager_reader_artifact.rs:520-570`). i2 reports `MissingExport` for a `field` literal. This step reports the same for an `entity` literal, because `param_type.ts` and `iso.ts` import the entity's const for its backing type.

```rust
// from crates/isograph_extract_typescript/src/lib.rs, TypeScriptHostError, added after MissingExport
    #[error(
        "This isograph entity literal must be exported as a named export, for example as `export const {suggested_name}`"
    )]
    MissingEntityExport {
        suggested_name: EntityNameWrapper,
    },
```

`EntityNameWrapper` is imported from `isograph_parser`. If it does not implement `Display`, it gets the `Display` that `SelectableNameWrapper` has, written the same way in the same file.

```rust
// from crates/isograph_extract_typescript/src/lib.rs, literal_errors, before
        let parsed_item = parsed.item.as_ref().and_then(item_of);
        if let Some(IsoLiteralItem::Selectable(selectable)) = parsed_item {
            if extraction.context.const_export_name.is_none() {
                errors.push(
                    TypeScriptHostError::MissingExport {
                        suggested_name: selectable.name.item,
                    }
                    .with_span(selectable.name.location.with_offset(span.start)),
                );
            }
            if let AssociatedJsFunction::Absent = extraction.context.associated_js_function {
                errors.push(TypeScriptHostError::MissingAssociatedFunction.with_span(span));
            }
        }
        errors
```

```rust
// from crates/isograph_extract_typescript/src/lib.rs, literal_errors, after
        match parsed.item.as_ref().and_then(item_of) {
            Some(IsoLiteralItem::Selectable(selectable)) => {
                if extraction.context.const_export_name.is_none() {
                    errors.push(
                        TypeScriptHostError::MissingExport {
                            suggested_name: selectable.name.item,
                        }
                        .with_span(selectable.name.location.with_offset(span.start)),
                    );
                }
                if let AssociatedJsFunction::Absent = extraction.context.associated_js_function {
                    errors.push(TypeScriptHostError::MissingAssociatedFunction.with_span(span));
                }
            }
            Some(IsoLiteralItem::Entity(entity)) => {
                if extraction.context.const_export_name.is_none() {
                    errors.push(
                        TypeScriptHostError::MissingEntityExport {
                            suggested_name: entity.name.item,
                        }
                        .with_span(entity.name.location.with_offset(span.start)),
                    );
                }
            }
            Some(IsoLiteralItem::Entrypoint(_)) | None => {}
        }
        errors
```

The function pushes to a local `Vec` today, and this step keeps that. The extraction regex is unchanged: `` export const User = iso(`entity User`)<{ ... }>(); `` already gives `const_export_name: Some("User")`, and the `<` after `)` gives `associated_js_function: Absent`, which nothing reads for an entity.

## Tests

Changed, because the behaviour they assert changes:

- `crates/isograph_compiler/src/entrypoint.rs`, `a_source_entity_cannot_parent_an_entrypoint` becomes `a_source_entity_is_an_entrypoint_root`: the same fixture, calling `entrypoint_root`, asserts `EntrypointRoot::Source.wrap_ok()`.
- `crates/isograph_lsp/src/file_diagnostics.rs`, `validation_tests::an_entrypoint_checks_its_entity_then_its_field`: its third assertion is `EntrypointNotFetchable(Entity(SourceEntity))` for an entrypoint on the source entity `Owner`. It becomes the assertion that the same entrypoint has no validation error. Its first assertion already covers an entrypoint that names an undefined field.
- `demos/pet-demo/src/Owner.ts:3` is `` iso(`entity Owner`); ``, and `crates/graphql_network_protocol/src/tests.rs` includes the file in tests that assert no compiler error. The line becomes `` export const Owner = iso(`entity Owner`); ``. The pet demo's `iso.ts` has one untyped signature, so its typecheck still passes.
- Any other test that asserts a project has no error and whose fixture has an `entity` literal without `export const` gets `export const <Name> = ` in the fixture. `cargo test --workspace` names each one.

`crates/graphql_network_protocol/src/tests/query.rs:449` asserts `query_for_entrypoint`'s `NotFetchable(Entity(SourceEntity))` and stays as it is.

Added, in the `tests` module of the file each function is in, with the fixtures those modules already use:

- `entrypoint.rs`: an entrypoint that names a field declared with `to` on a source entity is `ClientPointer`.
- `crates/isograph_lsp/src/file_diagnostics.rs`, module `validation_tests`, which tests `iso_literal_validation_errors_in_file` with source files only (`validation.rs` has no tests module): `entity Query`, `entity User`, `field Query.user to User`, `field User.name to User`, `field Query.Page { user { name } }` and `entrypoint Query.Page` have no validation error. The same sources with `entrypoint Query.user` have exactly one, `EntrypointNotFetchable(ClientPointer)`, located on `user`.
- `crates/graphql_network_protocol/src/tests`: a selection without braces of a protocol selectable that returns an object type is still `MissingSelectionSet`, if no test asserts that through validation today.
- `crates/isograph_extract_typescript/src/lib.rs`: `` iso(`entity User`)<T>() `` without an export has exactly `MissingEntityExport` located on `User`; with `export const Whatever = ` it has no error.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

Three commits, one per numbered section, in order. As a PR they are one commit: `Validate entrypoints and bare selections on source entities, and require an export on an entity literal`.
