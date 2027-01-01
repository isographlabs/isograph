# Each entry before a field is validated against the types in front of the selection sets around it and the type of its field

not behavior-preserving

A literal that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) accepts can get one of the errors of this PR, and a literal without `*` gets the errors of today. No generated file, no plan and no run-time behavior changes.

## What

### What is enforced

The rules use four terms.

- The layers of the type of a field are each `Cell`, each enum with exactly one type argument and each list in it, from the outside in, up to the first other type. A field without `to` has no layer.
- A starred type removes every layer of its type from each field in its selection set. If several selection sets around a field have the type in front of them, the nearest one decides.
- The entries of a field are for the layers that no starred type removes and that are no lists. The entry nearest to the field is for the outermost of these layers, and each further entry is for the next one.
- An entry with a name removes its layer. A layer stays at its field if its entry is `*_` or if it has no entry.

```tsx
// Pet.nickname: Async<Result<Option<String>>>. Its layers are `Async`, `Result` and `Option`.
// `Result*` removes `Result`. `*await` is for `Async` and removes it. `*_` is for `Option`, which stays.
export const PetCard = iso(`field Pet.PetCard => Result* Async(*await) { *_ *await nickname }`)(({ data }) => …);
```

This PR does not check a type in front of a selection set by itself, which [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) does.

1. The name of an entry is introduced by a type in front of a selection set around the field.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { *await name }`)(({ data }) => …);
   // Error at `*catch`: No block around this selection introduces the name `*catch`.
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { *catch name }`)(({ data }) => …);
   ```

2. An entry inside a nested `fn` uses only a name that a type inside that `fn` introduces.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => { load: fn() => Async(*await) { *await name } }`)(({ data }) => …);
   // Error at `*await`: A block outside of this `fn` introduces `*await`. A nested `fn` cannot use a name of a block around it.
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { load: fn() => { *await name } }`)(({ data }) => …);
   ```

3. Each entry of a field has a layer, so a field has at most as many entries as its type has layers that are left.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => Async(*await) Result(*catch) { *catch *await name }`)(({ data }) => …);
   // Error at the first `*catch`: No layer is left at `name` for `*catch`.
   export const PetCard = iso(`field Pet.PetCard => Async(*await) Result(*catch) { *catch *catch *await name }`)(({ data }) => …);
   ```

4. The layer of an entry with a name is a layer of the type that introduced the name.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => Result(*catch) { *catch *_ name }`)(({ data }) => …);
   // Error at `*catch`: `*catch` is introduced by `Result`, and the layer at its position is `Async`. The entry nearest to `name` is for its outermost layer.
   export const PetCard = iso(`field Pet.PetCard => Result(*catch) { *catch name }`)(({ data }) => …);
   ```

5. If several types around a field introduce one name, an entry with that name refers to the one in front of the nearest selection set, and to the first one if they stand in front of one selection set.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => Result(*x) { later: Async(*x) { *x name } }`)(({ data }) => …);
   // Error at `*x`: `*x` is introduced by `Result`, and the layer at its position is `Async`. The entry nearest to `name` is for its outermost layer.
   export const PetCard = iso(`field Pet.PetCard => Async(*x) { later: Result(*x) { *x name } }`)(({ data }) => …);
   ```

6. An entry does not use a name of a type if a nearer selection set has the same type starred in front of it.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { later: Result* { *await name } }`)(({ data }) => …);
   // Error at `*await`: The nearest block with `Async` has `Async*`, which removes every layer of `Async` from this selection, so `*await` has no layer to remove.
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { later: Async* { *await name } }`)(({ data }) => …);
   ```

7. If a type stands in front of one selection set both starred and with a name, the star removes every layer of the type, and an entry with the name has no layer of that type.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => Async* Result(*catch) { *catch name }`)(({ data }) => …);
   // Error at `*await`: `*await` is introduced by `Async`, and the layer at its position is `Result`. The entry nearest to `name` is for its outermost layer.
   export const PetCard = iso(`field Pet.PetCard => Async* Async(*await) { *await name }`)(({ data }) => …);
   ```

8. An entry removes a layer that is inside a `Cell` only if a `Cell` removes that `Cell` and stands before the type of the entry, in front of the same selection set or of one further out.

   ```tsx
   // Pet.name: Cell<Async<Result<String>>>
   export const PetCard = iso(`field Pet.PetCard => Cell* Async(*await) { *await name }`)(({ data }) => …);
   // Error at `*await`: `*await` cannot remove a layer of `name`, because the `Cell` of `name` is around it, and no `Cell` before `Async` removes that cell. Write `Cell*` before `Async` in front of the selection set.
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { *await name }`)(({ data }) => …);
   ```

9. A starred type removes a layer that is inside a `Cell` under the same condition.

   ```tsx
   // Pet.name: Cell<Async<Result<String>>>
   export const PetCard = iso(`field Pet.PetCard => Cell* Async* { name }`)(({ data }) => …);
   // Error at `name`: `Async*` cannot remove a layer of `name`, because the `Cell` of `name` is around it, and no `Cell` before `Async` removes that cell. Write `Cell*` before `Async` in front of the selection set.
   export const PetCard = iso(`field Pet.PetCard => Async* { name }`)(({ data }) => …);
   ```

10. Rules 8 and 9 hold also if the layer inside the `Cell` is a `Cell`, so a `Cell` inside a `Cell` that stays cannot be removed.

    ```tsx
    // Pet.name: Cell<Cell<String>>
    export const PetCard = iso(`field Pet.PetCard => Cell* { name }`)(({ data }) => …);
    // Error at `*live`: `*live` cannot remove a layer of `name`, because the `Cell` of `name` is around it, and no `Cell` before `Cell` removes that cell. Write `Cell*` before `Cell` in front of the selection set.
    export const PetCard = iso(`field Pet.PetCard => Cell(*live) { *live *_ name }`)(({ data }) => …);
    ```

The rules hold in each place where a type can stand in front of a selection set. In rule 2, the valid literal has its types after the `=>` of a `fn`, and they are inside that `fn`.

### Where the facts come from

No memo is new. The PR adds three plain functions that each return one fact, and one function that reports the errors.

```rust
// crates/isograph_compiler/src/enclosing_enums.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FnBetween { NoFn, NestedFn } // `NestedFn` if a nested `fn` stands between the type and the selection
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EnclosingEnum {
    pub enum_name: EntityName,
    pub introduced: Option<LayerName>, // `None` for a starred type
    pub block: usize, // 0 for the nearest selection set around the selection that has types in front of it
    pub index: usize, // the position of the type in front of its selection set
    pub fn_between: FnBetween,
}
pub(crate) fn enclosing_enums(selection: &SelectionPath<'_>) -> Vec<EnclosingEnum>;
// crates/isograph_compiler/src/type_layers.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layer<TEnum = EntityName, TCell = ()> { Cell(TCell), Enum(TEnum), List }
pub(crate) fn type_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &IsoType) -> Vec<Layer>;
// crates/isograph_compiler/src/entry_layers.rs; each struct has #[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EnumOfBlock { pub block: usize, pub index: usize } // the `block` and the `index` of an `EnclosingEnum`
pub(crate) struct CellLayer { pub entry: Option<usize>, pub removed_by: Option<EnumOfBlock> } // `entry` is an index in `Selection.entries`
pub(crate) struct EnumLayer { pub entity: EntityName, pub entry: Option<usize>, pub removed_by: Option<EnumOfBlock> }
pub(crate) fn entry_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &IsoType, enclosing: &[EnclosingEnum], entries: &[WithSpan<LayerEntry>]) -> Vec<Layer<EnumLayer, CellLayer>>;
// crates/isograph_compiler/src/validation/entries_before_field.rs
#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum EntryError {
    #[strum(to_string = "No block around this selection introduces the name `*{0}`.")]
    Unknown(LayerName),
    #[strum(to_string = "A block outside of this `fn` introduces `*{0}`. A nested `fn` cannot use a name of a block around it.")]
    OutsideFn(LayerName),
    // each of the four below has #[strum(transparent)]
    RemovedByStar(RemovedByStarError),
    NoLayer(NoLayerError),
    OtherEnum(OtherEnumError),
    LeavesCell(LeavesCellError),
}
// each struct below has #[derive(Clone, Debug, PartialEq, Eq)], and the first three also derive_more::Display
#[display("The nearest block with `{enum_name}` has `{enum_name}*`, which removes every layer of `{enum_name}` from this selection, so `*{entry}` has no layer to remove.")]
pub(crate) struct RemovedByStarError { pub entry: LayerName, pub enum_name: EntityName }
#[display("No layer is left at `{field}` for `{entry}`.")]
pub(crate) struct NoLayerError { pub entry: LayerEntry, pub field: SelectionName }
#[display("`*{entry}` is introduced by `{introducing}`, and the layer at its position is `{found}`. The entry nearest to `{field}` is for its outermost layer.")]
pub(crate) struct OtherEnumError { pub entry: LayerName, pub introducing: EntityName, pub found: EntityName, pub field: SelectionName }
// `entry` is `None` if a starred type removes the layer
pub(crate) struct LeavesCellError { pub entry: Option<LayerName>, pub enum_name: EntityName, pub field: SelectionName, pub cell_field: SelectionName }
pub(crate) fn entry_errors<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

Each variant of `EntryError` has one payload, and a message with several parts is the `Display` of a struct, as `ParseError::Expected(ExpectedFound)` has it ([parse_error.rs](../../../crates/isograph_parser/src/parse_error.rs)). `field` is the name of the field as the selection writes it. The `Display` of `LeavesCellError` is written by hand, as the one of `Expectation` is, because its message starts with the entry or with the starred type. In the message of rule 8, `*await` is `entry`, the first `name` is `field`, the second `name` is `cell_field`, and `Async` is `enum_name`.

#### `enclosing_enums` returns the types in front of the selection sets around one selection

- The types of the nearest selection set are first, the types of one selection set are in written order, and the types after the `=>` of the field declaration are last. A top-level `fn` has no field declaration around it, so its result ends with the types of the `fn`.
- A type that introduces a name gives one item for each name that parsed, and a starred type gives one item with `introduced: None`.
- Each type that stands outside a nested `fn` around the selection has `NestedFn`. The types after the `=>` of a `fn` are inside that `fn`, so they have `NoFn` for the selections of its selection set.
- `entry_errors` reads it for rules 1, 2, 5 and 6, and passes it to `entry_layers`. An entry with a name refers to the first item that introduces the name and has `NoFn`. Rule 1 is the error if no item introduces the name, and rule 2 is the error if only an item with `NestedFn` does. For rule 6, the items with `NoFn` and the `enum_name` of the item to which the entry refers count, and of these the ones of the nearest selection set. The entry has the error if one of them is starred and their `block` is smaller than the `block` of the item to which the entry refers.
- These three errors need no type, so `entry_errors` reports them also when the field has an error, and an entry with one of them gets no second error.

#### `type_layers` returns the layers of one type, from the outside in

- The entity `Cell` with one type argument is `Layer::Cell`. An entity for which `entity_keyword` returns `Enum` and that has exactly one type argument is `Layer::Enum` of its name. `Array` is `Layer::List`. The walk goes on in the type argument of each of the three.
- The walk ends at every other type: a struct, another entity without a body, an enum with another number of type arguments, an entity that is not defined and a type parameter.
- It is a plain function, it reads no variant of an enum, and it runs over the type after the type arguments are put in. `entry_layers` is its reader.

#### `entry_layers` returns, for each layer of one field, its entry and the type that removes it

An item of `enclosing` is for a layer if its `enum_name` is the entity of the layer. The entity of a `Cell` layer is `Cell`.

1. It calls `type_layers`.
2. For each `Cell` and each `Enum` layer, it takes the items with `NoFn` that are for the layer, and of these the ones of the nearest selection set. If one of them is starred, the `removed_by` of the layer is the first starred one, and the layer gets no entry.
3. It pairs the entries, from the one nearest to the field outwards, with the `Cell` and `Enum` layers that are left, from the outside in. `entry` is the position of the paired entry. No entry is for a `List`.
4. The `removed_by` of a layer with a name is the item to which the name refers, if that item is for the layer. Every other layer has `removed_by: None` and stays at the field. A `*_` is paired as a name is, and its layer has `removed_by: None`.

- `entry_errors` calls `entry_layers` for each selection with the types around it, so a starred type removes its layers at any depth of the selections, also in the arms of a `match`. `type_layers` returns every layer of a type, so a starred type removes them at any depth of the type, through every other enum and every list.
- Several layers of one type at one field have the same `removed_by`.
- A starred type removes no layer in a nested `fn`, whose items have `NestedFn`, and none inside a type at which the walk ends.
- If the nearest selection set has the type only with a name, a layer without that name stays at its field, and a starred type of a selection set further out does not remove it.
- The first starred item of a type in front of one selection set removes the layers. In `Option* Option* { … }`, the second one removes none.
- `entry_errors` is its reader in this PR. [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) stores its result, and the hover of [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md) prints from it.

#### `entry_errors` reports the errors of one literal

- It is part of `iso_literal_validation_errors`, which returns the errors of one literal. It asks `field_type` for the declared type of one field and `entity_keyword` for the keyword of one entity, and it uses all of each answer.
- An error is at its entry. The error of rule 9 is at the name of the field.
- Rule 3 is the error of an entry without a paired layer, also of a `*_`. A `*_` gets no other error. [pr-stays-entry.md](./pr-stays-entry.md) has everything else about `*_`.
- Rules 4, 5 and 7 are the error `OtherEnum` of a name whose paired layer has `removed_by: None`. `introducing` is the `enum_name` of the item to which the name refers, and `found` is the `entity` of the layer. If the paired layer is a `Cell`, the error is `LeavesCell` instead, which is the second literal of rule 8.
- For rules 8 to 10, it looks at each layer `X` with a `removed_by`, and at each `Cell` layer `C` that is around `X` and inside the selection set of that `removed_by`. These are the `Cell` layers before `X` in the result of `entry_layers`, and the `Cell` layers of each field whose braces the selection is inside, up to that selection set. `X` has the error if `C` has `removed_by: None`, if a selection set with a smaller `block` removes `C`, or if the same selection set removes `C` and the `index` of `C` is greater than the one of `X`.
- For a field around the selection, it calls `entry_layers` with the type, the enclosing types and the entries of that selection. A `block` counts from its own selection, so `entry_errors` adds the number of selection sets with types in front of them between the two selections before it compares.
- The GraphQL plugin declares the object itself as the type of a field with a list of objects ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L383-L391)), so `Root.pets` has no layer, and an entry before it breaks rule 3.

### An example from start to end

```tsx
// Pet.name: Cell<Async<Result<String>>>. Pet.age: Async<Result<Number>>.
export const PetFacts = iso(`
  field Pet.PetFacts => Cell* Async(*await) Result(*catch) {
    *await *catch name
    *catch *catch *await age
  }
`)(({ data }) => …);
```

1. `iso_literal_validation_errors(db, literal)` calls `selectable_declaration_errors`, which calls `entry_errors(db, client, parsed, report)`. It visits the two selections.
2. For both, `enclosing_enums` returns the starred `Cell` with `index` 0, `Async` with `await` and `index` 1, and `Result` with `catch` and `index` 2, all with `block` 0 and `NoFn`. Each entry refers to one of them. For the selection of `name`, `LiteralRecords::selected_field` returns the field `Pet.name`, and `selected_type` returns `Cell<Async<Result<String>>>`.
3. `entry_layers` gets `Cell`, `Enum(Async)` and `Enum(Result)` from `type_layers`. `Cell` is starred, so the `Cell` layer has the `removed_by` of block 0 and index 0, and no entry. The entry nearest to the field is `*catch`, which is paired with the layer `Async`. It refers to `Result`, so the `removed_by` of that layer is `None`. The same holds for `*await` and the layer `Result`.
4. The author gets the error of rule 4 at both entries. At `*catch` the message is `` `*catch` is introduced by `Result`, and the layer at its position is `Async`. The entry nearest to `name` is for its outermost layer. ``
5. For `age`, `*await` and the second `*catch` are paired with a layer of their type. No layer is left for the first `*catch`, and the author gets the error of rule 3 there: ``No layer is left at `age` for `*catch`.``

With `*catch *await name`, the field has no error.

## Why

After the two PRs before it, a name that no type introduces, an entry in the wrong order and an entry too many have no error, and the author learns of them only when [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) removes other layers than the ones that were meant. `entry_layers` is the one function that says which type in front of a selection set removes which layer of a field, and the check, the types and the hover read it. The rules are those of the sections "A starred enum", "Names" and "Which block removes a layer" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), and of "`Cell` and the enums of one block" of [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md).

## Changes

The line numbers are those of commit 5d038e111a on `i2`, before the PRs that this one depends on are built.

1. The PR adds `crates/isograph_compiler/src/enclosing_enums.rs`, with `mod enclosing_enums;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L7-L8). `enclosing_enums` follows the parents of the path, as `declaration_around_item` does ([type_parameter_for_path.rs](../../../crates/isograph_compiler/src/type_parameter_for_path.rs#L328-L346)). It sets `index` where it reads the types of a selection set, because counting the items of its result gives a wrong position when a type has no name or two names. Each type that it finds after a `SelectionItemParent::Loadable` has `NestedFn`.
2. The PR adds `crates/isograph_compiler/src/validation/entries_before_field.rs`, with its `mod` in [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1-L5). `entry_errors` visits each path with `for_each_path_with_records` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L205-L212)). For each `Selection` it calls `enclosing_enums` once, and reports `Unknown`, `OutsideFn` and `RemovedByStar` at `LiteralSpan(entry.location)`. `loadable_errors` (line 280) and `selectable_declaration_errors` (line 738) call it after `undeclared_variable_errors`.
3. The PR adds `crates/isograph_compiler/src/type_layers.rs`, with `mod type_layers;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L34-L35), before `mod type_parameter_for_path;`. `type_layers` knows `Array` and `Cell` with `OpaqueBuiltIn::of_entity`, as `native_type` does ([native_type.rs](../../../crates/typescript_artifacts/src/native_type.rs#L16-L24)).
4. The PR adds `crates/isograph_compiler/src/entry_layers.rs`, with `mod entry_layers;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L8-L9), after `mod entity_definition;`.
5. `entry_errors` goes on for a `Selection` that has an entry or an item of `enclosing_enums` with `NoFn`. It gets the field with `LiteralRecords::selected_field` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L191-L202)) and its type with `selected_type` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L275-L282)). It reports nothing more if the field or its type has an error, because that error is reported where it is written. `selected_type` returns `None` for a field without `to`, and each entry before such a field is `NoLayer`. Otherwise it calls `entry_layers` and reports `NoLayer`, `OtherEnum` and `LeavesCell`. `LayerEntry` in `selections.rs` gets `derive_more::Display`, which prints `*await` and `*_`.
6. The section that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) adds to [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) gets the four terms and the ten rules. `scripts/regenerate-lsp-fixtures.sh` writes the new errors into `responses.expected` of the two fixtures of that PR, for each literal there that has one. No file of a demo and no generated file changes, and the PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. The language server shows the new errors without a change of its own.

## Tests and demo

The tests are in `crates/isograph_compiler/src/iso_type_tests/enum_blocks.rs`, which [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) adds. Each fixture declares its fields with `to`.

- One test for each of the ten rules asserts the message and the text at the span, with the literal of the rule that breaks it.
- One test asserts the error of rule 3 for a `*_` before a field of the type `String`.
- One test asserts no error for `*nonNull *catch *await tags` with `tags` of the type `Async<Result<Array<Option<String>>>>` in `=> Async(*await) Result(*catch) Option(*nonNull) { … }`. It shows that no entry is for the list.
- One test asserts the error of rule 8 at `*await` for `=> Async(*await) Cell* { *await name }`, with `name` of the type `Cell<Async<Result<String>>>`. It shows that the `Cell` stands before the type of the entry. One test asserts no error for the valid literal of rule 8.
- A unit test in `entry_layers.rs` for each of the first five bullets under the steps of `entry_layers` asserts the `removed_by` of each layer.
- A test in `type_layers.rs` asserts that a struct `Page<Async<String>>` has no layer, because no error message shows where the walk ends.

The demo changes no declaration. The entries that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) writes into `PetDetails` and `RevealFunFact`, and the starred types of `PetCard`, have no error, so both demos compile, and that is what the demos show. A project with one of the new errors writes no generated file, so a demo cannot hold one, and the tests show the errors.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/check-git-status.sh && ./scripts/check-file-names.sh
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test && pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test
```

## Depends on

- [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md), which is not on `i2`. This PR reads its `Block`, `BlockEnum`, `BlockEnumForm`, `SelectableDeclaration.enums`, `Selection.entries` and `LayerEntry`.
- [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md), which is not on `i2`, for the file `enum_blocks.rs` of the tests. This PR calls no function of it.
- [pr-cell-is-a-built-in-type.md](./pr-cell-is-a-built-in-type.md), which is not on `i2`, for the entity `Cell` of `built_ins.iso` and for `OpaqueBuiltIn::Cell`. A type with a `Cell` layer can be declared only after it, so rules 8 to 10 need it. Changes 1 and 2 do not.
- It depends on no PR for `_`. This file is written with the types that are on `i2`. There, the type of a field is an `IsoType`, and a field without `to` has none. If [opaque-type-underscore.md](./opaque-type-underscore.md) lands first, `type_layers` and `entry_layers` take the type that it gives a field, and the walk also ends at a `_`.
- Each field of the GraphQL plugin is an `Async<Result<…>>` since commit 11962750b3, which is on `i2`.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts. It changes no core library.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- The owner can overrule rule 5. The other option is an error at the second type, in [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md).
- The owner can overrule rule 7. The other option is an error at the type in front of the selection set.
- The owner can overrule the place of the error of rule 9. [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) gives the place of the error only for an entry.
- The owner can overrule rule 10. Item 3 of "Not decided" in [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) has the other option.
- A type that breaks rule 2 of [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md), such as an enum `Stay` of the project, removes the layers of its entity in this check as every other type does. It has the error of that PR, and its entries get no second error.
- A `match` on a layer that a type in front of a selection set removes is not reported. [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) reports it, because nothing is removed before it.
- A layer of another enum than `Async`, `Result` and `Option`, such as `Access`, is a `Layer::Enum`, and an entry with a name at it breaks rule 4.
- The walk of `type_layers` ends at an enum with more than one type argument, and at a type parameter that is left in the type, such as `T` in `field<T> Page<T>.First`.
- The message of rule 3 has one sentence also for a field without `to`. [opaque-type-underscore.md](./opaque-type-underscore.md) gives it a second sentence there, which needs `field_writes_to`.
- `Layer` has a second type parameter for what a `Cell` layer holds, and `CellLayer` and `EnumLayer` repeat `entry` and `removed_by`.
- The messages say "block" for a selection set with types in front of it, as [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) does.
- The names of the types, the functions and the variants and the texts of the messages are proposals.
