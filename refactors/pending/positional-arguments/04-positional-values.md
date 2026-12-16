# A selection's and a directive's arguments are values in position

This is change 4 of [../positional-arguments.md](../positional-arguments.md). It ships after [03-no-dollar.md](../../past/positional-arguments/03-no-dollar.md), which it is written against, and after [01-duplicate-argument-definitions.md](../../past/positional-arguments/01-duplicate-argument-definitions.md). After it, `Avatar(48, size)` passes two values to the first two argument definitions of `User.Avatar`, a directive's arguments are a list of values too, and nothing in the language writes `name: value` outside an object literal. The planner still rejects a selection that passes arguments. [06-plan-arguments.md](06-plan-arguments.md) lifts that.

## What this doc rests on

- The owner decided that there are no named arguments ("Yes, there are no named arguments"), that a directive's arguments are positional too, that nothing is omitted, and that the entries of an object are sorted by key ("Yes, they are sorted").
- The discussion doc has no open question, so nothing in this change waits for an answer.
- A check of a literal's type against the type of its argument definition is a separate change. This doc adds none.

## Upstream

Upstream's arguments are `name: value` pairs (`parse_argument`, `../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:576-591`). Upstream reports a missing and an extra argument by name (`../isograph/crates/isograph_schema/src/validate_use_of_arguments.rs:366-433`). Upstream's directive arguments are a map of name to value (`../isograph/crates/isograph_lang_types/src/isograph_directives.rs:41-45`). Upstream sorts the keys of an object value in its store key (`../isograph/libs/isograph-react/src/core/cache.ts:512-521`). This doc deviates from the first three on the owner's decision and matches the fourth.

## What the user writes and sees

```tsx
// from demos/construction/src/HomePage.tsx, an example; the demo is not changed by this doc
export const HomePage = iso(`
  field Query.HomePage(friendSize: Int!) {
    user {
      large: Avatar(48)
      small: Avatar(32)
      friends {
        Avatar(friendSize)
      }
      nearby: users({ first: 10, after: null })
    }
  }
`)(({ data }) => page(data));
```

- The formatter prints one value per line inside the parentheses, with a comma after each, as it prints the items of a list literal today. It needs no change.
- A value has the semantic token of its kind (`Integer`, `String`, `BooleanOrNull`, `Variable`), and an object's key keeps `ObjectKey`. The token `Argument` no longer exists.
- Hover on a value shows the name of its node, as today. Hover on a comma or a parenthesis of the list shows `ArgumentList`.
- `Avatar(size: 48)` is a parse error on the colon. The value `size` parses as a variable, and the rest of the chunk is left over.

```text
// from crates/isograph_parser/src/parse_error.rs, the text of the error, produced by a prototype of this change
Expected a comma, a line break, or ')', found colon (':').
```

- `Avatar(48, 32)` against `field User.Avatar(size: Int!)` has an error on the `32`, and on every further argument.

```text
// from crates/isograph_compiler/src/validation.rs, the texts of the new error for a field with one, two and no definitions
`User.Avatar` declares 1 argument, and this selection passes 2.
`User.Card` declares 2 arguments, and this selection passes 3.
`User.name` declares no arguments, and this selection passes 1.
```

- `Avatar` and `Avatar()` against the same field have today's `MissingFieldArgument` on the selection's name, once for each definition that the selection does not reach.
- `users({ first: 10, first: 20 })` has an error on the second `first`.

```text
// from crates/isograph_compiler/src/validation.rs, the text of the new error
This object has more than one entry named `first`.
```

- A variable that the enclosing field does not declare is `UndefinedVariable` at any depth of a value, which includes a variable inside an object literal. Today a variable inside an object is not checked.
- A directive's argument errors keep serde's texts. `@disposable(1)` is "data did not match any variant of untagged enum SelectableDeclarationDirectiveSet", as `@disposable(x: 1)` is today. For a parameters struct with fields, serde's sequence messages count the arguments: "invalid length 1, expected struct Two with 2 elements" for one argument too few and "invalid length 3, expected 2 elements in sequence" for one too many. A scratch test of serde's derive with `deny_unknown_fields` and the untagged directive set produced these texts.

## The parser

`Argument` is a value in a slot of the list. It has the shape of `ListLiteralValue`, as a newtype, because a struct with one field is a newtype. `ArgumentList` keeps its definition.

```rust
// from crates/isograph_parser/src/arguments.rs
pub struct Argument {
    #[resolve_field]
    pub name: WithSpan<ArgumentNameWrapper>,
    #[resolve_field]
    #[parent_variant(Argument)]
    pub value: WithSpan<NonConstantValue>,
}
```

```rust
// from crates/isograph_parser/src/arguments.rs, after this change
pub struct Argument(
    #[resolve_field]
    #[parent_variant(Argument)]
    pub WithSpan<NonConstantValue>,
);
```

```rust
// from crates/isograph_parser/src/arguments.rs
fn parse_argument(cursor: &mut ItemCursor<'_>) -> Result<Argument, WithSpan<AstError>> {
    let (name, value) = parse_name_colon(
        cursor,
        |cursor| {
            require_interned_identifier(
                cursor,
                IsographSemanticToken::Argument,
                Expectation::Argument,
            )
        },
        parse_non_constant_value,
    )?;
    Argument {
        name: name.map(ArgumentNameWrapper),
        value,
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/arguments.rs, after this change
fn parse_argument(cursor: &mut ItemCursor<'_>) -> Result<Argument, WithSpan<AstError>> {
    Argument(parse_non_constant_value(cursor)?).wrap_ok()
}
```

`consume_argument_list` does not change, so a selection and a directive get the same list. `parse_name_colon` stays for object entries and argument definitions.

These have no reader left and are deleted.

- `ArgumentNameWrapper`, its alias `ArgumentNameWrapperPath`, the variant `IsographResolutionNode::ArgumentNameWrapper`, and both names in the exports of `crates/isograph_parser/src/lib.rs`.
- `IsographSemanticToken::Argument`.
- `Expectation::Argument` and its arm in the `Display` of `Expectation`. An empty slot or a slot that starts with something else reports `Expectation::Value`.

A prototype of these parser changes compiled together with those of changes 2 and 3. For `field User.Avatar(size: Int!) { large: Avatar(48, size) @foo(true, null) }` it recorded the tokens and resolved the nodes that this doc states, and `format_recorded` printed each value on its own line.

## The reader's selection set

`ReaderSelection.arguments` holds the values in position, without spans.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelection {
    pub name: SelectableName,
    pub arguments: Vec<ArgumentName>,
    pub selection_set: Option<ReaderSelectionSet>,
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after this change
pub struct ReaderSelection {
    pub name: SelectableName,
    pub arguments: Vec<ArgumentValue>,
    pub selection_set: Option<ReaderSelectionSet>,
}

/// A value that a selection passes. The entries of an object are sorted by
/// key, so two objects that differ in the order of their entries are equal.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArgumentValue {
    Variable(VariableName),
    String(StringLiteralValue),
    Integer(i64),
    Boolean(Boolean),
    Null,
    Object(BTreeMap<ValueKeyName, ArgumentValue>),
    List(Vec<ArgumentValue>),
}
```

`ArgumentValue` is the name that `mental-model.md` has for this enum. `Boolean` is the parser's enum, which derives `Ord` and `Hash`. `StringKey` compares as its string (`relay-crates/intern/src/string.rs`), so the map is in byte order of the keys. `lib.rs` exports `ArgumentValue`.

`ReaderSelectionSetError` gains one variant, for an object with two entries of one key, because a map cannot hold both.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
enum ReaderSelectionSetError {
    Unparsed,
    DuplicateAlias(SelectionName),
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after this change
enum ReaderSelectionSetError {
    Unparsed,
    DuplicateAlias(SelectionName),
    DuplicateObjectKey(ValueKeyName),
}
```

`selectable_reader_selection_set` turns the new variant into the diagnostic "A selection in the selection set of `{field}` passes an object with more than one entry named `{key}`.", through a new error struct `DuplicateObjectKeyError { field: SelectableKey, key: ValueKeyName }` beside `DuplicateAliasError` in `validation.rs`, with the same derives.

`reader_selection` converts each argument, and two new private functions convert a value.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
            .map_err(|_| ReaderSelectionSetError::Unparsed)?
            .into_iter()
            .map(|argument| argument.item.name.item.0)
            .collect(),
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after this change
            .map_err(|_| ReaderSelectionSetError::Unparsed)?
            .into_iter()
            .map(|argument| argument_value(argument.item.0.item.reference()))
            .collect::<Result<Vec<_>, _>>()?,
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after this change
fn argument_value(value: &NonConstantValue) -> Result<ArgumentValue, ReaderSelectionSetError> {
    match value {
        NonConstantValue::Variable(variable) => ArgumentValue::Variable(variable.0),
        NonConstantValue::String(string) => ArgumentValue::String(string.0),
        NonConstantValue::Integer(integer) => ArgumentValue::Integer(integer.0),
        NonConstantValue::Boolean(boolean) => ArgumentValue::Boolean(boolean.0),
        NonConstantValue::Null(_) => ArgumentValue::Null,
        NonConstantValue::Object(object) => ArgumentValue::Object(object_entries(object)?),
        NonConstantValue::List(list) => ArgumentValue::List(
            every_item(list.0.reference())
                .map_err(|_| ReaderSelectionSetError::Unparsed)?
                .into_iter()
                .map(|item| argument_value(item.item.value.item.reference()))
                .collect::<Result<Vec<_>, _>>()?,
        ),
    }
    .wrap_ok()
}

fn object_entries(
    object: &ObjectLiteral,
) -> Result<BTreeMap<ValueKeyName, ArgumentValue>, ReaderSelectionSetError> {
    every_item(object.0.reference())
        .map_err(|_| ReaderSelectionSetError::Unparsed)?
        .into_iter()
        .try_fold(BTreeMap::new(), |mut entries, entry| {
            let key = entry.item.name.item.0;
            match entries.entry(key) {
                Entry::Vacant(vacant) => {
                    vacant.insert(argument_value(entry.item.value.item.reference())?);
                    entries.wrap_ok()
                }
                Entry::Occupied(_) => ReaderSelectionSetError::DuplicateObjectKey(key).wrap_err(),
            }
        })
}
```

The readers of `ReaderSelection.arguments` are these.

- The planner's `insert_selection_set` tests `selection.arguments.is_empty()` and returns "A selection of `{key}` passes arguments, which execution plans do not support yet." That code compiles unchanged.
- `param_type.rs` reads the names and the nesting of a selection set and no argument.
- `push_selection_set_text` in `crates/typescript_artifacts/src/names.rs` writes the arguments into the text that names a record plan file. It writes the values, so that two keys that are not equal still have different texts.

```rust
// from crates/typescript_artifacts/src/names.rs
            if !selection.arguments.is_empty() {
                text.push('(');
                text.push_str(
                    selection
                        .arguments
                        .iter()
                        .map(|argument| argument.lookup())
                        .collect::<Vec<_>>()
                        .join(" ")
                        .as_str(),
                );
                text.push(')');
            }
```

```rust
// from crates/typescript_artifacts/src/names.rs, after this change
            if !selection.arguments.is_empty() {
                text.push('(');
                push_separated(text, selection.arguments.iter(), push_argument_value_text);
                text.push(')');
            }
```

```rust
// from crates/typescript_artifacts/src/names.rs, after this change
/// Calls `push` for each item, with one space between two items.
fn push_separated<T>(
    text: &mut String,
    items: impl Iterator<Item = T>,
    push: impl Fn(&mut String, T),
) {
    items.enumerate().for_each(|(index, item)| {
        if index > 0 {
            text.push(' ');
        }
        push(text, item);
    });
}

/// Appends `value` as `48`, `"abc"`, `true`, `null`, `$size`,
/// `{after:null first:10}` or `[1 2]`. A string is quoted and escaped, so no
/// two values have one text.
fn push_argument_value_text(text: &mut String, value: &ArgumentValue) {
    match value {
        ArgumentValue::Variable(name) => {
            text.push('$');
            text.push_str(name.lookup());
        }
        ArgumentValue::String(string) => {
            text.push('"');
            text.extend(string.lookup().escape_debug());
            text.push('"');
        }
        ArgumentValue::Integer(integer) => text.push_str(integer.to_string().as_str()),
        ArgumentValue::Boolean(Boolean::True) => text.push_str("true"),
        ArgumentValue::Boolean(Boolean::False) => text.push_str("false"),
        ArgumentValue::Null => text.push_str("null"),
        ArgumentValue::Object(entries) => {
            text.push('{');
            push_separated(text, entries.iter(), |text, (key, entry)| {
                text.push_str(key.lookup());
                text.push(':');
                push_argument_value_text(text, entry);
            });
            text.push('}');
        }
        ArgumentValue::List(items) => {
            text.push('[');
            push_separated(text, items.iter(), push_argument_value_text);
            text.push(']');
        }
    }
}
```

The `$` in this text is a mark for a variable inside the hashed text. It is not iso syntax, and no identifier or quoted string starts with it. The doc comment of `push_selection_set_text` changes its example to `{email friend:bestFriend(10 $after){name}}` and the words "the names of the arguments" to "the values of the arguments". No record plan file changes its name, because no selection set that reaches this function has an argument until change 6.

## Validation

`UnknownFieldArgument` is deleted with its variant and its export. Two variants are new.

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` declares {}, and this selection passes {passed}.",
    argument_count(.declared)
)]
pub struct TooManyFieldArguments {
    pub field: SelectableKey,
    pub declared: usize,
    pub passed: usize,
}

fn argument_count(count: &usize) -> String {
    match count {
        0 => "no arguments".to_owned(),
        1 => "1 argument".to_owned(),
        count => format!("{count} arguments"),
    }
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
    #[error("{0}")]
    TooManyFieldArguments(TooManyFieldArguments),
    #[error("This object has more than one entry named `{0}`.")]
    DuplicateObjectKey(ValueKeyName),
```

A position is the index of a slot in its list. A slot that did not parse still has its position, so the positions after it do not move. Two private functions give the slots of each list.

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
type DefinitionSlot =
    WithSpan<Result<Slot<VariableDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>;
type ArgumentSlot = WithSpan<Result<Slot<Argument, UnparsedChunkItems>, UnparsedChunkItems>>;

fn definition_slots(variables: Option<&WithSpan<VariableDeclarationList>>) -> &[DefinitionSlot] {
    variables
        .map(|list| list.item.0.as_slice())
        .unwrap_or_default()
}

fn argument_slots(arguments: Option<&WithSpan<ArgumentList>>) -> &[ArgumentSlot] {
    arguments
        .map(|list| list.item.0.as_slice())
        .unwrap_or_default()
}
```

`field_argument_errors` keeps its signature and its one caller, `validate_selection`. It reports the missing arguments, then the arguments past the last definition, then the errors of each value. The error for too many arguments is not reported while a definition does not parse, as `UnknownFieldArgument` is not today.

```rust
// from crates/isograph_compiler/src/validation.rs
    missing_field_arguments(field, declaration, selection)
        .map(move |missing| {
            ValidationError::MissingFieldArgument(missing).with_span(selection.name.location)
        })
        .chain(unknown)
        .chain(argument_value_errors(
            field_variables,
            selection.arguments.as_ref(),
            variables,
        ))
```

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
    let field_variables = declaration.variable_definitions.as_ref();
    let passed = argument_slots(selection.arguments.as_ref());
    let too_many = declared_variables(field_variables)
        .ok()
        .into_iter()
        .flat_map(move |declared| {
            let declared = declared.len();
            passed.iter().skip(declared).map(move |argument| {
                ValidationError::TooManyFieldArguments(TooManyFieldArguments {
                    field,
                    declared,
                    passed: passed.len(),
                })
                .with_span(argument.location)
            })
        });
    missing_field_arguments(field, declaration, selection)
        .map(move |missing| {
            ValidationError::MissingFieldArgument(missing).with_span(selection.name.location)
        })
        .chain(too_many)
        .chain(argument_value_errors(
            field_variables,
            selection.arguments.as_ref(),
            variables,
        ))
```

`missing_field_arguments` keeps its signature. It returns the parsed definitions at the positions that the selection does not reach, and nothing while an argument of the selection does not parse, as today.

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
        .flat_map(move |passed| {
            definition_slots(declaration.variable_definitions.as_ref())
                .iter()
                .skip(passed.len())
                .filter_map(|definition| definition.item.as_ref().ok())
                .map(move |definition| MissingFieldArgument {
                    field,
                    variable: definition.item.item.name.item.0,
                })
        })
```

`argument_value_errors` keeps its signature. It pairs each parsed argument with the definition at its position.

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
fn argument_value_errors(
    field_variables: Option<&WithSpan<VariableDeclarationList>>,
    arguments: Option<&WithSpan<ArgumentList>>,
    variables: Option<&WithSpan<VariableDeclarationList>>,
) -> Vec<WithSpan<ValidationError>> {
    let scope = Scope::of(variables);
    let definitions = definition_slots(field_variables);
    let mut errors = Vec::new();
    argument_slots(arguments)
        .iter()
        .enumerate()
        .filter_map(|(index, argument)| (index, argument.item.as_ref().ok()?).wrap_some())
        .for_each(|(index, argument)| {
            let value = argument.item.item.0.reference();
            untyped_value_errors(scope.reference(), value, &mut |error| errors.push(error));
            let expected = definitions
                .get(index)
                .and_then(|definition| definition.item.as_ref().ok())
                .and_then(|definition| variable_type(definition.item.item.type_.reference()));
            if let Some(expected) = expected {
                errors.extend(value_errors(scope.reference(), value, expected.reference()));
            }
        });
    errors
}
```

One new function reports what does not depend on the type of the position: a variable that is not declared, and a repeated key. It calls `report` for each error, because it recurses.

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
fn untyped_value_errors(
    scope: &Scope,
    value: &WithSpan<NonConstantValue>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    match value.item.reference() {
        NonConstantValue::Variable(variable) => {
            if scope.0.iter().all(|(declared, _)| *declared != variable.0) {
                report(ValidationError::UndefinedVariable(variable.0).with_span(value.location));
            }
        }
        NonConstantValue::String(_)
        | NonConstantValue::Integer(_)
        | NonConstantValue::Boolean(_)
        | NonConstantValue::Null(_) => {}
        NonConstantValue::Object(object) => {
            let mut seen = BTreeSet::new();
            items_that_parsed(object.0.reference()).for_each(|entry| {
                if !seen.insert(entry.item.name.item.0) {
                    report(
                        ValidationError::DuplicateObjectKey(entry.item.name.item.0)
                            .with_span(entry.item.name.location),
                    );
                }
                untyped_value_errors(scope, entry.item.value.reference(), report);
            });
        }
        NonConstantValue::List(list) => items_that_parsed(list.0.reference())
            .for_each(|item| untyped_value_errors(scope, item.item.value.reference(), report)),
    }
}
```

`value_errors` then no longer reports an undefined variable, so that it is reported once.

```rust
// from crates/isograph_compiler/src/validation.rs
                None => std::iter::once(
                    ValidationError::UndefinedVariable(name).with_span(value.location),
                )
                .boxed(),
                Some((_, None)) => std::iter::empty().boxed(),
```

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
                None | Some((_, None)) => std::iter::empty().boxed(),
```

The new Rust code of this section and of the section above was not compiled.

Validation still does not check three things, and this change leaves them to the separate check of literal types. A list literal passed to a definition of a named type has no error (the `NonConstantValue::List` arm of `value_errors` with a `Named` type). An object literal has no type error. A definition whose type `variable_type` cannot represent has no type check at all; today's grammar writes no union other than a type with `null`, so that case arises only when a list's inner type does not parse.

## Directives

`directive_set` gives serde a sequence of the values. `DirectiveDeserializer` keeps its field, and `serde::de::value::SeqDeserializer` joins the imports of `directive_set.rs`.

```rust
// from crates/isograph_compiler/src/directive_set.rs
        visitor.visit_map(MapDeserializer::new(self.0.into_iter().map(|argument| {
            (
                argument.item.name.item.0.lookup(),
                ValueDeserializer(argument.item.value.item.reference()),
            )
        })))
```

```rust
// from crates/isograph_compiler/src/directive_set.rs, after this change
        SeqDeserializer::new(
            self.0
                .into_iter()
                .map(|argument| ValueDeserializer(argument.item.0.item.reference())),
        )
        .deserialize_any(visitor)
```

serde's derived `Deserialize` for a struct with named fields accepts a sequence and fills the fields in the order of their declaration, so the order of the fields of a directive's parameters struct is the directive's interface. `SeqDeserializer::deserialize_any` reports the elements that the visitor did not take, so one argument too many is an error. A directive's argument cannot be omitted either: a parameters struct declares no `#[serde(default)]` field. `rename_all = "camelCase"` on `DisposableDirectiveParameters` and `EmptyDirectiveSet` has no reader for the parameters and stays on the directive sets, where the directives of one declaration are still a map from directive name to arguments. `ValueDeserializer` does not change. No directive in i2 takes an argument, so no literal outside the tests changes.

## Readers of what changes

- `crates/isograph_lsp/src/semantic_tokens.rs` loses the `Argument` token from one arm, and its test loses the assertion for `Argument`.

```rust
// from crates/isograph_lsp/src/semantic_tokens.rs
        IsographSemanticToken::ObjectKey | IsographSemanticToken::Argument => TYPE_PARAMETER,
```

```rust
// from crates/isograph_lsp/src/semantic_tokens.rs, after this change
        IsographSemanticToken::ObjectKey => TYPE_PARAMETER,
```

- `crates/isograph_lsp/src/completion.rs` and `crates/isograph_lsp/src/entity_or_selectable.rs` each lose the line `| IsographResolutionNode::ArgumentNameWrapper(_)`. Completion still returns `None` inside an argument list.
- Hover prints the name of the resolved node. A position on a colon inside an argument list no longer exists outside an object entry.
- The runtime, the printer of steps, `iso.ts`, `param_type.ts`, the transforms and the editor extensions do not change in this change. Every step still has `args: []`.
- `docs-website/docs/design-docs/mental-model.md` changes as follows. In the code block under "Arguments", `struct Argument` is removed with its two fields, and `Directive` holds `arguments: Vec<ArgumentValue>`. In the code block under "Selection", `arguments: Vec<Argument>,` becomes `arguments: Vec<ArgumentValue>,`. The sentence "A selection passes every argument that the selectable defines." of change 2 gains ", in the order of the definitions". Four paragraphs and the example change.

```text
// from docs-website/docs/design-docs/mental-model.md, as it reads after change 3
An argument is a `name: value` pair. The names are argument definitions of the selectable or directive being applied. A value is a variable or a literal. A variable names an argument of the enclosing selectable declaration.

`user(id: id)` passes `id` set to the variable `id`. `user(id: 4)` passes a different value to the same definition.

A directive takes the same `Argument` type. `@name(flag: true)` passes `flag` set to `true`. The iso parser records every directive list as written. Validation accepts `@disposable` or nothing on a `field` declaration, and nothing on an `entity`, an `entrypoint` or a selection.
```

```text
// from docs-website/docs/design-docs/mental-model.md, after this change
An argument is a value. The first argument of a selection is passed to the first argument definition of the selectable, the second to the second, and so on. A value is a variable or a literal. A variable names an argument definition of the enclosing selectable declaration.

`user(id)` passes the variable `id` to the first argument definition of `Query.user`. `user(4)` passes a different value to the same definition.

A directive takes arguments in the same way. `@name(true)` passes `true` to the first parameter of the directive. The iso parser records every directive list as written. Validation accepts `@disposable` or nothing on a `field` declaration, and nothing on an `entity`, an `entrypoint` or a selection.
```

```text
// from docs-website/docs/design-docs/mental-model.md, as it reads after change 3
`name` in `{ name }` is a selection of `User.name` with no arguments. `friends { name }` is a selection of `User.friends` with a nested selection set on `User`. `user(id: id)` is a selection of `Query.user` with one argument, `id` set to the variable `id`. `user(id: 4)` is a selection of the same selectable with a different argument value.
```

```text
// from docs-website/docs/design-docs/mental-model.md, after this change
`name` in `{ name }` is a selection of `User.name` with no arguments. `friends { name }` is a selection of `User.friends` with a nested selection set on `User`. `user(id)` is a selection of `Query.user` with one argument, the variable `id`. `user(4)` is a selection of the same selectable with a different argument value.
```

In the example, the line `  user(id: id) {` becomes `  user(id) {`, and in the paragraph that starts with "Selections inside `Query.HomePage`", "`user(id: id) { Avatar, friends { name } }`. `user(id: id)` is a selection of `Query.user` with argument `id` set to `id`, which names HomePage's argument `id`." becomes "`user(id) { Avatar, friends { name } }`. `user(id)` is a selection of `Query.user` whose argument is the variable `id`, which names HomePage's argument definition `id`."

## The demo

No literal of `demos/construction` passes an argument, and `DEMO` in `crates/isograph_compiler/src/test_profile.rs` has none. This change regenerates no file of `demos/construction/src/__isograph`. The demo first uses an argument in change 6.

## Tests

The counts are of tests that write `name(arg:` inside a string literal, by a search of each crate's test code, and they are approximate.

- `crates/isograph_parser` has about 16 outside `arguments.rs`, most of them in `parse_iso_literal.rs` and `format.rs`. The 40 tests of `arguments.rs` build their inputs as `name: value` pairs through the helper `parsed_pairs`. That helper becomes a helper over values, and each test keeps its values and drops its names. Tests of the name itself (`argument_names_resolve_through_the_selection`, and the tests of a missing name or a missing colon in an argument) are deleted, because that state no longer exists. The new tests assert that a list of values parses in order, that `f(a: 1)` is the error above on the colon, that `f()` is an empty list, and that `f(, 1)` keeps today's `CommaWithoutItem`.
- `crates/isograph_compiler` has 7. In `directive_set.rs` the inputs become `@disposable(v)`, `@disposable({ a: 1 })`, `@disposable([1])` and `@disposable(1)`, with the same expected errors. The test of `reader_selection_set` in `field_declaration.rs` that expects argument names expects values. Two new tests there assert that an object's entries are sorted by key and that two entries with one key are an `Err`.
- `crates/isograph_lsp` has 13, most in `file_diagnostics.rs`. `an_argument_a_field_does_not_declare_is_an_error_on_its_name` and `an_unknown_argument_is_not_reported_while_a_declared_variable_does_not_parse` become the tests of `TooManyFieldArguments`, on the extra arguments. `a_missing_argument_is_not_reported_while_a_passed_argument_does_not_parse` keeps its cases with positional inputs (`both(1, 2)`, `both(1)`, `both`, `both(1, y 2)`). The tests of value errors pass their values in position. The new tests assert that a variable inside an object that the declaration does not declare is `UndefinedVariable`, that a repeated key is `DuplicateObjectKey` on the second key, and that a field without definitions that is passed one argument has `TooManyFieldArguments`, which is the degenerate case.
- `crates/isograph_cli` has 2 in `state.rs`. `hover_on_argument_colons_and_commas_of_the_pet_literal` and `hover_range_on_argument_colons_and_commas_is_that_char` use `@foo(bar: 123, baz: $qux)`. They become tests of the commas of `@foo(123, qux)`.
- `crates/typescript_artifacts` has none. In `crates/isograph_compiler/src/execution_plan.rs`, the three tests whose literals pass `(id: 1)` pass `(1)` and still expect the planner's error.
- The checks of the demo run with this change, as with every change. They are `pnpm --filter construction-demo typecheck`, `pnpm --filter construction-demo build`, and `the_construction_demo_has_no_errors_and_generates_its_artifacts` in `crates/isograph_cli/src/compile.rs`.
