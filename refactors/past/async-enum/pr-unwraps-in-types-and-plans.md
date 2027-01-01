# An unwrap removes its layers from the fields and puts them around the selection set

The unwraps decide the generated TypeScript type of its value and the calls in the generated plan that compute this value. This is built, as [PR 2538](https://github.com/isographlabs/isograph/pull/2538). [enum-layers-in-selection-sets.md](../../pending/async-enum/enum-layers-in-selection-sets.md) has the rules for authors, [pr-entry-validation.md](./pr-entry-validation.md#which-layer-an-entry-is-for) says which type removes which layer, and [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#the-value-of-an-unwrapped-selection-set) says what the value is at run time.

The types of `data` in this file are written without `readonly`.

```tsx
// Pet.nicknames: Cell<Async<Result<Array<String>>>>
// Pet.favoritePhrase: Cell<Async<Result<Option<String>>>>
// data: ReadonlyCell<Async<Result<{ favoritePhrase: Async<Option<string>>; nicknames: ReadonlyArray<string> }>>>
export const PetDetails = iso(`
  field Pet.PetDetails => Cell* Async(*await) Result* {
    *await nicknames
    *_ favoritePhrase
  }
`)(({ data }) => …);
```

- Each unwrap puts one layer around the object of the selection set, and the first unwrap gives the outermost layer.
- A field loses each layer that an unwrap removes. `Cell*` and `Result*` remove the `Cell` and the `Result` of both fields, `*await` removes the `Async` of `nicknames`, and `*_` keeps the `Async` of `favoritePhrase`.
- This holds after the `=>` of a field, where it gives `data`, after the `=>` of a `fn`, where it gives what a call returns, and after an alias. An unwrap around an alias removes layers of the fields inside, too.

  ```text
  // Root.name: Cell<Async<Result<String>>>. Root.age: Cell<Async<Result<Number>>>.
  => Cell* Async(*await) Result* { *await name, later: Async* { age } }
  data: ReadonlyCell<Async<Result<{ later: Async<{ age: number }>; name: string }>>>
  ```

- A `when` or a `match` on a layer that stays loses the removed layers inside it.

  ```text
  // Root.chart: Cell<Async<Result<Chart>>>. Chart.weight: Number.
  => Cell* Result* { chart { when Ready { weight } } }
  data: ReadonlyCell<Result<{ chart: { Ready: { weight: number } | null } }>>
  ```

- An unwrap outside a list removes nothing inside the list. An `Async*` inside a list below a `Cell*` outside of it removes nothing from a `Cell<Async<…>>`, and no error is reported. [pr-unwraps-go-through-lists.md](../../pending/async-enum/pr-unwraps-go-through-lists.md) changes this.

## The removed layers in a plan

These types are in [selection_set_layers.rs](../../../crates/isograph_compiler/src/plan_layers.rs). [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#plandata) shows them with their comments.

```rust
/// What the unwraps remove.
pub struct SelectionSetLayers {
    /// In written order.
    pub unwraps: Vec<LayerType>,
    /// One item for each alias of the selection set. `None` for a value that
    /// stays as it is.
    pub selections: BTreeMap<SelectionName, Option<PlanLayers>>,
}

pub struct LayerType {
    pub entity: EntityName,
    /// The variant whose payload is the type parameter. `None` for `Cell`.
    pub variant: Option<VariantName>,
}

/// Where the removed layers are in one value.
pub enum PlanLayers {
    /// The value is a layer that an unwrap removes.
    Removed(RemovedLayer),
    /// The value is of an enum that stays.
    Variants(PlanVariants),
    /// The value is a `Cell` that stays. The item is for the value in it.
    Cell(Box<PlanLayers>),
    /// The value is the object of braces, of a `when` or of an aliased
    /// selection set without an unwrap.
    Object(BTreeMap<SelectionName, Option<PlanLayers>>),
    /// The value is the object of a selection set with unwraps.
    SelectionSet(SelectionSetLayers),
}

pub struct RemovedLayer {
    pub removed_by: UnwrapPosition,
    /// For the value inside the layer.
    pub payload: Option<Box<PlanLayers>>,
}

/// The place of an unwrap.
pub struct UnwrapPosition {
    /// Counts the selection sets with an unwrap outwards, from the
    /// `SelectionSetLayers` whose `selections` hold the layer.
    pub selection_set: usize,
    /// The index in the `unwraps` of that `SelectionSetLayers`.
    pub index: usize,
}

pub struct PlanVariants {
    pub entity: EntityName,
    /// One arm for each variant whose payload does not stay as it is.
    pub arms: BTreeMap<VariantName, PlanLayers>,
}
```

These types hold them:

```rust
// crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelectionSet<TVariable, TTypeArguments = Vec<FieldType>, TRecord = FieldType> {
    pub selection_set_layers: Option<SelectionSetLayers>,
    pub selections: BTreeMap<SelectionName, ReaderSelectionItem<TVariable, TTypeArguments, TRecord>>,
}
pub struct ReaderLoadable<TVariable, TTypeArguments = Vec<FieldType>, TRecord = FieldType> {
    /// Where the removed layers are in the value of `selection`.
    pub layers: Option<PlanLayers>,
    ..
}

// crates/isograph_compiler/src/execution_plan.rs
pub struct PlanData {
    pub selection_set: PlanSelectionSet,
    pub selection_set_layers: Option<SelectionSetLayers>,
}
pub struct ExecutionPlanStep {
    pub data: Option<PlanData>,
    ..
}
pub enum PlanReader {
    WholeRecord,
    Fields(PlanData),
    Match(MatchProjection),
}
```

### Where `selection_set_layers` are

Only three selection sets can have `selection_set_layers`.

- The selection set of a declaration has them with its unwraps.
- A nested `fn` has one in the reader of its plan. Its alias `value` is for the selection after the `=>`, and `loadable_plan` makes it from `ReaderLoadable.layers`.
- The braces of a list have one in the reader of the items. With a `match` on the items, the reader of each arm has one.

Without unwraps of its own, which a nested `fn` and a list never have, the `selection_set_layers` have an empty `unwraps`, and they are there only if a selection set inside has unwraps.

A selection set after an alias that has unwraps is a `PlanLayers::UnwrappedSelectionSet` in the nearest of these three around it. In the literal with `later` above, the layers of `age` are in the `SelectionSet` at `later`. Its `Cell` is removed by `selection_set: 1, index: 0`, its `Async` by `selection_set: 0, index: 0` and its `Result` by `selection_set: 1, index: 2`.

### A nested `fn` captures a field with unwraps in its braces

A `fn` captures the value of a field that the page selects too, instead of constructing it again, if the readers of the two selections are equal. The reader of a field has no `selection_set_layers` for the selection sets in its braces, so an unwrap around the field changes the reader only if it removes an enum from this field or from a field in its braces.

```text
// Root.mother: Pet. Pet.nickname: Async<String>. Root.biography: Async<String>.
=> {
  mother { later: Async* { nickname } }
  loadBiography: fn() => Async* { biography, mother { later: Async* { nickname } } }
}
```

The page and the `fn` have the same reader for `mother`, so a call of `loadBiography` constructs only `biography`. The captured value of `mother` still has the `Async` of `nickname`, and the reader of the `fn` removes it. Each call returns a new object for `mother`, with the same contents as the one of the page.

### How the compiler finds the layers

The functions are in [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs), [entry_layers.rs](../../../crates/isograph_compiler/src/entry_layers.rs) and [selection_set_layers.rs](../../../crates/isograph_compiler/src/plan_layers.rs).

```rust
pub(crate) fn layers_at_selection(db, client, field, target: &FieldType, enclosing: &[EnclosingType], entries) -> Vec<LayerAtSelection>;
pub(crate) fn plan_layer(db, client, selection_sets_in_reach: usize, layer: &LayerAtSelection, inside: Option<PlanLayers>) -> Option<PlanLayers>;
fn reader_selection_set_with_unwraps(db, client, scope, parent, unwraps, selection_set) -> DiagnosticResult<(ReaderSelectionSet<VariableName>, Option<SelectionSetLayers>)>;
fn body_with_selection_set_layers(body: NestedSelectionSet<VariableName>, layers: Option<PlanLayers>) -> NestedSelectionSet<VariableName>;

pub(crate) struct LayerAtSelection {
    /// The declared type from this layer inwards.
    pub type_: EntityType<FieldType>,
    /// `None` if the layer stays at the field.
    pub removed_by: Option<UnwrapPosition>,
}
```

- `reader_selection_set`, `reader_item`, `reader_body` and `reader_selection` return the removed layers next to the reader.
- `layers_at_selection` gives the layers of a selected field with the unwrap that removes each of them, and `plan_layer` makes the `PlanLayers` of one layer around those of the value inside it.
- `reader_selection_set_with_unwraps` makes the `SelectionSetLayers` of a selection set. For a declaration they become the `selection_set_layers`, and for a selection set after an alias a `PlanLayers::UnwrappedSelectionSet`.
- `body_with_selection_set_layers` puts the layers of the braces of a list into the `selection_set_layers` of their reader, or of the reader of each arm.
- `Scope.selection_sets_in_reach` ends the reach of an unwrap at a list and at a `fn`. An unwrap removes a layer only if its `selection_set` is less than this number.

## The generated type

The functions are in [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs). `item_type`, `object_type` and `nested_type` have the parameter `layers: Option<&PlanLayers>`, the removed layers of the value whose type they write.

- `object_type` writes the TypeScript type of each unwrap around the object of a selection set. The one of `Cell` is `ReadonlyCell`.
- `layered_type` writes the type of a field with a removed layer. It follows the declared type and leaves out each removed layer. The type of a field without one is computed by TypeScript from the function of the field, as `ReturnType<typeof Pet__nicknames__read<…>>`.

## The generated plan

[generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs) writes the `selectionSetLayers` as the first argument of a function of `@isograph/runtime`.

```ts
// Around the function of a step, for the `selection_set_layers` of a declaration
export function removeLayers<TOutput>(
  selectionSetLayers: SelectionSetLayers,
  field: (input: never) => TOutput,
): (input: { readonly data: SelectionData }) => TOutput;

// Around the reader of a nested `fn` or of the items of a list
export function readWithoutLayers(selectionSetLayers: SelectionSetLayers, read: Reader): Reader;
```

This is the step of `PetDetails`:

```ts
{
  kind: 'ConstructOpaqueField',
  field: removeLayers({
    unwraps: ['Cell', 'Async.Ready', 'Result.Ok'],
    selections: [
      {
        alias: 'favoritePhrase' as SelectionName,
        layers: {
          kind: 'Removed', selectionSet: 0, index: 0,
          payload: {
            kind: 'Variants',
            arms: [{
              kind: 'Async.Ready',
              payload: { kind: 'Removed', selectionSet: 0, index: 2, payload: null },
            }],
          },
        },
      },
      {
        alias: 'nicknames' as SelectionName,
        layers: {
          kind: 'Removed', selectionSet: 0, index: 0,
          payload: {
            kind: 'Removed', selectionSet: 0, index: 1,
            payload: { kind: 'Removed', selectionSet: 0, index: 2, payload: null },
          },
        },
      },
    ],
  }, Pet__PetDetails__resolver),
  selfKey: 'id',
  args: [],
  data: [
    { alias: 'favoritePhrase' as SelectionName, valueIndex: 1 as ValueIndex },
    { alias: 'nicknames' as SelectionName, valueIndex: 2 as ValueIndex },
  ],
}
```

[pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#an-example-from-start-to-end) shows each value that the cell in `data` of `PetDetails` holds.

This is the reader of the items of `pets` in `=> { kennel { pets { later: Async* { nickname } } } }`, with `struct Kennel { pets: Array<Pet> }`:

```ts
readWithoutLayers(
  {
    unwraps: [],
    selections: [
      {
        alias: 'later' as SelectionName,
        layers: {
          kind: 'SelectionSet',
          selectionSetLayers: {
            unwraps: ['Async.Ready'],
            selections: [
              {
                alias: 'nickname' as SelectionName,
                layers: { kind: 'Removed', selectionSet: 0, index: 0, payload: null },
              },
            ],
          },
        },
      },
    ],
  },
  readFields([{ alias: 'later' as SelectionName, valueIndex: 1 as ValueIndex }]),
);
```

## A field whose function returns another structure than its type

The compiler takes the layers from the declared type, and no value is inspected to find one. If the function of a field returns a list or a wrapper that the declared type does not have, as `promisedRecords` in [external-data-sources.md](../../../docs-website/docs/external-data-sources.md) does, an unwrap that removes a layer inside the braces of the field, or stands inside them, gives a wrong value without an error. A field of the GraphQL plugin with a list of objects is such a field until [pr-graphql-list-fields-declare-their-list.md](../../pending/async-enum/pr-graphql-list-fields-declare-their-list.md) is built.
