# Argument definitions and variables have no `$`

This is change 3 of [../positional-arguments.md](../positional-arguments.md). It ships after [01-duplicate-argument-definitions.md](../../past/positional-arguments/01-duplicate-argument-definitions.md) and [02-no-default-values.md](../../past/positional-arguments/02-no-default-values.md), which it is written against. After it, a field declares `(size: Int!)`, a variable is a bare name, and `$` is not part of the language. Arguments keep their names in this change, so a selection is `Avatar(size: size)`.

## What this doc rests on

- The owner decided that the `$` is removed and that no enum literal is planned ("That's a GraphQLism"). A bare name in value position therefore has one reading.
- The discussion doc has no open question, so nothing in this change waits for an answer.
- [04-positional-values.md](04-positional-values.md) removes the name and the colon from an argument. This doc leaves `Argument`, `ArgumentNameWrapper` and `UnknownFieldArgument` in place.

## Upstream

Upstream requires `$` on a definition (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:738`) and on a variable (`:599`). This doc deviates on the owner's decision. Upstream holds a variable as one name, without a wrapper for the `$`: `NonConstantValueInner::Variable(VariableNameWrapper)` (`../isograph/crates/isograph_lang_types/src/declarations/selection_argument.rs:50`) and `VariableDeclarationInner.name` (`../isograph/crates/isograph_lang_types/src/declarations/variable_declaration.rs:16`), with one parent enum for the name (`VariableNameWrapperParentType`, `../isograph/crates/isograph_lang_types/src/string_key_wrappers.rs:99-109`). This doc takes that shape.

## What the user writes and sees

```tsx
// from demos/construction/src/HomePage.tsx, an example; the demo is not changed by this doc
export const HomePage = iso(`
  field Query.HomePage(friendSize: Int!) {
    user {
      friends {
        Avatar(size: friendSize)
      }
    }
  }
`)(({ data }) => page(data));
```

- A definition's name and a variable have the semantic token `Variable`, as the `$` and the name have today. `true`, `false` and `null` in value position keep the token `BooleanOrNull`.
- Hover on a definition's name or on a variable shows `VariableNameWrapper`, where it shows `VariableDeclarationOrUsage` on the `$` today.
- The formatter prints the literal as today without the `$`. It needs no change, because it works on the recorded semantic tokens and has no rule for `Variable`.
- A `$` is an error. The tokenizer gives it the kind `Error`, and the two messages are these, the first for a definition and the second for a value.

```text
// from crates/isograph_parser/src/parse_error.rs, the texts of the two errors, produced by a prototype of this change
Expected a variable declaration, like 'id: ID!', found error.
Expected a value, like foo, 42, "bar", true, false, null, or an object literal, found error.
```

- A definition named `true`, `false` or `null` parses, and validation reports it on its name, because a selection in the field's own literal reads that word as a literal.

```text
// from crates/isograph_compiler/src/validation.rs, the text of the new error
`User.Avatar` declares an argument named `true`, and `true` in a value is a literal, so no selection can pass this argument on.
```

- The other messages lose their `$`.

```text
// from crates/isograph_compiler/src/validation.rs, the texts after this change
`User.Avatar` declares `size`, and this selection does not pass it.
`User.Avatar` declares no variable `shape`.
`User.Avatar` declares `size` more than once.
This variable is not defined: missing
Mismatched type. Received maybe, with type Int, expected Int!.
```

## The parser's types

A variable is its name. `VariableUse` and `VariableDeclarationOrUsage` exist today to hold the span of `$name` around the span of `name`. Without the `$` the three spans are one, and a value's span lives on its nearest wrapper exactly once (`AGENTS.md`, "Coding standards: nits"), so both types are deleted with their path aliases and their two variants of `IsographResolutionNode`.

```rust
// from crates/isograph_parser/src/arguments.rs
#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = VariableDeclarationOrUsageParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariableDeclarationOrUsage(#[resolve_field] pub WithSpan<VariableNameWrapper>);

#[derive(Debug)]
pub enum VariableDeclarationOrUsageParent<'a> {
    Declaration(VariableDeclarationPath<'a>),
    Usage(VariableUsePath<'a>),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariableUse(
    #[resolve_field]
    #[parent_variant(Usage)]
    pub WithSpan<VariableDeclarationOrUsage>,
);
```

```rust
// from crates/isograph_parser/src/arguments.rs, after this change
#[derive(Debug)]
pub enum VariableNameWrapperParent<'a> {
    Declaration(VariableDeclarationPath<'a>),
    Usage(NonConstantValueParent<'a>),
}
```

`VariableNameWrapper` keeps its definition and gets the new parent type.

```rust
// from crates/isograph_parser/src/arguments.rs
#[resolve_position(parent_type = VariableDeclarationOrUsagePath<'a>, resolved_node = IsographResolutionNode<'a>)]
```

```rust
// from crates/isograph_parser/src/arguments.rs, after this change
#[resolve_position(parent_type = VariableNameWrapperParent<'a>, resolved_node = IsographResolutionNode<'a>)]
```

```rust
// from crates/isograph_parser/src/arguments.rs, after this change
pub type VariableNameWrapperPath<'a> =
    PositionResolutionPath<&'a VariableNameWrapper, VariableNameWrapperParent<'a>>;
```

`NonConstantValue` holds the name directly, as it holds a string or an integer, and the value's `WithSpan` carries the span.

```rust
// from crates/isograph_parser/src/arguments.rs
    Variable(VariableUse),
```

```rust
// from crates/isograph_parser/src/arguments.rs, after this change
    Variable(#[parent_variant(Usage)] VariableNameWrapper),
```

`VariableDeclaration` holds the name with its span.

```rust
// from crates/isograph_parser/src/variables.rs, after this change
pub struct VariableDeclaration {
    #[resolve_field]
    #[parent_variant(Declaration)]
    pub name: WithSpan<VariableNameWrapper>,
    #[resolve_field]
    #[parent_variant(Variable)]
    pub type_: WithSpan<TypeAnnotation>,
}
```

`crates/isograph_parser/src/lib.rs` exports `VariableNameWrapperParent` and no longer exports `VariableDeclarationOrUsage`, `VariableDeclarationOrUsageParent`, `VariableDeclarationOrUsagePath`, `VariableUse` and `VariableUsePath`.

## The parser's functions

`parse_variable_name` is deleted. A definition's name is an identifier, read with the function that reads an argument's name today. `require_interned_identifier` becomes `pub(crate)` for that, and `lib.rs` lists it in `pub(crate) use arguments::{...}` in the place of `parse_variable_name`.

```rust
// from crates/isograph_parser/src/variables.rs
    let (name, type_) = parse_name_colon(
        cursor,
        |cursor| parse_variable_name(cursor, Expectation::VariableDeclaration),
        parse_type_annotation,
    )?;
```

```rust
// from crates/isograph_parser/src/variables.rs, after this change
    let (name, type_) = parse_name_colon(
        cursor,
        |cursor| {
            require_interned_identifier(
                cursor,
                IsographSemanticToken::Variable,
                Expectation::VariableDeclaration,
            )
        },
        parse_type_annotation,
    )?;
    VariableDeclaration {
        name: name.map(VariableNameWrapper),
        type_,
    }
    .wrap_ok()
```

In value position an identifier is `true`, `false`, `null` or a variable. The semantic token differs between the two groups and is recorded when the token is consumed, so the parser reads the identifier's text before it consumes the identifier. `parse_boolean_or_null` is replaced by `parse_identifier_value`, and `parse_non_constant_value` is its one caller, in the arm for an identifier.

```rust
// from crates/isograph_parser/src/arguments.rs
fn parse_boolean_or_null(
    cursor: &mut ItemCursor<'_>,
) -> Result<NonConstantValue, WithSpan<AstError>> {
    let span = cursor
        .require_token(
            NonBracketTokenKind::Identifier,
            IsographSemanticToken::BooleanOrNull,
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    match span.text() {
        "true" => NonConstantValue::Boolean(BooleanValue(Boolean::True)).wrap_ok(),
        "false" => NonConstantValue::Boolean(BooleanValue(Boolean::False)).wrap_ok(),
        "null" => NonConstantValue::Null(NullValue).wrap_ok(),
        _ => AstError::expected(
            Expectation::Value,
            Found::Token(NonBracketTokenKind::Identifier),
        )
        .with_span(span.location)
        .wrap_err(),
    }
}
```

```rust
// from crates/isograph_parser/src/arguments.rs, after this change
/// What an identifier in value position is.
#[derive(Copy, Clone)]
enum IdentifierValue {
    Boolean(Boolean),
    Null,
    Variable,
}

fn identifier_value(text: &str) -> IdentifierValue {
    match text {
        "true" => IdentifierValue::Boolean(Boolean::True),
        "false" => IdentifierValue::Boolean(Boolean::False),
        "null" => IdentifierValue::Null,
        _ => IdentifierValue::Variable,
    }
}

fn parse_identifier_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<NonConstantValue, WithSpan<AstError>> {
    let Some(location) = cursor.peek().map(|peek| peek.view().location) else {
        return cursor.expected(Expectation::Value).wrap_err();
    };
    let kind = identifier_value(&cursor.text()[location.as_usize_range()]);
    let token = match kind {
        IdentifierValue::Boolean(_) | IdentifierValue::Null => IsographSemanticToken::BooleanOrNull,
        IdentifierValue::Variable => IsographSemanticToken::Variable,
    };
    let name = cursor
        .require_token(NonBracketTokenKind::Identifier, token)
        .map_err(|()| cursor.expected(Expectation::Value))?;
    match kind {
        IdentifierValue::Boolean(boolean) => NonConstantValue::Boolean(BooleanValue(boolean)),
        IdentifierValue::Null => NonConstantValue::Null(NullValue),
        IdentifierValue::Variable => {
            NonConstantValue::Variable(VariableNameWrapper(name.interned().item))
        }
    }
    .wrap_ok()
}
```

`parse_non_constant_value` loses its first arm and calls the new function.

```rust
// from crates/isograph_parser/src/arguments.rs
            Some(ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Dollar))) => {
                return NonConstantValue::Variable(VariableUse(parse_variable_name(
                    cursor,
                    Expectation::Token(NonBracketTokenKind::Dollar),
                )?))
                .wrap_ok();
            }
```

```rust
// from crates/isograph_parser/src/arguments.rs
                return parse_boolean_or_null(cursor);
```

```rust
// from crates/isograph_parser/src/arguments.rs, after this change
                return parse_identifier_value(cursor);
```

`Found` is no longer imported in `arguments.rs`.

## Tokens and messages

`Dollar` has no reader. `IsographLangTokenKind` loses these lines, and `Identifier` loses the word "non-variable".

```rust
// from crates/isograph_parser/src/token_kind.rs
    #[token("$")]
    #[display("dollar ('$')")]
    Dollar,
```

```rust
// from crates/isograph_parser/src/token_kind.rs
    #[display("non-variable identifier (e.g. 'x' or 'Foo')")]
```

```rust
// from crates/isograph_parser/src/token_kind.rs, after this change
    #[display("identifier (e.g. 'x' or 'Foo')")]
```

`NonBracketTokenKind` loses its `Dollar` variant and these two arms, and `leftover_token` loses the third line.

```rust
// from crates/isograph_parser/src/non_bracket_token.rs
            IsographLangTokenKind::Dollar => SplitToken::NonBracket(NonBracketTokenKind::Dollar),
```

```rust
// from crates/isograph_parser/src/non_bracket_token.rs
            NonBracketTokenKind::Dollar => IsographLangTokenKind::Dollar,
```

```rust
// from crates/isograph_parser/src/semantic_token.rs
            | NonBracketTokenKind::Dollar
```

Three expectations change their text.

```rust
// from crates/isograph_parser/src/parse_error.rs
            Expectation::Argument => write!(f, "an argument, like 'id: $id'"),
```

```rust
// from crates/isograph_parser/src/parse_error.rs, after this change
            Expectation::Argument => write!(f, "an argument, like 'id: userId'"),
```

```rust
// from crates/isograph_parser/src/parse_error.rs
                "a value, like $foo, 42, \"bar\", true, false, null, or an object literal"
```

```rust
// from crates/isograph_parser/src/parse_error.rs, after this change
                "a value, like foo, 42, \"bar\", true, false, null, or an object literal"
```

```rust
// from crates/isograph_parser/src/parse_error.rs
                write!(f, "a variable declaration, like '$id: ID!'")
```

```rust
// from crates/isograph_parser/src/parse_error.rs, after this change
                write!(f, "a variable declaration, like 'id: ID!'")
```

A prototype of every parser change of this doc compiled with `cargo check -p isograph_parser`, which includes the `ResolvePosition` derive on the new shapes. The messages, the semantic tokens and the resolved nodes stated in this doc are its output for `field User.Avatar(size: Int!) { large: Avatar(48, size) }`, `field Q.x($a: Int) { f($a) }` and `field Q.x(true: Int) { f(true, [a, 1]) }`.

## Validation

The paths to a name get shorter, and the messages lose `$`.

- `variable.item.name.item.0.item.0` becomes `variable.item.name.item.0` in `field_argument_errors`, `Scope::of`, `missing_field_arguments` and `duplicate_argument_definition_errors`. In the last one the span of the error is `variable.item.name.location`, unchanged in code, and it now covers `size` where it covered `$size`.
- In `value_errors`, `let name = variable.0.item.0.item.0;` becomes `let name = variable.0;`.
- The `#[error]` texts of `MissingFieldArgument`, `UnknownFieldArgument`, `DuplicateArgumentDefinition`, `UndefinedVariable` and `VariableTypeMismatch` lose their `$`, as "What the user writes and sees" lists them.

One error is new.

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` declares an argument named `{variable}`, and `{variable}` in a value is a literal, so no selection can pass this argument on."
)]
pub struct LiteralArgumentName {
    pub field: SelectableKey,
    pub variable: VariableName,
}
```

`ValidationError` gains `#[error("{0}")] LiteralArgumentName(LiteralArgumentName)` after `DuplicateArgumentDefinition`, and `lib.rs` exports the struct. One new function returns the error for each parsed definition with such a name, at the name. `selectable_declaration_errors` chains it after `duplicate_argument_definition_errors`.

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
fn literal_argument_name_errors<'a>(
    field: SelectableKey,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .filter(|variable| {
            matches!(
                variable.item.name.item.0.lookup(),
                "true" | "false" | "null"
            )
        })
        .map(move |variable| {
            ValidationError::LiteralArgumentName(LiteralArgumentName {
                field,
                variable: variable.item.name.item.0,
            })
            .with_span(variable.item.name.location)
        })
}
```

## Readers of what changes

- `crates/isograph_lsp/src/completion.rs` and `crates/isograph_lsp/src/entity_or_selectable.rs` each match every `IsographResolutionNode`. Each loses the lines `| IsographResolutionNode::VariableUse(_)` and `| IsographResolutionNode::VariableDeclarationOrUsage(_)`. Both still return `None` for `VariableNameWrapper`.
- `crates/isograph_lsp/src/semantic_tokens.rs` maps `Variable` to `FUNCTION` and does not change.
- `crates/isograph_compiler/src/references.rs` reads the types of the definitions and does not change. `directive_set.rs` rejects a variable in a directive's argument with the same text as today.
- `ReaderSelection.arguments` holds the names of the arguments, which have no `$` today. The planner, the printer and the runtime do not change.
- The Babel and swc transforms match `(entrypoint|field|pointer)`, the entity and the field with a regular expression that stops at `(`. Neither reads the list.
- `vscode-extension` and `zed-extension` have no grammar and no highlighting query for iso literals. Their highlighting is the LSP's semantic tokens.
- `docs-website/docs/design-docs/mental-model.md` changes as follows. In the paragraph that [02-no-default-values.md](../../past/positional-arguments/02-no-default-values.md) rewrites, the two sentences "A selectable declaration writes it as `$name: Type`: `field Query.HomePage($id: ID!)` defines `id` of type `ID`. The `$` is syntax." become "A selectable declaration writes it the same way: `field Query.HomePage(id: ID!)` defines `id` of type `ID`." In every other place of the file, `$id` becomes `id`: the two paragraphs that start with "`user(id: $id)` passes" and "`name` in `{ name }`", the two lines `field Query.HomePage($id: ID!) {` and `  user(id: $id) {` of the example, and the two paragraphs that start with "`Query.user` has argument definition" and "Selections inside `Query.HomePage`". The other pages of `docs-website` that show `$` document upstream Isograph and do not change.

## The demo

No literal of `demos/construction` holds a `$`, and `DEMO` in `crates/isograph_compiler/src/test_profile.rs` holds none. This change changes no literal, no hand-written TypeScript and no generated file of the demo. Its checks run with this change: `pnpm --filter construction-demo typecheck`, `pnpm --filter construction-demo build`, and `the_construction_demo_has_no_errors_and_generates_its_artifacts` in `crates/isograph_cli/src/compile.rs`.

## Tests

The counts are of tests that hold a `$` inside a string literal, by a search of each crate's test code. They are approximate by one or two.

- `crates/isograph_parser` has about 34 after change 2. In most of them the `$` leaves the literal and the expected text of the `Variable` token. Four are about the `$` itself. `a_dollar_in_a_declaration_resolves_to_declaration_or_usage_with_declaration_parent` and `a_dollar_in_a_use_resolves_to_declaration_or_usage_with_usage_parent` become tests that a definition's name and a variable resolve to `VariableNameWrapper` with the parent `Declaration` and `Usage`. `a_dollar_without_a_name_fails_that_variable` is deleted, because that state no longer exists. `leftover_dollars_after_entrypoint_are_extra` keeps its input and expects the kind `Error`. `punctuation_and_sigils_are_their_kinds` in `tokenize.rs` loses the `$`.
- The new parser tests assert these facts. An identifier in value position is a variable with the token `Variable`. `true`, `false` and `null` stay literals with the token `BooleanOrNull`. A `$` in a definition and a `$` in a value each give the message above. A definition named `true` parses.
- `crates/isograph_compiler` has 4 (one in `directive_set.rs`, two in `execution_plan.rs` and one in `references.rs`), `crates/isograph_lsp` has 8 (most in `file_diagnostics.rs`, whose expected span texts lose the `$`), and `crates/isograph_cli` has 3 (in `state.rs` and `adapter.rs`).
- `crates/isograph_lsp/src/file_diagnostics.rs` gains one validation test, in which `field Owner.x(true: Int, a: Int, null: Int)` has two `LiteralArgumentName` errors, on `true` and on `null`, and `field Owner.x(a: Int)` has none.
- `crates/typescript_artifacts`, `crates/ts_graphql_react_isograph_cli`, `crates/swc_isograph_plugin`, the runtime's tests and the demos hold no `$` in an iso literal.
