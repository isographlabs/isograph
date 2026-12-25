# Descriptions on record keys and parameters

An author can write a quoted description after each key of a struct and after each parameter:

```text
struct Range {
  from: Number
  "The first year, inclusive."

  until: Number
}

field User.avatar(
  size: Number
  "The width in pixels."

  shape: Shape
) to Image
"A square picture of the user."
```

A reader sees them on hover. Here `Root.page` selects `avatar(5, Shape { side: true })` on a `User`, and each block is one hover:

```text
avatar    `field User.avatar(size: Number, shape: Shape) to Image`
          A square picture of the user.
          `size`: The width in pixels.

5         `Number`
          parameter of `User.avatar`: `size: Number`
          The width in pixels.

from      key **from** of `Range`, of type `Number`
          The first year, inclusive.
```

`@description("...")` is not a way to write one. The two errors that an author gets for it name the problem:

```text
Expected a quoted description, a comma, a line break, or '}', found at symbol ('@').
`enum` declarations do not accept the directive `@description`.
```

## Where a name is declared

- An entity, a struct, an enum, a variant and a field have a description today. Nothing changes for them.
- A key of a struct gets one. It appears on hover at the declaration and at the key in a value, such as `Range { from: 1 }`. A selection never names a key, so there is no third place.
- A parameter of a field gets one. It appears on hover at the parameter, at each use of the variable, at the name of the field in its declaration and in each selection, and at each value that a selection passes for it.
- A parameter of a `loadable` gets one, because [anonymous-fields.md](anonymous-fields.md) parses it with the same function. It appears on hover at the parameter, at each use, and at the keyword.
- A type parameter does not get one. See "Decisions".
- A `loadable` does not get one. It has no name, so nothing refers to it, and the only place that could show the text is the literal that contains the text. A TypeScript comment serves there.
- An alias in a selection, an alias of a selection set and a match arm do not get one. An alias is a name for the component that reads the result, and it appears again only in the generated TypeScript, which contains no comments. A match arm declares no name.
- The type in the parentheses of a struct or a variant has no name. The description of the struct or the variant covers it.

## Position

The description stands after the type and before the separator. A key and a parameter have no directives and no braces, so nothing else can stand there. This is the order that a field, an entity and a variant have, and the order of [upstream](https://github.com/isographlabs/isograph/blob/main/crates/isograph_lang_parser/src/parse_iso_literal.rs), where `parse_optional_description` follows the directives of a field.

The position is unambiguous. No type continues with a string, and no key or parameter starts with one. The rule for the next line is the one that variants have: a string or a block string that starts a line belongs to the item before it when only line breaks stand between them. I ran these with a prototype:

- `{ first: String "a", last: String }` attaches. So do `"a"` on the next line, `"a"` after a blank line, and `"""a"""` over several lines.
- `{ first: String,` and then `"a"` on the next line is an error at the string: "Expected a record key, like 'name: String', found string literal". The comma ended the item.
- `{ first: String "a"` and then `"b"` on the next line is an error at `"b"`. An item has one description.
- `{ first: String "a" last: String }` is an error at `last`, because a description does not separate items.

## Formatting

A description stands on a line of its own, and a blank line follows an item that has a description and is not last. Both rules exist for variants, and the records get them without a change to the printer. A parameter list is on one line when it fits, and a list with a description always breaks:

```text
struct Range { from: Number "The first year.", until: Number }
field User.avatar(size: Number "The width in pixels.", shape: Shape) to Image { id }
```

```text
struct Range {
  from: Number
  "The first year."

  until: Number
}
field User.avatar(
  size: Number
  "The width in pixels."

  shape: Shape
) to Image {
  id
}
```

A list without descriptions stays as it is: `field User.avatar(size: Number, shape: Shape) to Image {`. A list of one parameter with a description also breaks. The prototype printed all of these, and formatting the output again returned the same text. The parameters of a `loadable` use the same kind of group and break in the same way.

## Completion and signature help

Completion does not change. It offers fields and variants, and each item already carries its own description. It offers no keys, no arguments and no variables, so there is no item that could carry the new ones.

The language server has no signature help. It would show `avatar(size: Number, shape: Shape)` with the current parameter marked and its description below, while the author types the argument. That needs a request handler, and the parse tree does not record the commas that decide which argument the caret is in. It is a separate document. Until then, hover on the name of the field lists every description.

## Generated TypeScript

Nothing changes. The generated files contain no comments today, for any description. The parameters stand after the name of the field, and the overloads in `iso.ts` compare the text up to the name, so a description of a parameter does not change an overload. The one exception is a `loadable`, whose overload and folder come from its exact text: an edit of a description inside the literal renames the folder, as any other edit of it does.

## Step 1: hover on a key reads its declaration

Not behavior-preserving. Hover on a key reads `member_type` today, a memo that resolves the type for the type checks. A description does not belong in it, because then an edit of a description would run every check of a value that writes the key. This step gives hover a reader that takes only what it shows. `variant_signature` in `schema.rs` is the same reader for variants.

```rust
// from crates/isograph_compiler/src/schema.rs
/// What a hover shows about a key of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeySignature {
    /// The parent as its declaration writes it, like `Pair<T>`.
    pub parent: String,
    pub type_: String,
}

pub fn key_signature<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    key: ValueKeyName,
) -> Option<KeySignature> {
    let literal = entity_literal(db, client, entity).ok()??;
    let declaration = record_keys(literal.item, key).next()?;
    key_signature_of_declaration(literal.item, declaration).wrap_some()
}

pub fn key_signature_of_declaration(
    parent: &EntityDeclaration,
    key: &RecordKeyDeclaration,
) -> KeySignature {
    KeySignature {
        parent: canonical_entity_name(parent),
        type_: canonical_type(key.type_.item.reference()),
    }
}
```

`key_signature` is a plain function. Its only caller is a hover, which runs once per request. In `hover_markdown`, the case for a key calls `key_signature_of_declaration` with the declaration around the caret when the key is in a declaration, and `key_signature(db, client, key_member(name).entity, name.inner.0)` when it is in a value. This replaces `member_hover` and its fallback, which looks for parse errors in the type.

`key_hover_markdown(key: ValueKeyName, signature: &KeySignature) -> String` prints the text of today. Two things change for the author. For `struct Bad { a: Array<,> }`, hover on `a` shows the type `Array<?>`, where it shows nothing today. A key in a Markdown document shows the type that the document writes, where today it can show the type of a struct with the same name in the project.

Tests: `member_hover_keeps_the_written_type_when_resolution_fails` stays. `hover_on_a_key_survives_a_mistake_in_its_type` is new.

## Step 2: a record key has a description

```rust
// from crates/isograph_parser/src/types.rs
/// `from: Number "The first year."`
pub struct RecordKeyDeclaration {
    // `key` and `type_` stay as they are.
    #[resolve_field]
    #[parent_variant(RecordKeyDeclaration)]
    pub description: Option<WithSpan<Description>>,
}
```

`DescriptionParent` gets the variant `RecordKeyDeclaration(RecordKeyDeclarationPath<'a>)`. `parse_record_key_declaration` calls `consume_description(cursor)` after the type, as `parse_variant_declaration` does.

The closure in `parse_variant_list` that recognizes a string on the next line moves to `chunk.rs`, because three lists use it after step 3. `parse_chunks_with_continuation` becomes private.

```rust
// from crates/isograph_parser/src/chunk.rs, in impl ChunkedLevel
/// Each item can end with a description, which can stand on the next line.
pub(crate) fn parse_described_chunks<P>(
    &self,
    parent: &mut ItemCursor<'_>,
    bracket: BracketKind,
    parse_item: impl Fn(&mut ItemCursor<'_>) -> Result<P, WithSpan<AstError>>,
) -> Vec<WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>>> {
    self.parse_chunks_with_continuation(
        parent,
        Expectation::Separator(bracket),
        parse_item,
        starts_with_string,
    )
}
```

`starts_with_string(item: &ChunkContentItem) -> bool` has the `matches!` of the closure, unchanged. It returns a `bool` because the parameter `continues_line` takes one today. `parse_record_declaration` and `parse_variant_list` call `parse_described_chunks` with `BracketKind::Brace` and the function that parses their item.

`KeySignature` gets `pub description: Option<DescriptionValue>`, filled with `key.description.map(|description| description.item.0)`. `key_hover_markdown` appends it after an empty line. Semantic tokens and folding of a block string work from the recorded token and need no change.

Tests: `a_record_key_can_have_a_description` parses the string on the same line, on the next line and as a block string. `a_description_after_a_comma_is_not_a_record_key` asserts the error at the string. `a_blank_line_follows_a_described_variant_that_is_not_last` gets the record of "Formatting". A new fixture `crates/isograph_cli/tests/fixtures/lsp/descriptions` hovers on `from` in the declaration and in a value. `mental-model.md` says in "EntityDeclaration" that a key can have a description.

## Step 3: a parameter has a description

`VariableDeclaration` in `variables.rs` gets the same field with `#[parent_variant(VariableDeclaration)]`, `DescriptionParent` gets `VariableDeclaration(VariableDeclarationPath<'a>)`, `parse_variable_declaration` calls `consume_description`, and `consume_variable_declaration_list` calls `parse_described_chunks` with `BracketKind::Parenthesis`.

The printer must break the list. Without this change it prints the description on a new line without indentation, because `fits` accepts a group as soon as it meets a line break:

```rust
// from crates/isograph_parser/src/layout.rs, in fits, before
Gap::Line | Gap::BlankLine => break true,
// after
// A description needs a line of its own in the group.
Gap::Line | Gap::BlankLine => break groups.len() == depth,
```

`groups.len() == depth` holds when the measured group is closed, so a description after the list, as in `field A.b(x: X)` and then `"text"`, does not break the list.

Hover on the parameter and on each use of the variable calls `parameter_hover_markdown(parameter: &VariableDeclaration) -> String` in `hover.rs`. It returns the text of today, such as `size: Number` in backticks, and appends an empty line and the description when there is one.

Tests: `a_parameter_can_have_a_description`, `a_described_parameter_breaks_its_list` and the unchanged `variable_list_stays_inline`. The fixture gets a hover on a parameter and on a use. `VariableDeclaration` in `mental-model.md` gets the field.

## Step 4: hover on a field lists its parameters

`field_value_parameters` in `field_declaration.rs` returns `Option<&VariableDeclarationList>` instead of the text of the list, so its last line is `list.item.reference().wrap_some()`. Its only caller, `field_hover_markdown`, calls `canonical_parameters` with the result.

`push_parameter_descriptions(text: &mut String, parameters: Option<&VariableDeclarationList>)` in `hover.rs` walks `items_that_parsed` of the list. For each parameter with a description it appends an empty line, the name in backticks, a colon and the description. `selectable_name_hover` and `field_hover_markdown` call it after the description of the field and before the lines such as "`T` is `Range`". `loadable_hover_markdown` calls it after the first block, which has the keyword and the parameters. A parameter without a description is only in the header. Test: the fixture hovers on `avatar` in the declaration and in a selection, and on the keyword of a `loadable`.

## Step 5: hover on an argument names its parameter

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs
/// The parameter that receives `argument`, and the declaration of its field.
pub fn parameter_for_argument<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    argument: &ArgumentPath<'_>,
) -> Option<(&'db SelectableDeclaration, &'db VariableDeclaration)> {
    let list = argument.parent.parent.reference();
    let ArgumentListParent::Selection(selection) = list.parent.reference() else {
        return None;
    };
    let location = argument.parent.inner.item.location;
    let index = positioned_items(list.inner.0.as_slice())
        .position(|argument| argument.location == location)?;
    let (_, parent) = item_context(db, client, selection.parent.reference()).ok()?;
    let name = selection.inner.name.item.0.unchecked_conversion();
    let field = parent.key(db, client, name).ok()?;
    let declaration = field_literal(db, client, field)?.item;
    let parameters = declaration.variable_definitions.as_ref()?;
    let parameter = positioned_items(parameters.item.0.as_slice()).nth(index)?;
    (declaration, parameter.item.reference()).wrap_some()
}
```

`positioned_items` returns the items whose position in the list is known. It stops at the first item with text that did not parse, because that text can hold another item. In `avatar(1 2, x)`, hover on `1` names the parameter and hover on `x` does not.

```rust
// from crates/isograph_parser/src/chunk.rs
/// The items whose position in the list is known. Text that did not parse can
/// hold an item, so an item in front of such text is the last one.
pub fn positioned_items<T, E>(
    slots: &[WithSpan<Result<Slot<T, E>, E>>],
) -> impl Iterator<Item = &WithSpan<T>> {
    let known = slots
        .split_inclusive(|slot| !slot.item.as_ref().is_ok_and(|parsed| parsed.extra.is_none()))
        .next();
    items_that_parsed(known.into_iter().flatten())
}
```

```rust
// from crates/isograph_lsp/src/hover.rs
fn value_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    value: String,
    parent: &NonConstantValueParent<'_>,
) -> String {
    let NonConstantValueParent::Argument(argument) = parent else {
        return value;
    };
    match parameter_for_argument(db, client, argument) {
        Some((field, parameter)) => format!(
            "{value}\n\nparameter of `{}.{}`: {}",
            canonical_type(field.parent_type.item.reference()),
            field.name.item.0,
            parameter_hover_markdown(parameter)
        ),
        None => value,
    }
}
```

The cases for a string, a number, a boolean and a used variable pass their text of today as `value`. So does the type name of a constructed value. Its parent comes from `constructed_value_parent<'p, 'a>(name: &'p EntityNameWrapperPath<'a>) -> Option<&'p NonConstantValueParent<'a>>`, which returns `value.parent` for the cases `Entity(value)` and `Variant(value)` of `TypeAnnotationParent`, and `None` for every other case.

The line about the parameter appears also when the parameter has no description, because its name and type help at `avatar(5, true)`. A value inside a list, a record or a payload shows its text of today, because it is a part of the argument. Tests: the fixture hovers on `5`, on `Shape` and on `true`, which is inside `Shape`. A unit test covers `avatar(1 2, x)`, and another one a generic parent: hover on an argument of `pick`, declared as `field<T> Option<T>.pick<U>(first: T, second: U)`, shows "parameter of `Option<T>.pick`". The expected output of the fixture `primitives` changes in one hover.

## Step 6: an error names the description that can stand there

`consume_description` tells the cursor that it found nothing. The cursor forgets this when it takes the next item, so an error names a description only at the place where one can stand.

```rust
// from crates/isograph_parser/src/parse_error.rs
#[derive(Copy, Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("Expected {}, found {found}.", with_optional(*optional, *expected))]
pub struct ExpectedFound {
    /// A part that the grammar also accepts at `found`.
    pub optional: Option<Expectation>,
    pub expected: Expectation,
    pub found: Found,
}

fn with_optional(optional: Option<Expectation>, expected: Expectation) -> impl fmt::Display {
    fmt::from_fn(move |f| match (optional, expected) {
        (None, expected) => write!(f, "{expected}"),
        // The text of a separator is a list already.
        (Some(optional), Expectation::Separator(_)) => write!(f, "{optional}, {expected}"),
        (Some(optional), expected) => write!(f, "{optional} or {expected}"),
    })
}
```

- `Expectation` gets the variant `Description`, printed as "a quoted description".
- `ItemCursor` gets `optional: Option<Expectation>`, which starts as `None`. `CursorPeek` borrows it, as it borrows `previous`, and `take_item` sets it to `None`.
- `ItemCursor::accepts(&mut self, optional: Expectation)` sets it. `consume_description` calls `cursor.accepts(Expectation::Description)` when neither token is there.
- `report_leftover` and the `Some` case of `expected` put `self.optional` into the error. "Found nothing more" does not name a description, because there the missing part is the required one. `AstError::expected` keeps its signature and writes `None`.

The prototype printed these messages:

```text
enum E { Small @description("x") }
  before  Expected a comma, a line break, or '}', found at symbol ('@').
  after   Expected a quoted description, a comma, a line break, or '}', found at symbol ('@').
enum E { Small "a" @foo }
  same    Expected a comma, a line break, or '}', found at symbol ('@').
field A.b 5
  before  Expected the end of the declaration, found number (e.g. '42' or '3.14').
  after   Expected a quoted description or the end of the declaration, found number (e.g. '42' or '3.14').
```

Tests: `an_error_names_a_description_only_where_one_can_stand` asserts the first two. 25 parser tests compare errors at such a place and get `optional: Expectation::Description.wrap_some()` or the new text. The fixture `partial-header` changes in one message.

## Step 7: an unknown directive is named

`DirectiveSetError` gets a variant, and its `serde::de::Error` impl overrides `unknown_field`. Directives take their arguments by position, so serde calls it only for the name of a directive.

```rust
// from crates/isograph_compiler/src/directive_set.rs, in DirectiveSetError
#[from(skip)]
#[error("The directive `@{0}` is not accepted.")]
UnknownDirective(IsographDirectiveName),
// in impl Error for DirectiveSetError
fn unknown_field(name: &str, _: &'static [&'static str]) -> Self {
    DirectiveSetError::UnknownDirective(name.intern().to())
}
```

`SelectableDeclarationDirectiveSet` is `untagged` today, as [upstream](https://github.com/isographlabs/isograph/blob/main/crates/isograph_lang_types/src/client_selectable_directive_set.rs) has it. Serde tries each variant and discards its error, so a field never learns the name. The enum keeps its variants and its readers, and is read through a struct:

```rust
// from crates/isograph_compiler/src/directive_set.rs
// `SelectableDeclarationDirectiveSet` has `#[serde(from = "SelectableDeclarationDirectives")]`
// where it has `#[serde(rename_all = "camelCase", untagged)]`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SelectableDeclarationDirectives {
    disposable: Option<DisposableDirectiveParameters>,
}

impl From<SelectableDeclarationDirectives> for SelectableDeclarationDirectiveSet {
    fn from(directives: SelectableDeclarationDirectives) -> Self {
        match directives.disposable {
            Some(disposable) => Self::Disposable(DisposableDirectiveSet { disposable }),
            None => Self::None(EmptyDirectiveSet {}),
        }
    }
}
```

The final pass knows what the list stands on. `ValidationError` gets `UnknownDirective(UnknownDirective)`:

```rust
// from crates/isograph_compiler/src/validation.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{target} do not accept the directive `@{directive}`.")]
pub struct UnknownDirective {
    pub target: DirectiveTarget,
    pub directive: IsographDirectiveName,
}

/// What a list of directives stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum DirectiveTarget {
    #[strum(to_string = "`{0}` declarations")]
    Entity(EntityKeyword),
    #[strum(to_string = "`field` declarations")]
    Field,
    #[strum(to_string = "`loadable` declarations")]
    Loadable,
    #[strum(to_string = "Selections")]
    Selection,
}
```

`directive_set_error::<T>(target: DirectiveTarget, directives)` has four callers, one per variant, and the entity passes `keyword_of(declaration)`. For `UnknownDirective(name)` it reports at the first directive of the list with that name, where today it reports at the whole list. It still reports one error per list. The prototype printed the messages below. Each "before" starts with "Error when deserializing." and an empty line:

```text
enum Size @description("x") { Small }
  before  unknown field `description`, there are no fields
  after   `enum` declarations do not accept the directive `@description`.
field Root.x to User @updatable
  before  data did not match any variant of untagged enum SelectableDeclarationDirectiveSet
  after   `field` declarations do not accept the directive `@updatable`.
field Root.x @disposable(1)
  before  data did not match any variant of untagged enum SelectableDeclarationDirectiveSet
  after   Error when deserializing. invalid length 1, expected 0 elements in sequence
```

The last one is still the text of serde, but it states the cause. A repeated `@disposable` likewise reports "duplicate field `disposable`".

Tests: `an_unknown_directive_names_what_it_stands_on` has one case per `DirectiveTarget`. Nine tests in `file_diagnostics.rs` read the errors through `directive_set_texts`, which must also accept the new variant, and `two_unknown_directives_on_a_selection_are_one_error_on_the_list` gets the first directive as its location. Three tests in `isograph_compiler` and the fixture `bad-directives` change.

## Order

Step 2 needs step 1, and steps 4 and 5 need step 3. Steps 6 and 7 need no other step.

- [literal-positions.md](literal-positions.md) lands first. It keeps `entity_literal` and `field_literal`, which are the readers here. Its step 4 changes the location type around `directive_set_error` and not the function's result.
- [checked-declarations.md](checked-declarations.md) makes the description of a field, an entity and a variant `Option<Result<WithSpan<Description>, ()>>`, so that an unknown one differs from an absent one. The two new fields change with them in its step 3. Its step 2 makes the type of a key and of a parameter a `Result` and says that hover on one without a type returns `None`. `key_signature_of_declaration` and `parameter_hover_markdown` then return an `Option`. Step 6 keeps the fact on the cursor and not in the parsed item, so it does not depend on which of `None` and `Err(())` the item holds.
- [anonymous-fields.md](anonymous-fields.md) needs nothing new for the parser. Its hover on the keyword calls `push_parameter_descriptions`. If it lands first, step 3 includes `loadable` parameters.
- [semantic-tokens.md](../../pending/semantic-tokens.md) has a role for a description already.

## Properties that change

- A string on the line after a record key or a parameter belongs to that item. Today it is an error of its own item.
- A parameter list can break although it would fit in the line.
- The error for an unknown directive is at that directive and not at the whole list.
- `ExpectedFound` has a third field, and `field_value_parameters` returns the list and not its text.

## Decisions

- Type parameters have no description. The Babel and SWC transforms find the name of a field with a regular expression that accepts no quote inside `field<T>`, and the overload in `iso.ts` includes that list, so a string there breaks both. Allowing it only on structs and after the name of a field would make one kind of list behave in two ways. The cost of the decision is that hover on `T` shows only its name, and the description of the declaration must explain it.
- The description follows the item. GraphQL puts it before the item. The other order would make the language inconsistent with its five existing places.
- A list with a described parameter always breaks. The alternative keeps `(size: Number "The width.")` on one line when it fits. It costs an exception to the rule that a description has its own line, and it makes a list change shape when a word is added.
- An error names only the description as an optional part. Naming every optional part would be more general, but `foo bar` in a selection set would list about seven alternatives.
- `@description` has no message of its own. The two general messages cover it.

## Open for the owner

Should the generated TypeScript carry the descriptions as JSDoc comments? [Upstream](https://github.com/isographlabs/isograph/blob/main/crates/artifact_content/src/generate_updatable_and_parameter_type.rs) writes them above the properties of a parameter type. TypeScript would then show the text at `range.from` and `data.avatar` in a component, which no step here gives. The costs are:

- The printer writes nodes without positions and has `comments: None` in `swc.rs`. The SWC printer finds a comment by the position of its node, so each commented node needs one. I read this in `swc_ecma_codegen` and did not try it.
- `extract_shared_types` merges two types with equal bodies. It would have to decide what happens when only their comments differ.
- An edit of a description rewrites the generated files that contain it.
- A `*/` in a description must be escaped.

It covers the five existing places as well as the new ones, so it is a separate document, and no step here depends on the answer.
