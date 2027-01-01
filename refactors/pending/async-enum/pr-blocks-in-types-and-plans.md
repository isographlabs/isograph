# A type in front of a selection set removes its layers from the fields and puts them around the selection set

not behavior-preserving

This PR is not built, and nothing in this file has run. It starts from the commits of [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md) and [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md), which are not built either, and from one PR that has no file yet, which "Depends on" describes. The types and signatures in this file are those of commit 29f7b70e96 on `i2`.

From this PR on, the types in front of a selection set and the entries before its fields change the type and the value that a reader gets. Before it, the compiler validates them and generates what it generates without them. This is `PetDetails` of `demos/pets`, whose literal does not change.

```tsx
// Pet.nicknames: Cell<Async<Result<Array<String>>>>
// Pet.favoritePhrase: Cell<Async<Result<Option<String>>>>
export const PetDetails = iso(`
  field Pet.PetDetails => Cell* Async(*await) Result* {
    *await nicknames
    *_ favoritePhrase
  }
`)(({ data }) => …);
```

```ts
// Before this PR, `data` is an object with one cell for each field.
type Before = {
  readonly favoritePhrase: ReadonlyCell<Async<Result<Option<string>>>>;
  readonly nicknames: ReadonlyCell<Async<Result<ReadonlyArray<string>>>>;
};

// After it, `data` has one layer for each type in front around the object.
type After = ReadonlyCell<
  Async<
    Result<{
      readonly favoritePhrase: Async<Option<string>>;
      readonly nicknames: ReadonlyArray<string>;
    }>
  >
>;
```

```ts
// Before this PR, `data` is this object. F and N are the cells that the
// functions of `favoritePhrase` and `nicknames` returned.
const before = { favoritePhrase: F, nicknames: N };

// After it, `data` is one cell. While N holds `Pending`, the cell holds this.
const pending = { kind: 'Async.Pending', value: null };

// After the response, it holds this.
const loaded = {
  kind: 'Async.Ready',
  value: {
    kind: 'Result.Ok',
    value: {
      favoritePhrase: {
        kind: 'Async.Ready',
        value: { kind: 'Option.Some', value: "Don't bother me!" },
      },
      nicknames: ['Princess'],
    },
  },
};
```

`Cell*` and `Result*` remove the `Cell` and the `Result` of both fields. `*await` removes the `Async` of `nicknames`, and `*_` keeps the `Async` of `favoritePhrase`. The generated file writes each member of `Before` as `ReturnType<typeof Pet__nicknames__read<…>>`, which TypeScript resolves to the type shown, and each member of `After` as shown.

## What

### What changes for an author

1. Each type in front of a selection set puts one layer of its type around the object of the selection set, and the first type is the outermost layer.
2. A field in the selection set loses each layer that a type in front removes. [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md), which is on `i2`, decides which type removes which layer. A starred type removes every layer of its type, a type with a name removes the layer at which an entry with that name stands, and a layer with `*_` stays.
3. The value of the selection set follows the removed layers. It is `Pending` while a removed `Async` layer is `Pending`, and it is a cell that changes when a removed cell changes. [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#the-value-of-a-block) has the rules.
4. The three rules hold at each place where a selection set with types in front stands. After the `=>` of a field, they give `data`. After the `=>` of a `fn`, they give what a call of the `fn` returns. After an alias, they give the value at the alias, and a type in front of the selection set around it removes layers of the fields inside, too.

   ```text
   // Pet.name: Cell<Async<Result<String>>>. Pet.age: Cell<Async<Result<Number>>>.
   => Cell* Async(*await) Result* { *await name, later: Async* { age } }

   data: ReadonlyCell<Async<Result<{ later: Async<{ age: number }>; name: string }>>>
   ```

This PR adds no error and no message, and a reader without a type in front of a selection set gets what it got before. The output type of a field does not change.

### The types and the signatures

```rust
// crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelectionSet<TVariable, TTypeArguments = Vec<FieldType>, TRecord = FieldType> {
    /// `None` without a type in front.
    pub block: Option<ReaderBlock>, // new
    // It was the one unnamed field.
    pub selections: BTreeMap<SelectionName, ReaderSelectionItem<TVariable, TTypeArguments, TRecord>>,
}

/// The types in front of a selection set.
pub struct ReaderBlock {
    /// In written order.
    pub types_in_front: Vec<LayerType>,
    pub computed_by: ComputedBy,
}

pub enum ComputedBy {
    /// The step of the selection set calls `removeLayers`.
    OwnStep,
    /// The `removeLayers` of a block around this one computes its value.
    BlockAround,
}

/// `Cell`, or an enum with one type parameter.
pub struct LayerType {
    pub entity: EntityName,
    /// The variant whose payload is the type parameter. `None` for `Cell`.
    pub variant: Option<VariantName>,
}

pub struct ReaderLayer {
    pub type_: LayerType,
    /// `None` if the layer stays at the field.
    pub removed_by: Option<TypeInFrontPosition>,
}

/// The `block` and the `index` of the `EnclosingType` that removes a layer.
pub struct TypeInFrontPosition {
    pub block: usize,
    pub index: usize,
}

pub struct ReaderSelection<TVariable, TTypeArguments = Vec<FieldType>, TRecord = FieldType> {
    // The four fields of today come first.
    /// The layers of the type of the field, from the outside in.
    pub layers: Vec<ReaderLayer>, // new
}

// crates/isograph_compiler/src/check_value.rs
pub(crate) struct Scope<'a> {
    /// The types in front that are in scope, those of the nearest selection
    /// set first. Empty at the start of a declaration and of a `fn`.
    pub(crate) enclosing_types: &'a [EnclosingType], // new
    // The four fields of today stay.
}

// crates/isograph_compiler/src/enclosing_types.rs
/// The types in front of one selection set, with `block: 0`.
pub(crate) fn types_of_block<'a>(types_in_front: impl Iterator<Item = &'a WithSpan<TypeInFront>>) -> Vec<EnclosingType>; // new

// crates/isograph_compiler/src/execution_plan.rs, in the API for plugins
pub struct ExecutionPlanStep {
    pub data: Option<PlanData>, // was Option<PlanSelectionSet>
    // The other fields stay.
}
pub enum PlanStep {
    SelectionSet(PlanData), // was SelectionSet(PlanSelectionSet)
    // The other variants stay.
}

pub struct PlanData {
    pub selection_set: PlanSelectionSet,
    /// `Some` if the function of the step is wrapped in `removeLayers`.
    pub block: Option<PlanBlock>,
}

/// What the types in front of one selection set remove.
pub struct PlanBlock {
    pub types_in_front: Vec<LayerType>,
    /// One item for each alias of the selection set. `None` for a value in
    /// which no layer is removed.
    pub selections: BTreeMap<SelectionName, Option<PlanLayers>>,
}

/// Where the removed layers are in one value.
pub enum PlanLayers {
    /// The value is a layer that a type in front removes.
    Removed(RemovedLayer),
    /// The value is an enum layer that stays.
    Variants(PlanVariants),
    /// The value is the object of braces, of a `when` or of an aliased
    /// selection set without a type in front.
    Object(BTreeMap<SelectionName, Option<PlanLayers>>),
    /// The value is the object of a selection set with types in front.
    Block(PlanBlock),
}

pub struct RemovedLayer {
    /// `block` counts the selection sets with a type in front outwards,
    /// from the `PlanBlock` whose `selections` hold this layer.
    pub removed_by: TypeInFrontPosition,
    /// For the value inside the layer.
    pub payload: Option<Box<PlanLayers>>,
}

pub struct PlanVariants {
    pub entity: EntityName,
    /// One arm for each variant whose payload has a removed layer.
    pub arms: BTreeMap<VariantName, PlanLayers>,
}

fn plan_block(block: &ReaderBlock, selections: &BTreeMap<SelectionName, ReaderSelectionItem<LocalOrGlobal, (), ()>>) -> PlanBlock;

// crates/typescript_artifacts/src/param_type.rs
fn block_type(types_in_front: &[LayerType], object: TypeScriptType, imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError>;
fn layered_type<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, owner: TypeOwner, selection: &ReaderSelection<VariableName>, imports: &mut ModuleImports) -> DiagnosticResult<TypeScriptType>;

// crates/typescript_artifacts/src/generated_plan.rs
fn block_expression(block: &PlanBlock, imports: &mut ModuleImports) -> Result<Expression, IdentifierError>;

// crates/typescript_artifacts/src/imports.rs
RuntimeFunctionName::RemoveLayers // written as `removeLayers`
```

Each new struct and enum derives `Clone, Debug, PartialEq, Eq, Hash`, and those of `field_declaration.rs` also derive `PartialOrd, Ord`, as `ReaderSelection` does. No memo is new. `selectable_reader_selection_set` and `nested_record_plan` return more than before, and the three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) have the answers of today for both. Each caller asks for one field or one plan key and uses all of the answer.

The reader gets its new facts in this way.

- `reader_selection` asks `entry_layers` with the declared type of the selection, `scope.enclosing_types` and the entries of the selection. It stores one `ReaderLayer` for each `EntityLayer`, with the `block` and the `index` of its `removed_by`.
- `selectable_reader_selection_set` and the arm for a block in `reader_item` set `block`. `computed_by` is `BlockAround` if `scope.enclosing_types` is not empty before the types of the block are added, and `OwnStep` otherwise. The fact is in the reader because a step and a nested plan are shared by equal readers, and the same aliased block can stand with and without a block around it.
- `LayerType.variant` is the variant of the enum whose declared payload is its type parameter, found with `entity_body` and `declared_variant_payload`. It is `Ready` for `Async`, `Ok` for `Result` and `Some` for `Option`.

The generated type follows two rules.

1. `object_type` writes `block_type` around the object of a selection set with a `block`. `block_type` applies the TypeScript type of each type in front once, the first one outside. The TypeScript type of `Cell` is `ReadonlyCell`, as in `typescript_type` ([iso_type_alias.rs](../../../crates/typescript_artifacts/src/iso_type_alias.rs)).
2. `selected_type` writes `layered_type` for a field selection with a removed layer. It follows the declared type, which `field_type` returns, and `layers` from the outside in. It writes nothing for a layer with a `removed_by`, and the TypeScript type of the entity for a layer that stays. After the last layer, it writes the object of the braces, the union of the `match`, or the TypeScript type of the rest of the declared type. A `match` on an enum layer that stays is written as today, and its arm of `variant` goes on with the layers after that layer. A selection without a removed layer keeps `read_type`.

`plan_block` builds the `PlanBlock` of a block with `OwnStep`. Each alias of the selection set gets one item.

- A field selection follows its `layers` from the outside in. A layer with a `removed_by` is a `Removed`, and its `payload` is what the layers after it give. An enum layer that stays is a `Variants`, with the arms of the `match` of the selection if it has one, and with one arm for `variant` otherwise. The arm of `variant` goes on with the layers after it. A `Cell` layer that stays gives `None`. After the last layer, braces are an `Object` of their selections.
- A `when` and an aliased selection set without a type in front are an `Object`. An aliased block is a `Block`, which `plan_block` builds from its own `ReaderBlock` and selections. A nested `fn` gives `None`.
- An `Object` and a `Variants` in which no item has a node are `None`.

### The plan before and after

The generated plan gets no kind of step and no field of a step. The `field` of the step of a block with `OwnStep` is the call `removeLayers(block, f)`, where `f` is the `field` that the step has without this PR. This is the step of `PetDetails` in the plan of a pet ([loadable.ts](../../../demos/pets/src/__isograph/loadables/99fae15394b0d500/loadable.ts)). No other step of that plan changes, and its `selectionSets` do not change.

```ts
const before = {
  kind: 'ConstructOpaqueField',
  field: Pet__PetDetails__resolver,
  selfKey: 'id',
  args: [],
  data: [
    { alias: 'favoritePhrase' as SelectionName, valueIndex: 1 as ValueIndex },
    { alias: 'nicknames' as SelectionName, valueIndex: 2 as ValueIndex },
  ],
};

const result = { kind: 'Removed', block: 0, index: 2, payload: null };
const after = {
  kind: 'ConstructOpaqueField',
  field: removeLayers(
    {
      typesInFront: ['Cell', 'Async.Ready', 'Result.Ok'],
      selections: [
        {
          alias: 'favoritePhrase' as SelectionName,
          layers: {
            kind: 'Removed',
            block: 0,
            index: 0,
            payload: {
              kind: 'Variants',
              arms: [{ kind: 'Async.Ready', payload: result }],
            },
          },
        },
        {
          alias: 'nicknames' as SelectionName,
          layers: {
            kind: 'Removed',
            block: 0,
            index: 0,
            payload: { kind: 'Removed', block: 0, index: 1, payload: result },
          },
        },
      ],
    },
    Pet__PetDetails__resolver,
  ),
  // `selfKey`, `args` and `data` are those of `before`.
};
```

The generated file writes the object of `result` in place at both positions. `block_expression` writes `'Entity.Variant'` for a `LayerType` with a variant and the name of the entity for one without. A step of an aliased selection set has `returnData` as its `field` today, so an aliased block with `OwnStep` has `removeLayers(block, returnData)`, and an aliased block with `BlockAround` keeps `returnData`. `loadable_plan` puts the item after the `=>` of a `fn` under the alias `value`, so a block there is an aliased block with `OwnStep`, and `execute` returns its value as it is.

### From the literal to the value

1. `selectable_reader_selection_set` of `Pet.PetDetails` puts the three types in front into `Scope.enclosing_types`, with `block: 0` and the `index` 0, 1 and 2. Its result has the `block` with `Cell`, `Async` with `Ready` and `Result` with `Ok`, and with `OwnStep`.
2. For `*await nicknames`, `entry_layers` returns three layers, and `reader_selection` stores `Cell` removed by (0, 0), `Async` by (0, 1) and `Result` by (0, 2). For `*_ favoritePhrase`, it stores `Cell` removed by (0, 0), `Async` without a `removed_by`, `Result` removed by (0, 2) and `Option` without one.
3. `param_type_module` asks for that reader. `layered_type` writes `ReadonlyArray<string>` and `Async<Option<string>>`, and `block_type` writes the type `After` of the first section around the object.
4. `nested_record_plan` of the record of a pet builds the step of `PetDetails`, and its `PlanData` has the `PlanBlock` that `plan_block` returns. `generated_plan.rs` writes the step `after`.
5. At run time, the executor constructs the two fields, builds `{ favoritePhrase: F, nicknames: N }` and calls the function that `removeLayers` returned. `Pet__PetDetails__resolver` gets one cell as `data`, and [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#an-example-from-start-to-end) has each value that the cell holds.

## Why

The syntax, the validation of the entries, the declared cells and `removeLayers` are in place, and a reader still gets what it gets without its types in front. The compiler knows from the declared types where each removed layer is. It writes that into the type of the reader and into the plan, so the executor inspects no value to find a layer.

## Changes

1. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs) gets the new types, the two named fields of `ReaderSelectionSet` and `ReaderSelection.layers`. Each place that builds a `ReaderSelectionSet` or reads its `.0` follows. `selectable_reader_selection_set`, `reader_item` and `reader_selection` do what "The types and the signatures" says, and `compose_selection_set` and `compose_selection` of [execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs) copy `block` and `layers`. [lib.rs](../../../crates/isograph_compiler/src/lib.rs) exports the new types.
2. In [check_value.rs](../../../crates/isograph_compiler/src/check_value.rs), `Scope` gets `enclosing_types`. Of the eight places that build a `Scope`, `selectable_reader_selection_set` passes `types_of_block` of the types in front of the declaration, and the seven others pass an empty slice. Two of them are in `reader_loadable`, because nothing is in scope past a `fn`. The arm for a block in `reader_item` passes the types of the block first, and then the ones that it received with 1 added to each `block`. [enclosing_types.rs](../../../crates/isograph_compiler/src/enclosing_types.rs) gets `types_of_block`, which `enclosing_types_of_item` calls for each selection set around its item, and `EnclosingType` derives `Clone`.
3. [execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs) gets `PlanData`, the four other types, the two changed types and `plan_block`. `StepField::step` and the step of an aliased selection set in `plan_selection_set` build a `PlanData`, whose `block` is `Some(plan_block(…))` for a `ReaderBlock` with `OwnStep`.
4. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs) gets `block_type` and `layered_type`, called as the two rules say.
5. In [generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs), `selection_set_step_expression` and `field_step_expression` take the `PlanData` and pass `removeLayers(block_expression(block), f)` as the `field` to `step_object` if it has a `block`. In [imports.rs](../../../crates/typescript_artifacts/src/imports.rs), `RuntimeFunctionName` gets `RemoveLayers`. The two `match`es on a `PlanStep` in [request.rs](../../../crates/graphql_plugin/src/request.rs) ignore the content of `SelectionSet` and do not change.
6. In [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md), the sections `PlanStep` and `ExecutionPlanStep` show `PlanData`, and the section `NestedPlan`, which shows `PlanSelectionSet`, gets `PlanData`, `PlanBlock`, `PlanLayers`, `RemovedLayer`, `PlanVariants`, `LayerType` and `TypeInFrontPosition`, each with its `///` comment. [writing-a-plugin.md](../../../docs-website/docs/plugins/writing-a-plugin.md) does not change, because its plugin reads no `data` of a step.
7. The commands of "Checks" write the generated files of both demos and the expected files of the fixtures.
8. `~/code/pico/plan-iso/i2/known-bugs.md` gets one line: "Braces after a field of the GraphQL plugin with a list of objects, such as `Root.pets`, under a type in front of a selection set get a wrong value, because the field declares the type of one item. `crates/isograph_compiler/src/execution_plan.rs`". The PR deletes no line.

## Tests and demo

- A test in [generate_artifacts.rs](../../../crates/typescript_artifacts/tests/generate_artifacts.rs) asserts the type of `data` and the step with `removeLayers` for the literal of `PetDetails`.
- A second test there asserts `removeLayers(…, returnData)` in the plan of `load: fn() => Async* { weight }` with `Pet.weight` of the type `Async<Number>`, and that a call returns an `Async<{ readonly weight: number }>`.
- A test in `execution_plan.rs` asserts that `later: Async* { weight }` has a `PlanBlock` at its own step in `=> { later: … }`, and that in `=> Result* { later: … }` its step has none and the `PlanBlock` of the declaration has a `Block` at `later`.

The demo shows the PR with `PetDetails`, which has a starred type, a type with a name, an entry and a `*_`. Its function reads one cell, and the comment above its literal, which says that the forms change nothing yet, is deleted.

```tsx
// demos/pets/src/PetDetails.tsx
`)(({ data }) => {
  return function PetDetailsComponent() {
    const details = useCell(data);
    if (details.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (details.value.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    const { nicknames, favoritePhrase } = details.value.value;
    if (favoritePhrase.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    return (
      <>
        <h2>Nicknames</h2>
        <p>{nicknames.length === 0 ? 'None' : nicknames.join(', ')}</p>
        <h2>Favorite phrase</h2>
        <p>{favoritePhrase.value.value ?? 'None'}</p>
      </>
    );
  };
});
```

The second test of [app.test.ts](../../../demos/pets/test/app.test.ts), which calls `loadDetails` and renders `PetDetails`, reads the pet with `const { pet } = page.getUnsafe();`, because the `data` of `PetPage` is a cell now.

No literal of a demo stops compiling. The function of every other reader with a type in front stops type checking, because its `data` or the result of its `fn` has the layers of its types in front. These are `HomePage`, `PetPage` and `PetCard` of `demos/pets`, and `BiographySection`, `Card`, `Lineage`, `Nameplate`, `Stepper`, `TimelineRow`, `GalleryPage`, `LineagePage`, `MountRushmorePage`, `TimelinePage`, `RevealFunFact` and `FavoritesPage` of `demos/presidents`. [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md) changes them.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm compile-libs && pnpm --filter @isograph/runtime test
pnpm --filter pets-demo test -u graphql schema
pnpm --filter pets-demo test app -t loadDetails
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

From this PR until [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md), the typecheck of both demos fails, and so do the first test of `app.test.ts` and `generatedPlan.test.ts` of `demos/presidents`, which read the `data` of a reader with `Cell*`.

## Depends on

- [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md), which is on `i2`, for `EnclosingType`, `EntityLayer` and `entry_layers`.
- [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) and [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md). After them, the value at a field whose type starts with `Cell` is a `ReadonlyCell`, also when the field has braces, and each value of the cell holds what the plan of the braces built.
- [pr-braces-inside-a-cell-need-cell-in-front.md](./pr-braces-inside-a-cell-need-cell-in-front.md) and [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md). After them, braces and a `match` are inside a `Cell` only if a `Cell` in front removes it.
- A PR without a file, which lands before this one. After it, braces and a `match` after a field are on its type without the enum layers that a type in front removes. `=> Cell* Async* Result* Option* { pet(id) { name } }` is valid, `=> Cell* Async* { match pet(id) { Pending => {} Ready => {} } }` is an error, and the value at `pet` has each removed enum layer, with the object of the braces inside the variant that holds the type argument. `plan_block` and `layered_type` take the braces from the reader that that PR builds for such a field. Without that PR, a `match` can have arms for a layer that this PR removes.
- [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md), for `removeLayers` and the object that `block_expression` writes.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. The generated plan grows by the call of `removeLayers` in the `field` of a step. The API for plugins grows by `PlanData` and the six types in it, and `ExecutionPlanStep.data` and `PlanStep::SelectionSet` change. The type of `data` changes for every reader with a type in front of its selection set. It changes no core library.

## Decisions needed before the build

### The owner decides

- What does a type in front remove at a list? The owner has put lists aside, so this file is written without a node for an `Array`, as [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#decisions-needed-before-the-build) is. A layer inside an `Array` of a type has no `removed_by` in the reader, and `reader_selection` passes an empty `enclosing_types` into the braces of a field whose type has an `Array`, so every layer there stays. The other option is a `PlanLayers::List`, with which a type in front removes a layer of each item.

### Built as written

- A field of the GraphQL plugin with a list of objects, such as `Root.pets`, declares the type `Pet` of one item, so the compiler cannot tell that its value is a list. Braces after such a field under a type in front get an `Object` node, and the value is wrong at run time. No reader of a demo has this form, and change 8 records it. The rule for lists decides what that field declares.
- For a selection with a removed layer, the compiler writes the type from the declared type of the field. TypeScript no longer computes it from the function of the field, as `read_type` does, so a function whose `readerSelectionSet` returns another shape than the declared type gives a wrong type without an error.
- The value of a block inside another block is computed by the `removeLayers` of the outer one, because a cell that the outer block removes can be around a layer that the inner block removes. `ComputedBy` records that.
- `LayerType.variant` is derived from the declaration of the enum, and the definition of an entity gets no new fact. `Async`, `Result` and `Option` have one variant with their type parameter. [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md) decides it for an enum of a project.
- The typecheck and two tests of the demos fail between this PR and [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md), which also lists `PetDetails.tsx` and the line of `app.test.ts` and loses both when this PR is built first.
- The names `ReaderBlock`, `ComputedBy`, `LayerType`, `ReaderLayer`, `TypeInFrontPosition`, `PlanData`, `PlanBlock`, `PlanLayers`, `RemovedLayer`, `PlanVariants`, `plan_block`, `block_type`, `layered_type`, `block_expression` and `types_of_block` are proposals.
