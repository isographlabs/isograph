# Hover shows the type without and with an unwrap of a selection set or an entry before a field

not behavior-preserving

This PR is built, as [PR 2544](https://github.com/isographlabs/isograph/pull/2544). Only hover changes. The hovers of an unwrap, of an introduced name and of an entry with a name keep the text of [pr-hover-explains-unwraps-and-entries.md](./pr-hover-explains-unwraps-and-entries.md) and get two types of the host language below it.

## What

### The texts

```tsx
// Pet.name: Async<Result<String>>. Pet.microchip: Option<Async<String>>.
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result* {
    *await name
    *await *_ microchip
  }
`)(({ data }) => …);
```

The hover of an unwrap, on its name or on its star, ends with the type of its selection set without this unwrap and with it. The hover of an introduced name ends with the same two types. The hover of an entry with a name ends with the type that the reader gets at that field without this entry and with it. The hover of `*_` does not change, because a `*_` removes no layer and both types would be equal.

Each example below is the fenced code that follows the text of the hover. A line that starts with `// on` says where the cursor is and is no part of the text.

```text
// on `Async` or on `*await` in `Async(*await)`
// without Async(*await)
Result<{
  readonly microchip: Option<Async<string>>;
  readonly name: Async<string>;
}>
// with Async(*await)
Async<Result<{
  readonly microchip: Option<string>;
  readonly name: string;
}>>

// on `Result` or on the star in `Result*`
// without Result*
Async<{
  readonly microchip: Option<string>;
  readonly name: Result<string>;
}>
// with Result*
Async<Result<{
  readonly microchip: Option<string>;
  readonly name: string;
}>>

// on `*await` in `*await *_ microchip`
// without *await
microchip: Option<Async<string>>
// with *await
microchip: Option<string>
```

- "Without" means that the layers that the unwrap or the entry removes stay at their fields. Every other layer is as in the literal. Without `Async(*await)`, the `Result` of `name` is still removed.
- The types are left out only if an error stops the compiler from reading the selection under the cursor, if the entry removes no layer, if the parentheses do not hold exactly one name, or if the unwrap is neither `Cell` nor an enum with a payload of the type `T`. The hover then shows its text alone. An error elsewhere in the literal does not hide the types.
- The language of the fence is `HostLanguage::MARKDOWN_LANGUAGE`, as in the hover of a top-level `fn`.
- The text of a type is what the compiler generates for `data`. Each key is `readonly`, the keys are ordered by name, and a generated type appears with its name, such as `Pet__name__output_type`. A field with braces whose enum layer stays has a union of `{ kind, value }` records, as in the generated type.
- The two lines `// without …` and `// with …` hold the text of the unwrap or of the entry as the author wrote it. For an entry, the name of the selection in `data` and `: ` stand before each type.
- An entry for a layer inside a list shows two equal types, because an unwrap does not remove a layer inside a list until [pr-unwraps-go-through-lists.md](../../pending/async-enum/pr-unwraps-go-through-lists.md) is built.

### The signatures

No memo is new, and no memo changes. The trait `HostLanguage` in [host_language.rs](../../../crates/isograph_compiler/src/host_language.rs) gets one function:

```rust
/// `field` is the declaration that `item` is in, and `None` in a top-level
/// `fn`. `layers` are those that an unwrap further out removes from the
/// value.
fn reader_item_type<TProfile: CompilationProfile<HostLanguage = Self>>(db: &IsographDb<TProfile>, client: ClientId, field: Option<SelectableKey>, item: &ReaderSelectionItem<VariableName>, layers: Option<&PlanLayers>) -> DiagnosticResult<String>;
```

`TypeScriptHostLanguage` implements it with `reader_item_type_text` of [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs), which has the same parameters and prints the result of `item_type`, the function that writes the generated type.

[types_without_and_with.rs](../../../crates/isograph_compiler/src/types_without_and_with.rs) is new:

```rust
pub struct TypesWithoutAndWith {
    pub without: String,
    pub with: String,
}
pub fn types_without_and_with_unwrap<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, unwrap: &UnwrapPath<'_>) -> Option<TypesWithoutAndWith>;
// `removed_by` is the unwrap that removes the layer of `entry`
pub fn types_without_and_with_entry<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, selection: &SelectionPath<'_>, entry: &WithSpan<LayerEntry>, removed_by: &EnclosingType) -> Option<TypesWithoutAndWith>;

// what the reader of one selection needs from the literal around it
struct ScopeAtPath<'a> {
    owner: SelectionOwner<'a>,
    type_parameters: IndexSet<TypeParameterName>,
    variables: Vec<ArgumentDefinition>,
    enclosing_types: Vec<EnclosingType>,
    selection_sets_in_reach: usize,
    parent: TargetAtSelection,
}
// the layers without the unwrap at `index`, in which each layer that it removes stays
fn without_unwrap<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, layers: SelectionSetLayers, index: usize) -> SelectionSetLayers;
// each layer of the type `entity` that the unwrap at `removed_by` removes stays at its field
fn keep_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, layers: &mut PlanLayers, entity: EntityName, removed_by: UnwrapPosition);
```

- Both public functions read only the syntax under the cursor. They call `reader_selection_set_with_unwraps` and `reader_selection` of [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs), which also make the reader of a whole declaration, with the `Scope` of a `ScopeAtPath`.
- Two entries of one field can be for the same unwrap. `types_without_and_with_entry` therefore reads a copy of the selection in which the entry is for an unwrap of its own, and `keep_layers` keeps the layer of that unwrap.
- `item_record` of [selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs) counts the unwraps and the nested `fn`s between a layer and the selection with `TargetAtSelection::inside_selection_set`, as the reader of a declaration does.

[hover.rs](../../../crates/isograph_lsp/src/hover.rs) gets two functions. `unwrap_hover_markdown` and `introduced_name_hover_markdown` call the first one, and `entry_hover_markdown` calls the second one:

```rust
// `written` is the text of the unwrap or of the entry, and `before_type` is the name in `data` with `: ` for an entry
fn types_of_unwrap_markdown<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, unwrap: &UnwrapPath<'_>, written: &str) -> String;
fn two_types_markdown<TProfile: CompilationProfile>(written: &str, before_type: &str, types: &TypesWithoutAndWith) -> String;
```

### The printed types of a `Cell`

`param_type.rs` prints two types in another way. No generated file of a valid literal changes.

- A `Cell` that stays around a removed layer is printed. Without `Cell*`, a field of the type `Cell<Async<String>>` is `ReadonlyCell<string>` in `Cell* Async* { … }`.
- An unwrap is printed as `ReadonlyCell` only if it is `Cell`.

### An example from start to end

The cursor is on `Async` in `Async(*await)`.

1. `unwrap_hover_markdown` writes the text and calls `types_of_unwrap_markdown`, which calls `types_without_and_with_unwrap`.
2. `reader_selection_set_with_unwraps` returns the selection set and its layers. The unwraps are `Async` and `Result`.
3. `without_unwrap` at index 0 returns these layers with the unwrap `Result` alone, and the `Async` of `name` and of `microchip` stays.
4. `HostLanguage::reader_item_type` prints the selection set once with each of the two layers.
5. `two_types_markdown` writes both types into the fence below the text.

## Why

The text of the hover says which layer an entry is for. It does not say what the component gets, and the type of `data` is in a generated file that the author has to open. The function that writes the generated type also writes both types of the hover, so the hover and the generated file agree.

## Tests and demo

- The fixture `lsp/hover-unwraps-and-entries` shows the types of "The texts", the unchanged hover of `*_`, the types of a selection set after an alias, and the types in a literal that selects `later` twice, which is an error outside the selection under the cursor.
- The fixture `plugin/enum-with-unwrappable` shows the types for an enum of a plugin.
- The test `without_an_unwrap_the_layers_of_a_nested_unwrap_stay_removed` in `types_without_and_with.rs` asserts that `without_unwrap` at index 0 of `=> Async* { name, later: Async* { name } }` keeps the `Async` of the first `name` and not the one under `later`.

[PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx) and [PetCard.tsx](../../../demos/pets/src/PetCard.tsx) have unwraps, so the editor shows the types in the demo.
