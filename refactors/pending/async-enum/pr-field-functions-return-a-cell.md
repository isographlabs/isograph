# The function of a field whose type starts with `Cell` returns the cell, and TypeScript checks it

not behavior-preserving

This PR is not built. It starts from the commit "The fields of the GraphQL plugin and of the presidents demo declare `Cell`" ([pr-field-types-start-with-cell.md](./pr-field-types-start-with-cell.md), 9f0e9e59f6 in the worktree `fields-declare-cell`) and from the commit of the entry validation ([pr-entry-validation.md](./pr-entry-validation.md), dad126dc05 in the worktree `entry-validation`). Neither is on `i2` yet, and nothing in this file has run.

The function of a field with `to Cell<…>` returns the cell itself. This is `President.funFact` of `demos/presidents`, before and after.

```ts
// demos/presidents/src/data-layer/fields.ts
// field President.funFact(cache: ResponseCache @global) to Cell<Async<Result<String>>> @disposable
// loaded(wrapper) is a ReadonlyCell<Async<Result<string>>>.

// before
return [latestRecord(loaded(wrapper)), cancel];
// after
return [applyDirectly(loaded(wrapper)), cancel];
```

`iso` demands the cell, so TypeScript reports a function that returns something else. This is the overload of `iso` for the same field, before and after.

```ts
// demos/presidents/src/__isograph/iso.ts
// before
<
  F extends (
    input: President__funFact__param,
  ) => ItemCleanupPair<ConstructedField<Async<Result<string>>>>,
>(
  field: F,
) => F;
// after
<
  F extends (
    input: President__funFact__param,
  ) => ItemCleanupPair<ConstructedField<ReadonlyCell<Async<Result<string>>>>>,
>(
  field: F,
) => F;
```

Before this PR, the function of the author ran the selections below the field on each value of its cell, with `latestRecord`. After it, the function only returns the cell, and the runtime runs those selections on each value, with one new function that a step of the generated plan calls.

## What

### What changes for an author

1. The function of a field returns a value of the type after `to`. For `to Cell<Async<Result<String>>>` that is `applyDirectly(cell)` with a `ReadonlyCell<Async<Result<string>>>`. `latestRecord(cell)` is a TypeScript error there, because its record is the value in the cell.

2. Braces and a `match` after a field are on the type of the field without the `Cell` layers that a type in front of a selection set removes. Nothing goes into a cell that stays.

   ```tsx
   // Root.pet: Cell<Async<Result<Option<Pet>>>>

   // Valid. `Cell*` removes the cell, and the `match` is on the `Async`.
   // data.pet: ReadonlyCell<{ kind: 'Async.Pending'; value: {} } | { kind: 'Async.Ready'; value: {} }>
   export const PetPage = iso(`field Root.PetPage(id: String) => Cell* { match pet(id) { Pending => {} Ready => {} } }`)(({ data }) => …);

   // Error at `pet`: `pet` has type `Cell<Async<Result<Option<Pet>>>>`, and `Cell<Async<Result<Option<Pet>>>>` is an opaque entity, so it has no variants to match.
   export const PetPage = iso(`field Root.PetPage(id: String) => { match pet(id) { Pending => {} Ready => {} } }`)(({ data }) => …);
   ```

   ```tsx
   // Root.favoritePet: Cell<Pet>. Pet.name: Cell<Async<Result<String>>>.

   // Valid. data.favoritePet: ReadonlyCell<{ name: ReadonlyCell<Async<Result<string>>> }>
   export const HomePage = iso(`field Root.HomePage => Cell* { favoritePet { name } }`)(({ data }) => …);

   // Error at `name`: Field `Cell<Pet>.name` is not defined.
   export const HomePage = iso(`field Root.HomePage => { favoritePet { name } }`)(({ data }) => …);
   ```

   Before this PR, both literals without `Cell*` are valid, because braces and a `match` go through each `Cell` at the outside of the type of a field with a function.

3. The rule holds at every place where braces or a `match` stand, which is after a field and after an arm of a `match`. With `Pet.shelter: Option<Cell<Kennel>>`, `=> Cell* { match shelter { None => {} Some => { number } } }` is valid, and without `Cell*` the author gets ``Field `Cell<Kennel>.number` is not defined.`` at `number`.

4. A member of a struct follows the same rule, because a member is a field. With `struct SillyPet { mood: Cell<SillyMood> }`, `=> Cell* { sillyPet { mood { when Hungry { wants } } } }` is valid, and `data.sillyPet.mood` is a `ReadonlyCell<{ Hungry: { wants: string } | null }>`. Before this PR, braces on such a member are on the `Cell` with and without `Cell*`.

5. A `Cell` in front of a selection set around a nested `fn` removes nothing inside the `fn`, as for every type in front. `=> Cell* { load: fn() => match pet(id) { … } }` has the error of item 2, and `load: fn() => Cell* { match pet(id) { … } }` is valid.

What does not change:

- A selection without braces gives the value of the field, which is the cell. No `Cell` in front of a selection set acts before [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), so a reader with `Cell*` gets the cell at the field, as before this PR, and every component keeps its `useCell`.
- Braces on a type with an enum layer are on that type, as today. `=> Cell* { pet(id) { name } }` is the error ``Field `Async<Result<Option<Pet>>>.name` is not defined.`` [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) makes `=> Cell* Async* Result* Option* { pet(id) { name } }` valid.
- A field that is declared on `Cell<T>` can be selected in braces on a cell that stays, as today.
- Braces on a member whose outermost type is `Array<X>` are on `X`, as today.
- A field of the GraphQL plugin with a list of objects, such as `Root.pets`, declares the type `Pet` of one item and no `Cell`, and its function handles its list and its cell itself, as today. The owner has put the rules for lists aside.

### What the runtime gets

`@isograph/runtime` gets two exports that a generated plan calls. Authors do not call them.

```ts
// libs/isograph-runtime/src/executionPlan.ts

/**
 * The function of a step whose record is a cell. The nested plan of the step
 * runs on each value that the cell holds, and each reader gets a cell.
 */
export function selectCellValue(
  kinds: ReadonlyArray<`${string}.${string}`>,
): (input: { readonly self: ReadonlyCell<unknown> }) => {
  readonly mergedSelectionSet: <C>(
    constructRecord: (record: unknown) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<ReadonlyCell<C>>;
  readonly readerSelectionSet: <C, T>(
    constructed: ReadonlyCell<C>,
    read: (constructedRecord: C) => T,
  ) => ReadonlyCell<T>;
};

/** The reader that returns the value of one step. */
export function readValue(valueIndex: ValueIndex): Reader;

// libs/isograph-runtime/src/cell.ts. `index.ts` does not export it.
export function constructLatest<T, C>(
  cell: ReadonlyCell<T>,
  construct: (value: T) => ItemCleanupPair<C>,
  isSame: (current: T, next: T) => boolean,
): ItemCleanupPair<ReadonlyCell<C>>;
```

- `mergedSelectionSet` returns `constructLatest(self, constructRecord, isSame)`. `constructLatest` subscribes to `self`, runs `constructRecord` on the value that the cell holds, and returns a cell of the result. Its cleanup ends the subscription and runs the cleanup of the last run.
- When `self` holds a value that is not the same as the one of the last run, `constructLatest` runs `constructRecord` on the new value, sets its own cell and then runs the cleanup of the run before. This is the code of `constructLatest` of the GraphQL plugin ([constructLatest.ts](../../../crates/graphql_plugin/src/constructLatest.ts)).
- When `self` holds the same value again, `constructLatest` does nothing. It runs no plan and no cleanup, and it does not set its cell. The selections below the field are then not constructed again, no request is sent again, and the components below keep their state.
- `readerSelectionSet` returns `mapCell(constructed, read)`, which subscribes to nothing until a caller subscribes to it.
- `readValue(valueIndex)` returns `values[valueIndex]`. `readFields` returns an object and `readMatch` a `{ kind, value }`, so no reader of today returns the value of one step as it is.

Two values of a cell are the same if `Object.is` holds for them. Two values of an enum are also the same if they have the same `kind` and their payloads are the same. `kinds` says how the payloads are compared. It has one entry for each enum layer that the type has directly inside the `Cell`, from the outside in, and the entry is the `kind` of the variant whose payload is the type argument of the layer. The payload of that variant is compared by this rule with the next entry. Every other payload, and every value after the last entry, is compared with `Object.is`.

```ts
// Root.pet: Cell<Async<Result<Option<Pet>>>>
selectCellValue(['Async.Ready', 'Result.Ok', 'Option.Some']);
// the same: two objects { kind: 'Async.Ready', value: { kind: 'Result.Ok', value: { kind: 'Option.Some', value: pet } } } with one `pet`
// the same: two objects { kind: 'Async.Pending', value: null }
// not the same: the two objects above with two records, also if both records have the same ID
```

The list ends before a layer that is a `Cell` or a list, and before an enum that does not have exactly one variant whose payload is the type argument. For `Cell<Pet>` it is empty.

### What the generated plan gets

A generated plan gets one new form of a step and one new reader. The step has the kind `ConstructField`, which exists, with `selectCellValue(…)` as its `field`, as the step of a variant has `selectVariant(…)`. The reader is `readValue(…)` in `selectionSets`. The executor does not change.

This is the step of `pet(id)` in the plan of `PetPage` of `demos/pets` ([loadable.ts](../../../demos/pets/src/__isograph/loadables/99fae15394b0d500/loadable.ts)). The step itself does not change. The plan in its `nested` does.

```ts
{
  kind: 'ConstructField',
  field: Root__pet__resolver,
  selfKey: null,
  args: [/* id, graphqlStore */],
  data: null,
  nested: getRecordPlan1,
},

// before: `getRecordPlan1` is the plan of the `match`, and `Root__pet__resolver` runs it on each value of its cell
const getRecordPlan1 = (): NestedPlan => (recordPlan1 ??= {
  steps: [
    { kind: 'ConstructField', field: selectVariant('Async.Pending'), selfKey: null, args: [], data: null, nested: getRecordPlan2 },
    { kind: 'ConstructField', field: selectVariant('Async.Ready'), selfKey: null, args: [], data: null, nested: getRecordPlan3 },
  ],
  selectionSets: [readMatch([/* the two arms */])],
});

// after: `getRecordPlan1` runs on the cell that `Root__pet__resolver` returns, and `getRecordPlan2` is the plan of the `match`
const getRecordPlan1 = (): NestedPlan => (recordPlan1 ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectCellValue(['Async.Ready', 'Result.Ok', 'Option.Some']),
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan2,
    },
  ],
  selectionSets: [readValue(0 as ValueIndex)],
});
```

A plan of a cell has one such step for all readers that go into the cell, so the cell is subscribed to once. A reader without braces has `readRecord` in the same `selectionSets` and gets the cell itself.

### What the compiler and the API for plugins get

```rust
// crates/isograph_compiler/src/field_declaration.rs
pub enum ReaderBody<F, M, C> {
    Fields(F),
    Match(M),
    Cell(C), // new
}
pub type NestedSelectionSet<V, A = Vec<FieldType>, R = FieldType> =
    ReaderBody<ReaderSelectionSet<V, A, R>, ReaderMatch<V, A, R>, ReaderCell<V, A, R>>;

/// Braces or a `match` inside a `Cell` layer that a type in front of a
/// selection set removes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderCell<V, A = Vec<FieldType>, R = FieldType> {
    /// For each enum layer directly inside the `Cell`, the variant whose
    /// payload is the type argument of the layer.
    pub payload_variants: Vec<(EntityName, VariantName)>,
    pub value: Box<NestedSelectionSet<V, A, R>>,
}

/// The type after the `Cell` layers at the outside of `type_` that a type in
/// front of a selection set removes, the number of these layers, and the
/// layers of the returned type.
pub(crate) fn inside_removed_cells<'t, 'l>(
    type_: &'t FieldType,
    layers: &'l [Layer<EntityLayer>],
) -> (&'t FieldType, usize, &'l [Layer<EntityLayer>]);

// `enclosing` and `entries` are new. The result is the type that
// `inside_removed_cells` returns.
pub(crate) fn selected_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: &SelectedField,
    enclosing: &[EnclosingType],
    entries: &[WithSpan<LayerEntry>],
) -> Option<DiagnosticResult<FieldType>>;

// crates/isograph_compiler/src/check_value.rs
pub(crate) struct Scope<'a> {
    /// The types in front of the selection sets around the selection, those
    /// of the nearest one first. The ones around a nested `fn` are left out.
    pub(crate) enclosing_types: &'a [EnclosingType], // new
    // the other fields as today
}

// crates/isograph_compiler/src/enclosing_types.rs, of the entry validation
/// The items of the types in front of one selection set, with `block: 0`
/// and `FnBetween::NoFn`.
pub(crate) fn types_of_block<'a>(types_in_front: impl Iterator<Item = &'a WithSpan<TypeInFront>>) -> Vec<EnclosingType>;

// crates/isograph_compiler/src/record_plan_key.rs, in the API for plugins
pub enum RecordPlanReader {
    WholeRecord,
    Fields(MemoRef<ReaderSelectionSet<LocalOrGlobal, (), ()>>),
    Match(MemoRef<ReaderMatch<LocalOrGlobal, (), ()>>),
    Cell(MemoRef<ReaderCell<LocalOrGlobal, (), ()>>), // new
}

// crates/isograph_compiler/src/execution_plan.rs, in the API for plugins
pub enum PlanStep {
    Field(ExecutionPlanStep),
    Variant(VariantStep),
    /// The record of the plan is a cell, and `nested` is the plan of each
    /// value that the cell holds.
    CellValue(CellValueStep), // new
    SelectionSet(PlanSelectionSet),
    Loadable(LoadableStep),
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CellValueStep {
    pub payload_variants: Vec<(EntityName, VariantName)>,
    pub nested: RecordPlanKey,
}
pub enum PlanReader {
    WholeRecord,
    Fields(PlanSelectionSet),
    Match(MatchProjection),
    /// The value of the `CellValue` step at this position.
    CellValue(ValueIndex), // new
}

// crates/typescript_artifacts/src/imports.rs
RuntimeFunctionName::SelectCellValue // written as `selectCellValue`
RuntimeFunctionName::ReadValue // written as `readValue`
```

`FieldType::inside_cells` of [pr-field-types-start-with-cell.md](./pr-field-types-start-with-cell.md) has no caller after this PR, and the PR deletes it.

- `selected_target` no longer takes the `Cell` layers at the outside off for every field with a function. It asks `entry_layers` of the entry validation with the declared type, `enclosing` and `entries`, and takes off only the `Cell` layers at the outside that have a `removed_by`. It does so for a member and for a field with a function alike. The errors of items 2 and 3 above are the errors that the compiler has today for a `match` on an opaque entity and for a field that a type does not have, so this PR adds no check and no message.
- `reader_selection` builds the body on that type and puts one `ReaderBody::Cell` around it for each `Cell` layer that was taken off. `reader_body` does the same for the payload of an arm. An arm whose payload is the type argument of the matched enum gets the layers after that enum, and every other arm gets no layers, so its payload is as it is declared.
- `payload_variants` comes from `enum_variants` and `resolve_variant`, which `reader_body` calls for a `match` today.
- For a record with a `Cell` reader, `nested_record_plan` makes one `CellValue` step with the plan of all its `Cell` readers, and each such reader is a `PlanReader::CellValue`. `StepOrder.variants` does the same for the arms of a `match` today.
- In `iso.rs`, `field_overload` matches on the declared type again, so the overload has `ReadonlyCell<…>` for each `Cell`. In `output_type.rs`, `inferred_type` infers the type of a `_` from the declared type again.
- `param_type.rs` writes `ReadonlyCell<…>` around the type of the body for a `ReaderBody::Cell`. The type of a selection is still what TypeScript computes from the function of the field, with `ReturnType<typeof Root__pet__read<…>>`.
- The GraphQL plugin reads the plan to build its requests. In `request.rs`, a `CellValue` step is handled as a `Variant` step is: the selections of its nested plan are on the same object.

The three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) for the one memo whose result changes, `nested_record_plan`: its callers use all of the plan that it returns, each asks for one plan key, and the key has exactly the readers that decide the plan.

### The functions of the plugin and of the demo

Against the state after [pr-field-types-start-with-cell.md](./pr-field-types-start-with-cell.md), these functions change.

- `readField` of the GraphQL plugin, which is the function of each field that is not a list of objects, returns the cell.

  ```ts
  // crates/graphql_plugin/src/readField.ts
  export const readField =
    <T>(type: string, field: string, convert: Convert<T>) =>
    (input: Input) =>
      applyDirectly(
        mapCell(cellOf(type, field, input), (value) =>
          mapAsyncResult(value, convert),
        ),
      );
  ```

- `readLinks` of the GraphQL plugin, which is the function of a field with a list of objects, does not change. The field declares no `Cell`, so its function keeps running the nested plan on each item of each list that its cell holds, with `constructLatest.ts` of the plugin. That file stays for this one caller.
- The thirteen functions of `demos/presidents` that return `latestRecord(…)` return `applyDirectly(…)` with the same argument. Twelve are in [fields.ts](../../../demos/presidents/src/data-layer/fields.ts): `funFact`, `birthplace`, `facts`, `fetchPresidentWithId`, `fetchPresident`, `fetchTermWithId`, `fetchTerm`, `presidents`, `presidentsConnection`, `term`, `neighbor` and `predecessor`. The thirteenth is `Biography` in [BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx).
- `latestRecord` has no caller left and is deleted. `loaded` stays, and its file gets the name `loaded.ts`.

These generated files change, and no other.

- `iso.ts` of `demos/presidents`: the overload of each of the thirteen fields demands `ConstructedField<ReadonlyCell<X>>` in place of `ConstructedField<X>`.
- `output_type.ts` of `President.Biography`: the alias of its `_` is inferred from `ReadonlyCell<Async<Result<infer TOpaque>>>` in place of `Async<Result<infer TOpaque>>`.
- `param_type.ts` of each reader that selects a field whose type starts with `Cell`: the type argument of `…__read<…>` has `ReadonlyCell<…>` around it. The type of each key of `data` is the same as before, so no component changes.
- `loadable.ts` of each plan with braces or a `match` inside a cell: the plan of the cell with `selectCellValue` and `readValue`, as above.
- `readField.ts` under `__isograph/plugins/graphql` of `demos/pets`, which is a copy of the file of the plugin.

### An example from start to end

`PetPage` of `demos/pets` has `=> Cell* { match pet(id) { … } }`, and its literal does not change.

1. `signature` of the GraphQL plugin returns `Cell<Async<Result<Option<Pet>>>>` as the type of `Root.pet`.
2. `selectable_reader_selection_set` puts the starred `Cell` of the declaration into `Scope.enclosing_types`. For the selection `pet(id)`, `entry_layers` returns the layers `Cell`, `Async`, `Result` and `Option`, and the `Cell` has a `removed_by`. `selected_target` returns `Async<Result<Option<Pet>>>`.
3. `reader_selection` builds the `ReaderMatch` of today on that type, inside a `ReaderCell` with the variants `Async.Ready`, `Result.Ok` and `Option.Some`.
4. The plan of the record of `pet(id)` has the `CellValue` step and the reader `PlanReader::CellValue(ValueIndex(0))`, and the generated file has `getRecordPlan1` as shown above.
5. At run time, `Root__pet__resolver` returns `applyDirectly(cell)`, where `cell` holds `{ kind: 'Async.Pending', value: null }`. The executor runs `getRecordPlan1` on `cell`. `selectCellValue` subscribes to `cell` and runs the plan of the `match` on the pending value. `data.pet` is a cell that holds `{ kind: 'Async.Pending', value: {} }`, and the component reads it with `useCell(data.pet)`, as before this PR.
6. The store sets `cell` to `Ready(Ok(Some(pet)))`. The value is not the same, so `selectCellValue` runs the plan of the `match` on it, sets its cell and cleans up the run on the pending value. `PetCard` is constructed on the record of the pet.
7. A later response has the same pet. The store of the plugin compares the new value with the one that its cell holds and does not set the cell, so nothing runs.

## Why

The owner decided that the function of a field that declares `Cell` returns a `Cell`, and that TypeScript asserts it. After [pr-field-types-start-with-cell.md](./pr-field-types-start-with-cell.md), the type says `Cell`, and the function returns a `ConstructedField` that hides the cell, which TypeScript cannot check. With this PR, the value of every field is what its type says, a `Cell` means the same at every position of a type, and a member and a field with a function have one mechanism. The owner also decided that no layer is hidden from a reader, so braces and a `match` go into a cell only where the literal has a `Cell` in front of a selection set.

## Changes

The file names and functions are those of commit a7daa0f70e on `i2` and of the two commits that this PR starts from.

1. [cell.ts](../../../libs/isograph-runtime/src/cell.ts) gets `constructLatest`. [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts) gets `selectCellValue` after `selectVariant`, and `readValue` after `readMatch`. [index.ts](../../../libs/isograph-runtime/src/index.ts) exports `selectCellValue` and `readValue`. This change can land alone first, as a behavior-preserving addition.
2. [check_value.rs](../../../crates/isograph_compiler/src/check_value.rs): `Scope` gets `enclosing_types`. `enclosing_types.rs` gets `types_of_block`, `enclosing_types_of_item` calls it for each selection set around its item, and `EnclosingType` derives `Clone` and `Copy`. Of the eight places that build a `Scope`, those of a field declaration pass `types_of_block` of `declaration.types_in_front`, and those of a `fn` pass an empty slice. The arm for a block in `reader_item` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs)) and in `validate_item` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs)) passes the types of the block first and the ones that it received with 1 added to each `block`.
3. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs): `ReaderBody` gets `Cell`, the file gets `ReaderCell` and `inside_removed_cells`, and `selected_target` gets its two parameters. `resolve_selection` ([resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs)) gets the parameter `enclosing` and returns the layers in `ResolvedSelection`, next to `record`. `reader_selection` and `validate_selection` pass `scope.enclosing_types`. `reader_body` and `validate_body` take the layers of their type and call `inside_removed_cells` for the payload of each arm. `target_record` and `body_record` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs)) pass what `enclosing_types_of_item` returns, so hover, completion and go to definition resolve a selection in a body on the same type. `fields_with_targets` ([missing_field.rs](../../../crates/isograph_compiler/src/validation/missing_field.rs)) passes empty slices.
4. [record_plan_key.rs](../../../crates/isograph_compiler/src/record_plan_key.rs): `RecordPlanReader` gets `Cell`. [execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs): `PlanStep` gets `CellValue`, `PlanReader` gets `CellValue`, and the file gets `CellValueStep`. `compose_nested` maps a `ReaderBody::Cell`. `StepOrder` gets the readers of the cell of its record, next to `variants`, and `steps` puts the `CellValue` step after the steps of the variants. [lib.rs](../../../crates/isograph_compiler/src/lib.rs) exports `CellValueStep` and `ReaderCell`.
5. [generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs) writes the step of a `CellValue` as `variant_step_expression` writes the one of a variant, and `readValue(…)` for a `PlanReader::CellValue`. [imports.rs](../../../crates/typescript_artifacts/src/imports.rs): `RuntimeFunctionName` gets the two variants. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs): `nested_type` writes `ReadonlyCell<…>` for a `ReaderBody::Cell`. [iso.rs](../../../crates/typescript_artifacts/src/iso.rs) and [output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs) lose their calls of `inside_cells`, and [iso_type.rs](../../../crates/iso_types/src/iso_type.rs) loses the function.
6. [request.rs](../../../crates/graphql_plugin/src/request.rs): the two `match`es on a `PlanStep` get `CellValue` next to `Variant`. [readField.ts](../../../crates/graphql_plugin/src/readField.ts) gets the body above.
7. `demos/presidents`: the thirteen functions, the deletion of `latestRecord` and the new name `loaded.ts` of [latestRecord.ts](../../../demos/presidents/src/data-layer/latestRecord.ts), with the imports in `fields.ts` and `BiographySection.tsx`.
8. [lib.rs](../../../crates/isograph_test_plugin/src/lib.rs) of `isograph_test_plugin`: the member `mood` of `SillyPet` gets the type `Cell<SillyMood>`, and the function `sillyPet` returns `mood: createCell({ kind: 'SillyMood.Hungry', value: { wants: 'a bone' } })`. In [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx), the literal stays, the component gets `const mood = useCell(sillyPet.mood);`, and it shows `mood.Hungry?.wants`.
9. `target/debug/isograph compile --config demos/pets/isograph.config.json` and `target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json` write the generated files, `./scripts/regenerate-demo-graphs.sh` the two graphs, `./scripts/regenerate-lsp-fixtures.sh` the expected files of the fixtures, and `pnpm --filter pets-demo test -u` each `run.expected`. A compile case with a `match` or braces on a field of the GraphQL plugin that has no `Cell` in front gets `Cell*` after its `=>`.
10. Docs under `docs-website/docs`. [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md) gets `PlanStep::CellValue`, `CellValueStep`, `PlanReader::CellValue` and the fourth variant of `RecordPlanReader`, each with a `///` comment, and the sentence that the function of a field returns a value of the type of the field. [writing-a-plugin.md](../../../docs-website/docs/plugins/writing-a-plugin.md) gets that sentence where it shows a function of a field. [fields.md](../../../docs-website/docs/fields.md), [pagination.md](../../../docs-website/docs/pagination.md) and [presidents-demo.md](../../../docs-website/docs/presidents-demo.md) show `applyDirectly(loaded(…))` in place of `latestRecord(loaded(…))`, and `pagination.md` loses the code of `latestRecord`. [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) and [match.md](../../../docs-website/docs/match.md) get the rule of item 2.
11. `~/code/pico/plan-iso/i2/known-bugs.md`: the line "`constructLatest` of the GraphQL plugin and `latestRecord` of the presidents demo have the same code and could be one function of `@isograph/runtime`" becomes "`constructLatest` exists in `libs/isograph-runtime/src/cell.ts` and in `crates/graphql_plugin/src/constructLatest.ts`, which `readLinks` calls until a field with a list of objects declares its list and its cell."

## Tests and demo

- In `libs/isograph-runtime/test/executionPlan.test.ts`, a step with `selectCellValue([])` and a nested plan of one disposable field runs on `createCell('Makayla')`. Its value is a cell that holds `{ card: 'Makayla' }`. After `set('Mimi')` it holds `{ card: 'Mimi' }`, and the cleanup of the first run has run once.
- A second test there uses `selectCellValue(['Async.Ready'])` on a cell that holds `{ kind: 'Async.Ready', value: record }`. After a `set` with a new object with the same `kind` and the same `record`, the field was constructed once and no cleanup has run. After a `set` with another record, it was constructed twice.
- A third test asserts that a plan with `readRecord` and `readValue(0)` gives the first reader the cell itself, by `toBe`.
- A test in `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs` asserts no error for the two valid literals of item 2 and the two messages for the literals without `Cell*`. A second test asserts the literals of items 3 and 5.
- A test in `generate_artifacts.rs` asserts `ConstructedField<ReadonlyCell<Pet>>` in the overload of a field with `to Cell<Pet>`, and the step with `selectCellValue([])` and the reader `readValue(0)` for braces on it under `Cell*`.
- The test of `request.rs` that builds a request through a `match` runs with a field whose type starts with `Cell`.

`demos/pets` shows the ability with `PetPage` and `HomePage`, whose `match` on `pet` now runs through `selectCellValue`. `demos/presidents` shows a member with a `Cell` with `SillyPet.mood`. No reader and no function of a demo stops compiling or type checking with this PR: every reader with a `match` inside a cell has `Cell*` in front on `i2`, and `loadMoreTerms` of `TimelinePage` has it since [pr-field-types-start-with-cell.md](./pr-field-types-start-with-cell.md).

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm compile-libs && pnpm --filter @isograph/runtime test && pnpm --filter @isograph/react test
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

- [pr-field-types-start-with-cell.md](./pr-field-types-start-with-cell.md), after which each field that returns a cell declares it.
- [pr-entry-validation.md](./pr-entry-validation.md), for `EnclosingType`, `enclosing_types_of_item`, `Layer`, `EntityLayer` and `entry_layers`.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. The generated plan grows by the step with `selectCellValue` and by the reader `readValue`, the API for plugins grows by `PlanStep::CellValue`, `CellValueStep`, `PlanReader::CellValue` and `RecordPlanReader::Cell`, and a `match` or braces inside a cell without a `Cell` in front become an error for an author. It changes no core library: `libs/isograph-runtime` is not in the list of `AGENTS.md`.

## Decisions needed before the build

### The owner decides

- When are two values of a cell the same, so that nothing below is constructed again? The two stores of today set a new `{ kind, value }` object with each `set`: `write` of the GraphQL plugin builds `Ready(Ok(value))` each time ([store.ts](../../../crates/graphql_plugin/src/store.ts)), and `loaded` of the presidents demo builds its value from the `PromiseWrapper`. Neither sets the same record a second time today. The store of the plugin compares the new value with the old one and sets nothing for an equal one, and `loaded` sets its cell once. So no demo shows the difference between the two options, and only the runtime test does.
  - The comparison goes through the enum layers to the record, with `kinds`. This file is written with this option. The step has one argument, and a data layer can set a new `Ready(Ok(record))` around the same record without a new construction.
  - Two values are the same only if `Object.is` holds. Then `selectCellValue` is the function of the step itself and has no argument, `ReaderCell` and `CellValueStep` lose `payload_variants`, and a data layer must not set a new object around the same record.

### Built as written

- The two error messages are those that the compiler has today. The other option adds the sentence "`Cell*` in front of the selection set removes the cell." to both.
- A `Cell` layer is one step of the plan of its record, as a variant of an enum is. The other option wraps the function of the step of the field, which cannot serve two readers that go through a different number of cells.
- `constructLatest` of the runtime is not exported, and the plugin keeps its file for `readLinks`. The other option exports it, and `readLinks` imports it.
- `readField` maps the cell of the store with `mapCell`, so each `set` of the store gives one converted value for all readers of one construction.
- A record of the GraphQL plugin is a new `{ id }` object for each converted value, so the comparison never finds the same record there. The store of the plugin has compared the values before.
- The demo of a member with a `Cell` is `SillyPet.mood`, whose cell never changes. The runtime tests change a cell.
- The names `selectCellValue`, `readValue`, `ReaderCell`, `CellValueStep`, `payload_variants`, `inside_removed_cells`, `types_of_block` and `loaded.ts` are proposals.
