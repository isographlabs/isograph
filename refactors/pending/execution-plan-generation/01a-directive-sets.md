# Step 1a: directive sets are deserialized with serde, on demand

Overview: [overview.md](overview.md), decision 11.

The parser accepts any directive list and records it. It does not know which directives exist. The compiler deserializes a directive list into a directive-set type with serde when something asks for the set. Validation asks for every list, which is where an invalid list is first reported. A literal with an invalid directive list still parses, so hover, semantic tokens and formatting work on it.

A directive is a struct, and its arguments are the struct's fields. Adding an argument to a directive adds a field and no parsing code.

This step converts `@loadable`, the one directive i2 has. Step 2 adds `@disposable`.

## Upstream

Upstream keeps the directive list on the AST and deserializes it with `from_isograph_field_directives` (`../isograph/crates/isograph_lang_types/src/isograph_directives.rs:19`) into types such as `ScalarSelectionDirectiveSet` (`selection_directive_set.rs`) and `ClientScalarSelectableDirectiveSet` (`client_selectable_directive_set.rs`). Validation deserializes to report the error (`../isograph/crates/isograph_schema/src/validate.rs:190`), and each reader deserializes again.

Deltas from upstream, each with its reason:

- The deserializer uses `serde::de::value::MapDeserializer` in place of upstream's two hand-written `MapAccess` types (`NameValuePairVecDeserializer`, `IsographFieldDirectiveVecDeserializer`). serde provides it, and it has no arm for "an index that does not exist".
- A variable, an object or a list as an argument value is an error. Upstream has `todo!()` and `panic!` there. Source text must not panic the compiler.
- Upstream deserializes a selection's directives in the parser (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:458`). Here no directive list is deserialized in the parser, by the user's decision of 2026-12-10: invalid directives must not break parsing.

## Existing properties this step alters

- An unknown directive, or `@loadable` with an argument, is a validation error. It was a parse error.
- `AstError::UnexpectedDirective` and `AstError::LoadableArguments` are deleted. `ValidationError::DirectiveSet` replaces them.
- The error is located on the whole directive list. It was located on the one directive, or on its argument list.
- A list with two invalid directives gives one error. It gave two.
- `@loadable @loadable` is an error. It was accepted.
- `@loadable()` is accepted. It was `LoadableArguments`.
- The error's message is serde's (`data did not match any variant of untagged enum SelectionDirectiveSet`). The user decided on 2026-12-10 that the message does not matter now.
- `Selection::loadability`, `Loadability`, `SelectionDirectiveName`, `DeclarationDirectiveName` and `DirectivePosition` are deleted.
- `LoadableParentNotFetchable` is located on the directive list. It was located on `@loadable`. The two ranges are equal for `@loadable` alone.
- `common_lang_types::DeserializationError` derives `Clone, PartialEq, Eq`.

## 1. The parser

```rust
// from crates/isograph_parser/src/directives.rs, deleted
/// A directive name the iso parser accepts on a selection.
#[derive(Copy, Clone, Debug, PartialEq, Eq, strum::EnumString)]
pub(crate) enum SelectionDirectiveName {
    #[strum(serialize = "loadable")]
    Loadable,
}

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

`consume_directives` and `parse_directive_after_at` lose the `position` parameter, and `parse_directive_after_at` loses its `match position`:

```rust
// from crates/isograph_parser/src/directives.rs, after
pub(crate) fn consume_directives(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<IsographFieldDirectiveList>>, WithSpan<AstError>> {
    if !next_is_at(cursor) {
        return None.wrap_ok();
    }
    cursor
        .spanning(|cursor| {
            let mut directives = Vec::new();
            while let Some(at) =
                cursor.consume_token_if(NonBracketTokenKind::At, IsographSemanticToken::At)
            {
                directives.push(parse_directive_after_at(cursor, at.location)?);
            }
            IsographFieldDirectiveList(directives).wrap_ok()
        })
        .map(|list| list.wrap_some())
}

fn parse_directive_after_at(
    cursor: &mut ItemCursor<'_>,
    at: Span,
) -> Result<WithSpan<IsographFieldDirective>, WithSpan<AstError>> {
    let name = cursor
        .require_token(
            NonBracketTokenKind::Identifier,
            IsographSemanticToken::DirectiveName,
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    let arguments = consume_argument_list(cursor);
    let end = arguments
        .as_ref()
        .map(|list| list.location.end)
        .unwrap_or(name.location.end);
    IsographFieldDirective {
        name: name.interned().map(IsographDirectiveNameWrapper),
        arguments,
    }
    .with_span(Span::new(at.start, end))
    .wrap_ok()
}
```

The three callers (`parse_entrypoint` and `parse_selectable_declaration` in `parse_iso_literal.rs`, `parse_selection` in `selections.rs`) call `consume_directives(cursor)`.

```rust
// from crates/isograph_parser/src/parse_error.rs, deleted from AstError
    #[error("unexpected directive")]
    UnexpectedDirective,
    #[error("`@loadable` takes no arguments.")]
    LoadableArguments,
```

```rust
// from crates/isograph_parser/src/selections.rs, deleted
/// Whether a selection carries `@loadable`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Loadability {
    /// Without `@loadable`.
    Eager,
    /// `@loadable`, at this literal-relative span.
    Loadable(Span),
}
```

`impl Selection { pub fn loadability(&self) }` is deleted with it. The `pub use` and `pub(crate) use` lines of `lib.rs` lose the deleted names. `strum` leaves `crates/isograph_parser/Cargo.toml` if `grep -rn strum crates/isograph_parser/src` then lists nothing.

The AST does not change. `directive_set: Option<WithSpan<IsographFieldDirectiveList>>` on `EntrypointDeclaration`, `SelectableDeclaration` and `Selection` keeps its name and type.

## 2. `common_lang_types::DeserializationError`

```rust
// from crates/common_lang_types/src/deserialization_error.rs, before
#[derive(Debug, Error)]
pub enum DeserializationError {
```

```rust
// from crates/common_lang_types/src/deserialization_error.rs, after
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum DeserializationError {
```

`ValidationError` derives these three, and it carries the error.

## 3. `crates/isograph_compiler/src/directive_set.rs`, new

```rust
// hypothetical crates/isograph_compiler/src/directive_set.rs
use common_lang_types::DeserializationError;
use intern::Lookup;
use isograph_parser::{
    Boolean, IsographFieldDirective, IsographFieldDirectiveList, NonConstantValue,
};
use prelude::Postfix;
use serde::Deserialize;
use serde::de::value::MapDeserializer;
use serde::de::{Deserializer, Error, IntoDeserializer, Visitor};
use span::WithSpan;

/// The directives a selection accepts: `@loadable`, or none.
#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase", untagged)]
pub enum SelectionDirectiveSet {
    Loadable(LoadableDirectiveSet),
    None(EmptyDirectiveSet),
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LoadableDirectiveSet {
    pub loadable: LoadableDirectiveParameters,
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LoadableDirectiveParameters {}

/// No directive. What an `entrypoint` accepts, and a `field` declaration until step 2.
#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EmptyDirectiveSet {}

/// `directives` as the directive set `T`.
pub fn directive_set<'de, T: Deserialize<'de>>(
    directives: &'de IsographFieldDirectiveList,
) -> Result<T, DeserializationError> {
    from_directives(directives.0.iter())
}

/// The directive set of a node whose directive list is `directives`. A node without a list
/// has the set that no directive deserializes to.
pub fn directive_set_opt<'de, T: Deserialize<'de>>(
    directives: Option<&'de WithSpan<IsographFieldDirectiveList>>,
) -> Result<T, DeserializationError> {
    from_directives(directives.into_iter().flat_map(|list| list.item.0.iter()))
}

fn from_directives<'de, T: Deserialize<'de>>(
    directives: impl Iterator<Item = &'de WithSpan<IsographFieldDirective>>,
) -> Result<T, DeserializationError> {
    T::deserialize(MapDeserializer::new(directives.map(|directive| {
        (
            directive.item.name.item.0.lookup(),
            DirectiveDeserializer(directive.item.reference()),
        )
    })))
}

/// One directive, as the map of its arguments.
struct DirectiveDeserializer<'de>(&'de IsographFieldDirective);

impl<'de> IntoDeserializer<'de, DeserializationError> for DirectiveDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for DirectiveDeserializer<'de> {
    type Error = DeserializationError;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        visitor.visit_map(MapDeserializer::new(
            self.0
                .arguments
                .iter()
                .flat_map(|list| list.item.0.iter())
                .filter_map(|slot| slot.item.item.as_ref())
                .map(|argument| {
                    (
                        argument.item.name.item.0.lookup(),
                        ValueDeserializer(argument.item.value.item.reference()),
                    )
                }),
        ))
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

/// The value of one argument of a directive.
struct ValueDeserializer<'de>(&'de NonConstantValue);

impl<'de> IntoDeserializer<'de, DeserializationError> for ValueDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for ValueDeserializer<'de> {
    type Error = DeserializationError;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        match self.0 {
            NonConstantValue::String(value) => visitor.visit_borrowed_str(value.0.lookup()),
            NonConstantValue::Integer(value) => visitor.visit_i64(value.0),
            NonConstantValue::Boolean(value) => visitor.visit_bool(match value.0 {
                Boolean::True => true,
                Boolean::False => false,
            }),
            NonConstantValue::Null(_) => visitor.visit_none(),
            NonConstantValue::Variable(_) => {
                DeserializationError::custom("A directive argument cannot be a variable.")
                    .wrap_err()
            }
            NonConstantValue::Object(_) => {
                DeserializationError::custom("A directive argument cannot be an object.")
                    .wrap_err()
            }
            NonConstantValue::List(_) => {
                DeserializationError::custom("A directive argument cannot be a list.").wrap_err()
            }
        }
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}
```

The main chat ran this shape of deserializer in a scratch crate on 2026-12-10, with stand-in AST types: no directive, the one directive, an argument, an unknown directive and a duplicate directive give `None`, the variant, and three errors. If a name here does not compile against the real AST (`lookup`, a field path), the implementer fixes the path and reports it. An argument slot that did not parse is skipped, because the parser already reported it.

`lib.rs` gains `mod directive_set;` and `pub use directive_set::{EmptyDirectiveSet, LoadableDirectiveParameters, LoadableDirectiveSet, SelectionDirectiveSet, directive_set, directive_set_opt};`. `directive_set_opt` gets its first caller in step 4 (`resolve_selection`); it is added there, not here.

There is no memo per selection or per entrypoint literal. Neither has a key, and the pico design doc keys a memo by the narrowest input that determines the result. Their sets are deserialized inside the memo that walks them: `iso_literal_validation_errors_in_file` here, `declared_field` in step 4. The memo that answers "what is the directive set of this field" is `field_directive_set`, which step 4 adds with its reader.

## 4. Validation reports an invalid directive list

```rust
// from crates/isograph_compiler/src/validation.rs, added to ValidationError
    /// A directive list that is not one of the sets its position accepts.
    #[error("{0}")]
    DirectiveSet(DeserializationError),
```

```rust
// hypothetical crates/isograph_compiler/src/validation.rs
/// `DirectiveSet` on `directives` when the list is not a `T`.
fn directive_set_error<'a, T: Deserialize<'a>, TProfile: CompilationProfile>(
    directives: Option<&'a WithSpan<IsographFieldDirectiveList>>,
) -> Option<WithSpan<ProfileValidationError<TProfile>>> {
    let list = directives?;
    directive_set::<T>(list.item.reference())
        .err()
        .map(|error| ValidationError::DirectiveSet(error).with_span(list.location))
}
```

`item_validation_errors` chains it for the two declarations:

```rust
// from crates/isograph_compiler/src/validation.rs, after
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_errors(db, client, declaration)
                .chain(directive_set_error::<EmptyDirectiveSet, TProfile>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
        IsoLiteralItem::Entrypoint(declaration) => {
            entrypoint_declaration_error(db, client, declaration)
                .into_iter()
                .chain(directive_set_error::<EmptyDirectiveSet, TProfile>(
                    declaration.directive_set.as_ref(),
                ))
                .boxed()
        }
```

`validate_selection` reads the selection's set once, for the error and for `@loadable`:

```rust
// from crates/isograph_compiler/src/validation.rs, before
            let loadable = match selection.loadability() {
                Loadability::Eager => None,
                Loadability::Loadable(span) => {
                    loadable_parent_error(db, client, key).map(|error| {
                        ValidationError::LoadableParentNotFetchable(error).with_span(span)
                    })
                }
            };
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
            let loadable = selection.directive_set.as_ref().and_then(|list| {
                match directive_set::<SelectionDirectiveSet>(list.item.reference()) {
                    Err(error) => ValidationError::DirectiveSet(error)
                        .with_span(list.location)
                        .wrap_some(),
                    Ok(SelectionDirectiveSet::None(EmptyDirectiveSet {})) => None,
                    Ok(SelectionDirectiveSet::Loadable(_)) => loadable_parent_error(db, client, key)
                        .map(|error| {
                            ValidationError::LoadableParentNotFetchable(error)
                                .with_span(list.location)
                        }),
                }
            });
```

A selection of an undefined field (`Definitions::Undefined`) and of a duplicated one also get `directive_set_error::<SelectionDirectiveSet, TProfile>(selection.directive_set.as_ref())` chained to their errors, so that an invalid list is reported whatever the selection names. If that needs more than chaining one iterator in those two arms, the step stops and asks.

Any other `match` on `ValidationError` in the workspace gains the arm the compiler asks for. In the conversion to a diagnostic (`crates/isograph_lsp`), the arm has the shape of `LoadableParentNotFetchable`'s.

## Tests

Parser tests that asserted `UnexpectedDirective` or `LoadableArguments`: the same input now parses with no error, and the test asserts that and what it asserted about the AST and the tokens. The helper `unexpected_directives` in `parse_iso_literal.rs` and `formatted_with_unexpected_directives` in `format.rs` are deleted; their callers use the helpers that assert no error. A test whose only assertion was the error is deleted, and its input moves to the validation tests below. `loadability` tests are deleted.

Added, in `crates/isograph_compiler/src/directive_set.rs`, parsing each literal with `isograph_parser::parse_iso_literal` and reading the selection's list:

- no list, through `directive_set_opt`: step 4 adds this test with the function.
- `@loadable` is `SelectionDirectiveSet::Loadable(LoadableDirectiveSet::default())`.
- `@loadable()` is the same value.
- `@loadable(x: 1)`, `@updatable`, `@loadable @loadable`, `@loadable @updatable` are each an error.
- `@loadable(x: $v)`, `@loadable(x: { a: 1 })`, `@loadable(x: [1])` are each an error, and none panics.
- `@loadable` as `EmptyDirectiveSet` is an error.

Added, in `crates/isograph_lsp/src/file_diagnostics.rs`, module `validation_tests`:

- `entrypoint Query.Page @loadable` has `DirectiveSet` located on `@loadable`.
- `field Query.Page @updatable { x }` has `DirectiveSet` located on `@updatable`.
- A selection `x @updatable` has `DirectiveSet` located on `@updatable`, and a selection `x @a @b` has one `DirectiveSet` located on `@a @b`.
- A selection `missing @updatable` of an undefined field has both `UnknownSelectable` and `DirectiveSet`.
- A literal with an invalid directive list has no parse error (`parse_iso_literal(...).errors` is empty) and one validation error.

The existing tests of `LoadableParentNotFetchable` keep their assertions; the span they assert is the directive list's.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

As a PR this step is one commit, based on `i2`, below step 2: `Deserialize directive sets with serde in validation`.
