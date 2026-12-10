# Step 2: the parser accepts `@disposable` on a `field` declaration

Overview: [overview.md](overview.md), decision 11.

```
field Query.user to User @disposable
field Query.Header @disposable { user { email } }
```

Today both parse, and the parser reports `unexpected directive` on `@disposable`, because the parser accepts no directive on a declaration. After this step the parser reports nothing on `@disposable` on a `field` declaration. The directive list is already in the AST (`SelectableDeclaration::directive_set`), so the AST does not change. Step 4 adds the function that reads it.

Upstream has no `@disposable`. Upstream accepts directives on a declaration by deserializing them into a struct per declaration kind (`../isograph/crates/isograph_lang_types/src/client_field_directive_set.rs`). i2 accepts a directive by a variant of an enum of names (`SelectionDirectiveName::Loadable`), and this step follows i2.

This step changes `crates/isograph_parser/src/directives.rs`, `crates/isograph_parser/src/parse_error.rs` and two call sites in `crates/isograph_parser/src/parse_iso_literal.rs`.

## What the user sees

| Literal | Errors |
| --- | --- |
| `field Query.user to User @disposable` | none |
| `field Query.Header @disposable { user }` | none |
| `field Query.user @disposable(x: 1)` | `` `@disposable` takes no arguments. `` on `(x: 1)` |
| `field Query.user @updatable` | `unexpected directive` on `@updatable`, as today |
| `entrypoint Query.HomePage @disposable` | `unexpected directive` on `@disposable`, as today |
| `field Query.X { user @disposable }` | `unexpected directive` on `@disposable`, as today |
| `field Query.user @disposable @disposable` | none. A repeated `@loadable` is not an error today either. |

Highlighting, formatting, hover and the other language server features are unchanged. The parser records the same semantic tokens for a directive whether or not it accepts the name.

## Existing properties this step alters

- `DirectivePosition::Declaration` is replaced by two variants, `EntrypointDeclaration` and `SelectableDeclaration`, because the two declarations now accept different names. The two names are the names `IsographFieldDirectiveListParent` already uses for the same two parents.
- `DeclarationDirectiveName` keeps its name and gains one variant. It is the names a `field` declaration accepts. An `entrypoint` declaration accepts no name and has no enum.

## The change to `directives.rs`

```rust
// from crates/isograph_parser/src/directives.rs, before
/// A directive name the iso parser accepts on an `entrypoint` or `field` declaration. v1
/// accepts none.
#[derive(Copy, Clone, Debug, PartialEq, Eq, strum::EnumString)]
enum DeclarationDirectiveName {}

/// Where a directive list sits, which decides the names it accepts.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum DirectivePosition {
    Declaration,
    Selection,
}
```

```rust
// from crates/isograph_parser/src/directives.rs, after
/// A directive name the iso parser accepts on a `field` declaration.
#[derive(Copy, Clone, Debug, PartialEq, Eq, strum::EnumString)]
enum DeclarationDirectiveName {
    #[strum(serialize = "disposable")]
    Disposable,
}

/// Where a directive list sits, which decides the names it accepts.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum DirectivePosition {
    /// On an `entrypoint` declaration, which accepts no name.
    EntrypointDeclaration,
    SelectableDeclaration,
    Selection,
}
```

```rust
// from crates/isograph_parser/src/directives.rs, parse_directive_after_at, before
    match position {
        DirectivePosition::Declaration => match name.text().parse::<DeclarationDirectiveName>() {
            Ok(supported) => match supported {},
            Err(strum::ParseError::VariantNotFound) => {
                cursor.report_error(AstError::UnexpectedDirective.with_span(location));
            }
        },
        DirectivePosition::Selection => match name.text().parse::<SelectionDirectiveName>() {
```

```rust
// from crates/isograph_parser/src/directives.rs, parse_directive_after_at, after
    match position {
        DirectivePosition::EntrypointDeclaration => {
            cursor.report_error(AstError::UnexpectedDirective.with_span(location));
        }
        DirectivePosition::SelectableDeclaration => {
            match name.text().parse::<DeclarationDirectiveName>() {
                Ok(DeclarationDirectiveName::Disposable) => {
                    if let Some(arguments) = arguments.as_ref() {
                        cursor.report_error(
                            AstError::DisposableArguments.with_span(arguments.location),
                        );
                    }
                }
                Err(strum::ParseError::VariantNotFound) => {
                    cursor.report_error(AstError::UnexpectedDirective.with_span(location));
                }
            }
        }
        DirectivePosition::Selection => match name.text().parse::<SelectionDirectiveName>() {
```

The `DirectivePosition::Selection` arm and the rest of the function are unchanged.

## The change to `parse_error.rs`

```rust
// from crates/isograph_parser/src/parse_error.rs, AstError, before
    #[error("`@loadable` takes no arguments.")]
    LoadableArguments,
}
```

```rust
// from crates/isograph_parser/src/parse_error.rs, AstError, after
    #[error("`@loadable` takes no arguments.")]
    LoadableArguments,
    #[error("`@disposable` takes no arguments.")]
    DisposableArguments,
}
```

Every exhaustive match on `AstError` gets the new variant beside `LoadableArguments`, with the same treatment `LoadableArguments` has there. `cargo check --workspace` names each one.

## The change to `parse_iso_literal.rs`

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, parse_entrypoint, before
    let directive_set = consume_directives(cursor, DirectivePosition::Declaration)?;
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, parse_entrypoint, after
    let directive_set = consume_directives(cursor, DirectivePosition::EntrypointDeclaration)?;
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, parse_selectable_declaration, before
    let directive_set = consume_directives(cursor, DirectivePosition::Declaration)?;
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, parse_selectable_declaration, after
    let directive_set = consume_directives(cursor, DirectivePosition::SelectableDeclaration)?;
```

## Tests

No existing test uses `@disposable`, and the tests that assert `unexpected directive` on a declaration use `@updatable` or `@loadable`, which stay unexpected (`a_field_directive_sits_between_the_target_and_the_description`, `loadable_on_a_declaration_is_unexpected`, `an_entrypoint_directive_is_unexpected`). If an existing test fails, the step stops and reports the test.

Added, in the `tests` module of `parse_iso_literal.rs`, written as the three tests above are:

- `field Query.user to User @disposable` has no error, and its `directive_set` has one directive named `disposable`.
- `field Query.Header @disposable { user }` has no error and one selection.
- `field Query.user @disposable(x: 1)` has exactly the error `DisposableArguments`, located on `(x: 1)`.
- `entrypoint Query.HomePage @disposable` has exactly the error `UnexpectedDirective`.
- `field Query.X { user @disposable }` has exactly the error `UnexpectedDirective`.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

One commit: `Accept @disposable on a field declaration`.
