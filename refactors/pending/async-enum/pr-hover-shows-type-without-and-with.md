# Hover shows the type without and with a type in front of a selection set or an entry before a field

not behavior-preserving

Only hover changes. Three hovers of [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md) keep their text and get a block of the host language below it. No error, no generated file and no run-time behavior changes. Nothing in this file is built, and nothing has run.

This file uses the names `TypeInFront`, `types_in_front`, `EnclosingType`, `enclosing_types` and `TypeOfBlock`, as that file does. [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) changes while this file is written, so this file says what it reads of that PR and links it for the names.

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

The hover of a type in front, on its name or on its star, ends with the type of its block without this type and with it. The hover of an introduced name ends with the same two types. The hover of an entry with a name ends with the type that the reader gets at that field without this entry and with it. The hover of `*_` does not change, because a `*_` removes no layer and both types would be equal.

Each text below is the fenced block that follows the text of the first PR. A line that starts with `// on` says where the cursor is and is no part of the text.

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

- The language of the fence is `HostLanguage::MARKDOWN_LANGUAGE`, as in the hover of a top-level `fn` ([hover.rs](../../../crates/isograph_lsp/src/hover.rs#L311-L317)).
- The text of a type is what the compiler generates for `data`: each key is `readonly`, and the keys are ordered by name. The types above show the shape. The exact text is the one that `item_type` returns after [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), and it can contain the name of a generated type, such as `Pet__name__output_type`, as the hover of a top-level `fn` does today. The fixture records it.
- The two lines `// without …` and `// with …` hold the text of the type in front or of the entry as the author wrote it. For an entry, the alias of the selection and `: ` stand before each type.
- A hover shows no fenced block if the reader selection set of its declaration has an error, or if the host language returns an error for one of the two types. It then shows the text of the first PR alone.

### The signatures

No memo is new, and no memo changes.

```rust
// crates/isograph_compiler/src/host_language.rs, in `HostLanguage`
// `field` is the declaration that the item is in, and `None` in a top-level `fn`
fn reader_item_type<TProfile: CompilationProfile<HostLanguage = Self>>(db: &IsographDb<TProfile>, client: ClientId, field: Option<SelectableKey>, item: &ReaderSelectionItem<VariableName>) -> DiagnosticResult<String>;
// crates/typescript_artifacts/src/param_type.rs
pub fn reader_item_type_text<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, field: Option<SelectableKey>, item: &ReaderSelectionItem<VariableName>) -> DiagnosticResult<String>;
// crates/isograph_compiler/src/selectable_for_path.rs
// the declaration and the reader item of the selection set that a type stands in front of, and of one selection
pub fn reader_item_of_block<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, literal: LiteralId, block: &TypeInFrontParent<'_>) -> Option<(Option<SelectableKey>, ReaderSelectionItem<VariableName>)>;
pub fn reader_item_of_selection<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, literal: LiteralId, selection: &SelectionPath<'_>) -> Option<(Option<SelectableKey>, ReaderSelectionItem<VariableName>)>;
// crates/isograph_compiler/src/field_declaration.rs
// a copy of the item of a block without the type at `index`, in which no layer is removed by that type
pub fn without_type_in_front(block: &ReaderSelectionItem<VariableName>, index: usize) -> ReaderSelectionItem<VariableName>;
// a copy of the item of a selection in which the layer of the entry at `entry` is not removed
pub fn without_entry(selection: &ReaderSelectionItem<VariableName>, entry: usize) -> ReaderSelectionItem<VariableName>;
// crates/isograph_lsp/src/hover.rs
// `written` is the text of the type in front or of the entry; `alias` is `Some` for an entry
fn two_types_markdown<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, field: Option<SelectableKey>, written: &str, alias: Option<SelectionName>, without: &ReaderSelectionItem<VariableName>, with: &ReaderSelectionItem<VariableName>) -> Option<String>;
```

This PR reads three facts of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md):

- The reader selection set of a block holds the types in front of it, in written order.
- Each layer of a reader selection says which type in front removes it, as the `removed_by` of `entry_layers` does, and which entry is for it.
- `item_type` writes the type of a block with the layer of each type in front around the object, and the type of a selection without the layers that are removed.

The three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) for the calls of `selectable_reader_selection_set(db, client, field)` and of `anonymous_field(db, client, text)` in the two functions of `selectable_for_path.rs`:

- Does the caller use everything that it gets? It does not. It gets the reader items of the whole declaration and returns the one of the block or of the selection under the cursor. The hover of a top-level `fn` reads `anonymous_field` whole for the same reason, to print a type of the host language.
- Does the caller need one item? It needs one block or one selection, and no memo returns the reader item of one.
- If another part of the definition is broken, does the caller still get its answer? It does not. Both memos return an error if any selection of the declaration has one, and the hover then has no fenced block.

### An example from start to end

The cursor is on `Async` in `Async(*await)`.

1. `hover_markdown` gets the text of the first PR from `type_in_front_hover_markdown`.
2. It calls `reader_item_of_block(db, literal, parent)` with the parent of the `TypeInFront`, which is the field declaration. The function gets the key of `Pet.PetDetails` and the answer of `selectable_reader_selection_set`, and returns the key and the whole selection set as a `ReaderSelectionItem::SelectionSet`. Its types in front are `Async` and `Result`.
3. `Async` is at index 0. `without_type_in_front(item, 0)` returns a copy whose types in front are `Result`, and in which the `Async` layer of `name` and the one of `microchip` are not removed.
4. `two_types_markdown` calls `HostLanguage::reader_item_type` for the copy and for the item. The implementation for TypeScript calls `item_type` and prints each result.
5. The author gets the three paragraphs of the first PR and the first fenced block of "The texts".

## Why

The text of the first PR says which layer an entry is for. It does not say what the component gets, and the type of `data` is in a generated file that the author has to open. [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#hover) states that hover shows the type without and with the item under the cursor. Both types come from the function that writes the generated type, so the hover and the generated file agree.

## Changes

The line numbers are those of commit 783b8f6448 on `i2`, before the PRs that this one depends on are built.

1. [host_language.rs](../../../crates/isograph_compiler/src/host_language.rs#L106-L111): the trait `HostLanguage` gets `reader_item_type` after `loadable_function_type`. [lib.rs](../../../crates/isograph_extract_typescript/src/lib.rs#L67-L74) implements it for `TypeScriptHostLanguage` with a call of `reader_item_type_text`. `TestHostLanguage` ([test_profile.rs](../../../crates/isograph_compiler/src/test_profile.rs#L86-L93)) and `InHost` ([watch.rs](../../../crates/isograph_cli/src/watch.rs#L847-L854)) return an empty string, as their `loadable_function_type` does.
2. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L144-L170) gets `reader_item_type_text`. It calls `item_type` with `TypeOwner::Field(field)`, or with `TypeOwner::Loadable` for `None` ([imports.rs](../../../crates/typescript_artifacts/src/imports.rs#L54-L58)), and with a new `ModuleImports`. It prints the result with `swc::type_text`, as `loadable_function_type_text` does ([loadable.rs](../../../crates/typescript_artifacts/src/loadable.rs#L119-L134)). [lib.rs](../../../crates/typescript_artifacts/src/lib.rs#L33) exports it.
3. [selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L214-L298) gets the two functions and one private function that returns the reader item at a `SelectionItemParent`. That function follows the parents of the path, as `item_record` does in these lines, and goes down the reader items from the root by the same steps. The root of a field declaration is the answer of `selectable_reader_selection_set` for the key of `declared_parent` and `field_key` (lines 381 to 388). The root of a top-level `fn` is the `selection` of the answer of `anonymous_field` ([anonymous_field.rs](../../../crates/isograph_compiler/src/anonymous_field.rs#L13-L36)). An alias leads to the item with that key. A selection set after an alias and a block lead into the selection set of the item. The braces of a field lead into its `SelectedTarget::Body`, an arm of a `match` into the arm of that variant, a `when` into the selection set of its `ReaderVariant`, and a nested `fn` into the `selection` of its `ReaderLoadable` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L111-L190)). The function returns `None` if a memo returns an error or a step finds no item. `reader_item_of_block` returns the item of the selection set of a `TypeInFrontParent`, and wraps the selection set of a field declaration in `ReaderSelectionItem::SelectionSet`. [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L129) exports both functions.
4. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L111-L122) gets `without_type_in_front` and `without_entry`, and [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L74) exports them. `without_type_in_front` removes the type at `index` from the types in front of the block. It then visits each selection in the tree of the block and sets to "not removed" each layer that this type removes. A layer says which type removes it by a `block` that counts from its own selection and by the `index` of the type, so the function counts the selection sets with types in front between the block and the selection, and does not go into a nested `fn`. `without_entry` sets to "not removed" the layer whose entry is `entry`. Neither function corrects another index of the copy, because the printing reads only whether a layer is removed.
5. [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L311-L317) gets `two_types_markdown`. It calls `TProfile::HostLanguage::reader_item_type` for both items and returns `None` if one of the two is an error. Otherwise it returns the fence with the two comment lines and the two types. The arms of the first PR for the name of a type in front, for `Starred` and for a `LayerNameWrapper` in the parentheses call `reader_item_of_block`, `without_type_in_front` with the position of the `TypeInFront` in `types_in_front`, and `two_types_markdown`. The arm for a `LayerNameWrapper` before a field calls `reader_item_of_selection`, `without_entry` and `two_types_markdown` with the alias of the selection. Each arm appends the fence to the text of the first PR, and appends nothing for `None`.
6. `scripts/regenerate-lsp-fixtures.sh` writes the fenced blocks into `responses.expected` of the fixture `lsp/hover-types-in-front-and-entries` of the first PR. Its requests are at the positions of this PR, so the PR adds no fixture.
7. [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#L183) says what the trait `HostLanguage` decides, and the sentence gets "and how the type of a selection is written in hover".

The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. `HostLanguage` is no part of the API for plugins, so `plugin-api.md` and `writing-a-plugin.md` stay as they are.

## Tests and demo

- The fixture `lsp/hover-types-in-front-and-entries` shows the three fenced blocks of "The texts", the unchanged hover of `*_`, and the two types of a block after an alias for its literal with `later: Cell* Async(*await) { … }`.
- A test in `field_declaration.rs` asserts that `without_type_in_front` at index 0 of `=> Async* { name, later: Async* { name } }`, with `name` of the type `Async<String>`, leaves the `Async` layer of the first `name` not removed and the one under `later` removed. It shows that the function compares the `block` of a layer and not only the `index`.
- A test in `selectable_for_path.rs` asserts that `reader_item_of_selection` returns the item of `name` for a selection inside an arm of a `match` inside a nested `fn`.

No file of a demo changes. [PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx#L4-L9) and [PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L4-L11) have types in front and entries since [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), so the editor shows the two types in the demo.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
scripts/regenerate-lsp-fixtures.sh
./scripts/check-git-status.sh && ./scripts/check-file-names.sh
pnpm run format-prettier
```

## Depends on

- [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md), which is not on `i2`, for the arms, the texts and the fixture.
- [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), which is not on `i2`, for the three facts of "The signatures". It depends on every PR of the minimum before it in [enum-block-prs.md](./enum-block-prs.md).

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It is no core library. It adds a function to the trait `HostLanguage`, which every host language implements, and it reads the reader selection set of a whole declaration for one hover, which the first question of pico.md answers with no.

## Decisions needed before the build

### The owner decides

1. Does the text of the first PR stay above the two types? This file is written with it. [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#hover) shows only the two types. Without the text, each arm of change 5 returns the fence alone where it has one, and the text of the first PR where it has none.
2. How is a type printed? This file is written with the text that the compiler generates, with `readonly`, with the keys ordered by name and with the names of generated types. [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#hover) shows the keys in written order, without `readonly`, and with the names of the types of the iso language. That form needs a printer of its own in place of changes 1 and 2, and the hover and the generated file can then differ.

### Built as written

- The introduced name shows the two types of its type in front, because the name cannot be taken away without the type. The other option keeps only the text of the first PR there.
- The hover reads the reader selection set of the whole declaration and shows no fenced block while one selection of the declaration has an error. The other option is a memo that returns the reader item of one block, which `reader_selection_set` does not offer today.
- The type without a type in front is printed from the copy also where the literal without that type has an error. Without `Cell*`, a layer inside the cell can be removed there, which rule 8 of [pr-entry-validation.md](./pr-entry-validation.md) forbids.
- The two lines `// without …` and `// with …` are comments of TypeScript inside the fence. The other option is a line of Markdown before each of two fences, which is right for every host language.
- `TestHostLanguage` and `InHost` return an empty string, so their hover has an empty fence, as it has for a top-level `fn`.
- The PR adds no fixture and changes the one of the first PR.
- The names of the functions are proposals.
