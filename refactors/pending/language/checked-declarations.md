# Every function asks only for the facts that it needs

This doc converts the compiler and the editor to the rules in "Errors" of [pico.md](../../../docs-website/docs/design-docs/pico.md). All five steps of [literal-positions.md](literal-positions.md) land before it, and [final-pass.md](final-pass.md) comes after it.

```text
field Root.take(size: Number extra)
field Root.p { take("x") }
```

- Before, the only error is the one at `extra`.
- After, there is also "A value of type `String` does not fit `Number`" at `"x"`.

The type of `size` is in the tree, but `field_argument_definitions` finds a parse error inside the parameter and gives the parameter no type. Many functions work like this. They search the list of parse errors near the thing that they read, or ask whether the whole declaration is valid. The first hides real mistakes. The opposite fault exists too: a function says that something is missing when the text that did not parse can hold it.

After this doc, a function reads the part that it needs. The part is in the tree, is absent, or is not known. The function gives no answer only when the part is not known. No function outside the parser receives parse errors, compares spans, or asks whether a whole declaration is valid.

## New types

A fact that is in the tree needs no new type. "This is absent" does, because text that did not parse can hold the thing. There are three places where something can be absent.

`SlotList` is a list in the tree that knows whether it can have more items.

```text
field Root.page(a: Array<Number, b: Boolean) { e(b) }
```

- Before: "Undeclared variable `b`". The `<` is not closed, so it contains `b: Boolean`.
- After: only the parse error. The list of parameters is not complete, so nobody can say that `b` is not in it.

`ParsedItems` is what the compiler made of such a list: the known items, and whether they are all of them.

```text
field Root.e(a: Number b: Boolean, c: String)
field Root.p { e("x", true, "c") }
```

- Before: only the parse error at `b`.
- After: also "A value of type `String` does not fit `Number`" at `"x"`. Nothing is said about `true` and `"c"`, because their parameters are not known.

`OptionalParts` says whether an optional part of a declaration or a selection is absent or not known.

```text
field Root.foo(a: Number)
field Root.p { foo x(1) }
```

- Before: "Missing argument `a`". The parser stopped at `x`, in front of the arguments.
- After: only the parse error.

## Which steps give the effect

- Step 7 removes most false errors. In 38,680 declarations with one broken token, a correct selection of the field has a false error 5,788 times before it and 2,651 times after it.
- Step 8 finds most of the hidden mistakes. In 18,879 projects with a broken token in one literal and mistakes in others, all of the mistakes are reported 15,355 times before it and 15,951 times after it.
- Steps 1 to 6 add the types and change single errors. Steps 9 to 11 delete the code that is then unused.

## The steps

Each step is one PR, builds alone and passes its tests alone:

1. A list records whether it is closed.
2. A name without a type or a value stays in the tree.
3. An optional part of a field can be unknown.
4. Parameters are read by position and variables by name.
5. The members of an entity can be unknown.
6. The parts of a selection, a value and a `loadable` can be unknown.
7. A type annotation records whether its arguments are known.
8. A selection is checked next to a mistake in the header of its field.
9. No reader asks whether a whole field or entity is valid.
10. The generators read facts that the final pass has checked.
11. Directives read their own list, and nothing receives parse errors.

## The types in full

```rust
// from crates/isograph_parser/src/chunk.rs
/// The slots of a bracketed list, in source order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotList<T> {
    pub(crate) slots: Vec<T>,
    end: ListEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListEnd {
    Closed,
    /// The list or its last bracket is not closed, a closing bracket without
    /// an opening one is directly inside it, or text that did not parse
    /// directly follows the parameters.
    Unclosed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The answer can be in text that did not parse.")]
pub struct IncompleteListError;
```

A reader asks `complete()` when it says that something is absent or counts the items, and `positioned_items` when it reads an item by its position. When text that did not parse can hold the answer, the answer is `Err(IncompleteListError)`. `ListEnd` has no span and is no resolve leaf. An angle list needs no end, because the parser gives `Some(Err(()))` for an unclosed `<`.

```rust
// from crates/iso_value_check/src/lib.rs
/// The parsed items of a list, and whether they are all of its items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParsedItems<T> {
    Complete(T),
    Incomplete(T),
}

/// The members of a record or an enum, or the variables of a declaration.
pub type MemberNames<K, V> = ParsedItems<BTreeMap<K, V>>;

/// The parameters of a field or of a `loadable`, by position.
pub type ArgumentDefinitions = ParsedItems<Vec<ArgumentDefinition>>;

/// The variables that the selections of a declaration can use.
pub type Variables = MemberNames<VariableName, Result<IsoType, ParameterTypeError>>;
```

`known()` gives the items, and `complete()` gives them only when they are all. `MemberNames::get(name)` is `Err` when the name is not among the items and the list is incomplete. One declaration gives both `ArgumentDefinitions` and `Variables`, because the parameters of a field are read by position and the variables of a declaration by name. In the second example above, `ArgumentDefinitions` holds `a`, and `Variables` holds `a` and `c`.

```rust
// from crates/isograph_parser/src/chunk_stream.rs
/// Whether an item was read to its end.
#[derive(Clone, Copy)]
pub(crate) enum OptionalParts {
    /// A part that is not there is absent.
    Read,
    /// Text is left over, or the last bracket is not closed. A part that is not
    /// there can be in that text.
    Unread,
}
```

An optional part is `None` when it is absent and `Some(Err(()))` when it is not known. Leftover text makes every absent part unknown, also a part that comes before the last one that parsed.

## 1. A list records whether it is closed

`ArgumentList`, `ObjectLiteral`, `ListLiteral`, `WrappedValue`, `VariableDeclarationList`, `WrappedType`, `RecordDeclaration`, `VariantList`, `SelectionSet` and `MatchArms` hold a `SlotList` in place of the `Vec`. `&SlotList<T>` implements `IntoIterator`, and `parse_resolve_field_type` in `resolve_position_macros` accepts `SlotList` next to `Vec`.

```rust
// from crates/isograph_parser/src/chunk.rs, before
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ChunkContentItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ChunkedGroup {
    #[resolve_field]
    pub opening: WithSpan<OpenBracket>,
    #[resolve_field]
    pub children: WithSpan<ChunkedLevel>,
    #[resolve_field]
    pub closing: Option<WithSpan<CloseBracket>>,
}
```

```rust
// from crates/isograph_parser/src/chunk.rs, after
    pub closing: Option<WithSpan<CloseBracket>>,
    pub(crate) end: ListEnd,
}

impl ListEnd {
    fn of(group: &Bracketed) -> Self {
        let mut items = group.children.item.0.iter();
        let matched = items.all(|item| match item.item.reference() {
            BracketItem::Raw(_) => true,
            BracketItem::Bracketed(inside) => inside.closing.is_some(),
            BracketItem::UnclosedAngle(_) | BracketItem::UnmatchedClose => false,
        });
        if matched && group.closing.is_some() {
            Self::Closed
        } else {
            Self::Unclosed
        }
    }
}
```

`chunk_group` fills the field with `ListEnd::of(group)`. `consume_group_if` and `require_group` pass the `ChunkedGroup` to `parse_inside`. `parse_each_chunk` and `parse_chunks_with_continuation` move from `ChunkedLevel` to `ChunkedGroup` and return a `SlotList` with the `end` of the group.

```rust
// from crates/isograph_parser/src/chunk.rs
impl<T> SlotList<T> {
    pub fn closed(&self) -> Result<(), IncompleteListError> {
        match self.end {
            ListEnd::Closed => ().wrap_ok(),
            ListEnd::Unclosed => IncompleteListError.wrap_err(),
        }
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.slots.iter()
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        self.slots.get(index)
    }
}

impl<T, E> SlotList<WithSpan<Result<Slot<T, E>, E>>> {
    /// `Ok` when the slots hold every item of the list.
    pub fn complete(&self) -> Result<(), IncompleteListError> {
        self.closed()?;
        complete_slots(self.slots.iter())
    }
}

/// `Ok` when no slot lost text.
pub fn complete_slots<'a, T: 'a, E: 'a>(
    slots: impl IntoIterator<Item = &'a WithSpan<Result<Slot<T, E>, E>>>,
) -> Result<(), IncompleteListError> {
    slots
        .into_iter()
        .try_for_each(|slot| match slot.item.as_ref() {
            Ok(slot) if slot.extra.is_none() => ().wrap_ok(),
            Ok(_) | Err(_) => IncompleteListError.wrap_err(),
        })
}
```

Each reader asks for as much as its answer needs:

- `check_arguments` asks `complete()` of the arguments for a missing argument and for too many. `check_arguments` and `check_value` lose the parameter `parse_errors`.
- `check_record` asks `complete()` for a missing key, and `check_wrapped` and `check_wrapper` for the number of payloads.
- `check_coverage` asks `complete()` for a missing arm. The type of the payload of `_` depends only on the arms before `_`, so it asks `complete_slots(slots.iter().take(last))`.
- `reader_selection_set` asks `closed()`, and `reader_body` asks `complete_slots` for the arms before `_`. The call of `bracket_errors_in` in `selectable_reader_selection_set` goes away.

```rust
// from crates/iso_value_check/src/lib.rs, before, in check_wrapped
    let slots = wrapped.0.as_slice();
    if slots.len() != 1
        && slots
            .iter()
            .all(|slot| slot.item.as_ref().is_ok_and(|item| item.extra.is_none()))
    {
        let location = slots.get(1).map_or(location, |second| second.location);
```

```rust
// from crates/iso_value_check/src/lib.rs, after, in check_wrapped
    let miscounted = slots.complete().ok().and_then(|()| match slots.len() {
        0 => location.wrap_some(),
        1 => None,
        _ => slots.get(1).map(|second| second.location),
    });
```

What changes for the author:

- `a([1 2], 3)` for `a(x: Array<Number>, y: Number, z: Number)`: "Missing argument `z`" appears. The argument list is complete, and only the array lost text. The same holds for `e(1,, "c")` with three parameters.
- `f([], 1], 2)` for `f(n: Array<Number>, m: Number)`: "Too many arguments" goes away. The list holds a `]` without a `[`, so it is not closed.
- `take(1, 2 extra)` and `b(1 1, 2)` for one parameter: "Too many arguments" goes away. The parse error stays.
- `match e { A => {} B => {} }`: "This match needs an arm for `B`" goes away.

Tests that change:

- `state::tests::code_actions::a_broken_argument_list_cannot_be_edited` is deleted, because the error that carried the edit is no longer reported.
- The LSP fixture `broken-arguments` gets one more diagnostic, the missing argument `count`.

## 2. A name without a type or a value stays in the tree

`VariableDeclaration::type_` and `RecordKeyDeclaration::type_` become `Result<WithSpan<TypeAnnotation>, ()>`, and `ObjectEntry::value` becomes `Result<WithSpan<NonConstantValue>, ()>`. The three fields get `#[resolve_field(ok)]`.

```rust
// from crates/isograph_parser/src/arguments.rs
/// A missing name is an `Err`. After the name, a mistake is reported here.
pub(crate) fn parse_name_colon<L, R>(
    cursor: &mut ItemCursor<'_>,
    parse_lhs: impl FnOnce(&mut ItemCursor<'_>) -> Result<L, WithSpan<AstError>>,
    parse_rhs: impl FnOnce(&mut ItemCursor<'_>) -> Result<R, WithSpan<AstError>>,
) -> Result<(L, Result<R, ()>), WithSpan<AstError>> {
    let lhs = parse_lhs(cursor)?;
    let rhs = cursor
        .require_token(NonBracketTokenKind::Colon, IsographSemanticToken::Colon)
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Colon)))
        .and_then(|_| parse_rhs(cursor))
        .map_err(|error| cursor.report_error(error));
    (lhs, rhs).wrap_ok()
}
```

The readers of `Err(())`:

- `parameter_type` returns `ParameterTypeError::Unparsed`.
- `resolve_body` and `member_type` return `None`.
- `declaration_errors`, `header_types`, `duplicate_argument_definition_errors` and `check_value` skip the type or the value, and still report the name.
- `value_at_step`, and hover on a key or a variable, return `None`.
- `canonical_parameters` prints `size: ?`.

What changes for the author:

- `R { a: }` for `struct R { a: Number, b: Number }`: the missing key `b` appears.
- `(size: Number, size:)`: the duplicate `size` appears.

Tests that change:

- `values::an_incomplete_record_checks_known_values_without_guessing_missing_or_unknown_keys`: the entry that does not parse becomes `5`, because `bad` is now a known key.
- `iso_syntax_tests::a_record_key_without_a_type_is_an_error`: the key is in the tree with `Err(())`.
- `file_diagnostics::each_later_argument_definition_with_one_name_is_an_error_on_that_definition` and `parse_iso_literal::each_malformed_variable_declaration_degrades_alone`: a definition without a type counts as a definition.

## 3. An optional part of a field can be unknown

In `SelectableDeclaration`, `variable_definitions`, `directive_set`, `description` and `selection_set` change from `Option<X>` to `Option<Result<X, ()>>` with `#[resolve_field(ok)]`. The `description` of an entity and of a variant changes too. `type_parameters` and `target_type` have this shape already.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in parse_selectable_declaration
    let parts = cursor.optional_parts();
    cursor.consume_line_breaks();

    let type_parameters = parts.part(type_parameters, ());
    let variable_definitions = parts.part(variable_definitions.map(Ok), ());
    let target_type = parts.part(target_type, ());
    let directive_set = parts.part(directive_set.map(Ok), ());
    let description = parts.part(description, ());
    let selection_set = parts.part(selection_set, ());
```

The parameters end in front of text that can continue them, as in `take(n: Number), m: Number)`. The list is then `Unclosed`:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, between the two parts above
    let variable_definitions = match (
        target_type.as_ref(),
        directive_set.as_ref(),
        description.as_ref(),
        selection_set.as_ref(),
        parts,
    ) {
        (None, None, None, None, OptionalParts::Unread) => variable_definitions
            .map(|list| list.map(|list| VariableDeclarationList(list.0.unclosed()))),
        _ => variable_definitions,
    };
```

```rust
// from crates/isograph_parser/src/chunk_stream.rs
impl OptionalParts {
    pub(crate) fn part<T, E>(
        self,
        part: Option<Result<T, E>>,
        not_known: E,
    ) -> Option<Result<T, E>> {
        match (part, self) {
            (Some(part), _) => part.wrap_some(),
            (None, Self::Read) => None,
            (None, Self::Unread) => not_known.wrap_err().wrap_some(),
        }
    }
}

    /// Reads nothing. Line breaks are not leftover text.
    pub(crate) fn optional_parts(&mut self) -> OptionalParts {
        let next = self.items.peek().map(|peek| peek.view().dereference());
        let is_text = |item: &WithSpan<ChunkContentItem>| {
            !matches!(
                item.item,
                ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::LineBreak))
            )
        };
        if next.into_iter().chain(self.items.after_next()).any(is_text) {
            return OptionalParts::Unread;
        }
        match self.previous {
            Previous::Item(item) if is_unclosed(item.item.reference()).is_some() => {
                OptionalParts::Unread
            }
            Previous::Item(_) | Previous::Start(_) => OptionalParts::Read,
        }
    }
```

`consume_description` returns `Option<Result<WithSpan<Description>, ()>>`, and `Some(Err(()))` for an invalid escape. `field_target` returns `Ok(None)` for `None` and `TargetTypeError::Unparsed` for `Some(Err(()))`, and no longer calls `lost_header_text`. Hover and completion show the parts that are `Ok`.

"The type parameter `T` is not used" is a statement about absence too:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
fn mentions(
    ty: &TypeAnnotation,
    parameter: TypeParameterName,
) -> Result<Option<()>, IncompleteListError> {
    if ty.name.item.0 == parameter.unchecked_conversion::<EntityName>() {
        return ().wrap_some().wrap_ok();
    }
    match ty.arguments.as_ref() {
        None => None.wrap_ok(),
        Some(Err(())) => IncompleteListError.wrap_err(),
        Some(Ok(arguments)) => found_in_any(
            items_that_parsed(arguments.item.0.reference())
                .map(|argument| mentions(argument.item.reference(), parameter))
                .chain(std::iter::once(
                    complete_slots(arguments.item.0.iter()).map(|()| None),
                )),
        ),
    }
}

/// One part that has the answer is enough. Without one, a part that is not
/// known makes the answer unknown.
fn found_in_any(
    parts: impl Iterator<Item = Result<Option<()>, IncompleteListError>>,
) -> Result<Option<()>, IncompleteListError> {
    parts.fold(None.wrap_ok(), |found, part| match (found, part) {
        (Ok(Some(())), _) | (_, Ok(Some(()))) => ().wrap_some().wrap_ok(),
        (Err(error), _) | (_, Err(error)) => error.wrap_err(),
        (Ok(None), Ok(None)) => None.wrap_ok(),
    })
}

/// Where the own type parameters of a field can be.
fn header_mentions(
    declaration: &SelectableDeclaration,
    parameter: TypeParameterName,
) -> Result<Option<()>, IncompleteListError> {
    let in_type = |type_: Result<&WithSpan<TypeAnnotation>, ()>| {
        type_
            .map_err(|()| IncompleteListError)
            .and_then(|type_| mentions(type_.item.reference(), parameter))
    };
    let list = declaration.variable_definitions.as_ref();
    let complete = list.map(|list| match list {
        Ok(list) => list.item.0.complete().map(|()| None),
        Err(()) => IncompleteListError.wrap_err(),
    });
    let target = declaration
        .target_type
        .as_ref()
        .map(|target| in_type(target.as_ref().map_err(Postfix::dereference)));
    found_in_any(
        list.into_iter()
            .flatten()
            .flat_map(|list| items_that_parsed(list.item.0.reference()))
            .map(|parameter| in_type(parameter.item.type_.as_ref().map_err(Postfix::dereference)))
            .chain(complete)
            .chain(target),
    )
}
```

`check_own_type_parameters` reports `UnusedTypeParameter` when `header_mentions(declaration, parameter.item.0) == None.wrap_ok()`. `check_parent_type_parameters` reports `ParentTypeParameterNotInParent` when `mentions` of the parent type gives the same.

The edit that removes a selection set asks the set that it deletes, and no longer searches for parse errors:

```rust
// from crates/isograph_compiler/src/validation/opaque_selection.rs, before, in removal
        let nested = selection.selection_set.as_ref()?.as_ref().ok()?;
        // Removing only the braces would leave the match keyword.
        if matches!(nested.item, SelectionBody::Match(_))
            || parse_error_in(nested.location, errors).is_some()
        {
            return None;
        }
        let (declaration, _) = unique_declaration(db, client, self.0)?;
```

```rust
// from crates/isograph_compiler/src/validation/opaque_selection.rs, after, in removal
        let nested = selection.selection_set.as_ref()?.as_ref().ok()?;
        // Removing only the braces would leave the match keyword.
        let SelectionBody::Fields(set) = nested.item.reference() else {
            return None;
        };
        set.0.complete().ok()?;
        let (declaration, _) = unique_declaration(db, client, self.0)?;
```

`TooManyFieldArguments::removal` keeps its parse errors until step 4. Before that step, `take(n: Array<Number, m: Number>)` counts as one parameter with a wrong type, and the edit would delete a correct argument of `take([1], 2)`.

What changes for the author: `field Root.a<T>(x T)`, `field Root.a<T> to 1 T` and `field <T> Page<1 T>.a` no longer say that `T` is not used.

Parser tests read the four fields through the `Result`. Ten of them, in `parse_iso_literal.rs`, assert `None` for a part next to leftover text and assert `Some(Err(()))` after this step: `a_comma_between_the_name_and_the_selection_set_does_not_attach`, `a_directive_after_the_description_is_leftover`, `a_directive_on_the_next_line_does_not_attach`, `a_non_to_identifier_is_not_consumed_as_to`, `a_to_after_a_directive_is_leftover`, `a_to_after_the_description_is_not_a_target`, `an_invalid_description_leaves_the_selection_set_available`, `to_on_the_next_line_does_not_attach`, `uppercase_to_is_not_the_keyword` and `variables_on_the_next_line_do_not_attach`.

## 4. Parameters are read by position and variables by name

This step adds `ParsedItems`, its aliases and `positioned_items`. `MemberNames` keeps its name and meaning. The tuple type `ParsedItems` in `isograph_parser/src/parsed_items.rs`, which only tests use, becomes `ParsedSlots`, so that one name has one meaning.

```rust
// from crates/isograph_parser/src/chunk.rs
/// The items whose position in the list is known. Text that did not parse can
/// hold an item, so an item in front of such text is the last one.
pub fn positioned_items<'a, T: 'a, E: 'a>(
    slots: impl IntoIterator<Item = &'a WithSpan<Result<Slot<T, E>, E>>>,
) -> impl Iterator<Item = &'a WithSpan<T>> {
    let mut lost = None;
    slots.into_iter().map_while(move |slot| {
        if lost.is_some() {
            return None;
        }
        let slot = slot.item.as_ref().ok()?;
        lost = slot.extra.as_ref();
        slot.item.reference().wrap_some()
    })
}
```

```rust
// from crates/iso_value_check/src/lib.rs
impl<T> ParsedItems<T> {
    pub fn known(&self) -> &T {
        match self {
            Self::Complete(items) | Self::Incomplete(items) => items,
        }
    }

    pub fn complete(&self) -> Result<&T, IncompleteListError> {
        match self {
            Self::Complete(items) => items.wrap_ok(),
            Self::Incomplete(_) => IncompleteListError.wrap_err(),
        }
    }

    pub fn map<U>(&self, map: impl FnOnce(&T) -> U) -> ParsedItems<U> {
        match self {
            Self::Complete(items) => ParsedItems::Complete(map(items)),
            Self::Incomplete(items) => ParsedItems::Incomplete(map(items)),
        }
    }
}

impl<K: Ord, V> ParsedItems<BTreeMap<K, V>> {
    /// The first item of each name.
    pub fn of<'a, T: 'a, E: 'a>(
        list: &'a SlotList<WithSpan<Result<Slot<T, E>, E>>>,
        member: impl Fn(&'a T) -> (K, V),
    ) -> Self {
        let mut members = BTreeMap::new();
        items_that_parsed(list).for_each(|item| {
            let (name, value) = member(item.item.reference());
            members.entry(name).or_insert(value);
        });
        match list.complete() {
            Ok(()) => Self::Complete(members),
            Err(IncompleteListError) => Self::Incomplete(members),
        }
    }

    pub fn get(&self, name: &K) -> Result<Option<&V>, IncompleteListError> {
        match self {
            Self::Complete(members) => members.get(name).wrap_ok(),
            Self::Incomplete(members) => members.get(name).map(Some).ok_or(IncompleteListError),
        }
    }
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
/// Returns the first argument definition of each name of
/// `field entity.selectable`, in the order of the declaration. `Err` when the
/// field is not defined or when a definition did not parse.
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<ArgumentDefinition>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let definitions = argument_list(literal.reference())?;
    let parameters = field_parameters(literal.item);
    first_arguments(field, definitions)
        .map(|definition| {
            let definition = definition?;
            ArgumentDefinition {
                name: definition.item.item.name.item.0,
                type_: parameter_type(
                    db,
                    client,
                    parameters.as_slice(),
                    definition,
                    literal.parsed.errors.as_slice(),
                ),
            }
            .wrap_ok()
        })
        .collect()
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// Returns the parameters of `field entity.selectable`. `Err` when the field
/// is not defined.
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<ArgumentDefinitions> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    argument_definitions(
        db,
        client,
        field_parameters(literal.item).as_slice(),
        literal.item.variable_definitions.as_ref(),
    )
    .wrap_ok()
}

type VariableList = Result<WithSpan<VariableDeclarationList>, ()>;

/// The definitions whose position is known. A type that did not parse can hold
/// another definition, so the list ends in front of it.
pub(crate) fn argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    list: Option<&VariableList>,
) -> ArgumentDefinitions {
    let list = match list {
        None => return ArgumentDefinitions::Complete(Vec::new()),
        Some(Err(())) => return ArgumentDefinitions::Incomplete(Vec::new()),
        Some(Ok(list)) => list.item.0.reference(),
    };
    let definitions = positioned_items(list)
        .map(|definition| ArgumentDefinition {
            name: definition.item.name.item.0,
            type_: parameter_type(db, client, type_parameters, definition.item.type_.as_ref()),
        })
        .take_while(|definition| definition.type_ != ParameterTypeError::Unparsed.wrap_err())
        .collect::<Vec<_>>();
    match list.complete() {
        Ok(()) if definitions.len() == list.len() => ArgumentDefinitions::Complete(definitions),
        Ok(()) | Err(IncompleteListError) => ArgumentDefinitions::Incomplete(definitions),
    }
}

pub(crate) fn variables<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    list: Option<&VariableList>,
) -> Variables {
    match list {
        None => Variables::Complete(BTreeMap::new()),
        Some(Err(())) => Variables::Incomplete(BTreeMap::new()),
        Some(Ok(list)) => Variables::of(list.item.0.reference(), |definition| {
            (
                definition.name.item.0,
                parameter_type(db, client, type_parameters, definition.type_.as_ref()),
            )
        }),
    }
}
```

The list of definitions ends in front of a parameter whose type did not parse. In `take(p0: , Number)`, `Number` counts as a second parameter since step 2, and `take(1)` would get "Missing argument `Number`". Variables are read by name, so this does not affect them.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
fn parameter_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: Result<&WithSpan<TypeAnnotation>, &()>,
) -> Result<IsoType, ParameterTypeError> {
    let annotation = annotation.map_err(|()| ParameterTypeError::Unparsed)?;
    record_type(db, client, type_parameters, annotation).map_err(|error| match error {
        TypeResolutionError::Unparsed => ParameterTypeError::Unparsed,
        TypeResolutionError::Invalid => ParameterTypeError::Invalid,
    })
}
```

`field_argument_names` and `parameters_type_artifact` read `complete()` of the definitions. `ResolvedSelection::parameters` becomes `ArgumentDefinitions`.

`Scope::variables` changes from `Option<&'a [ArgumentDefinition]>` to `&'a Variables`. The final pass and `selectable_reader_selection_set` build it from the declaration that they already have, so a field that overlaps an earlier one has its variables too:

```rust
// from crates/isograph_compiler/src/validation.rs, before, in selectable_declaration_errors
        let scope = if candidate.is_some_and(|field| field.overlaps.is_empty()) {
            field_scope(db, client, key, parameters.as_slice(), parse_errors)
        } else {
            Scope {
                field: key,
                variables: None,
                type_parameters: parameters.as_slice(),
                parse_errors,
            }
        };
// after
        let variables = variables(
            db,
            client,
            parameters.as_slice(),
            declaration.variable_definitions.as_ref(),
        );
        let scope = Scope {
            field: key,
            variables: variables.reference(),
            type_parameters: parameters.as_slice(),
            parse_errors,
        };
```

`iso_value_check::check_arguments` takes `variables: &Variables` and `declared: &ArgumentDefinitions`. After `list`, its body is:

```rust
// from crates/iso_value_check/src/lib.rs, after, in check_arguments
    let passed = list.map_or(0.wrap_ok(), |list| list.complete().map(|()| list.len()));
    let count = declared.complete().map(Vec::len);
    if let Ok(passed) = passed {
        declared.known().iter().skip(passed).for_each(|definition| {
            emit(
                report,
                ValueError::MissingFieldArgument(definition.name)
                    .with_span(selection.name.location),
            );
        });
        if let Ok(count) = count {
            list.into_iter().flatten().skip(count).for_each(|argument| {
                emit(
                    report,
                    ValueError::TooManyFieldArguments((count, passed)).with_span(argument.location),
                );
            });
        }
    }
    let positioned = list.into_iter().flat_map(positioned_items).count();
    let values = list
        .into_iter()
        .flat_map(items_that_parsed)
        .enumerate()
        .fold(Vec::new().wrap_some(), |values, (index, argument)| {
            let expected = if index < positioned {
                declared.known().get(index)
            } else {
                None
            };
            let value = check_value(
                variables,
                argument.item.0.reference(),
                expected.and_then(|definition| definition.type_.as_ref().ok()),
                resolve,
                emit,
                report,
            );
            let mut values = values?;
            values.push(value?);
            values.wrap_some()
        })?;
    (count.ok()? == passed.ok()?).to_option().map(|()| values)
```

A variable in `check_value` reads `variables.get(name)`. `Ok(None)` reports that the variable is not declared, and `Err` reports nothing.

"Too many arguments" is now reported only when both lists are complete, so the edit that comes with it needs no parse errors. `selection_diagnostic` loses the parameter `parse_errors`:

```rust
// from crates/isograph_compiler/src/validation/extra_arguments.rs, before, in removal
        let list = selection.arguments.as_ref()?;
        if parse_error_in(list.location, errors).is_some() {
            return None;
        }
        let (declaration, source) = unique_declaration(db, client, self.field)?;
        if let Some(parameters) = source.item.variable_definitions.as_ref()
            && parse_error_in(parameters.location, source.parsed.errors.as_slice()).is_some()
        {
            return None;
        }
        let arguments = list.item.0.as_slice();
```

```rust
// from crates/isograph_compiler/src/validation/extra_arguments.rs, after, in removal
        let list = selection.arguments.as_ref()?;
        let (declaration, _) = unique_declaration(db, client, self.field)?;
        let arguments = list.item.0.reference();
```

This step deletes `field_scope`, `argument_list`, `first_arguments` and `argument_list_problem`.

What changes for the author:

- The example at the top reports `"x"`, and the first two examples under "New types" have their new result.
- `field Root.a(s: String, 5) { b(s) }` with `b(n: Number)`: `s` is not a `Number`, next to the `5`.
- `field Root.a(x: Number, x: Number, y: String)` with `a(1, 2, 3)`: `3` is not a `String`, next to the duplicate `x`.
- `e(a: Number,, b: String)` with `e(1, true, "c")`: "Too many arguments", and `true` is not a `String`.
- `e(true: Number)` with `e`: "Missing argument `true`", next to the error for the name `true`.
- The second of two declarations of `Root.a`: its own undeclared variables are reported.
- `take(n: Array<Number, m: Number>)` with `take([1], 2)`: "Too many arguments" goes away.

Tests that change:

- `execution_plan::an_argument_definition_that_did_not_parse_is_an_error_of_a_selection_of_the_field` expects "passes arguments that have an error" for the page.
- `field_declaration::the_first_argument_definition_of_a_name_is_used` becomes `each_argument_definition_keeps_its_position`.
- `fields::a_duplicate_argument_reports_its_own_type_error_without_changing_the_first_definition` selects `use(1, 2)`.
- `declarations::a_selection_is_not_checked_against_a_header_with_a_mistake`: the case with `,,` selects `e(1, "c")`, and the case `e(true: Number)` selects `e(1)`.
- `declarations::a_mistake_in_a_header_does_not_hide_an_independent_mistake_in_a_selection`: `e<T>(a: T, a: T) to T` with `e<String>(1, 2) { x }` gives `["a", "1", "2", "x"]`.

## 5. The members of an entity can be unknown

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingBody {
    /// Text after an `entity` did not parse.
    Entity,
    Struct,
    Enum,
}
```

```rust
// from crates/iso_value_check/src/lib.rs
/// Whether a variant that is not a unit variant has a payload: `Err` when the
/// text after its name did not parse.
pub type VariantPayload = Result<(), ()>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConstructorShape {
    Opaque,
    Wrapper(Option<IsoType>),
    Record(MemberNames<ValueKeyName, ()>),
    Enum(MemberNames<VariantName, Option<VariantPayload>>),
}
```

`EntityDeclaration::directive_set` becomes `Option<Result<WithSpan<IsographFieldDirectiveList>, ()>>`, and `VariantDeclaration::payload` becomes `Option<Result<WithSpan<WrappedType>, ()>>`. The parsers of the declarations pass their optional parts to `OptionalParts::part`:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
fn parse_entity(cursor: &mut ItemCursor<'_>) -> Result<EntityDeclaration, WithSpan<AstError>> {
    let (name, type_parameters) = parse_entity_name_and_parameters(cursor)?;
    let (directive_set, description) = consume_directives_and_description(cursor);
    let parts = cursor.optional_parts();
    let type_parameters = parts.part(type_parameters, ());
    let directive_set = parts.part(directive_set.map(Ok), ());
    let description = parts.part(description, ());
    let body = parts.part(None, MissingBody::Entity);
    EntityDeclaration {
        name,
        type_parameters,
        directive_set,
        description,
        body,
    }
    .wrap_ok()
}
```

`parse_struct` and `parse_enum` have a body that is present or an error, so their body is `body.wrap_some()`.

`constructor_shape` builds both lists with `MemberNames::of`. The value of a variant is `variant.payload` without its type. `resolve_body` asks `complete()` of the body and of each payload. `resolve_variant` reports an unknown variant when `variants.get(..)` is `Ok(None)`, and `check_variant` reports nothing for `Some(Err(()))`. `keyword_of` gives `EntityKeyword::Entity` for `MissingBody::Entity`. `literal_errors` in `isograph_extract_typescript` asks for the export of an entity when the body is `None | Some(Err(MissingBody::Entity))`.

```rust
// from crates/isograph_compiler/src/declaration.rs, after
/// `None` when the payload does not hold exactly one type.
pub(crate) fn resolve_wrapper<T>(
    wrapped: &WrappedType,
    resolve: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<T>,
) -> Option<T> {
    if wrapped.0.len() > 1 {
        return None;
    }
    let slot = wrapped.0.get(0)?.item.as_ref().ok()?;
    resolve(slot.item.item.0.reference())
}
```

This step deletes `member_names`, `lost_type_parameters` and the search for parse errors in `resolved_declaration`.

What changes for the author:

- `struct Size(Number extra)` with `a(Size("x"))`: `"x"` is not a `Number`.
- `enum End { Died of(Number) }` with `as Died { n }`: "`Died` has no payload" goes away.
- `entity Mode { On, Off }` with `Mode.On`: "`Mode` is an opaque entity" goes away.

One test changes. `declarations::a_use_of_a_type_is_not_checked_against_a_header_with_a_mistake` loses the case `struct Box(Number`, because the type parameters of `Box` are now known to be none.

## 6. The parts of a selection, a value and a `loadable` can be unknown

`Selection::arguments`, `Selection::directive_set`, `VariantValue::payload` and `LoadableDeclaration::directive_set` change from `Option<X>` to `Option<Result<X, ()>>` with `#[resolve_field(ok)]`. `parse_selection_item` and `parse_constructed_value` pass them, and `selection_set`, to `OptionalParts::part`. The two `removal` functions return `None` for `Some(Err(()))`. `parse_loadable` does the same:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before, in parse_loadable
    let type_arguments = consume_type_argument_list(cursor);
    let directive_set = consume_directives(cursor);
    cursor.consume_line_breaks();
    LoadableDeclaration {
        parent_type,
        name: name.map(SelectableNameWrapper),
        type_arguments,
        directive_set,
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in parse_loadable
    let type_arguments = consume_type_argument_list(cursor);
    let directive_set = consume_directives(cursor).map(Ok);
    let parts = cursor.optional_parts();
    cursor.consume_line_breaks();
    LoadableDeclaration {
        parent_type,
        name: name.map(SelectableNameWrapper),
        type_arguments: parts.part(type_arguments, ()),
        directive_set: parts.part(directive_set, ()),
```

```rust
// from crates/iso_value_check/src/lib.rs, after, in check_arguments
    let list = selection
        .arguments
        .as_ref()
        .map(Result::as_ref)
        .transpose()
        .ok()?
        .map(|list| list.item.0.reference());
```

```rust
// from crates/iso_value_check/src/lib.rs, after, in check_variant
        (None, None) | (Some(Ok(())), Some(Ok(_))) => member.item.0.wrap_some(),
        (Some(Err(())), _) | (_, Some(Err(()))) => None,
```

`reader_selection` asks for the nested selection set before it asks for the target, and returns `Err` for `Some(Err(()))`.

What changes for the author:

- `foo x(1)`: the last example under "New types" has its new result.
- `Size.Between x(1)`: "`Size.Between` takes one value" goes away.
- ``loadable Root.a x<Number>``: "Wrong number of type arguments" goes away.
- From this step to step 2 of [final-pass.md](final-pass.md), a cycle is not reported when another selection of the same set is `b extra`.

`field_declaration::an_argument_that_did_not_parse_fails_the_selection_set_and_leftover_keeps_the_selection` becomes `a_selection_that_did_not_parse_completely_fails_the_selection_set`. `user(: 1)` and `user(1) extra` both give "passes arguments that have an error". Eight parser tests read the directives or the arguments through the `Result`.

## 7. A type annotation records whether its arguments are known

```rust
// from crates/isograph_parser/src/types.rs
/// A type at the end of an item. Text after its name can hold the arguments.
pub(crate) fn parse_last_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TypeAnnotation>, WithSpan<AstError>> {
    cursor.spanning(last_type_annotation)
}

fn last_type_annotation(cursor: &mut ItemCursor<'_>) -> Result<TypeAnnotation, WithSpan<AstError>> {
    let TypeAnnotation { name, arguments } = type_annotation(cursor)?;
    let arguments = cursor.optional_parts().part(arguments, ());
    TypeAnnotation { name, arguments }.wrap_ok()
}
```

`parse_last_type_annotation` parses the types of parameters and of record keys, the item of a payload and a type argument. The target of a field marks its arguments with the `parts` of the declaration:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in parse_selectable_declaration
    let target_type = target_type.map(|target| {
        target.map(|annotation| {
            annotation.map(|TypeAnnotation { name, arguments }| TypeAnnotation {
                name,
                arguments: parts.part(arguments, ()),
            })
        })
    });
    let target_type = parts.part(target_type, ());
```

The readers of type arguments and of type parameters:

```rust
// from crates/isograph_compiler/src/declaration.rs
pub(crate) type TypeArguments = Result<WithSpan<Box<TypeArgumentList>>, ()>;

/// The types of the arguments whose position is known. `resolve` is called for
/// every argument that parsed.
pub(crate) fn type_argument_types(
    arguments: Option<&TypeArguments>,
    resolve: impl FnMut(&WithSpan<TypeAnnotation>) -> Result<IsoType, TypeResolutionError>,
) -> ParsedItems<Vec<Result<IsoType, TypeResolutionError>>> {
    let slots = match arguments {
        None => return ParsedItems::Complete(Vec::new()),
        Some(Err(())) => return ParsedItems::Incomplete(Vec::new()),
        Some(Ok(list)) => list.item.0.reference(),
    };
    let mut types = items_that_parsed(slots).map(resolve).collect::<Vec<_>>();
    types.truncate(positioned_items(slots).count());
    match complete_slots(slots.iter()) {
        Ok(()) => ParsedItems::Complete(types),
        Err(IncompleteListError) => ParsedItems::Incomplete(types),
    }
}

/// `Err` when an argument has an error, or when it is not known which types are
/// the arguments. An incomplete list that has `declared` types is known, because
/// one more would be too many.
pub(crate) fn known_type_arguments(
    types: ParsedItems<Vec<Result<IsoType, TypeResolutionError>>>,
    declared: usize,
) -> Result<Vec<IsoType>, TypeResolutionError> {
    match types {
        ParsedItems::Incomplete(types) if types.len() != declared => {
            TypeResolutionError::Unparsed.wrap_err()
        }
        ParsedItems::Complete(types) | ParsedItems::Incomplete(types) => {
            types.into_iter().collect()
        }
    }
}

fn resolve_entity_type_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<EntityType, TypeResolutionError> {
    let name = annotation.item.name;
    let head = named_type_head(db, client, name.item.0).dereference();
    if let Err(problem) = head
        && let Some(error) = problem.validation_error()
    {
        report(error.with_span(name.location));
    }
    let arguments = type_argument_types(annotation.item.arguments.as_ref(), |argument| {
        resolve_type_with(db, client, type_parameters, argument, report)
    });
    let head = head.map_err(|_| TypeResolutionError::Invalid)?;
    head.apply(known_type_arguments(arguments, head.arity())?)
        .map_err(|error| {
            report(ValidationError::TypeArgumentCount(error).with_span(annotation.location));
            TypeResolutionError::Invalid
        })
}
```

A wrong number of type arguments is reported only for a complete list. An incomplete list that has the declared number of types is used, so `Array<Number extra>` is `Array<Number>`, just as `size: Number extra` is a `Number`.

```rust
// from crates/isograph_compiler/src/declaration.rs
/// `Err` when a type parameter can be missing, or when two have one name.
pub(crate) fn entity_type_parameters(
    declaration: &EntityDeclaration,
) -> Result<IndexSet<TypeParameterName>, NameProblem> {
    type_parameter_names(declaration.type_parameters.as_ref())
        .ok_or(NameProblem::InvalidDeclaration(declaration.name.item.0))
}
```

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs
/// `None` when a type parameter can be missing, or when two have one name.
pub(crate) fn type_parameter_names(
    list: Option<&Result<WithSpan<impl Borrow<TypeParameterList>>, ()>>,
) -> Option<IndexSet<TypeParameterName>> {
    let Some(list) = list else {
        return IndexSet::new().wrap_some();
    };
    let list = list.as_ref().ok()?.item.borrow().0.reference();
    complete_slots(list.iter()).ok()?;
    let names = items_that_parsed(list)
        .map(|parameter| parameter.item.0)
        .collect::<IndexSet<_>>();
    (names.len() == list.len()).to_option().map(|()| names)
}
```

`EntityHead::arity(self) -> usize` is new in `iso_types`. `resolve_type_with` treats `T extra` as the type parameter `T`. `named_type_head`, `member_type`, `constructor_shape` and `resolved_declaration` read `entity_type_parameters`. `field_type_parameters` reads `type_parameter_names` of both lists and returns "A type parameter list of `{key}` has an error." when one is `None`.

This step deletes `resolved_type_parameters`, `resolve_type_arguments`, `parameters_parsed`, `check_parsed_annotations`, `annotation_is_unparsed`, `resolve_field_type` and `Scope::parse_errors`. These functions lose the parameter with the parse errors: `target_type`, `target_detail_of_declaration`, `variant_signature_of_declaration`, `variant_candidate`, `written_arguments`, `field_header_check`, `loadable_resolution`, `declaration_errors` and `resolve_selection`.

What changes for the author:

- `field Root.q to Page<Number extra>` has the target `Page<Number>`, and selections in it are checked.
- `field Root.a(x: Option Number)`, with a missing `<`: "Wrong number of type arguments" goes away.
- `a(["s"])` for `a(x: Array<Number extra>)`: `"s"` is not a `Number`.
- Hover on a key, a payload, a target or a parameter with a broken type shows `Array<?>`, where it shows nothing today.

`iso_syntax_tests::type_arguments_without_a_separator_are_an_error` expects `Some(Err(()))` for the arguments of `Number`.

## 8. A selection is checked next to a mistake in the header of its field

```rust
// from crates/iso_types/src/iso_type.rs
    /// `None` when `substitution` has no type for a type parameter.
    pub fn substitute_all(
        &self,
        substitution: &BTreeMap<TypeParameterName, IsoType>,
    ) -> Option<Self> {
        match self {
            Self::Parameter(name) => substitution.get(name).cloned(),
            Self::Entity(entity) => Self::Entity(EntityType {
                name: entity.name,
                arguments: entity
                    .arguments
                    .iter()
                    .map(|argument| argument.substitute_all(substitution))
                    .collect::<Option<Vec<_>>>()?,
            })
            .wrap_some(),
        }
    }
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, before
struct Instantiation {
    field: SelectableKey,
    type_arguments: Vec<IsoType>,
    bindings: BTreeMap<TypeParameterName, IsoType>,
}

fn instantiate<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    mut bindings: BTreeMap<TypeParameterName, IsoType>,
    own: Vec<IsoType>,
    report: &mut impl FnMut(SelectionTypeArgumentCountError),
) -> Option<Instantiation> {
    let types = field_type_parameters(db, client, field).as_ref().ok()?;
    if types.own.len() != own.len() {
        if field_header_problem(db, client, field).is_none() {
            report(SelectionTypeArgumentCountError {
                field: field.selectable,
                declared: types.own.len(),
                passed: own.len(),
            });
        }
        return None;
    }
    if types.parent.len() != bindings.len() {
        return None;
    }
    let mut type_arguments = types
        .parent
        .iter()
        .map(|name| bindings.get(name).cloned())
        .collect::<Option<Vec<_>>>()?;
    types
        .own
        .iter()
        .copied()
        .zip(own.iter())
        .try_for_each(|(name, ty)| {
            prelude::vacant_entry_if_unique(&mut bindings, name)
                .ok()?
                .insert(ty.clone());
            ().wrap_some()
        })?;
    type_arguments.extend(own);
    Instantiation {
        field,
        type_arguments,
        bindings,
    }
    .wrap_some()
}
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, after
struct Instantiation {
    /// `None` when one of them is not known.
    type_arguments: Option<Vec<IsoType>>,
    /// The type parameters that stand for a known type.
    bindings: BTreeMap<TypeParameterName, IsoType>,
}

/// `bindings` has the type parameters of the parent.
fn instantiate<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    mut bindings: BTreeMap<TypeParameterName, IsoType>,
    own: ParsedItems<Vec<Result<IsoType, TypeResolutionError>>>,
    report: &mut impl FnMut(SelectionTypeArgumentCountError),
) -> Instantiation {
    // The parent's name of a type is not known when the field can have a type
    // parameter with that name.
    let Ok(types) = field_type_parameters(db, client, field) else {
        return Instantiation {
            type_arguments: None,
            bindings: BTreeMap::new(),
        };
    };
    let declared = types.own.len();
    let own = match own.complete() {
        Ok(own) if own.len() != declared => {
            report(SelectionTypeArgumentCountError {
                field: field.selectable,
                declared,
                passed: own.len(),
            });
            [].as_slice()
        }
        Ok(_) | Err(IncompleteListError) => own.known().as_slice(),
    };
    types.own.iter().enumerate().for_each(|(index, name)| {
        if types.parent.contains(name) {
            bindings.remove(name);
        } else if let Some(Ok(ty)) = own.get(index) {
            bindings.insert(name.dereference(), ty.clone());
        }
    });
    Instantiation {
        type_arguments: types
            .parent
            .iter()
            .chain(types.own.iter())
            .map(|name| bindings.get(name).cloned())
            .collect(),
        bindings,
    }
}
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, after
pub(crate) struct ResolvedSelection {
    pub field: SelectableKey,
    /// `None` when one of them is not known.
    pub type_arguments: Option<Vec<IsoType>>,
    pub parameters: ArgumentDefinitions,
    pub record: DiagnosticResult<Option<IsoType>>,
}
```

`resolve_selection` applies `substitute_all` to the type of each parameter and to the target. `None` becomes `ParameterTypeError::Invalid` or `TargetTypeError::Invalid`. `loadable_resolution` and `selection_details` return `None` when `type_arguments` is `None`. `parse_selection_item` passes `type_arguments` to `OptionalParts::part`.

`reader_selection` rejects a selection that it resolved when anything was reported. It asks for the type arguments instead, which is the fact that it needs:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before, in reader_selection
    .filter(|_| problem.is_none())
    .ok_or_else(|| unresolved_selection(scope.field, problem))?;
    let type_arguments = resolved.type_arguments?;
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after, in reader_selection
    .ok_or_else(|| unresolved_selection(scope.field, problem))?;
    let type_arguments = resolved
        .type_arguments
        .ok_or_else(|| unresolved_selection(scope.field, None))?;
```

This step deletes `field_header_problem`, `type_parameter_problem`, `lost_header_text`, `field_header_diagnostic`, `without_parameters`, `ParameterList`, `unparsed_rest`, `unmatched_bracket_before` and the branch for a header with a mistake in `resolve_selection`.

What changes for the author, next to the mistake in the header:

- `e<T>(a: Number)` with `e("s")`: the wrong number of type arguments, and `"s"` is not a `Number`.
- `e<Number>(a: Number)` with `e<String>(1)`: `1` is not a `String`, because the type parameter has the name `Number`.
- `field Root.a(s: String) { b(s)`, which is not closed, with `a(1)`: `1` is not a `String`.

Tests that change:

- `declarations::a_selection_is_not_checked_against_a_header_with_a_mistake`: the selections become correct for the header as it is, for example `e<String>(1)` for `e<T>(a: Number)`.
- `declarations::a_mistake_in_a_header_does_not_hide_an_independent_mistake_in_a_selection`: `e<T>(a: Number) to String` with `e(x) { x }` gives `["T", "e", "x", "x"]`.

## 9. No reader asks whether a whole field or entity is valid

`selectable_reader_selection_set` needs the parent type, the variables and the selections. It returns `Err` only for a selection that it cannot resolve, and loses its call of `field_validity`:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before, in selectable_reader_selection_set; after, these lines are gone
    if field_validity(db, client, field).dereference() == FieldValidity::Invalid {
        return Diagnostic::new(
            format!("The declaration of field `{field}` has an error."),
            None,
        )
        .wrap_err();
    }
```

This step deletes `FieldValidity`, `field_validity`, `type_validity` and `entity_validity`, and `local_shape` becomes `pub(crate)`.

What changes for the author, when a `loadable` reaches the field:

- `field Root.a<T> { a<String> }`: the error that `Root.a` selects itself appears next to the unused `T`.
- `field Root.A(size: Number, other: Missing) { A(size, 1) }`: the same error appears next to `Missing`.

Tests that change:

- `a_malformed_payload_defines_an_invalid_entity_without_a_count_error` and `a_malformed_variant_or_payload_invalidates_the_enum` ask `local_shape`. The second becomes `an_enum_with_a_malformed_variant_or_payload_has_no_shape`.
- `recursive_wrappers_are_valid` becomes `recursive_wrappers_have_no_error`, and `a_recursive_variant_may_name_its_own_enum` loses the line about validity.
- These are deleted, because they test only `entity_validity`: `an_error_invalidates_only_the_wrappers_that_reach_it`, `a_failed_record_slot_invalidates_its_dependents`, `a_record_depends_on_the_declarations_of_its_member_types` and `an_enum_depends_on_the_declarations_of_its_payload_types`.

## 10. The generators read facts that the final pass has checked

```rust
// from crates/isograph_compiler/src/schema.rs, before
pub fn loadable_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DeclarationKeys<LoadableKey>

pub fn loadable_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<LoadableText, DiagnosticResult<LoadableKey>>

pub fn declared_field_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DeclarationKeys<SelectableKey>
```

```rust
// from crates/isograph_compiler/src/schema.rs, after
/// The loadables whose field and type arguments are known.
#[memo]
pub fn loadable_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<LoadableKey> {
    loadable_literals(db, client).values().cloned().collect()
}

/// The loadable that each text of a top-level `loadable` literal selects. A
/// text whose field or type arguments are not known has no entry.
#[memo]
pub fn loadable_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<LoadableText, LoadableKey> {
    literals_declaring(db, client, DeclaredName::Loadable)
        .iter()
        .filter_map(|literal| {
            let source = literal_item(db, literal.dereference())?;
            match source.item {
                IsoLiteralItem::Loadable(declaration) => {
                    let key = loadable_resolution(db, client, declaration, &mut |_| {})?;
                    let text = loadable_text(source.literal.iso_literal_text.as_str());
                    (text, key).wrap_some()
                }
                IsoLiteralItem::Selectable(_) | IsoLiteralItem::Entity(_) => None,
            }
        })
        .collect()
}

/// The fields whose parent is known. The first of several declarations that
/// match the same record has the key.
#[memo]
pub fn declared_field_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<SelectableKey> {
    field_names(db, client)
        .iter()
        .flat_map(|name| fields_named(db, client, name.dereference()))
        .filter_map(|parent| parent.as_ref().ok())
        .filter(|field| field.overlaps.is_empty())
        .map(|field| field.key)
        .collect()
}
```

A `loadable` has a key when `loadable_resolution` returns `Some`, also when it reports an error. `iso_module`, which writes `iso.ts`, passes each key of `loadable_literals` to `loadable_file` and loses its `clone_err()?`. `types.rs` in `typescript_artifacts` reads `local_shape`, which becomes `pub`, and `imports.rs` no longer asks whether an entity is valid. The callers of `loadable_keys` and `declared_field_keys` lose `.checked()?` and `.keys`.

This step deletes `entity_host_validity`, `entity_host_shape`, `literal_host_validity`, `validity_of_reachable`, `push_dependencies`, `push_type_dependencies` and `DeclarationKeys`. No error changes. In 2,722 random projects without errors, generation never failed.

The tests of `loadable_keys` and `declared_field_keys` lose `.checked()`, and `the_text_of_a_loadable_has_lf_line_ends` expects the key without `Ok`. In `typescript_artifacts/tests/generate_artifacts.rs`, `a_field_whose_parent_has_no_entity_literal_is_an_error` is deleted, because `project_errors` reports the mistake and generation leaves the field out. `an_entity_literal_that_is_not_exported_is_an_error` expects "The `entity User` literal is not assigned to an exported const."

## 11. Directives read their own list, and nothing receives parse errors

```rust
// from crates/isograph_compiler/src/directive_set.rs, after
fn from_directives<'de, T: Deserialize<'de>>(
    directives: impl Iterator<Item = &'de Result<WithSpan<IsographFieldDirective>, ()>>,
) -> Result<T, DirectiveSetError> {
    let directives = directives
        .map(|directive| {
            let directive = directive
                .as_ref()
                .map_err(|()| DirectiveSetError::UnparsedDirective)?;
            let name = directive.item.name.item.0;
            let arguments = directive.item.arguments.as_ref();
            arguments
                .map_or(().wrap_ok(), |list| list.item.0.complete())
                .map_err(|_| UnparsedDirectiveArgumentError(name))?;
            let arguments = arguments
                .into_iter()
                .flat_map(|list| items_that_parsed(list.item.0.reference()))
                .collect();
            (name.lookup(), DirectiveDeserializer(arguments)).wrap_ok::<DirectiveSetError>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    T::deserialize(MapDeserializer::new(directives.into_iter()))
}
```

`field_directive_set` also returns `Err` for `Some(Err(()))`. This step deletes `bracket_errors_in`, `every_item` with its four tests, and `parse_error_in`. No error changes. After it, `ParsedIsoLiteral::errors` has two kinds of readers: the final pass, and the edits that need all of the text to have parsed, such as formatting.

## New tests

Each example under "What changes for the author" becomes one test of the exact list of errors. Step 1 has a table for `complete`, step 3 one for the parts of `e extra`, `e extra to String`, `e { a`, `e(a: Number`, `e<T(a: T) to T` and `e { a } to String`, and step 4 one for `positioned_items`. Step 10 adds a test over the demos and the fixture projects that `generate_artifacts` returns `Ok` when `project_errors` is empty.

## Measurements

The numbers are for today, after step 3, after step 6, after step 7, after step 8 and after step 11.

- 38,680 declarations with one broken token, and a correct selection of the field. Selections with a false error: 5,734, 5,734, 5,788, 2,651, 2,651, 2,651. Of today's, 4,669 are a wrong number of type arguments and 411 are too many arguments. After step 11 these are 1,506 and 0. In 1,065 cases the parser takes another word for the name of a type, and that entity is not defined. No wrong edit is offered and no missing argument is reported, before or after.
- 10,310 correct projects from each of which one closing bracket was deleted. Projects with a false error: 960, 908, 983, 983, 983, 983.
- 5,690 correct projects from each of which another token was deleted: 3,288, 3,275, 3,260, 3,260, 3,260, 3,260. In 3,000 of them a name is not defined, because its declaration lost its keyword or its name.
- 18,879 projects with a broken token in one literal and mistakes in others. Projects in which all of the mistakes are reported: 15,304, 15,304, 15,280, 15,355, 15,951, 15,951.
- 4,556 projects with the broken token and the mistakes in one literal: 2,833, 2,748, 2,725, 2,725, 2,725, 2,725. The lost ones are too many arguments in a list that is not complete, and a missing argument next to leftover text.

## Known limits

When a bracket is missing, the bracket matcher can blame another bracket. A list that is closed then holds items that belong to the text after it. In the 10,310 projects with a deleted bracket, before and after:

- An undeclared variable: 123 and 199. Most of them are an alias that is pulled into an argument list, as `s1` in `f2(8, s1: f2(0)`.
- An unknown key of a record, as `Option` in `Range { from: 5, to: 3 , Option<Number>.None)`: 0 and 35.
- A missing arm of a `match`: 200 and 171.
- "Too many arguments": 88 and 0.

An extra name in front of a type, as in `Option<Number Array<Number>>`, makes the first name the type. A correct value then does not fit: 51 and 80 of the 38,680 declarations.

## Decisions for the owner

- "Too many arguments" is reported only when the list of the call and the list of the declaration are complete. I hold this, because otherwise the edit that comes with the error can delete a correct argument. The cost is that `take(1, 2 extra)` shows only the parse error until the author corrects it.
- The parameters end in front of the first one whose type did not parse. I hold this. The cost is that the arguments after it are not checked until the author corrects it. If the list did not end there, 537 of the 38,680 correct selections would have a false "Missing argument", and 411 a wrong edit.
- An incomplete list of type arguments is used when it has the declared number of types. I hold this, because a parameter `size: Number extra` follows the same rule. It finds 84 more of the real mistakes in 18,879 projects, and it adds 80 false errors in 38,680 declarations.
- A comma without an item does not make a list incomplete. I hold this, because no text is lost and every item is known. The cost is a second error when the author forgot the item, as in `e(1,, "c")` for three parameters.
