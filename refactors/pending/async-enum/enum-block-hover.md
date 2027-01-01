# Hover on an enum of a block, on an introduced name and on an entry

These two PRs add hover for an enum in front of a selection set, for the name that it introduces, for an entry before a field and for `*_`. The first PR explains what is under the cursor. It comes after [enum-name-usage-validation.md](./enum-name-usage-validation.md) and can land while a block changes no type. The second PR adds how the type changes, and comes after [enum-block-transformation.md](./enum-block-transformation.md). Nothing in this doc is built, and nothing has run. Each statement about the code comes from reading it.

## The code today

- `hover_for_position` is a plain function. It finds the literal at the position, and `resolve_offset` returns the innermost node of the parse under the cursor as an `IsographResolutionNode`, whose path leads to every parent ([hover.rs](../../../crates/isograph_lsp/src/hover.rs#L39-L60), [parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L383-L391)).
- `hover_markdown` has one arm for each variant of `IsographResolutionNode`, and the variants without hover return `None` ([hover.rs](../../../crates/isograph_lsp/src/hover.rs#L62-L260)). No memo returns the text. An arm asks memos for one fact each.
- The name of a type shows `entity_hover_markdown` with the answers of the memos `entity_keyword` and `entity_description` ([hover.rs](../../../crates/isograph_lsp/src/hover.rs#L98-L124), [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L579-L586)). On `Option`, the text is `enum **Option**` and the description from `built_ins.iso` ([built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso#L22-L27)).
- The name of a selected field shows a text such as `field **President.portraitUrl**: **String**`. `selection_hover` in the compiler returns the facts, and `selection_hover_markdown` in the language server writes the text ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L307-L322), [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L514-L577)).
- In a `match`, the name of an arm shows ``variant **Item** of `Choice<String>`, with a payload of type `String` ``, and `_` shows one fixed sentence ([hover.rs](../../../crates/isograph_lsp/src/hover.rs#L137-L162)). The word `match` has no hover.
- Hover on the `fn` of a top-level `fn` contains a type of the host language. `HostLanguage::loadable_function_type` returns it as text, and the text contains the names of generated types, such as `Root__page__output_type` ([host_language.rs](../../../crates/isograph_compiler/src/host_language.rs#L94-L99), [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L311-L317)).
- A node of the parse becomes a variant of `IsographResolutionNode` through `#[derive(ResolvePosition)]`. On a struct, the derive accepts a field of the type `WithSpan<T>`, `Vec<…>`, `Option<…>` or `NonEmpty<…>` ([resolve_position_macro.rs](../../../crates/resolve_position_macros/src/resolve_position_macro.rs#L736-L783)). An enum is no node. Each of its variants needs one unnamed field, and a position resolves to that field ([resolve_position_macro.rs](../../../crates/resolve_position_macros/src/resolve_position_macro.rs#L350-L367)). `ArmPattern` therefore holds the unit struct `Wildcard` for the `_` of an arm ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L225-L234)).

## The example

```tsx
// Pet.name       Async<Result<String>>
// Pet.microchip  Option<Async<String>>
// data, after enum-block-transformation.md:
// ReadonlyCell<Async<Result<{ name: string; microchip: Option<string> }>>>
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result* {
    *await name
    *await *_ microchip
  }
`)(({ data }) => …);
```

Before that PR, the block and the entries change no type.

## The first PR: hover explains

Each text is the whole hover.

```text
// on `Async` in `Async(*await)`
enum **Async**

A value that can still be loading. It is `Ready` with a value of type `T`, or `Pending`.

In front of this selection set, it introduces the name `*await`.

// on `Result` or on the star in `Result*`
enum **Result**

The result of an operation that can fail. It is `Ok` with a value of type `T`, or `Err`.

In front of this selection set, it is starred. It is for every `Result` layer in the tree of this selection set.

// on `*await` in `Async(*await)`
name `*await` of `Async`

An entry `*await` before a field in this selection set is for one `Async` layer of that field.

// on `*await` in `*await *_ microchip`
name `*await` of `Async`, introduced in front of the selection set of this field

Here it is for the layer `Async<String>` of `Pet.microchip`, whose type is `Option<Async<String>>`.

// on `*_`
`*_` is for the layer `Option<Async<String>>` of `Pet.microchip`, whose type is `Option<Async<String>>`. This layer stays at the field.
```

- The first two paragraphs of an enum are the hover that the name of a type has today.
- No text says that a layer is removed, because no layer is removed before [enum-block-transformation.md](./enum-block-transformation.md). "Is for" is the relation that the main doc states between an entry and a layer.
- A layer is shown as the part of the field's type that starts at it. The type is the declared type with the type arguments of the selection put in, as the check of the entries reads it.
- For a block after an alias, the first line of an entry ends with ``introduced in front of the selection set at `later` ``.
- An entry with an error of [enum-name-usage-validation.md](./enum-name-usage-validation.md) shows the parts whose facts exist. Without an enum that introduced its name, it has no hover. Without a layer, it shows only the first line.

```rust
// crates/isograph_compiler/src/enclosing_enums.rs
// `EnclosingEnum` and `enclosing_enums` become `pub`, and the struct gets `alias`.
pub struct EnclosingEnum {
    pub enum_name: EntityName,
    pub introduced: Option<WithSpan<LayerName>>,
    pub block: usize,
    pub outside_fn: bool,
    /// `None` for the block of a field declaration.
    pub alias: Option<SelectionName>,
}

// crates/isograph_compiler/src/validation/entries_before_field.rs
pub fn entry_layers<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
) -> Option<Vec<Option<IsoType>>>;

// crates/isograph_lsp/src/hover.rs
fn block_enum_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    block_enum: &BlockEnumPath<'_>,
) -> Option<String>;

fn introduced_name_hover_markdown(block_enum: &BlockEnumPath<'_>) -> Option<String>;

fn entry_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
    entry: usize,
) -> Option<String>;
```

- `entry_layers` returns one item for each entry of the selection, from the entry nearest to the field outwards. An item is the part of the field's type that starts at the layer of that entry, and `None` for an entry without a layer. The result is `None` if the field or its type has an error. `entry_errors` does this pairing in its steps 2 to 4. The PR moves the pairing into this function, and `entry_errors` and hover both call it. [enum-block-transformation.md](./enum-block-transformation.md) needs the same pairing as a function to fill `removed_by`, and one function can serve all three.
- `entry_hover_markdown` covers a name and `*_`. `entry` is the index in `Selection.entries`, which hover finds by the location of the node, as `argument_index` does for an argument ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L349-L353)). The function gets the enum and the block of a name from `enclosing_enums`, by step 1 of the check of [enum-name-usage-validation.md](./enum-name-usage-validation.md), and the field from `selection_hover`.
- `BlockEnumPath` is the path of the node `BlockEnum` of [enum-block-syntax.md](./enum-block-syntax.md). After that PR, the name of an enum of a block is an `EntityNameWrapper`, so it shows the first two paragraphs without this PR. `hover_markdown` gets an arm for each new variant of `IsographResolutionNode`, and the arm for an `EntityNameWrapper` adds the third paragraph.

## The second PR: hover shows both types

The hover of an enum of a block and of a name before a field keeps its text and ends with a block of the host language, as the main doc states in ["Hover"](./enum-layers-in-selection-sets.md#hover). An enum shows the type of its block without this enum and with it. A name before a field shows the type that the reader gets at that field without this name and with it.

```ts
// on `Async` or on `*await` in `Async(*await)`
// without Async(*await)
Result<{
  readonly microchip: Option<Async<string>>;
  readonly name: Async<string>;
}>;
// with Async(*await)
Async<Result<{ readonly microchip: Option<string>; readonly name: string }>>;

// on `Result*`
// without Result*
Async<{ readonly microchip: Option<string>; readonly name: Result<string> }>;
// with Result*
Async<Result<{ readonly microchip: Option<string>; readonly name: string }>>;

// on `*await` in `*await *_ microchip`
// without *await
microchip: Option<Async<string>>;
// with *await
microchip: Option<string>;
```

- Hover reads the `ReaderSelectionSet` of the declaration from `selectable_reader_selection_set`, and goes to the block or to the selection under the cursor by the aliases on the path ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L400-L428)). After [enum-block-transformation.md](./enum-block-transformation.md), a block has its `enums` there, and each layer of a selection has a `removed_by`.
- The type with the enum or the name is the type of that item. For the type without it, hover prints a copy of the item. Without an enum, the copy has one enum less, and each layer that this enum removed has `removed_by: None`. These include the layers of the entries with its name. Without a name, the layer of that one entry has `removed_by: None`. The other indexes in the copy are not corrected, because the printing reads only whether a layer is removed.
- `*_` keeps the hover of the first PR. It removes no layer, so both types would be equal.
- The text of a type is what the compiler generates for `data`, so it has `readonly`, and its keys are ordered by name.

```rust
// crates/isograph_compiler/src/host_language.rs, in `HostLanguage`
fn reader_item_type<TProfile: CompilationProfile<HostLanguage = Self>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: Option<SelectableKey>,
    item: &ReaderSelectionItem<VariableName>,
) -> DiagnosticResult<String>;
```

`field` is the declaration that the item is in, and `None` for a top-level `fn`. The implementation for TypeScript calls `item_type`, which after that doc writes a block with `block_type` and a selection with `layered_type`, and prints the result as `loadable_function_type_text` does ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L144-L170), [loadable.rs](../../../crates/typescript_artifacts/src/loadable.rs#L126-L141)).

## What follows

- Neither PR changes `resolve_position` or `resolve_position_macros`. Hover reads only the node that `resolve_offset` returns, and the new nodes are variants of `IsographResolutionNode`, which is in `isograph_parser`.
- Hover needs this from [enum-block-syntax.md](./enum-block-syntax.md): a position on the star of a starred enum, on a name in the parentheses, on an entry and on `*_` each resolves to a node whose path leads to the `BlockEnum` or to the `Selection`, and the span of a name and of an entry contains its star. That doc shows `BlockEnumForm::Starred` and `LayerEntry::Stays` without a field. The derive refuses such a variant, so each needs a unit struct as its field, as `ArmPattern::Wildcard` has. Otherwise `resolve_position_macros` has to change, and the owner approves every change to it.
- The first PR depends on [unused-enum-name-warning.md](./unused-enum-name-warning.md) for the location in `introduced`, and on [enum-name-usage-validation.md](./enum-name-usage-validation.md) for `enum_name`, `block` and the pairing. It needs nothing of [enum-block-declaration.md](./enum-block-declaration.md). The second PR depends on [enum-block-transformation.md](./enum-block-transformation.md) for `enums`, `removed_by`, `block_type` and `layered_type`.
- Each PR adds a fixture in `crates/isograph_cli/tests/fixtures/lsp` with one request for each text above.

## Not decided

- It is not decided whether the first PR is one PR. The hover of an enum and of an introduced name needs only [enum-block-syntax.md](./enum-block-syntax.md), so these two can land before the validation. The hover of an entry and of `*_` needs the pairing.
- It is not decided what the introduced name shows in the second PR. As this doc stands, it shows the two types of its enum, because the name cannot be taken away without its enum. The other option is to keep only the text of the first PR.
- It is not decided whether the text of the first PR stays above the two types in the second PR. As this doc stands, it stays. The main doc shows only the two types.
- It is not decided how the second PR prints a type. The main doc shows the keys in written order and without `readonly`. As this doc stands, hover prints what the compiler generates, as the hover of a top-level `fn` does today.
- It is not decided how the first PR shows a layer. The part of the type that starts at the layer is a proposal. For the outermost layer, it equals the whole type.
- It is not decided whether an entry says which block introduced its name. As this doc stands, it does, by the alias of the block. Without that text, `EnclosingEnum` needs no new field.
