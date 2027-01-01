# An argument definition has no default value

This is change 2 of [../positional-arguments.md](../positional-arguments.md). It ships on its own, before or after change 1. After it, an argument definition is a name and a type, `= value` is not part of the language, and every selection passes every argument that the selected field declares.

## What this doc rests on

- The owner decided that nothing can be omitted ("I don't want anything omitted ever") and that default values go ("Yes, I don't want default values"). A default is read only when an argument is omitted, so with no omission it has no reader.
- The discussion doc has no open question, so nothing in this change waits for an answer.
- Arguments still have names and `$` in this change. [03-no-dollar.md](03-no-dollar.md) and [04-positional-values.md](04-positional-values.md) change that.

## Upstream

Upstream declares `($name: Type = default)` (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:732-765`), requires the default to be a constant (`:767-792`), and lets a selection omit an argument whose definition has a default or a nullable type (`../isograph/crates/isograph_schema/src/validate_use_of_arguments.rs:380-381`). This doc deviates on the owner's decision. Omission can be added later, and the default returns with it.

## What the user sees

```tsx
// from demos/construction/src/HomePage.tsx, an example; the demo is not changed by this doc
export const Avatar = iso(`
  field User.Avatar($size: Int! = 32) {
    name
  }
`)(({ data }) => avatar(data.name));
```

`=` is not a token after this change, so the tokenizer gives it the kind `Error`, as it does for every character outside the language. The definition parses as `$size: Int!`, the `= 32` is the leftover of its chunk, and the error is on the `=`.

```text
// from crates/isograph_parser/src/parse_error.rs, the text of the error, produced by a prototype of this change
Expected a comma, a line break, or ')', found error.
```

The other definitions of the list and the rest of the literal parse as before, because each definition is its own chunk.

A selection that does not pass a declared argument has today's `MissingFieldArgument` error on the selection's name, now for every declared argument. Its text loses the words about a default.

```text
// from crates/isograph_compiler/src/validation.rs, the text of the error, before and after
before:  `User.Avatar` declares `$size` with no default, and this selection does not pass it.
after:   `User.Avatar` declares `$size`, and this selection does not pass it.
```

`Avatar` and `Avatar()` on a field that declares no argument stay as today.

No literal outside the tests writes a default. No demo literal has an argument or an argument definition.

## The parser

`VariableDeclaration` loses its third field.

```rust
// from crates/isograph_parser/src/variables.rs
pub struct VariableDeclaration {
    #[resolve_field]
    #[parent_variant(Declaration)]
    pub name: WithSpan<VariableDeclarationOrUsage>,
    #[resolve_field]
    #[parent_variant(Variable)]
    pub type_: WithSpan<TypeAnnotation>,
    #[resolve_field]
    #[parent_variant(VariableDefault)]
    pub default_value: Option<WithSpan<NonConstantValue>>,
}
```

```rust
// from crates/isograph_parser/src/variables.rs, after this change
pub struct VariableDeclaration {
    #[resolve_field]
    #[parent_variant(Declaration)]
    pub name: WithSpan<VariableDeclarationOrUsage>,
    #[resolve_field]
    #[parent_variant(Variable)]
    pub type_: WithSpan<TypeAnnotation>,
}
```

`parse_variable_declaration` reads a name, a colon and a type, and nothing after the type. `parse_each_chunk` reports what is left in the chunk, which is how the `=` gets its error.

```rust
// from crates/isograph_parser/src/variables.rs
    let default_value =
        match cursor.consume_token_if(NonBracketTokenKind::Equals, IsographSemanticToken::Equals) {
            Some(_) => parse_non_constant_value(cursor)?.wrap_some(),
            None => None,
        };
    VariableDeclaration {
        name,
        type_,
        default_value,
    }
    .wrap_ok()
```

```rust
// from crates/isograph_parser/src/variables.rs, after this change
    VariableDeclaration { name, type_ }.wrap_ok()
```

A value then has three places in which it can stand, so `NonConstantValueParent` loses one variant, and the resolve path of a value never passes through a `VariableDeclaration`.

```rust
// from crates/isograph_parser/src/arguments.rs
    VariableDefault(VariableDeclarationPath<'a>),
```

`parse_non_constant_value` has no caller outside `crates/isograph_parser/src/arguments.rs` after this change. It becomes a private function, and `crates/isograph_parser/src/lib.rs` drops it from its `pub(crate) use arguments::{...}` list.

The token `=` has no reader left, so the three token types lose it. `IsographLangTokenKind` loses these lines.

```rust
// from crates/isograph_parser/src/token_kind.rs
    #[token("=")]
    #[display("equals ('=')")]
    Equals,
```

`NonBracketTokenKind` loses its `Equals` variant and the two conversion arms.

```rust
// from crates/isograph_parser/src/non_bracket_token.rs
            IsographLangTokenKind::Equals => SplitToken::NonBracket(NonBracketTokenKind::Equals),
```

```rust
// from crates/isograph_parser/src/non_bracket_token.rs
            NonBracketTokenKind::Equals => IsographLangTokenKind::Equals,
```

`IsographSemanticToken` loses its `Equals` variant, and `leftover_token` loses this line of its `Content` arm.

```rust
// from crates/isograph_parser/src/semantic_token.rs
            | NonBracketTokenKind::Equals
```

The formatter's two spacing rules lose the variant. No other formatter rule reads it.

```rust
// from crates/isograph_parser/src/format_iso_literal.rs
fn space_after(role: IsographSemanticToken) -> bool {
    matches!(
        role,
        IsographSemanticToken::Keyword
            | IsographSemanticToken::Colon
            | IsographSemanticToken::Equals
    )
}

fn space_before(role: IsographSemanticToken, lexeme: &str) -> bool {
    matches!(
        role,
        IsographSemanticToken::Keyword | IsographSemanticToken::Equals | IsographSemanticToken::At
    ) || lexeme == "{"
}
```

```rust
// from crates/isograph_parser/src/format_iso_literal.rs, after this change
fn space_after(role: IsographSemanticToken) -> bool {
    matches!(
        role,
        IsographSemanticToken::Keyword | IsographSemanticToken::Colon
    )
}

fn space_before(role: IsographSemanticToken, lexeme: &str) -> bool {
    matches!(
        role,
        IsographSemanticToken::Keyword | IsographSemanticToken::At
    ) || lexeme == "{"
}
```

A prototype of the parser changes of this doc, of [03-no-dollar.md](03-no-dollar.md) and of [04-positional-values.md](04-positional-values.md) together compiled with `cargo check -p isograph_parser`, and the error text above is its output for `field Q.x(a: Int = 1) { f }`.

## Validation

`missing_field_arguments` loses the filter on the default, so it returns every parsed definition that the selection does not pass.

```rust
// from crates/isograph_compiler/src/validation.rs
                .filter(|variable| variable.item.default_value.is_none())
```

The message of `MissingFieldArgument` changes.

```rust
// from crates/isograph_compiler/src/validation.rs
#[error("`{field}` declares `${variable}` with no default, and this selection does not pass it.")]
```

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
#[error("`{field}` declares `${variable}`, and this selection does not pass it.")]
```

Nothing else in `crates/isograph_compiler` reads `default_value`. `references.rs` reads the types of the definitions only.

## Readers of what changes

- The LSP's `lsp_type_index` in `crates/isograph_lsp/src/semantic_tokens.rs` loses `| IsographSemanticToken::Equals` from its `OPERATOR` arm.
- Hover and completion do not change. A position on what was a default now lies in the leftover of its definition's chunk, and resolves as every leftover does.
- The planner, the printer, the runtime, the Babel and swc transforms and the editor extensions do not read a default.
- `docs-website/docs/design-docs/mental-model.md` changes in two places. In the code block under "Arguments", `ArgumentDefinition` loses the line `    default_value: Option<ArgumentValue>,`. The paragraph below it changes as follows.

```text
// from docs-website/docs/design-docs/mental-model.md
An argument definition is a name, a type, and an optional default. A GraphQL field writes it as `name: Type`: `user(id: ID!)` defines `id` of type `ID`. A selectable declaration writes it as `$name: Type`: `field Query.HomePage($id: ID!)` defines `id` of type `ID`. The `$` is syntax. `$id: ID! = "x"` has a default.
```

```text
// from docs-website/docs/design-docs/mental-model.md, after this change
An argument definition is a name and a type. A GraphQL field writes it as `name: Type`: `user(id: ID!)` defines `id` of type `ID`. A selectable declaration writes it as `$name: Type`: `field Query.HomePage($id: ID!)` defines `id` of type `ID`. The `$` is syntax. A selection passes every argument that the selectable defines.
```

## The demo

No literal of `demos/construction` writes a default or declares an argument, and `DEMO` in `crates/isograph_compiler/src/test_profile.rs` has none. This change changes no literal, no hand-written TypeScript and no generated file of the demo. Its checks run with this change: `pnpm --filter construction-demo typecheck`, `pnpm --filter construction-demo build`, and `the_construction_demo_has_no_errors_and_generates_its_artifacts` in `crates/isograph_cli/src/compile.rs`.

## Tests

Six literals in the tests write a default, all in `crates/isograph_parser/src/parse_iso_literal.rs`, in three tests.

- `defaults_parse_including_variables` (five literals) and `a_default_variable_resolves_through_variable_default` (one literal) are deleted.
- `an_equals_without_a_default_fails_that_variable` is replaced by `an_equals_after_a_type_is_the_leftover_of_that_variable_alone`. It parses `field Query.Foo($a: Int = 1, $b: Int) { bar }` and asserts one parse error with the text above on the `=`, that the first slot of the variable list holds the definition of `a` with `= 1` as its leftover, and that the second slot holds the definition of `b`.
- `punctuation_and_sigils_are_their_kinds` in `crates/isograph_parser/src/tokenize.rs` tokenizes `"$@:=!,"`. The `=` leaves the input and `IsographLangTokenKind::Equals` leaves the expected kinds.
- The test of `lsp_type_index` in `crates/isograph_lsp/src/semantic_tokens.rs` loses its `Equals` assertion.
- No test in `crates/isograph_compiler`, `crates/isograph_lsp` or `crates/isograph_cli` writes a default, and none asserts the text of `MissingFieldArgument`. The existing tests of `MissingFieldArgument` pass unchanged, because their fields declare no default.
