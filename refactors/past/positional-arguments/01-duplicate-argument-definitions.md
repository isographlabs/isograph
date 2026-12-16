# Validation reports two argument definitions with one name

This is change 1 of [../positional-arguments.md](../positional-arguments.md). It ships on its own and changes no syntax. After it, a `field` literal that declares one name twice has a validation error on each later definition.

## What this doc rests on

- This change rests on no decision of the discussion doc. It is needed under every option, because a variable names an argument definition and two definitions with one name give a variable two meanings.
- The discussion doc has no open question, so nothing in this change waits for an answer.
- Change 3 ([03-no-dollar.md](03-no-dollar.md)) removes the `$` from this change's message and from the span that the error covers. Nothing else in this change is revised later.

## Upstream

Upstream has no such check. A search of `../isograph/crates/isograph_schema`, `../isograph/crates/isograph_lang_parser` and `../isograph/crates/isograph_lang_types` for a comparison of the names of a declaration's variables finds none, and upstream builds its variable context from the list as written (`../isograph/crates/isograph_schema/src/variable_context.rs:19-85`). This doc deviates, because the planner of [06-plan-arguments.md](06-plan-arguments.md) maps each variable to the position of its definition, and that map needs one definition per name.

## What the user sees

```tsx
// from demos/construction/src/HomePage.tsx, an example; the demo is not changed by this doc
export const Avatar = iso(`
  field User.Avatar($size: Int!, $shape: String, $size: Int) {
    name
  }
`)(({ data }) => avatar(data.name));
```

The editor and `isograph compile` report one error, on the second `$size`.

```text
// from crates/isograph_compiler/src/validation.rs, the text of the new error
`User.Avatar` declares `$size` more than once.
```

A third definition named `size` is a second error with the same text, on the third `$size`. The first definition has no error. A definition that did not parse is not compared, and the parse error is its only report.

Every other reader of the declaration still works on such a literal. Hover, semantic tokens, formatting and go-to-definition do not read this error, and a selection of `User.Avatar` in another literal is validated against the first definition of each name, as today (`Scope::of` in `crates/isograph_compiler/src/validation.rs` finds the first match).

## The error type

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` declares `${variable}` more than once.")]
pub struct DuplicateArgumentDefinition {
    pub field: SelectableKey,
    pub variable: VariableName,
}
```

`ValidationError` gains one variant, after `DuplicateResponseName`.

```rust
// from crates/isograph_compiler/src/validation.rs
    #[error("{0}")]
    DuplicateResponseName(DuplicateResponseName),
```

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
    #[error("{0}")]
    DuplicateResponseName(DuplicateResponseName),
    #[error("{0}")]
    DuplicateArgumentDefinition(DuplicateArgumentDefinition),
```

`crates/isograph_compiler/src/lib.rs` exports `DuplicateArgumentDefinition` in the list that exports `MissingFieldArgument`.

## The check

The check is one new function. It returns an error for each definition whose name an earlier definition of the same list has, in the order of the list. It has the form of the check for two selections with one alias in `validate_selection_set`.

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
fn duplicate_argument_definition_errors<'a>(
    field: SelectableKey,
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a {
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .scan(BTreeSet::new(), move |seen, variable| {
            let name = variable.item.name.item.0.item.0;
            (!seen.insert(name))
                .to_option()
                .map(|()| {
                    ValidationError::DuplicateArgumentDefinition(DuplicateArgumentDefinition {
                        field,
                        variable: name,
                    })
                    .with_span(variable.item.name.location)
                })
                .wrap_some()
        })
        .flatten()
}
```

`selectable_declaration_errors` is its one caller. It chains the result after the error for a duplicated field and before the errors of the `to` type.

```rust
// from crates/isograph_compiler/src/validation.rs
            duplicate
                .into_iter()
                .chain(targets)
```

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
            duplicate
                .into_iter()
                .chain(duplicate_argument_definition_errors(
                    key,
                    declaration.variable_definitions.as_ref(),
                ))
                .chain(targets)
```

The check runs in the branch in which the parent entity is defined or duplicated. A declaration on an undefined entity keeps its one `UnknownEntity` error, as today.

## Readers of what changes

- `iso_literal_validation_errors_in_file` returns the new error with the others, so `compiler_errors_in_file`, the LSP's diagnostics (`crates/isograph_lsp/src/file_diagnostics.rs`) and `isograph compile` show it without a change of their own.
- No AST type, resolve node, semantic token, formatter rule, generated file or runtime type changes.
- The planner does not read validation. [06-plan-arguments.md](06-plan-arguments.md) returns a diagnostic with the same text when it meets such a declaration.

## The demo

No literal of `demos/construction` declares an argument, and `DEMO` in `crates/isograph_compiler/src/test_profile.rs` declares none. This change changes no literal, no hand-written TypeScript and no generated file of the demo. Its checks run with this change, as with every change: `pnpm --filter construction-demo typecheck`, `pnpm --filter construction-demo build`, and `the_construction_demo_has_no_errors_and_generates_its_artifacts` in `crates/isograph_cli/src/compile.rs`. The demo first uses an argument in [06-plan-arguments.md](06-plan-arguments.md).

## Tests

One new test in the validation tests of `crates/isograph_lsp/src/file_diagnostics.rs`, beside `a_missing_argument_is_not_reported_while_a_passed_argument_does_not_parse`. No existing test changes, because no existing fixture declares one name twice.

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs, after this change
    #[test]
    fn each_later_argument_definition_with_one_name_is_an_error_on_that_definition() {
        let duplicate = || {
            (
                ValidationError::DuplicateArgumentDefinition(
                    isograph_compiler::DuplicateArgumentDefinition {
                        field: key("Owner", "x"),
                        variable: "a".intern().to(),
                    },
                ),
                "$a".to_owned(),
            )
        };
        assert_eq!(
            errors_in("iso(`field Owner.x($a: Int, $b: Int)`)", &[]),
            vec![]
        );
        assert_eq!(
            errors_in("iso(`field Owner.x($a: Int, $b: Int, $a: String)`)", &[]),
            duplicate().wrap_vec()
        );
        assert_eq!(
            errors_in("iso(`field Owner.x($a: Int, $a: Int, $a: Int)`)", &[]),
            vec![duplicate(), duplicate()]
        );
        assert_eq!(
            errors_in("iso(`field Owner.x($a: Int, $a Int)`)", &[]),
            vec![]
        );
    }
```

The last assertion is the degenerate case. The second definition does not parse, so the list has one parsed definition and no duplicate.
