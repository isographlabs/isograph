# Hover explains an unwrap, the name that it introduces and an entry before a field

not behavior-preserving

This is built: the hover of an unwrap as [PR 2541](https://github.com/isographlabs/isograph/pull/2541), and the hovers of an introduced name, of an entry before a field and of `*_` as [PR 2543](https://github.com/isographlabs/isograph/pull/2543). Only hover changes.

The examples use this literal:

```tsx
// Pet.name: Async<Result<String>>. Pet.microchip: Option<Async<String>>.
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result* {
    *await name
    *await *_ microchip
  }
`)(({ data }) => …);
```

A line that starts with `//` says where the cursor is and is no part of the text. [pr-hover-shows-type-without-and-with.md](./pr-hover-shows-type-without-and-with.md) adds two types below the texts of an unwrap, of an introduced name and of an entry with a name.

## An unwrap

```text
// on `Async` in `Async(*await)`
enum **Async**

A value that can still be loading. It is `Ready` with a value of type `T`, or `Pending`.

`Async(*await)` unwraps the `Async` of each field with `*await` in front, and puts one `Async` around the selection set.

// on `Result` or on the star in `Result*`
enum **Result**

The result of an operation that can fail. It is `Ok` with a value of type `T`, or `Err`.

`Result*` unwraps the `Result` of the fields in this selection set, and puts one `Result` around the selection set.
```

- The last paragraph is the same for every type, with the name of the type in it.
- A type whose parentheses do not hold exactly one name shows no last paragraph. A name without an entity has no hover.

## An introduced name, an entry and `*_`

```text
// on `*await` in `Async(*await)`
name `*await` of `Async`

An entry `*await` before a field in this selection set is for one `Async` layer of that field.

// on `*await` in `*await *_ microchip`
name `*await` of `Async`, introduced in front of the selection set of this field

Here it is for the layer `Async<String>` of `Pet.microchip`, whose type is `Option<Async<String>>`.

// on `*_`
`*_` is for the layer `Option<Async<String>>` of `Pet.microchip`, whose type is `Option<Async<String>>`. This layer stays at the field.
```

- A layer is shown as the part of the type of the field that starts at it. The type is the declared type with the type arguments of the selection put in.
- The first line of an entry ends with the place of the unwrap that introduces its name. After the `=>` of a field declaration, the end is `of this field`. After an alias, as in `later: Async(*await) { … }`, it is ``at `later` ``. After the `=>` of a nested `fn`, it is the same with the alias of the `fn`. After the `=>` of a top-level `fn`, it is ``of this `fn` ``.
- The first line of an entry is about the unwrap that removes the layer. In `Async(*x) { later: Result(*x) { *x name } }`, that is `Async(*x)` of this field, because `*x` is for the `Async` of `name`. If the entry removes no layer, the line is about the nearest unwrap that introduces the name.
- Two names in parentheses, as in `Async(*a, *b)`, are an error, and so is `*_` in `Async(*_)`. Each of them shows only its first line.
- A name that no unwrap introduces has no hover. A name without a layer, or before a field whose type has an error, shows only its first line. A `*_` without a layer has no hover.

## The functions

[entry_layers.rs](../../../crates/isograph_compiler/src/entry_layers.rs) says which layer an entry is for and which unwrap removes it. An entry that removes no layer, such as `*_`, has `None` in `removed_by`.

```rust
pub struct LayerAtEntry<'a> {
    pub type_: &'a FieldType,
    pub removed_by: Option<EnclosingType>,
}
pub fn layer_at_entry<'a, TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, selection: &SelectionPath<'_>, type_: &'a FieldType, entry: &WithSpan<LayerEntry>) -> Option<LayerAtEntry<'a>>;
```

[enclosing_types.rs](../../../crates/isograph_compiler/src/enclosing_types.rs) finds the unwraps around a selection. `EnclosingType` is an unwrap with its name and its place, and it is public.

```rust
// the nearest unwrap that introduces `name`
pub fn introducing_unwrap(selection: &SelectionPath<'_>, name: LayerName) -> Option<EnclosingType>;
// the alias in front of the selection set or of the nested `fn` of `unwrap`
pub fn alias_at_unwrap(selection: &SelectionPath<'_>, unwrap: &EnclosingType) -> Option<SelectionName>;
// for go to definition
pub fn introduced_name_location(path: &LayerNameWrapperPath<'_>) -> Option<LiteralSpan>;
```

[hover.rs](../../../crates/isograph_lsp/src/hover.rs) writes the texts. `unwrap_hover_markdown` writes the one of an unwrap, `introduced_name_hover_markdown` the one of an introduced name, and `entry_hover_markdown` the ones of an entry and of `*_`. `entry_hover_markdown` finds the entry by the cursor, because two entries of one field can have the same name.

```rust
fn entry_hover_markdown<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, literal_id: LiteralId, selection: &SelectionPath<'_>, cursor: LiteralSpan) -> Option<String>;
```

With the cursor on `*await` before `microchip`, `selection_hover` returns `Pet.microchip` with its type. `layer_at_entry` returns the part `Async<String>` of that type and the unwrap `Async(*await)`. `alias_at_unwrap` returns `None`, so the first line ends with `of this field`.

## Tests

The fixture `lsp/hover-unwraps-and-entries` has a request for each text, for the ends ``at `later` `` and ``of this `fn` ``, for a name that no unwrap introduces, for a name without a layer, and for `*x` in `Async(*x) { later: Result(*x) { *x name } }`. The fixture `lsp/name-before-a-field` shows the same hovers for its own literal.
