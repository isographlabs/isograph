# Step 8: an entity literal has a directive list, and an entity and a selection accept no directive

A selection's directive list deserializes as `EmptyDirectiveSet`. `@loadable` on a selection becomes a `DirectiveSet` validation error, the same as any other directive there. `SelectionDirectiveSet`, the two `Loadable` types, the `LoadableParentNotFetchable` check, the execution plan's `Loadable` error and `entity_fetch_plan` are deleted.

Upstream: `ScalarSelectionDirectiveSet { Updatable, Loadable, None }` and `ObjectSelectionDirectiveSet { Updatable, None }` (`../isograph/crates/isograph_lang_types/src/selection_directive_set.rs:9` and `:17`). Deviation: nothing in i2 generates anything for `@loadable`. The merged selection map ignores it, and the execution plan rejects it. AGENTS.md: "We do not have anything we do not use." The set returns with the feature.

An `entity` literal gets a directive list in the grammar: `entity Foo @bar` parses, and validation reports the list because an entity accepts no directive. The user asked for this on 2026-12-10: every place a directive might go parses one (`entity`, `entrypoint`, `field`, selection), and validation says which sets each place accepts. After this step those are: `@disposable` or nothing on a `field`, and nothing on the other three.

Upstream has no `entity` literal. The pattern is i2's `EntrypointDeclaration`, which has the same shape (`crates/isograph_parser/src/parse_iso_literal.rs`, `parse_entrypoint`).

## What the user sees

```ts
// src/Page.ts
iso(`field Query.Page { user @loadable }`)   // `@loadable`: unknown field `loadable`, there are no fields (the serde message), on the directive list
iso(`field Query.Page2 { missing @loadable }`) // `@loadable`: the same error, then `missing`: Field `Query.missing` is not defined.
iso(`entity Owner @bar`)                       // `@bar`: the same error, on the directive list. `Owner` is defined: hover, go-to-definition and `field Owner.x` work.
```

## Existing properties this step alters

- `@loadable` on a selection: accepted before (with `LoadableParentNotFetchable` when the parent cannot be fetched by itself), a `DirectiveSet` error on the directive list after.
- The order of a selection's errors: the `DirectiveSet` error comes before every other error of that selection. Before, it came after `UnknownSelectable` for an undefined field.
- `entity Foo @bar`: a parse error before (`@` and what follows it are leftover), a parse without an error and a `DirectiveSet` validation error on the directive list after. The entity is defined in both cases.
- `EntityDeclaration` gains the field `directive_set`. `IsographFieldDirectiveListParent` gains the variant `EntityDeclaration`.
- `ValidationError::LoadableParentNotFetchable`, `LoadableParentNotFetchable`, `ProfileLoadableParentNotFetchable`, `DeclaredFieldError::Loadable` and `entity_fetch_plan` no longer exist.

## `crates/isograph_parser`

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
pub struct EntityDeclaration {
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub name: WithSpan<EntityNameWrapper>,
}

fn parse_entity(cursor: &mut ItemCursor<'_>) -> Result<EntityDeclaration, WithSpan<AstError>> {
    let name = cursor
        .require_token(NonBracketTokenKind::Identifier, IsographSemanticToken::Type)
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    cursor.consume_line_breaks();
    EntityDeclaration {
        name: name.interned().map(EntityNameWrapper),
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
pub struct EntityDeclaration {
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

fn parse_entity(cursor: &mut ItemCursor<'_>) -> Result<EntityDeclaration, WithSpan<AstError>> {
    let name = cursor
        .require_token(NonBracketTokenKind::Identifier, IsographSemanticToken::Type)
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    let directive_set = consume_directives(cursor)?;
    cursor.consume_line_breaks();
    EntityDeclaration {
        name: name.interned().map(EntityNameWrapper),
        directive_set,
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/directives.rs, after
#[derive(Debug)]
pub enum IsographFieldDirectiveListParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    EntrypointDeclaration(EntrypointDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    Selection(SelectionPath<'a>),
}
```

The order of a directive list and the line break after it is `parse_entrypoint`'s. `consume_directives` is unchanged, so the `@` and the directive name get the semantic tokens they get elsewhere. If the formatter, the semantic tokens or position resolution need a change that this section does not list for `entity Foo @bar` to behave as `entrypoint Query.Page @bar` does, stop and ask.

`docs-website/docs/design-docs/mental-model.md`, section Argument: the sentences "`@loadable(lazyLoadArtifact: true)` passes `lazyLoadArtifact` set to `true`. v1 supports no directive: the iso parser parses each directive and reports `unexpected directive` on its span." become "`@name(flag: true)` passes `flag` set to `true`. The iso parser records every directive list as written. Validation accepts `@disposable` or nothing on a `field` declaration, and nothing on an `entity`, an `entrypoint` or a selection."

`docs-website/docs/design-docs/mental-model.md`, section EntityDeclaration: the sentence "The parser accepts `entity` followed by the entity name and nothing else; a description, directives, or a body are not part of the grammar yet." becomes "The parser accepts `entity`, the entity name, and an optional directive list; validation accepts no directive there. A description or a body is not part of the grammar yet."

## `crates/isograph_compiler/src/directive_set.rs`

Delete `SelectionDirectiveSet`, `LoadableDirectiveSet` and `LoadableDirectiveParameters`. `EmptyDirectiveSet`'s doc comment becomes:

```rust
// from crates/isograph_compiler/src/directive_set.rs
/// No directive. What an `entity`, an `entrypoint` and a selection accept.
```

## `crates/isograph_compiler/src/lib.rs`

The `pub use` lines lose `LoadableDirectiveParameters`, `LoadableDirectiveSet`, `SelectionDirectiveSet`, `LoadableParentNotFetchable`, `ProfileLoadableParentNotFetchable` and `entity_fetch_plan`.

## `crates/isograph_compiler/src/validation.rs`

Delete the `LoadableParentNotFetchable` variant of `ValidationError`, the struct `LoadableParentNotFetchable`, the alias `ProfileLoadableParentNotFetchable`, and `loadable_parent_error`.

`item_validation_errors` checks an entity's directive list the way it checks an entrypoint's:

```rust
// from crates/isograph_compiler/src/validation.rs, before
        IsoLiteralItem::Entity(declaration) => duplicate_entity_error(db, client, declaration.name)
            .into_iter()
            .boxed(),
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
        IsoLiteralItem::Entity(declaration) => duplicate_entity_error(db, client, declaration.name)
            .into_iter()
            .chain(directive_set_error::<EmptyDirectiveSet, TProfile>(
                declaration.directive_set.as_ref(),
            ))
            .boxed(),
```

`validate_selection` asks for the directive set once, before the match. No arm mentions directives.

```rust
// from crates/isograph_compiler/src/validation.rs, before
    match selectable_definitions(db, client, key.entity, key.selectable) {
        Definitions::Undefined => std::iter::once(
            ValidationError::UnknownSelectable(UnknownSelectableError(key))
                .with_span(selection.name.location),
        )
        .chain(directive_set_error::<SelectionDirectiveSet, TProfile>(
            selection.directive_set.as_ref(),
        ))
        .boxed(),
        Definitions::Unique(selectable) => {
            let loadable = selection.directive_set.as_ref().and_then(|list| {
                match directive_set::<SelectionDirectiveSet>(list.item.reference()) {
                    Err(error) => ValidationError::DirectiveSet(error)
                        .with_span(list.location)
                        .wrap_some(),
                    Ok(SelectionDirectiveSet::None(EmptyDirectiveSet {})) => None,
                    Ok(SelectionDirectiveSet::Loadable(_)) => {
                        loadable_parent_error(db, client, key).map(|error| {
                            ValidationError::LoadableParentNotFetchable(error)
                                .with_span(list.location)
                        })
                    }
                }
            });
            // arguments and nested, unchanged
            loadable.into_iter().chain(arguments).chain(nested).boxed()
        }
        Definitions::Duplicated | Definitions::ProtocolLookupFailed(_) => {
            directive_set_error::<SelectionDirectiveSet, TProfile>(selection.directive_set.as_ref())
                .into_iter()
                .boxed()
        }
    }
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
    let errors: ValidationErrors<'a, TProfile> =
        match selectable_definitions(db, client, key.entity, key.selectable) {
            Definitions::Undefined => std::iter::once(
                ValidationError::UnknownSelectable(UnknownSelectableError(key))
                    .with_span(selection.name.location),
            )
            .boxed(),
            Definitions::Unique(selectable) => {
                // arguments and nested, unchanged
                arguments.into_iter().chain(nested).boxed()
            }
            Definitions::Duplicated | Definitions::ProtocolLookupFailed(_) => {
                std::iter::empty().boxed()
            }
        };
    directive_set_error::<EmptyDirectiveSet, TProfile>(selection.directive_set.as_ref())
        .into_iter()
        .chain(errors)
        .boxed()
```

`directive_set` is no longer imported in `validation.rs` if `directive_set_error` is its only remaining user there; `directive_set_error` itself is unchanged.

## `crates/isograph_compiler/src/entrypoint.rs`

Delete `entity_fetch_plan`. `loadable_parent_error` was its only caller. `protocol_entity_fetch_plan`, `EntityNotFetchableError` and `ProfileEntityNotFetchableError` stay; `entrypoint_root` and `query.rs` use them.

## `crates/isograph_compiler/src/execution_plan.rs`

Delete `DeclaredFieldError::Loadable`.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
    match directive_set_opt::<SelectionDirectiveSet>(selection.directive_set.as_ref())
        .map_err(DeclaredFieldError::DirectiveSet)?
    {
        SelectionDirectiveSet::Loadable(_) => return DeclaredFieldError::Loadable(key).wrap_err(),
        SelectionDirectiveSet::None(EmptyDirectiveSet {}) => {}
    }
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
    let EmptyDirectiveSet {} =
        directive_set_opt::<EmptyDirectiveSet>(selection.directive_set.as_ref())
            .map_err(DeclaredFieldError::DirectiveSet)?;
```

## Tests

`crates/isograph_compiler/src/directive_set.rs`:

- Deleted: `loadable_is_the_loadable_set`, `loadable_with_an_empty_argument_list_is_the_loadable_set`.
- `an_argument_an_unknown_directive_or_a_repeated_directive_is_an_error` deserializes `SelectableDeclarationDirectiveSet` from `declaration_directives` of `@disposable(x: 1)`, `@updatable`, `@disposable @disposable`, `@disposable @updatable`. If step 2's tests already assert one of these inputs for `@disposable`, that input is not repeated.
- `a_variable_an_object_or_a_list_argument_is_an_error` deserializes `SelectableDeclarationDirectiveSet` from `@disposable(x: $v)`, `@disposable(x: { a: 1 })`, `@disposable(x: [1])`.
- `loadable_is_not_the_empty_set` stays.
- New: `no_directive_list_on_a_selection_is_the_empty_set` if step 4's `directive_set_opt` test does not already assert `EmptyDirectiveSet` for `None`.

`crates/isograph_compiler/src/validation.rs` and `crates/isograph_lsp/src/file_diagnostics.rs`:

- `an_unknown_directive_on_a_selection_of_a_defined_field_is_one_error` stays and gains the input `@loadable` beside `@updatable`.
- New: `a_directive_on_a_selection_of_an_undefined_field_is_reported_before_the_unknown_field`: `field Owner.x { missing @loadable }` gives two errors, `DirectiveSet` on `@loadable` then `UnknownSelectable` on `missing`.
- Every test that asserts the old order (`UnknownSelectable` before `DirectiveSet`) asserts the new one.

`crates/isograph_compiler/src/execution_plan.rs`:

- The table row `field Query.Page { user @loadable }` with `DeclaredFieldError::Loadable` is deleted; `an_unknown_directive_on_a_selection_is_a_directive_set_error` covers a directive on a selection.

`crates/graphql_network_protocol/src/tests.rs`:

- Deleted: `a_loadable_selection_is_an_error_on_the_directive_when_its_parent_cannot_be_fetched`.
- `a_broken_node_field_is_an_error_on_loadable_selections_under_node_entities`: deleted if another test asserts the error of a broken `node` field through an entrypoint or `protocol_entity_fetch_plan`'s other caller. If no other test asserts it, stop and ask.

`crates/graphql_network_protocol/src/tests/merged_selection.rs`:

- Deleted: `a_loadable_selection_merges_as_without_the_directive`.

`crates/isograph_parser/src/parse_iso_literal.rs`:

- New: `an_entity_directive_parses`: `entity Pet @bar` has no parse error, tokens `Keyword`, `Type`, `At`, `DirectiveName`, and a directive list with the one directive `bar` whose span is `@bar`.
- New: `an_entity_without_a_directive_has_no_directive_list`: `entity Pet` has `directive_set: None`.
- New: `a_token_after_an_entity_directive_is_leftover`: `entity Pet @bar extra` reports the leftover error on `extra` and keeps the directive list.
- New: `a_position_on_an_entity_directive_name_resolves_to_the_directive_name`: the resolved node is the directive name, and its path's directive list has the parent `IsographFieldDirectiveListParent::EntityDeclaration`.
- New in the formatter's tests: `entity Pet   @bar` formats as `entity Pet @bar`, if the formatter's tests cover an entrypoint's directive in the same way; otherwise no formatter test.
- Every existing test that builds or compares an `EntityDeclaration` gains `directive_set: None`. `a_token_after_an_entity_is_leftover` and the other leftover tests stay.
- The parser's other tests do not change. They assert the parse only.

`crates/isograph_compiler/src/validation.rs` or `crates/isograph_lsp/src/file_diagnostics.rs`, beside the entrypoint's directive test:

- New: `a_directive_on_an_entity_is_a_directive_set_error`: `entity Owner @bar` gives exactly one error, `DirectiveSet` on `@bar`.
- New: `an_entity_with_an_invalid_directive_is_still_defined`: `entity Owner @bar` with `field Owner.x` in another literal gives no `UnknownEntity`, and hover on `Owner` in the `field` literal shows the entity.

## Commit and PR

One commit, `Parse a directive list on an entity, and accept no directive on an entity or a selection`, on branch `epg/08-no-selection-directives`, on top of `epg/07-retire-pet-demo`. The PR is added at the top of stack 1045.
