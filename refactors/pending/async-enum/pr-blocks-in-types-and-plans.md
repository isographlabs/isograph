# A type in front of a selection set removes its layers from the fields and puts them around the selection set

not behavior-preserving

This PR is not built, and nothing in this file has run. It starts from the commits of [pr-braces-are-on-the-type-without-removed-layers.md](./pr-braces-are-on-the-type-without-removed-layers.md), [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md) and [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md), which are not built either. The types and signatures in this file are those of commit 3fd46ee660 on `i2`.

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
    /// What the types in front remove. `None` without a type in front, and
    /// inside a selection set that has one.
    pub block: Option<PlanBlock>, // new
    // It was the one unnamed field.
    pub selections: BTreeMap<SelectionName, ReaderSelectionItem<TVariable, TTypeArguments, TRecord>>,
}

// Each of the four returns what it returns today and, with it, the tree of
// the value that it reads. Their parameters stay.
fn reader_selection_set<TProfile: CompilationProfile>(…) -> DiagnosticResult<(ReaderSelectionSet<VariableName>, BTreeMap<SelectionName, Option<PlanLayers>>)>;
fn reader_item<TProfile: CompilationProfile>(…) -> DiagnosticResult<(ReaderSelectionItem<VariableName>, Option<PlanLayers>)>;
fn reader_body<TProfile: CompilationProfile>(…) -> DiagnosticResult<(NestedSelectionSet<VariableName>, Option<PlanLayers>)>;
fn reader_selection<TProfile: CompilationProfile>(…) -> DiagnosticResult<(ReaderSelection<VariableName>, Option<PlanLayers>)>;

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
    /// In written order.
    pub types_in_front: Vec<LayerType>,
    /// One item for each alias of the selection set. `None` for a value in
    /// which the types in front change nothing.
    pub selections: BTreeMap<SelectionName, Option<PlanLayers>>,
}

/// `Cell`, or an enum with one type parameter.
pub struct LayerType {
    pub entity: EntityName,
    /// The variant whose payload is the type parameter. `None` for `Cell`.
    pub variant: Option<VariantName>,
}

/// Where the removed layers are in one value.
pub enum PlanLayers {
    /// The value is a layer that a type in front removes.
    Removed(RemovedLayer),
    /// The value is an enum that stays.
    Variants(PlanVariants),
    /// The value is the object of braces, of a `when` or of an aliased
    /// selection set without a type in front.
    Object(BTreeMap<SelectionName, Option<PlanLayers>>),
    /// The value is the object of a selection set with types in front.
    Block(PlanBlock),
}

pub struct RemovedLayer {
    pub removed_by: TypeInFrontPosition,
    /// For the value inside the layer.
    pub payload: Option<Box<PlanLayers>>,
}

/// The `block` and the `index` of the `EnclosingType` that removes a layer.
/// `block` counts the selection sets with a type in front outwards, from the
/// `PlanBlock` whose `selections` hold the layer.
pub struct TypeInFrontPosition {
    pub block: usize,
    pub index: usize,
}

pub struct PlanVariants {
    pub entity: EntityName,
    /// One arm for each variant whose payload has a node.
    pub arms: BTreeMap<VariantName, PlanLayers>,
}

// crates/typescript_artifacts/src/param_type.rs
// `object_type`, `item_type`, `nested_type` and `selected_type` get the
// parameter `layers: Option<&PlanLayers>`, the node of the value whose type
// they write.
fn block_type(types_in_front: &[LayerType], object: TypeScriptType, imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError>; // new
fn layered_type<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, owner: TypeOwner, selection: &ReaderSelection<VariableName>, layers: &PlanLayers, imports: &mut ModuleImports) -> DiagnosticResult<TypeScriptType>; // new

// crates/typescript_artifacts/src/generated_plan.rs
fn block_expression(block: &PlanBlock, imports: &mut ModuleImports) -> Result<Expression, IdentifierError>; // new

// crates/typescript_artifacts/src/imports.rs
RuntimeFunctionName::RemoveLayers // written as `removeLayers`
```

Each new struct and enum derives `Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord`, as `ReaderSelectionSet` does. No memo is new. `selectable_reader_selection_set` and `nested_record_plan` return more than before, and the three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) have the answers of today for both. Each caller asks for one field or one plan key and uses all of the answer.

The whole tree of a block stands in the `block` of its selection set, and no selection inside it has a new fact. The reader builds the tree in this way.

- `selectable_reader_selection_set`, for the types in front of a declaration, and the arm for a block in `reader_item` make a `PlanBlock` from the types in front and from the map that `reader_selection_set` returns. If no type is in scope around the block, the `PlanBlock` is the `block` of its selection set. Otherwise it is a `PlanLayers::Block` in the tree of the block around it, and its selection set has `block: None`.
- `reader_selection` asks `entry_layers` with the declared type of the selection, `scope.enclosing_types` and the entries of the selection, and follows the layers from the outside in. A layer with a `removed_by` is a `Removed` with the `block` and the `index` of that `EnclosingType`, and its `payload` is what the layers after it give. An enum layer that stays is a `Variants`, with the arms of the `match` of the selection if it has one on that layer, and with one arm for `variant` otherwise. The arm of `variant` goes on with the layers after it. A `Cell` layer that stays gives `None`.
- After the last layer, braces are an `Object` of their selections. A `match` on the named type itself, as in `match stay { AtHome => {} Boarding => { number } }`, is a `Variants` of that type with the arms of the `match`.
- A `when` and an aliased selection set without a type in front are an `Object`. A nested `fn` gives `None`, because nothing is in scope past a `fn`.
- An `Object` and a `Variants` in which no item has a node are `None`.

The generated type follows the tree together with the declared type.

1. `object_type` writes `block_type` around the object of a selection set with a `block`, and of one at a `PlanLayers::Block`. `block_type` applies the TypeScript type of each type in front once, the first one outside. The TypeScript type of `Cell` is `ReadonlyCell`, as in `typescript_type` ([iso_type_alias.rs](../../../crates/typescript_artifacts/src/iso_type_alias.rs)).
2. `selected_type` writes `layered_type` for a field selection with a node. `layered_type` follows the declared type, which `field_type` returns, and the node from the outside in. It writes nothing for a layer at a `Removed`, and the TypeScript type of each other layer. After the last layer, it writes the object of the braces, the union of the `match`, or the TypeScript type of the rest of the declared type. A `match` on an enum layer that stays is written as today, and its arm of `variant` goes on with the layers after that layer. A selection without a node keeps `read_type`.

### The plan before and after

The generated plan gets no kind of step and no field of a step. `StepField::step` and the step of an aliased selection set copy the `block` of their reader into their `PlanData`, and the `field` of a step with a `block` is the call `removeLayers(block, f)`, where `f` is the `field` that the step has without this PR. This is the step of `PetDetails` in the plan of a pet ([loadable.ts](../../../demos/pets/src/__isograph/loadables/99fae15394b0d500/loadable.ts)). No other step of that plan changes, and its `selectionSets` do not change.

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

const after = {
  kind: 'ConstructOpaqueField',
  // The generated file has the object `petDetailsBlock` in place.
  field: removeLayers(petDetailsBlock, Pet__PetDetails__resolver),
  // `selfKey`, `args` and `data` are those of `before`.
};
```

[pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#an-example-from-start-to-end) shows `petDetailsBlock`. `block_expression` writes a `PlanBlock` as the `Block` of that file. A `LayerType` is `'Entity.Variant'` with a variant and `'Cell'` without one, a map is an array of `{ alias, layers }` in the order of the map, each alias has the cast `as SelectionName`, and `None` is `null`.

A step of an aliased selection set has `returnData` as its `field` today, so the step of an aliased block is `removeLayers(block, returnData)`. The selection set of a block inside a block has `block: None`, so its step keeps `returnData`, and the `removeLayers` of the outermost block computes its value. `loadable_plan` puts the item after the `=>` of a `fn` under the alias `value`, so a block there is an aliased block with a `block` of its own, and `execute` returns its value as it is.

### From the literal to the value

1. `selectable_reader_selection_set` of `Pet.PetDetails` puts the three types in front into `Scope.enclosing_types`, with `block: 0` and the `index` 0, 1 and 2.
2. For `*await nicknames`, `entry_layers` returns `Cell` removed by (0, 0), `Async` by (0, 1) and `Result` by (0, 2), and `reader_selection` returns three `Removed`, each in the `payload` of the one before. For `*_ favoritePhrase`, `entry_layers` returns `Cell` removed by (0, 0), an `Async` that stays, `Result` removed by (0, 2) and an `Option` that stays. `reader_selection` returns a `Removed`, in it a `Variants` of `Async` with the arm `Ready`, and in that arm a `Removed`. Both `ReaderSelection`s are those of today.
3. The reader of `Pet.PetDetails` has a `block` with `Cell`, `Async` with `Ready`, `Result` with `Ok`, and the two trees.
4. `param_type_module` asks for that reader. `layered_type` writes `ReadonlyArray<string>` and `Async<Option<string>>`, and `block_type` writes the type `After` of the first section around the object.
5. `nested_record_plan` of the record of a pet builds the step of `PetDetails`, whose `PlanData` has the `block`. `generated_plan.rs` writes the step `after`.
6. At run time, the executor constructs the two fields, builds `{ favoritePhrase: F, nicknames: N }` and calls the function that `removeLayers` returned. `Pet__PetDetails__resolver` gets one cell as `data`, and [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#an-example-from-start-to-end) has each value that the cell holds.

## Why

The syntax, the validation of the entries, the declared cells and `removeLayers` are in place, and a reader still gets what it gets without its types in front. The compiler knows from the declared types where each removed layer is. It writes that into the type of the reader and into the plan, so the executor inspects no value to find a layer.

The tree stands at the outermost block, and not in the selections, because readers are compared for equality, in the `FieldValue` that `captured_values` looks for in the plan around a `fn`, which holds the reader of the braces of a selection, and in the set of readers of a `RecordPlanKey`. With a fact about removed layers in each selection, the reader of `pet(id) { name }` under `Cell* Async*` would differ from the one in a nested `fn` with only `Cell*` in front, and the `fn` would construct `pet(id)` again, although the executor constructs the same value for both.

## Changes

1. In [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs), `ReaderSelectionSet` gets its two named fields, and each place that builds one or reads its `.0` follows. The four reader functions return the tree as "The types and the signatures" says, and `reader_loadable` uses only the item of what `reader_item` returns. `compose_selection_set` of [execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs) copies `block`.
2. In [check_value.rs](../../../crates/isograph_compiler/src/check_value.rs), `Scope` gets `enclosing_types`. Of the eight places that build a `Scope`, `selectable_reader_selection_set` passes `types_of_block` of the types in front of the declaration, and the seven others pass an empty slice. Two of them are in `reader_loadable`, because nothing is in scope past a `fn`. The arm for a block in `reader_item` passes the types of the block first, and then the ones that it received with 1 added to each `block`. [enclosing_types.rs](../../../crates/isograph_compiler/src/enclosing_types.rs) gets `types_of_block`, which `enclosing_types_of_item` calls for each selection set around its item, and `EnclosingType` derives `Clone`.
3. [execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs) gets `PlanData`, the six types in it and the two changed types. `StepField::step` and the step of an aliased selection set in `plan_selection_set` build a `PlanData`. [lib.rs](../../../crates/isograph_compiler/src/lib.rs) exports the new types.
4. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs) gets `block_type`, `layered_type` and the parameter `layers`, used as the two rules say. [loadable.rs](../../../crates/typescript_artifacts/src/loadable.rs) passes `None` to `item_type`.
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

No literal of a demo stops compiling. With this PR alone, the function of every other reader with a type in front stops type checking, because its `data` or the result of its `fn` has the layers of its types in front, and the first test of `app.test.ts` and `generatedPlan.test.ts` of `demos/presidents` fail, because they read the `data` of a reader with `Cell*`. CI runs the typecheck and the tests of both demos, so this PR cannot land before [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md), which changes those readers and tests. The three PRs, [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md), this one and the one of the demos, are reviewed one by one and land together. The file of the demos also lists `PetDetails.tsx` and the line of `app.test.ts`, which are changes of this PR.

## Depends on

- [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md), which is on `i2`, for `EnclosingType`, `EntityLayer` and `entry_layers`.
- [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) and [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md), which are on `i2`. After them, the value at a field whose type starts with `Cell` is a `ReadonlyCell`, also when the field has braces, and each value of the cell holds what the plan of the braces built.
- [pr-braces-are-on-the-type-without-removed-layers.md](./pr-braces-are-on-the-type-without-removed-layers.md) and [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md). After them, braces and a `match` after a field are on its type without the layers that a type in front removes, so a `match` has no arm for a layer that this PR removes, and the value at the field still has each removed layer. The tree and `layered_type` follow the reader that the first of them builds for such a field.
- [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md), for `removeLayers` and the `Block` that `block_expression` writes.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. The generated plan grows by the call of `removeLayers` in the `field` of a step. The API for plugins grows by `PlanData` and the six types in it, and `ExecutionPlanStep.data` and `PlanStep::SelectionSet` change. The type of `data` changes for every reader with a type in front of its selection set. It changes no core library.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- The owner has put lists aside. The tree has no node for an `Array`, as in [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#decisions-needed-before-the-build), so a layer inside an `Array` stays, also where validation accepts an entry or a starred type for it, and the braces of a field whose type has an `Array` start with no type in scope.
- For a selection with a node, the compiler writes the type from the declared type of the field. TypeScript no longer computes it from the function of the field, as `read_type` does, so a function whose `readerSelectionSet` returns another shape than the declared type gives a wrong type without an error.
- `LayerType.variant` is the variant of the enum whose declared payload is its type parameter, found with `entity_body` and `declared_variant_payload`, and the definition of an entity gets no new fact. It is `Ready` for `Async`, `Ok` for `Result` and `Some` for `Option`. [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md) decides it for an enum of a project.
- The names `LayerType`, `TypeInFrontPosition`, `PlanData`, `PlanBlock`, `PlanLayers`, `RemovedLayer`, `PlanVariants`, `block_type`, `layered_type`, `block_expression` and `types_of_block` are proposals.
