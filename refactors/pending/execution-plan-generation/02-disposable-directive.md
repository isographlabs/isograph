# Step 2: `@disposable` is a directive set of a `field` declaration

Overview: [overview.md](overview.md), decision 11.

A `field` declaration accepts exactly two directive sets: no directive, or one `@disposable` with no arguments. `@disposable` deserializes from an empty object. An argument added to it later is a field on `DisposableDirectiveParameters` and no other code.

This step needs step 1a. The parser does not change.

## Upstream

`ClientScalarSelectableDirectiveSet` (`../isograph/crates/isograph_lang_types/src/client_selectable_directive_set.rs:5-19`) is an untagged enum of `Component(ComponentDirectiveSet)` and `None(EmptyDirectiveSet)`, and `ComponentDirectiveParameters` is an empty struct with `deny_unknown_fields`. The types below have the same shape with `disposable` in place of `component`.

## The types

```rust
// hypothetical crates/isograph_compiler/src/directive_set.rs, added
/// The directives a `field` declaration accepts: `@disposable`, or none.
#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase", untagged)]
pub enum SelectableDeclarationDirectiveSet {
    Disposable(DisposableDirectiveSet),
    None(EmptyDirectiveSet),
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DisposableDirectiveSet {
    pub disposable: DisposableDirectiveParameters,
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DisposableDirectiveParameters {}
```

`crates/isograph_compiler/src/lib.rs` exports the three.

## Validation

```rust
// from crates/isograph_compiler/src/validation.rs, item_validation_errors, before (as step 1a leaves it)
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_errors(db, client, declaration)
                .chain(directive_set_error::<EmptyDirectiveSet, TProfile>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
```

```rust
// from crates/isograph_compiler/src/validation.rs, item_validation_errors, after
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_errors(db, client, declaration)
                .chain(directive_set_error::<SelectableDeclarationDirectiveSet, TProfile>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
```

That type argument is the whole change outside the types. An `entrypoint` keeps `EmptyDirectiveSet`, and a selection keeps `SelectionDirectiveSet`, so `@disposable` on either is still a `DirectiveSet` error.

The reader of the set, `field_directive_set`, arrives in step 4 with `declared_field`.

## Tests

Added, in `crates/isograph_compiler/src/directive_set.rs`, written as step 1a's tests are:

- `field Query.user to User @disposable` is `SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default())`.
- `field Query.user to User @disposable()` is the same value.
- `@disposable(x: 1)`, `@disposable @disposable`, `@updatable` and `@disposable @updatable` on a `field` declaration are each an error.

Added, in `crates/isograph_lsp/src/file_diagnostics.rs`, module `validation_tests`:

- `field Query.Header @disposable { user }` (with `Query` and `user` declared) has no validation error.
- `field Query.Header @disposable(x: 1) { user }` has `DirectiveSet` located on `@disposable(x: 1)`.
- `entrypoint Query.HomePage @disposable` has `DirectiveSet` located on `@disposable`.
- A selection `user @disposable` has `DirectiveSet` located on `@disposable`.

Step 1a's test `field Query.Page @updatable { x }` keeps its assertion.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

As a PR this step is one commit, PR 1037, rewritten on top of step 1a: `Accept @disposable on a field declaration`.
