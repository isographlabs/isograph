# Hover explains a type in front of a selection set, the name that it introduces and an entry before a field

not behavior-preserving

Only hover changes. The hover of the name of a type in front of a selection set gets a third paragraph, and a star, an introduced name and an entry get a hover where they have none. No error, no generated file and no run-time behavior changes. Nothing in this file is built, and nothing has run.

The files that this one links to still write `BlockEnum`, `EnclosingEnum` and `enclosing_enums`. Their build renames them, and this file uses the new names: `TypeInFront`, `TypeInFrontForm`, `types_in_front`, `EnclosingType` with `type_name`, `enclosing_types` and `TypeOfBlock`. It assumes that `TypeInFrontPath`, `TypeInFrontParent`, `IsographResolutionNode::TypeInFront` and `EntityNameWrapperParent::TypeInFront` are renamed with them.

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

Each text is the whole hover. A line that starts with `//` says where the cursor is and is no part of the text.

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

- The first two paragraphs of a type in front are the hover that the name of a type has today, which is the answer of `entity_keyword`, the name and the answer of `entity_description` ([hover.rs](../../../crates/isograph_lsp/src/hover.rs#L98-L124)). Every type gets the third paragraph in the same way, so `Cell*` shows `entity **Cell**`, its description and the paragraph of a starred type with `Cell` in it.
- A type whose parentheses hold another number of names than one shows no third paragraph. It has the error of rule 3 of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md).
- No text says that a layer is removed. "Is for" is the relation between an entry and a layer in [pr-entry-validation.md](./pr-entry-validation.md).
- A layer is shown as the part of the type of the field that starts at it. The type is the declared type with the type arguments of the selection put in, as `entry_errors` reads it.
- The first line of an entry ends with the place of the type that introduced its name. After the `=>` of a field declaration, the end is `of this field`. After an alias, as in `later: Async(*await) { … }`, it is ``at `later` ``. After the `=>` of a nested `fn`, it is the same with the alias of the `fn`. After the `=>` of a top-level `fn`, it is ``of this `fn` ``.
- An entry with an error of [pr-entry-validation.md](./pr-entry-validation.md) shows the parts whose facts exist. A name has no hover if `introducing_type` finds no type for it. A name without a layer, or before a field whose type has an error, shows only its first line. A `*_` without a layer has no hover.

### The signatures

No memo is new, and no memo changes.

```rust
// crates/isograph_compiler/src/enclosing_types.rs, of pr-entry-validation.md
pub struct EnclosingType {
    // the alias of the selection set that the type stands in front of, or of the nested `fn` after whose `=>` it stands;
    // `None` after the `=>` of a field declaration or of a top-level `fn`
    pub alias: Option<SelectionName>, // new
    // type_name, introduced, block, index and fn_between as today
}
pub fn enclosing_types(selection: &SelectionPath<'_>) -> Vec<EnclosingType>; // was pub(crate)
// the first item that introduces `name` and has `FnBetween::NoFn`
pub fn introducing_type(enclosing: &[EnclosingType], name: LayerName) -> Option<&EnclosingType>;
// crates/isograph_compiler/src/entry_layers.rs, of pr-entry-validation.md; was pub(crate)
pub fn entry_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &IsoType, enclosing: &[EnclosingType], entries: &[WithSpan<LayerEntry>]) -> Vec<Layer<EnumLayer, CellLayer>>;
// crates/isograph_lsp/src/hover.rs
fn type_in_front_hover_markdown<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_in_front: &TypeInFrontPath<'_>) -> Option<String>;
fn introduced_name_hover_markdown(name: LayerName, type_name: EntityName) -> String;
// `entry` is an index in `Selection.entries`
fn entry_hover_markdown<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, selection: &SelectionPath<'_>, entry: usize) -> Option<String>;
```

- `FnBetween`, `Layer`, `EnumLayer`, `CellLayer` and `TypeOfBlock` become `pub` with the functions that return them, and [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L38) exports all of them.
- `introducing_type` is the rule to which name an entry refers. [pr-entry-validation.md](./pr-entry-validation.md) states the rule and gives it no function. This PR adds the function, and `entry_errors` and `entry_layers` call it, unless the build of that file or of [pr-unused-introduced-name-warning.md](./pr-unused-introduced-name-warning.md) has added it before.
- `hover_markdown` is a plain function with one arm for each node ([hover.rs](../../../crates/isograph_lsp/src/hover.rs#L62-L260)). Each new function asks for one fact at a time. The facts are `entity_keyword` and `entity_description` of one entity, `selection_hover` of one selection, and `entry_layers` of one field with its entries.

### An example from start to end

The cursor is on `*await` in `*await *_ microchip`.

1. `hover_for_position` resolves the position to the node `LayerNameWrapper`, whose parent is the `Selection` of `microchip`. `hover_markdown` finds the entry with the location of the node at index 0 of `Selection.entries`, and calls `entry_hover_markdown(db, client, selection, 0)`.
2. `enclosing_types(selection)` returns `Async` with the name `await` and the starred `Result`, both with `alias: None`. `introducing_type(enclosing, await)` returns the item of `Async`, so the first line is ``name `*await` of `Async`, introduced in front of the selection set of this field``.
3. `selection_hover(db, client, selection)` returns the field `Pet.microchip`, and the type of the selection is `Option<Async<String>>`.
4. `entry_layers` returns `Enum(Option)` with `entry: Some(1)` and `Enum(Async)` with `entry: Some(0)`. The layer of the entry is the second one, and the part of the type that starts at it is `Async<String>`.
5. The author gets the fourth text of "The texts".

## Why

`Async(*await)` and `*await *_ microchip` are new syntax, and the order of the entries decides which layer each one is for. Without hover, an author learns the layer of an entry only from an error of [pr-entry-validation.md](./pr-entry-validation.md) or from the generated type. The hover reads the function that the check reads, so both say the same.

## Changes

The line numbers are those of commit 783b8f6448 on `i2`, before the PRs that this one depends on are built.

1. `crates/isograph_compiler/src/enclosing_types.rs`: `EnclosingType` gets `alias`, and `enclosing_types` sets it where it reads the types of a selection set. The file gets `introducing_type`, and `entry_errors` and `entry_layers` call it. The struct, `FnBetween` and both functions become `pub`. In `entry_layers.rs` and `type_layers.rs`, `entry_layers`, `Layer`, `EnumLayer`, `CellLayer` and `TypeOfBlock` become `pub`. Each test of [pr-entry-validation.md](./pr-entry-validation.md) that builds an `EnclosingType` gets `alias: None`. [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L38) exports the two functions of `enclosing_types.rs`, `entry_layers` and the six types.
2. [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L98-L124) gets `type_in_front_hover_markdown`. It writes the three paragraphs for the `TypeInFront` of its path: `entity_hover_markdown` with the answers of `entity_keyword` and `entity_description` (lines 579 to 586), and the third paragraph by the `form`. It returns `None` for a name without an entity, as the arm does today. The arm of `EntityNameWrapper` calls it if the parent is `EntityNameWrapperParent::TypeInFront`, before line 112. A new arm for `IsographResolutionNode::Starred` calls it with the parent of the node.
3. [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L137-L141) gets an arm for `IsographResolutionNode::LayerNameWrapper`. With the parent `LayerNameWrapperParent::IntroducedNameSlot`, it calls `introduced_name_hover_markdown` with the name and with the name of the `TypeInFront` two parents further out. With the parent `LayerNameWrapperParent::Selection`, it calls `entry_hover_markdown`. A new arm for `IsographResolutionNode::Stays` calls `entry_hover_markdown` too. Both find the index of the entry by the location of the node, as `argument_index` does for an argument ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L349-L353)). The three nodes leave the list of `None` (lines 204 to 258), where [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) puts them. `Block`, `TypeInFront`, `IntroducedNames` and `IntroducedNameSlot` stay in it.
4. [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L514-L577) gets `entry_hover_markdown`. For a name, it calls `enclosing_types` and `introducing_type`, returns `None` without an item, and writes the first line from `type_name` and `alias`. With `alias: None`, the line ends with `of this field` or ``of this `fn` `` by the declaration at the root of the path. It gets the field and the details from `selection_hover` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L307-L322)). The type is `SelectionDetails.type_`, and the answer of `field_type` without details, as `selection_hover_markdown` reads it (lines 523 to 530 and 554 to 558). The name of the field is the text of `written_field_name` ([field_key.rs](../../../crates/isograph_compiler/src/field_key.rs#L35-L45)). It calls `entry_layers` with the type, the enclosing types and `Selection.entries`, and takes the layer whose `entry` is the index. For the part of the type that starts at this layer, it takes the first type argument once for each layer before it ([iso_type.rs](../../../crates/iso_types/src/iso_type.rs)).
5. The PR adds the folder `crates/isograph_cli/tests/fixtures/lsp/hover-types-in-front-and-entries` with `model.iso.input`, which declares the struct `Pet`, and `view.ts.input`. The second file declares the two fields as below, as [view.ts.input](../../../crates/isograph_cli/tests/fixtures/lsp/wrap-in-field/view.ts.input) declares its fields. It holds the literal of "The texts" and the three literals of "Tests and demo", and one `textDocument/hover` request for each position that "Tests and demo" lists, as [main.ts.input](../../../crates/isograph_cli/tests/fixtures/lsp/built-in-hovers/main.ts.input) has them. `scripts/regenerate-lsp-fixtures.sh` writes `responses.expected` and the `*.expected` files.

```ts
export const name = iso(`field Pet.name to Async<Result<String>>`)(f);
export const microchip = iso(`field Pet.microchip to Option<Async<String>>`)(f);
```

No docs page changes, because [workflow.md](../../../docs-website/docs/workflow.md#L76) says that the language server provides hover and lists no text. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. `resolve_position` and `resolve_position_macros` do not change, because hover reads only the node that `resolve_offset` returns.

## Tests and demo

The fixture `lsp/hover-types-in-front-and-entries` is the test, and each request shows one behavior.

- The five positions of "The texts" show the five texts.
- `*await` before `microchip` in `field Pet.Later => { later: Cell* Async(*await) { *await *_ microchip } }` shows the first line that ends with ``at `later` ``, and `Cell` in it shows `entity **Cell**` with the paragraph of a starred type.
- `*await` in `field Pet.NoType => { *await name }` shows no hover, because no type introduces the name.
- The first `*await` in `field Pet.NoLayer => Async(*await) Result* { *await *await name }` shows only its first line, because `name` has one `Async` layer.

No file of a demo changes. [PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx#L4-L9) has `Async(*await) Result(*catch)` and two fields with entries since [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), and [PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L4-L11) has `Async* Result*`, so the editor shows four of the five texts in the demo. No declaration of a demo has a `*_`, and the fixture shows that text.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
scripts/regenerate-lsp-fixtures.sh
./scripts/check-git-status.sh && ./scripts/check-file-names.sh
pnpm run format-prettier
```

## Depends on

- [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), for the nodes `TypeInFront`, `Starred`, `LayerNameWrapper` and `Stays`, whose paths lead to the `TypeInFront` or to the `Selection`, and for the spans of a name and of an entry, which contain the star.
- [pr-entry-validation.md](./pr-entry-validation.md), which is not on `i2`, for `EnclosingType`, `enclosing_types` and `entry_layers`. It depends on [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) and on [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md). This PR reads no fact of the first one, and of the second one only the entity `Cell` of the fixture.

It does not depend on [pr-stays-entry.md](./pr-stays-entry.md). The starred form, `*_` and the rule that a layer with `*_` stays at its field are in the two files above.

## Approval

A subagent that did not write the PR reviews it, and the owner does not approve it. By "Landing" in `AGENTS.md`, a change that is not core and not particularly complicated needs no approval, and this PR changes only the text of hover and the visibility of six types and three functions of the compiler. The texts are a design of this file, and the owner approves this file before the build.

## Decisions needed before the build

### The owner decides

1. Does the first line of an entry say where the type that introduced its name stands? This file is written with it, and with the four endings of "The texts". The planning of this PR had no text for a type after the `=>` of a `fn`, so the two endings for a `fn` are new here. Without the place, the first line is ``name `*await` of `Async` ``, `EnclosingType` gets no `alias`, and change 4 reads no declaration.

### Built as written

- The hover of a type in front, of an introduced name, of an entry and of `*_` is one PR. Changes 2 and 3 without `entry_hover_markdown` need only [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), so they can be a PR of their own before the validation.
- A layer is shown as the part of the type that starts at it. For the outermost layer, that is the whole type. The other option shows only the name of the entity of the layer.
- The hover reads no fact about whether a type can stand in front of a selection set. A type with the error of rule 2 of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md), such as an enum `Stay` of the project, gets the same third paragraph.
- An entry whose layer is of another type than the one that introduced its name shows that layer, and the error of rule 4 of [pr-entry-validation.md](./pr-entry-validation.md) says the rest.
- The compiler exports `enclosing_types` and `entry_layers`, and the language server writes the text from them. `selection_hover` is the other way, in which a function of the compiler returns the facts of one hover.
- The names of the functions and of the field and the texts are proposals.
