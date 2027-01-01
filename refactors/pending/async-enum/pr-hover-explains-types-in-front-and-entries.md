# Hover explains a type in front of a selection set, the name that it introduces and an entry before a field

not behavior-preserving

Only hover changes. The hover of a type in front of a selection set is built, as [PR 2541](https://github.com/isographlabs/isograph/pull/2541). The hovers of an introduced name, of an entry before a field and of `*_` are left to do.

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

Each text is the whole hover. A line that starts with `//` says where the cursor is and is no part of the text.

## Built: a type in front of a selection set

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
- `type_in_front_hover_markdown` in [hover.rs](../../../crates/isograph_lsp/src/hover.rs) writes the text, and the fixture `lsp/name-before-a-field` shows it.

## Left to do: an introduced name, an entry and `*_`

Today `*await` has the hover `` `Async(*await)` `` with the description of `Async`, in the parentheses and before a field. `*_` has no hover. They get these texts:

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
- The first line of an entry ends with the place of the type that introduced its name. After the `=>` of a field declaration, the end is `of this field`. After an alias, as in `later: Async(*await) { … }`, it is ``at `later` ``. After the `=>` of a nested `fn`, it is the same with the alias of the `fn`. After the `=>` of a top-level `fn`, it is ``of this `fn` ``.
- A name that no type introduces has no hover. A name without a layer, or before a field whose type has an error, shows only its first line. A `*_` without a layer has no hover.

`hover.rs` gets two functions. The facts come from `selection_hover` and from `entry_layers` ([entry_layers.rs](../../../crates/isograph_compiler/src/entry_layers.rs)), which `isograph_compiler` does not export yet.

```rust
fn introduced_name_hover_markdown(name: LayerName, type_name: EntityName) -> String;
// `entry` is an index in `Selection.entries`
fn entry_hover_markdown<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, selection: &SelectionPath<'_>, entry: usize) -> Option<String>;
```

The test is the fixture `lsp/hover-types-in-front-and-entries`, with one request for each of the three texts, one for the end ``at `later` ``, one for a name that no type introduces and one for a name without a layer. `responses.expected` of `lsp/name-before-a-field` changes too.

## Decisions needed before the build

### The owner decides

1. Does the first line of an entry say where the type that introduced its name stands? This file is written with it. Without the place, the first line is ``name `*await` of `Async` ``. With it, `EnclosingType` ([enclosing_types.rs](../../../crates/isograph_compiler/src/enclosing_types.rs)) gets the alias of its selection set.

### Built as written

- A layer is shown as the part of the type that starts at it. For the outermost layer, that is the whole type. The other option shows only the name of the entity of the layer.
- An entry whose layer is of another type than the one that introduced its name shows that layer.
- The names of the functions and the texts that are left to do are proposals.
