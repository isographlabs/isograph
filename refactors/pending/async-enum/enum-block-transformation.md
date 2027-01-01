# An entry before a field removes its layer from the generated types and from the value

These three PRs make the compiler and the runtime act on the enums of a block and on the entries before a field. PR 1 puts the braces of a field on its named type. PR 2 adds the runtime function `removeLayers`. PR 3 makes the compiler write the type of a block and call `removeLayers` in the generated plan. A layer is removed exactly where an entry with an introduced name stands, as in `Async(*await) Result(*catch) { *catch *await name }`. They are the last PRs of track B in [enum-block-prs.md](./enum-block-prs.md). They build the sections "The type of a selection set", "Blocks", "Names", "The value of a block", "Lists" and "Run time" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), which this doc calls the main doc. What the starred enum and `*_` add is in [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md). Nothing in this doc is built, and nothing has run. Every statement about the code after the PRs is derived by reading those docs and the code.

## The code today

- `runPlan` builds the `data` of a step from `step.data` with `selectionData` and passes it to `step.field` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L349-L376)). A selection set in a plan is a list of `{ alias, valueIndex }` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L118-L133)).
- An aliased selection set, such as `details: { name }`, is a step of its own. The compiler appends it before the step that reads it ([execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs#L1017-L1031)). The generated step is a `ConstructOpaqueField` with the function `returnData` and the selection set as `data` ([generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs#L346-L359), [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L250-L254)). The fields inside it are steps of the same plan, on the same record ([execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs#L512-L537)).
- The braces of a selection are on the declared type of the field with all of its layers ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L776-L797)). A `match` with one arm for each variant goes through a layer. Each layer is then one nested plan with a `selectVariant` step for each variant and a `readMatch` ([loadable.ts](../../../demos/pets/src/__isograph/loadables/99fae15394b0d500/loadable.ts#L121-L226)). `readMatch` takes the arm whose value is not null ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L261-L271)).
- `param_type.rs` writes `data` as a `ReadonlyCell` of the object of the selection set ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L53-L59)) and an aliased selection set as an object ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L153)). For a field with a function it writes `ReturnType<typeof …__read<…>>`, so TypeScript computes this type from the function of the field ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L234-L259)).
- The types and the plans of a declaration come from its `ReaderSelectionSet` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L111-L163)). `PlanStep` and `ExecutionPlanStep` are in the API for plugins ([plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#L1834-L1862)).

## The example

`Pet.name` has the type `Async<Result<String>>`, `Pet.favoritePhrase` has `Async<Result<Option<String>>>`, and `Pet.age` has `Async<Result<Number>>`. The types of this doc are written without `Cell`, and the value at each field in the object of a selection set is a plain value.

```ts
export const PetCard = iso(`
  field Pet.PetCard => Async(*await) Result(*catch) {
    *catch *await name
    *catch *await favoritePhrase
    later: Async(*awaitLater) Result(*catchLater) {
      *catchLater *awaitLater age
    }
  }
`)(({ data }) => …);
```

## The types

1. For a field selection, the compiler takes the layers of the field from the outside in. It writes nothing for a layer that is removed, and `Async<…>`, `Result<…>`, `Option<…>` or `ReadonlyArray<…>` for a layer that stays. At the named type it writes the object of the braces, the union of a `match`, or the type of the entity if the selection has no braces.
2. For a block, it writes the object of the selections with one application of each enum of the block around it, the first enum outside. `data` is a `ReadonlyCell` of the type of the selection set of the declaration, and an aliased block has its type at its alias.

```rust
// crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelectionSet<V, A = Vec<IsoType>, R = IsoType> {
    /// The enums of the block in written order. Empty without a block.
    pub enums: Vec<EntityName>, // PR 3
    pub selections: BTreeMap<SelectionName, ReaderSelectionItem<V, A, R>>,
}
pub struct ReaderSelection<V, A = Vec<IsoType>, R = IsoType> {
    /// From the outside in.
    pub layers: Vec<Layer>, // PR 1. PR 3 makes it a Vec<Layer<EnumLayer>>.
    // the other fields as today
}

// crates/typescript_artifacts/src/param_type.rs, in place of `read_type`
fn layered_type(layers: &[Layer<EnumLayer>], named: TypeScriptType, imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError>; // PR 1, with &[Layer]
fn block_type(enums: &[EntityName], object: TypeScriptType, imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError>; // PR 3
```

- `Layer`, `type_layers`, `EnumLayer`, `EnumOfBlock` and `entry_layers` are those of [enum-name-usage-validation.md](./enum-name-usage-validation.md). In PR 1, `layers` is the result of `type_layers`. In PR 3, it is the result of `entry_layers`, and this doc reads the `removed_by` of each layer from it.
- `entry_layers` takes the enums around the selection as `&[EnclosingEnum]`. In PR 3, the `Scope` of the reader holds them, with the nearest block first, as it holds the variables of each enclosing `fn` today ([check_value.rs](../../../crates/isograph_compiler/src/check_value.rs#L23-L28)).
- `param_type_module` and the arm for an aliased selection set in `item_type` call `block_type`, and `selected_type` calls `layered_type`.

The first type below is the `data` of `Pet__PetCard__param` after PR 1, and the second is the `data` after PR 3.

```ts
data: ReadonlyCell<{
  readonly favoritePhrase: Async<Result<Option<string>>>;
  readonly later: { readonly age: Async<Result<number>> };
  readonly name: Async<Result<string>>;
}>;

data: ReadonlyCell<
  Async<
    Result<{
      readonly favoritePhrase: Option<string>;
      readonly later: Async<Result<{ readonly age: number }>>;
      readonly name: string;
    }>
  >
>;
```

The output type does not change. A block changes what the function of its field receives, and the output type is what that function returns.

## What changes in the plan

The plan gets one runtime function that a generated plan calls. It gets no kind of step and no field of a step, and a selection set stays a list of `{ alias, valueIndex }`. That a function carries the block is a choice of this doc.

```ts
// libs/isograph-runtime/src/removeLayers.ts
export function removeLayers<TInput, TOutput>(
  block: Block,
  field: (input: TInput) => TOutput,
): (input: TInput) => TOutput;

type VariantKind = `${string}.${string}`;
type Block = { enums: ReadonlyArray<VariantKind>; selections: Selections };
type Selections = ReadonlyArray<{ alias: SelectionName; layers: Layers }>;
type Layers =
  | { kind: 'Removed'; block: number; index: number; payload: Layers }
  | { kind: 'Variants'; arms: ReadonlyArray<Arm> }
  | { kind: 'List'; item: Layers }
  | { kind: 'Object'; selections: Selections }
  | { kind: 'Block'; block: Block }
  | null;
type Arm = { kind: VariantKind; payload: Layers };
```

- The step whose `data` is the selection set of a block carries the block. Its `field` is `removeLayers(block, f)`, where `f` is the `field` of the same step without the block. For a field declaration, `f` is the function of the field. For a block after an alias, `f` is `returnData`.
- `enums` has, for each enum of the block in written order, the `kind` of the variant that `removable_layer` of [enum-block-syntax.md](./enum-block-syntax.md) returns. `selections` has every alias of the object. `layers` says where the removed layers are in the value at that alias, and it is `null` if there is none. Every property is `readonly`.
- `Removed` is at an enum value whose layer has a `removed_by`, and `block` and `index` are those of the `EnumOfBlock`. `Variants` is at an enum value that stays, which is a layer without an entry or a `match`. It has an arm for each variant with a removed layer in its payload. `List` is at an array. `Object` is at the object of the braces of a field, of an arm, of a `when` or of an aliased selection set without enums, and the walk ends at the `null` of a `when`. `Block` is at the object of a block inside the block.
- The tree needs `Variants` and `Object` although only an entry removes a layer, because an entry can stand before a field at any depth of the selections, below layers that stay.
- A `_`, the value of a nested `fn` and a value without a removed layer have the `layers` `null`.
- `Cell` is a further kind of layer in this tree, and [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) has its rules. A field of the GraphQL plugin returns a cell of its `Async`, so an entry removes that `Async` only after the rules of that doc have removed the `Cell` around it.
- Only a block that is not inside another block has a `removeLayers`. A block inside it is a `Block` in its `layers`, and the step of that inner block keeps `returnData`. The steps, the nested plans, their `selectionSets` and every `{ alias, valueIndex }` are those of the same declaration without its enums and entries.

```rust
// crates/isograph_compiler/src/execution_plan.rs
/// `block` is `Some` for a block that is not inside another block.
pub struct PlanData { pub selection_set: PlanSelectionSet, pub block: Option<PlanBlock> }

// crates/typescript_artifacts/src/generated_plan.rs
fn block_expression(block: &PlanBlock, imports: &mut ModuleImports) -> Result<Expression, IdentifierError>;
```

`ExecutionPlanStep::data` becomes an `Option<PlanData>`, and `PlanStep::SelectionSet` holds a `PlanData`. `PlanBlock` and `PlanLayers` have the members of `Block` and `Layers`, with a `BTreeMap` from alias in place of each list. `RuntimeFunctionName` gets `RemoveLayers`. These types are in the API for plugins, so PR 3 updates `plugin-api.md`.

## The plan of the example

This is the plan of the same selections without the enums and the entries, shown without arguments and casts. It is derived by reading `nested_record_plan`, and the compiler has not written it.

```ts
// petPlan, which runs on the record of one pet
steps: [
  /* 0 */ { kind: 'ConstructField', field: Pet__favoritePhrase, data: null, nested: wholeRecord },
  /* 1 */ { kind: 'ConstructField', field: Pet__age, data: null, nested: wholeRecord },
  /* 2 */ { kind: 'ConstructField', field: Pet__name, data: null, nested: wholeRecord },
  /* 3 */ { kind: 'ConstructOpaqueField', field: returnData, data: [{ alias: 'age', valueIndex: 1 }] },
  /* 4 */ { kind: 'ConstructOpaqueField', field: Pet__PetCard,
            data: [{ alias: 'favoritePhrase', valueIndex: 0 }, { alias: 'later', valueIndex: 3 },
                   { alias: 'name', valueIndex: 2 }] },
],
```

After PR 3, steps 0 to 3 and the `data` of step 4 are the same, and the `field` of step 4 is `removeLayers(petCardBlock, Pet__PetCard)`. The generated file writes the block in place. The other four constants are names of this doc for the parts that occur more than once. The `Option` of `favoritePhrase` has no entry and no removed layer inside it, so the `payload` of `result` is `null`.

```ts
const enums = ['Async.Ready', 'Result.Ok'];
const result = { kind: 'Removed', block: 0, index: 1, payload: null };
const asyncResult = { kind: 'Removed', block: 0, index: 0, payload: result };
const later = { enums, selections: [{ alias: 'age', layers: asyncResult }] };
const petCardBlock = {
  enums,
  selections: [
    { alias: 'favoritePhrase', layers: asyncResult },
    { alias: 'later', layers: { kind: 'Block', block: later } },
    { alias: 'name', layers: asyncResult },
  ],
};
```

## What the executor does

The executor does not change. Every step constructs what it constructs without the block, so the section "Run time" of the main doc holds. The steps below are for a `data` that is one cell of an object with a plain value at each field, and that holds a new object after each change. [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) says how a selection set gets such an object from fields that return cells.

1. `runPlan` runs steps 0 to 3. Values 0, 1 and 2 are the values of the three fields. Value 3 is the object `{ age }`, in which `age` is an `Async<Result<number>>`.
2. For step 4, `runPlan` builds the `data` of the step, as for every step. This is a cell D of `{ favoritePhrase, later: { age }, name }` with every layer in place. D holds a new object when value 0, 2 or 3 changes.
3. `runPlan` calls the `field` of step 4 with D as `data`. This is the function that `removeLayers(petCardBlock, Pet__PetCard)` returned. It calls `Pet__PetCard` with the same input, except that `data` is `mapCell(D, (object) => valueOfBlock(petCardBlock, object))`. That cell is the `data` of `PetCard`. It reads only D, and it holds one plain value and a new one after each change of D.
4. `valueOfBlock` walks the object along `selections` and `layers`. At a `Removed`, it reads the `kind` of the enum value. If that is the `kind` in `enums` of the block of the node, the walk goes on in `value` with `payload`. Otherwise it records the enum value for that enum of that block and ends there, because a layer inside this value does not exist. At a `Variants` it goes on in `value` with the arm of the current `kind`, if there is one. At a `List` it visits each item, and at an `Object` each selection. At a `Block` it walks the selections of the inner block and then does 5 and 6 for that block. A value that is recorded for an enum of an outer block goes on to the outer block.
5. If a value is recorded for an enum of the block, the enum with the lowest `index` counts, because the layer of the first enum is decided first. The value of the block is the enum value that was recorded first for this enum, such as `{ kind: 'Result.Err', value: null }`, inside one `{ kind, value }` with the `kind` of `enums` for each enum before it.
6. Otherwise the value of the block is a new object in which each `Removed` enum value is replaced by its `value`, inside one `{ kind, value }` for each entry of `enums`, the first outside. An enum whose name no entry uses still gives the block its layer in this way.

`data` holds these values over time.

- At construction all three fields are `Pending`. The walk records the `Pending` of `age` for enum 0 of `later`, and the `Pending` of `favoritePhrase` and of `name` for enum 0 of the field. `data` holds `{ kind: 'Async.Pending', value: null }`.
- The store sets `name` to `Ready(Ok('Makayla'))` and `favoritePhrase` to `Ready(Ok(None))`. Nothing is recorded for the field. `data` holds `Ready(Ok({ name: 'Makayla', favoritePhrase: { kind: 'Option.None', value: null }, later: { kind: 'Async.Pending', value: null } }))`.
- The store sets `age` to `Ready(Err)`. The walk records it for enum 1 of `later`, so `later` is `{ kind: 'Async.Ready', value: { kind: 'Result.Err', value: null } }`. The field stays `Ready(Ok(…))` with a new object.
- The store sets `name` to `Ready(Err)`. `data` holds `{ kind: 'Async.Ready', value: { kind: 'Result.Err', value: null } }`.

The main doc decides the order for two fields in different states. While `name` is `Pending` and `favoritePhrase` is `Ready(Err)`, `Async(*await) Result(*catch)` gives `Pending`, and `Result(*catch) Async(*await)` gives `{ kind: 'Result.Err', value: null }`.

## Entries and nesting

- A layer without an entry stays. In `field Pet.PetCard => Async(*await) Result(*catch) { *catch *await name, *await age }`, the type is `Async<Result<{ name: string; age: Result<number> }>>`. The `layers` of `age` are the `Removed` of the `Async` with the `payload` `null`.
- In a block inside a block, a layer that an enum of the outer block removes has `block: 1`. The walk reads the object of the inner block before the layers of that block are around it. With `*await age` in `later` above, the field is `Pending` while `age` is `Pending`, and `later` does not wait for `age`. This is rule 1 of "Which block removes a layer" of the main doc.
- In a list, the layers of each item are the `item` of a `List`. A value that is recorded in one item counts for the block. An empty list records nothing, and step 6 gives a new array.
- The plan of a nested `fn` is a plan of its own, and a block in the selection set of the `fn` has its own `removeLayers` there.
- A `match` stands before the entries of its field and handles the outermost enum that no entry removes. A `match` with an arm for a layer that an entry removes is an error from PR 3 on, as the main doc states.

## The PRs

### PR 1: the braces of a field are on its named type

- It adds `ReaderSelection.layers` as a `Vec<Layer>` and `layered_type`, which writes the layers around the object.
- In the plan, each enum layer is the nested plan that a `match` with one arm for each variant has today. The arm of a variant whose payload is the type argument has the next layer or the braces as its nested plan. Every other arm has `wholeRecord`, so the reader gets `{ kind: 'Async.Pending', value: null }`. This lowering is a choice of this doc, and it adds nothing to the plan.
- It changes `field_declaration.rs`, `validation.rs` and `execution_plan.rs` in `crates/isograph_compiler/src`, `param_type.rs` in `crates/typescript_artifacts/src`, the declarations and the generated files of both demos, and the pages of `docs-website/docs` that show a `match` on `Async`, `Result` or `Option`.
- It depends on [enum-name-usage-validation.md](./enum-name-usage-validation.md) for `type_layers`. It also needs the step of a variant, a `readMatch` that takes the arm of the `kind` of the record, and the step for each item of a list, which is `selectListVariant` of [async-enum-prs.md](./async-enum-prs.md) for the payload of a variant. Item 3 of "Not decided" says what is open about these.
- It changes what an author writes and the generated types, so the owner approves it.
- The demos show that each `match` whose other arms are empty becomes braces, and that a component reads `null` in place of `{}` in those variants. The tests of the compiler show the `data` type of a field with braces below a layered field, and the fixtures show the generated plan.

### PR 2: `removeLayers` is in the runtime

- It adds `removeLayers`, `valueOfBlock` and the types `Block`, `Selections`, `Layers` and `Arm` in the new `libs/isograph-runtime/src/removeLayers.ts`, and exports `removeLayers` from `@isograph/runtime`.
- It is a behavior-preserving addition, and no generated plan calls the function yet. It depends on `mapCell` of the PR of track A that puts the cell functions into `@isograph/runtime` ([data-as-one-cell.md](./data-as-one-cell.md)). It adds a function that the execution plan calls, so the owner approves it.
- The tests in `libs/isograph-runtime` show steps 4 to 6 on plain objects: the values of the example above, a list, a block inside a block, and an enum without a recorded value.

### PR 3: the compiler writes the type of a block and calls `removeLayers`

- It adds `ReaderSelectionSet.enums`, the enums in `Scope`, `block_type`, `PlanData`, `PlanBlock`, `PlanLayers`, `block_expression` and `RuntimeFunctionName::RemoveLayers`, and makes `ReaderSelection.layers` the result of `entry_layers`.
- It changes `field_declaration.rs`, `check_value.rs`, `validation.rs` and `execution_plan.rs` in `crates/isograph_compiler/src`, `param_type.rs`, `generated_plan.rs` and `imports.rs` in `crates/typescript_artifacts/src`, `plugin-api.md`, and both demos with their generated files.
- It depends on PR 1, PR 2, [enum-block-syntax.md](./enum-block-syntax.md) and [enum-name-usage-validation.md](./enum-name-usage-validation.md), and on [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) for a `data` with a plain value at each field. It changes the execution plan and the API for plugins, so the owner approves it.
- A `match` with an arm for a layer that an entry removes is an error from this PR on, and each such `match` in the demos is rewritten. Both demos change to blocks in this PR, and `demos/presidents` also gets each form that `demos/pets` does not use. `PetPage` of the pets demo has a `match` with three levels today ([PetPage.tsx](../../../demos/pets/src/PetPage.tsx#L5-L21)), and this after PR 3:

```ts
// data: ReadonlyCell<Async<Result<Option<{ pet: { PetCard: …; loadDetails: … } }>>>>
export const PetPage = iso(`
  field Root.PetPage(id: String) => Async(*await) Result(*catch) Option(*nonNull) {
    *nonNull *catch *await pet(id) {
      PetCard
      loadDetails: fn() => PetDetails
    }
  }
`)(({ data }) => …);
```

- The tests show the `data` type of the example above and its generated plan with `petCardBlock`, and the tests of the demos show `Pending`, `Err` and the loaded page of `PetPage`.

## The differences from upstream

- Upstream returns `MissingData` for the whole selection set of a client field if one value is missing ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L179-L187)), also below a linked field ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L840-L849)), and the read then suspends ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L91-L121)). Here the author writes the enum and the entries, and a layer without an entry stays at its field, because the type of each field states whether it loads.
- Upstream throws `NetworkError` from the read if the one request of the fragment failed ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L111-L114)). Here a `Result` in front of a selection set gives `Err` as a value in `data`, because a field never throws.
- Upstream leaves a null link at its field ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L813-L817)) and a null item in its list ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L722-L725)). Here that is the default, and an entry moves the `None` to the block, because the main doc gives the three enums one rule.
- A field with `@loadable` upstream and a nested `fn` here do not differ. Upstream gives the parent a function, and the data of the field is not part of the read of the parent ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L278-L310)).

## Not decided

1. It is not decided what the step of an aliased selection set appends. PR 3 needs the cell that `returnData` received as `data`. If the step stays a `ConstructOpaqueField` and `returnData` returns `data`, the value is a constant cell around a cell. One option makes the step a `ConstructField` with `wholeRecord`, whose function returns the cell of its record. It depends on how the executor knows that a function returned a cell. The other option is a kind of step whose value is its `data`. It grows the plan, and a block after an alias then needs another place for its `Block`. This item blocks the build of PR 3, because the doc builds neither option.
2. It is not decided what the braces of an arm of a `match` are on if the payload of the variant has layers, as in `match pet(id) { Pending => {} Ready => { PetCard } }`. Either they are on the named type, as the braces of a field, or on the payload, as today. This item blocks the build of PR 1, because the doc builds neither option.
3. It is not decided how a step says that its nested plan runs on a variant or on each item of a list. The plan gets a kind of step for each, or `selectVariant` and `selectListMember` stay functions that return a `ConstructedField` which only the runtime uses. This item blocks the build of PR 1, because the doc builds neither option.
4. It is not decided whether `valueOfBlock` keeps the result for a part of the value that is the same object as before. This doc builds the option without it, so PR 2 can be built: each change walks the whole value of the block, and a list of n pets with one write for each pet walks n times n items. With it, a part that did not change is also the same object for React.
5. Item 1 of "Not decided" in [enum-block-syntax.md](./enum-block-syntax.md#not-decided) decides whether a block can stand after the `=>` of a `fn`. It does not block these PRs: if it can, its step is the step of a block after an alias.
6. Item 2 of "Not decided" in [enum-block-declaration.md](./enum-block-declaration.md#not-decided) decides which value the layer of a block has if two removed layers of one enum have different variants that do not hold the value that stays. It does not block these PRs, because `Async`, `Result` and `Option` have one such variant each, without a payload. Step 5 builds the option that the value counts which the walk records first, in the order of the aliases.
