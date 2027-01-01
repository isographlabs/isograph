# The braces on a member of a struct go through the `Cell` and `Array` layers of its type

not behavior-preserving

Nothing in this file is built, and no code of it has run. The session that built the `Cell` type ([pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md)) ran two things that this file states: `Cell<String>` is valid as the type of a member, and braces on a field with `to Cell<Async<Result<Pet>>>` are the error "Field `Cell<Async<Result<Pet>>>.name` is not defined." A test on `i2` asserts what a member with two `Array` layers does today ([members.rs](../../../crates/isograph_compiler/src/iso_type_tests/members.rs#L43-L57)). Every other statement is derived from the code at commit 3127c33486, and the TypeScript below is not type checked.

## What

### What changes for an author

```iso
struct Pet {
  name: String
}

struct Kennel {
  favorite: Cell<Pet>
  guest: Cell<Option<Pet>>
  all: Cell<Array<Pet>>
  each: Array<Cell<Pet>>
  rows: Array<Array<Pet>>
}
```

1. The braces on a member whose type has a `Cell` at its outside select from the type inside the cell, and the reader gets a cell of the object of the braces.

   ```tsx
   export const KennelCard = iso(`
     field Kennel.KennelCard => {
       favorite {
         name
       }
     }
   `)(({ data }) => {
     // Before this PR, `name` is the error "Field `Cell<Pet>.name` is not defined."
     // After this PR, favorite is a ReadonlyCell<{ readonly name: string }>.
     return function KennelCardComponent() {
       const { favorite } = useCell(data);
       const { name } = useCell(favorite);
       return <p>{name}</p>;
     };
   });
   ```

2. The braces go through every `Cell` and every `Array` at the outside of the type, in the order in which the type has them. `all { name }` is the error "Field `Cell<Array<Pet>>.name` is not defined." before this PR and a `ReadonlyCell<ReadonlyArray<{ readonly name: string }>>` after it. `each { name }` is the error "Field `Cell<Pet>.name` is not defined." before this PR and a `ReadonlyArray<ReadonlyCell<{ readonly name: string }>>` after it.
3. The braces on a member with two `Array` layers select from one item of the inner list. `rows { name }` is the error "Field `Array<Pet>.name` is not defined." before this PR and a `ReadonlyArray<ReadonlyArray<{ readonly name: string }>>` after it.
4. A field that is declared on `Array<T>` or on `Cell<T>` cannot be selected in the braces of a member that has this layer at its outside. With `field<T> Array<T>.first to T`, `rows { first { name } }` is valid before this PR and the error "Field `Pet.first` is not defined." after it.
5. A `match` on a member is on the same type as its braces. `match guest { Some => { name }, None => {} }` is the error "… is an opaque entity, so it has no variants to match." before this PR, and the reader gets a `ReadonlyCell` of the union of the `match` after it.

A member that is selected without braces gives the value of the member as it is in the record, as today. `favorite` gives the cell itself, with the type `ReadonlyCell<Pet>`. A member whose type is a type parameter, as `node: T` is, has no layer, also when `T` stands for a `Cell` or an `Array`, as today. A member with one `Array` layer, as `terms: Array<TermRef>` is, keeps its braces and its reader type.

### What changes in the generated plan

The generated plan of every project changes. Each step of a member calls `selectMember` with a second argument, and no plan calls `selectListMember`. The execution plan gets no new kind of step and no new key.

The step of `PresidentList.presidents`, of the type `Array<President>`, is this before the PR ([loadable.ts](../../../demos/presidents/src/__isograph/loadables/7567d5f805394b4c/loadable.ts#L223-L230)):

```ts
{
  kind: 'ConstructField',
  field: selectListMember('presidents'),
  selfKey: null,
  args: [],
  data: null,
  nested: getRecordPlan5,
},
```

After the PR, it is this:

```ts
{
  kind: 'ConstructField',
  field: selectMember('presidents', ['Array']),
  selfKey: null,
  args: [],
  data: null,
  nested: getRecordPlan5,
},
```

The step of a member without a layer changes from `field: selectMember('id'),` to `field: selectMember('id', []),`. The second argument has the layers of the declared type of the member, from the outside in. The compiler always writes it, also when it is `[]`.

```ts
// libs/isograph-runtime/src/executionPlan.ts

// This type is new, and the file does not export it.
type MemberLayer = 'Array' | 'Cell';

// The parameter `layers` is new.
export function selectMember<Name extends string>(
  name: Name,
  layers: ReadonlyArray<MemberLayer>,
): (input: {
  readonly self: { readonly [member in Name]: unknown };
}) => ConstructedField<unknown>;

// `selectListMember` is removed, also from the exports of `@isograph/runtime`.
```

`@isograph/runtime` gets no new export. `ConstructedField`, `applyDirectly`, `selectVariant`, the kinds of steps and the executor do not change.

```rust
// crates/isograph_compiler/src/selectable_definition.rs

// This enum is new.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::IntoStaticStr)]
pub enum MemberLayer {
    Array,
    Cell,
}

// `SelectListMember` is removed, `SelectMember` gets its payload, and the enum
// no longer derives `Copy`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectableFunction {
    Attached,
    SelectMember(Vec<MemberLayer>),
    Plugin(ExportOfPlugin),
}

// This function is new. It returns the layers from the outside in, and the
// type inside them.
fn member_layers(type_: &IsoType) -> (Vec<MemberLayer>, &IsoType);
```

`member_layers` takes a layer off while the type is the entity `Array` or the entity `Cell` with exactly one type argument, and goes on in that argument. It finds the two entities with `OpaqueBuiltIn::of_entity` ([built_in.rs](../../../crates/iso_types/src/built_in.rs#L34-L38)). It reads the declared type, in which no type parameter is replaced. `Cell<Array<Pet>>` gives `[Cell, Array]` and `Pet`. `Option<Cell<Pet>>` and `T` give no layer and the type itself.

Each member of `Kennel` has this step and this reader type:

- `favorite { name }` has the step `selectMember('favorite', ['Cell'])` and the reader type `ReadonlyCell<{ readonly name: string }>`. `favorite` without braces has the same step and the reader type `ReadonlyCell<Pet>`.
- `all { name }` has the step `selectMember('all', ['Cell', 'Array'])` and the reader type `ReadonlyCell<ReadonlyArray<{ readonly name: string }>>`. `all` without braces has the same step and the reader type `ReadonlyCell<ReadonlyArray<Pet>>`.
- `each { name }` has the step `selectMember('each', ['Array', 'Cell'])` and the reader type `ReadonlyArray<ReadonlyCell<{ readonly name: string }>>`. `each` without braces has the same step and the reader type `ReadonlyArray<ReadonlyCell<Pet>>`.

A step serves every reader of its member, so a plan that selects `favorite` with braces and without has one step.

These generated files change, because each of them has a step of a member:

- `demos/pets/src/__isograph/loadables/52434a9079778c9a/loadable.ts` and `demos/pets/src/__isograph/loadables/99fae15394b0d500/loadable.ts`.
- `demos/presidents/src/__isograph/loadables`: `08c2036814789e76/loadable.ts`, `108f2bd260eae3c5/loadable.ts`, `3e3a43e463de91fe/loadable.ts`, `69e1e2a1a39aa6e7/loadable.ts` and `7567d5f805394b4c/loadable.ts`. The third and the fifth also lose their import of `selectListMember`.
- 17 files `loadable.ts.expected` under `crates/isograph_cli/tests/fixtures/compile`. The cases `graphql-aliases`, `graphql-link-from-the-project-with-data`, `graphql-list-with-an-object-twice`, `graphql-objects`, `graphql-query-type-with-id`, `graphql-recursive-fn`, `graphql-two-links`, `graphql-two-types-with-one-id`, `graphql-fn-under-a-link-from-the-project`, `plugin-defined-and-not-listed`, `plugin-field-listed-and-not-defined` and `plugin-files` have it in `7dcb5122cc1a4012`, `graphql-fn-on-an-object` in `712a65a13f95e138`, `no-errors` in `87a256d3d233249d`, and `graphql-several-pages` in `52434a9079778c9a`, `99fae15394b0d500` and `b69dcd1038eb454d`. No file of the `lsp`, `plugin` and `format` cases has a step of a member.

The demo change of this PR changes five generated files of `demos/presidents` that are not in this list, and "Tests and demo" has them.

### How it is built

The section above has `MemberLayer`, `SelectableFunction`, `member_layers` and the signature of `selectMember`. These are the other new and changed signatures:

```rust
// crates/isograph_compiler/src/selectable_definition.rs. Both signatures stay.
#[memo]
pub fn field_target<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, field: SelectableKey) -> Option<DiagnosticResult<IsoType>>;
#[memo]
pub fn field_function<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, field: SelectableKey) -> DiagnosticResult<SelectableFunction>;

// crates/typescript_artifacts/src/imports.rs. `SelectListMember` is removed.
pub(crate) enum RuntimeFunctionName { Execute, ReadFields, ReadMatch, ReadRecord, ReturnData, SelectMember, SelectVariant, WholeRecord }
```

```ts
// libs/isograph-runtime/src/cell.ts. The function is new, and `index.ts` does
// not export it.
export function constructLatest<T, C>(
  cell: ReadonlyCell<T>,
  construct: (value: T) => ItemCleanupPair<C>,
): ItemCleanupPair<ReadonlyCell<C>>;

// libs/isograph-runtime/src/executionPlan.ts. Both functions are new, and the
// file does not export them.
function constructInLayers<C>(
  layers: ReadonlyArray<MemberLayer>,
  depth: number,
  value: unknown,
  constructRecord: (record: unknown) => ItemCleanupPair<C>,
): ItemCleanupPair<unknown>;

function readInLayers<C>(
  layers: ReadonlyArray<MemberLayer>,
  depth: number,
  constructed: unknown,
  read: (constructedRecord: C) => unknown,
): unknown;
```

- `definition_of_key` stores `SelectMember(layers)` with the layers that `member_layers` returns for the type of the member. A type that did not parse has no layers.
- `field_target` returns the type that `member_layers` returns for a member, with the check that it runs today. So the braces and a `match` on a member, and completion inside the braces, read the type inside the layers, through `selected_target` as today. `field_type` still returns the declared type.
- `function_expression` of `generated_plan.rs` writes `selectMember(name, layers)`, and `read_type` of `param_type.rs` writes `ReadonlyArray<…>` for each `Array` and `ReadonlyCell<…>` for each `Cell` around the type on the record, from the inside out. The plan builder does not read the layers, so `ExecutionPlanStep` and the API for plugins do not change.
- `selectMember(name, layers)` returns a `ConstructedField`. Its `mergedSelectionSet` is `constructInLayers(layers, 0, self[name], constructRecord)`. Its `readerSelectionSet` returns `self[name]` itself if `read` is `readRecord`, and `readInLayers(layers, 0, constructed, read)` otherwise.
- `constructInLayers` has one case for each kind of layer. Past the last layer, it returns `constructRecord(value)`. At an `'Array'`, it returns `joinCleanupsOfArray` of the items, each constructed at `depth + 1`. At a `'Cell'`, it returns `constructLatest(value, …)` with a function that constructs the held value at `depth + 1`.
- `readInLayers` has the same three cases. Past the last layer, it returns `read(constructed)`. At an `'Array'`, it maps the items. At a `'Cell'`, it returns `mapCell(constructed, …)`, which subscribes to nothing until a caller subscribes to it.
- `constructLatest` has the code of the function with this name in the GraphQL plugin ([constructLatest.ts](../../../crates/graphql_plugin/src/constructLatest.ts#L9-L28)), with `createCell` of the runtime. For a later value of the cell, it constructs that value, sets its own cell and then runs the cleanup of the previous value.

The results of two memos change, and these are the answers to the three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) for them:

- `function_expression` and `read_type` use the variant and the layers that `field_function` returns. `field_self`, `field_function_export` of `imports.rs`, `schema.rs` and `project_graph.rs` read only which variant it is, as today. Each caller asks for one field. A member whose type has an error still gets `SelectMember`, with no layers.
- `selected_target` uses all of what `field_target` returns, and `iso.rs` calls it only for a field with a function. Each caller asks for one field. The memo needs only the type of the member, so an error in another member does not reach it.

This is the example from start to end, with `favorite { name }` on the `Kennel` above:

1. `member_layers` returns `[Cell]` and `Pet` for `Cell<Pet>`. `field_function` returns `SelectMember([Cell])`, and `field_target` returns `Pet`, so `name` resolves to `Pet.name`.
2. Before this PR, the literal has an error and no plan. After it, the plan of the record of the kennel has this step, and `getRecordPlan1` is the plan of the braces:

   ```ts
   {
     kind: 'ConstructField',
     field: selectMember('favorite', ['Cell']),
     selfKey: null,
     args: [],
     data: null,
     nested: getRecordPlan1,
   },
   ```

   ```ts
   const getRecordPlan1 = (): NestedPlan =>
     (recordPlan1 ??= {
       steps: [
         {
           kind: 'ConstructField',
           field: selectMember('name', []),
           selfKey: null,
           args: [],
           data: null,
           nested: wholeRecord,
         },
       ],
       selectionSets: [
         readFields([
           {
             alias: 'name' as SelectionName,
             valueIndex: 0 as ValueIndex,
           },
         ]),
       ],
     });
   ```

3. At run time, the record of the kennel is `{ favorite }`, and `favorite` is a cell from `createCell` that holds the record of Makayla. The executor calls `mergedSelectionSet` of the step. `constructLatest` subscribes to `favorite`, runs `getRecordPlan1` on the record of Makayla and returns a cell that holds the result of that run.
4. The executor calls `readerSelectionSet` with that cell and the reader of the braces. The component gets `mapCell` of the two, which holds `{ name: 'Makayla' }`.
5. The data layer calls `favorite.set` with the record of Mimi. `constructLatest` runs `getRecordPlan1` on the record of Mimi, sets its cell and runs the cleanup of the run on Makayla. The cell of the component holds `{ name: 'Mimi' }`, and `useCell` renders the component again.
6. The cleanup of the step ends the subscription to `favorite` and runs the cleanup of the run on Mimi.

An enum layer in the type of a member ends the walk of `member_layers`:

- `partner: Option<Pet>` has no layer. Its braces are on `Option<Pet>`, as today, and [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md) makes them go through the `Option`. The two PRs land in either order, because that PR builds its `ReaderMatch` on the type that `selected_target` returns.
- `guest: Cell<Option<Pet>>` has the layer `Cell`, and its braces are on `Option<Pet>`. After both PRs, `guest { name }` gives a `ReadonlyCell<Option<{ readonly name: string }>>`.
- `shelter: Option<Cell<Pet>>` has no layer, because the `Cell` is not at the outside. After both PRs, the braces go through the `Option` and end at the `Cell`, so `shelter { name }` is the error "Field `Cell<Pet>.name` is not defined."

## Why

The owner decided that the braces go through the cell for a member of a struct too, because a member is a field. Today a struct cannot hold a cell of a record from which a component selects: the braces on such a member are an error, and a list is the only layer that a member function goes through. One function that gets the layers replaces two functions that each handle one case, so `Cell<Array<Pet>>` and `Array<Cell<Pet>>` need no code of their own.

## Changes

1. [cell.ts](../../../libs/isograph-runtime/src/cell.ts): add `constructLatest` with the signature above, after `mapCell` of [pr-cell-functions-in-runtime.md](../../past/async-enum/pr-cell-functions-in-runtime.md). [index.ts](../../../libs/isograph-runtime/src/index.ts#L42) does not export it.
2. [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L227-L248): replace `selectMember` (lines 227 to 230) and `selectListMember` (lines 232 to 248) with the type `MemberLayer`, the two functions `constructInLayers` and `readInLayers` and the new `selectMember`. The import of line 6 gets `constructLatest` and `mapCell`.
3. [index.ts](../../../libs/isograph-runtime/src/index.ts#L11): delete the line `selectListMember,`.
4. [executionPlan.test.ts](../../../libs/isograph-runtime/test/executionPlan.test.ts#L529-L627): delete the import of `selectListMember` (line 11) and import `createCell`. In `describe('members of a struct')`, `selectMember('president')` (line 534) becomes `selectMember('president', [])`, and the three calls `selectListMember('terms')` (lines 549, 577 and 613) become `selectMember('terms', ['Array'])`. "Tests and demo" lists the three tests that the block gets.
5. [selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L93-L99): add `MemberLayer` and change `SelectableFunction` as above. Add `member_layers` next to `only_type_argument` (lines 378 to 386), which it calls. In `definition_of_key`, delete `is_list` (line 160), and `function` (lines 172 to 176) becomes `SelectableFunction::SelectMember(layers)`. The import of `ARRAY` (line 9) goes away. In `field_target` (lines 671 to 678), the arm of `SelectMember(_)` takes the type of `member_layers`, the other two arms stay, and the `match` is on a reference. The last sentence of its comment (line 659) becomes "For a member, this is the type inside the `Array` and `Cell` layers at its outside." `field_function` (line 688) clones the function.
6. [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L119-L125): export `MemberLayer` next to `SelectableFunction`.
7. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L242): the arm becomes `SelectableFunction::SelectMember(_)`.
8. [members.rs](../../../crates/isograph_compiler/src/iso_type_tests/members.rs#L43-L57): the test `one_level_of_a_list_member_is_unwrapped` gets the name `every_list_layer_of_a_member_is_unwrapped` and the two assertions of "Tests and demo", and the file gets one test for a `Cell`.
9. [imports.rs](../../../crates/typescript_artifacts/src/imports.rs#L89): delete `SelectListMember` from `RuntimeFunctionName`.
10. [generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs#L386-L407): in `function_expression`, the arms of lines 396 and 397 become one arm `SelectableFunction::SelectMember(layers)`, and `args` gets a second entry, an `Expression::Array` with an `Expression::String` for each layer.
11. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L243-L247): in `read_type`, the arms of lines 243 to 247 become one arm `SelectableFunction::SelectMember(layers)`. It starts with `on_record(imports)?` and goes over the layers from the last to the first. An `Array` puts today's `ReadonlyArray<…>` around the type, and a `Cell` puts `imports.generic_runtime_type(RuntimeTypeName::ReadonlyCell, …)` around it.
12. [generate_artifacts.rs](../../../crates/typescript_artifacts/tests/generate_artifacts.rs#L2010-L2054): `Connection<T>` of `MEMBERS` gets the member `latest: Cell<Edge<T>>`, and `Root.Page` selects `latest { node { name } }` and `held: latest`. The expected steps of lines 2051 to 2053 become `selectMember('cursor',[])`, `selectMember('edges',['Array'])` and `selectMember('node',[])`, with `selectMember('latest',['Cell'])` as a fourth. The test of line 2022 also expects `readonlylatest:ReadonlyCell<{readonlynode:{readonlyname:Name;};}>;` and `readonlyheld:ReadonlyCell<Edge<President>>;`. Line 2173 becomes `("selectMember('name',[])", "null")`.
13. [isograph_test_plugin/src/lib.rs](../../../crates/isograph_test_plugin/src/lib.rs#L192): the type of `mood` becomes `IsoType::Entity(EntityType::new("Cell".intern().to(), entity_type("SillyMood").wrap_vec()))`. In `SILLY` (lines 403 to 414), the import becomes `import { applyDirectly, createCell } from '@isograph/runtime';`, and line 411 becomes `mood: createCell({ kind: 'SillyMood.Hungry', value: { wants: 'a bone' } }),`.
14. [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx#L82-L83): the component gets `const mood = useCell(sillyPet.mood);` after line 83, and line 125 reads `mood.Hungry?.wants`. The literal stays.
15. These commands write the generated files. `cargo build --bin isograph`, then `pnpm --filter pets-demo iso compile`, writes the two files of `demos/pets`. `cargo build -p isograph_test_plugin_cli`, then `pnpm --filter presidents-demo iso compile`, writes the files of `demos/presidents`. `./scripts/regenerate-demo-graphs.sh` writes `demos/presidents/graph.mmd` and `demos/presidents/graph.dot`. `./scripts/regenerate-lsp-fixtures.sh` writes the 17 files `loadable.ts.expected`. No `run.expected` changes, and `pnpm --filter pets-demo test` shows that.
16. These pages under `docs-website/docs` change:
    - [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#L349): the third item of the list becomes "When the type of the member has `Array` or `Cell` layers at its outside, as `Cell<Array<X>>` has, its target is the type inside them. With a selection set, the reader receives a `ReadonlyArray` for each `Array` and a `ReadonlyCell` for each `Cell`, around the object for each record. A member that is declared with a type parameter, as `node: T` is, has no such layer, also when `T` stands for an `Array` or a `Cell`."
    - [fields.md](../../../docs-website/docs/fields.md#L146) gets the sentence "If its type is a cell, as in `favorite: Cell<Pet>`, the braces select from the value that the cell holds, and the selection gives a cell."
    - [isograph-rules.md](../../../docs-website/docs/isograph-rules.md#L138) gets the item "If a member is a cell, the braces select from the value that the cell holds, and the selection gives a cell. A list and a cell combine, so `Cell<Array<Pet>>` gives a cell of an array."
    - [generated-artifacts.md](../../../docs-website/docs/how-isograph-works/generated-artifacts.md#L204): the calls of lines 204 and 212 become `selectMember('name', [])` and `selectMember('photoUrl', [])`.
    - [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#L2257-L2259) shows the comment of `field_target`, and gets the sentence of change 5.
    - [presidents-demo.md](../../../docs-website/docs/presidents-demo.md#L31) gets the sentence "The member `mood` has the type `Cell<SillyMood>`, and the page reads it with `useCell`." after the sentence about `toys`.
17. `~/code/pico/plan-iso/i2/known-bugs.md` gets two lines under "Runtime and React", and the PR deletes none:
    - "A member with `Array` or `Cell` layers that every reader selects without braces still has its layers constructed: `selectMember` subscribes to each cell and builds an array and a cell that no reader gets (derived from the code, not run). `libs/isograph-runtime/src/executionPlan.ts`"
    - "`constructLatest` exists three times: in `libs/isograph-runtime/src/cell.ts`, in `crates/graphql_plugin/src/constructLatest.ts` and as `latestRecord` in `demos/presidents/src/data-layer/latestRecord.ts`."

The PR for `_` ([opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md)) is on `i2` since that commit, so `field_target` holds a `FieldType` where these changes say `IsoType`, and `member_layers` takes that type.

## Tests and demo

`describe('members of a struct')` of `executionPlan.test.ts` gets three tests:

- The test "each value of a cell member is a record of its step" runs a step `selectMember('favorite', ['Cell'])` with a nested plan of one disposable field on `{ favorite: createCell('Makayla') }`. The value is a cell that holds `{ card: 'Makayla' }`. After `favorite.set('Mimi')`, it holds `{ card: 'Mimi' }`, and the cleanup of the first run has run once.
- The test "a reader of a cell member without a selection set receives the cell itself" has `selectionSets: [readRecord]`, and its value is the cell of the record, by `toBe`.
- The test "the layers of a member combine" runs a step `selectMember('all', ['Cell', 'Array'])` on a cell that holds `['Makayla', 'Mimi']`, and its value is a cell that holds `[{ card: 'Makayla' }, { card: 'Mimi' }]`.

`members.rs` has these two tests:

- In `every_list_layer_of_a_member_is_unwrapped`, `fn() => terms { rows { number } }` has no error, and with `field<T> Array<T>.first to T`, `fn() => terms { rows { first { number } } }` has the error "Field `Term.first` is not defined."
- In `the_braces_on_a_member_go_through_a_cell`, with `struct Office { holder: Cell<Term>, past: Cell<Array<Term>> }`, `field Office.Card => { holder { number }, past { number } }` has no error.

Change 12 has the tests of the generated text. No compile case is added, because the demo compiles and runs a member with a `Cell`.

The demo is `SillyPet.mood` of the plugin `test`, which `MountRushmorePage` selects with braces. The literal is the same before and after:

```tsx
sillyPet {
  mood {
    when Hungry {
      wants
    }
  }
}
```

Before this PR, the function of the plugin and the component are:

```tsx
mood: { kind: 'SillyMood.Hungry', value: { wants: 'a bone' } },

const { washington, jefferson, roosevelt, lincoln, silly, sillyPet } =
  useCell(data);
// …
{sillyPet.mood.Hungry?.wants}
```

After this PR, they are:

```tsx
mood: createCell({ kind: 'SillyMood.Hungry', value: { wants: 'a bone' } }),

const { washington, jefferson, roosevelt, lincoln, silly, sillyPet } =
  useCell(data);
const mood = useCell(sillyPet.mood);
// …
{mood.Hungry?.wants}
```

The compile of change 15 then also changes these generated files of `demos/presidents`: `src/__isograph/loadables/69e1e2a1a39aa6e7/loadable.ts` gets `selectMember('mood', ['Cell'])`, `src/__isograph/entities/Root/fields/MountRushmorePage/param_type.ts` gets `ReadonlyCell<…>` around the object of `mood`, `src/__isograph/types.ts` gets `readonly mood: ReadonlyCell<SillyMood>;`, the file `silly_18f1ba95bbac95d3.ts` under `src/__isograph/plugins/test/functions` gets the new text and a new hash in its name, and the two graphs show `to Cell<SillyMood>`.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test -p isograph_compiler && cargo test -p typescript_artifacts && cargo test -p isograph_cli --lib fixtures
pnpm compile-libs && pnpm --filter @isograph/runtime test && pnpm --filter @isograph/react test
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm run lint --deny-warnings && pnpm run format-prettier && ./scripts/check-file-names.sh
target/debug/isograph format --check --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin format --check --config demos/presidents/isograph.config.json
```

After these commands and those of change 15, `git status` shows no file that the commit does not contain.

## Depends on

- It needs [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md) for the entity `Cell`, `OpaqueBuiltIn::Cell` and the TypeScript type `ReadonlyCell<T>` of a member.
- It needs [pr-cell-functions-in-runtime.md](../../past/async-enum/pr-cell-functions-in-runtime.md) for `createCell` and `mapCell` in `@isograph/runtime`.

It depends on no other PR of [enum-block-prs.md](./enum-block-prs.md). It does not read `Layer` and `type_layers` of [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md), and it lands before or after [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md).

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It gives a function that generated plans call a second parameter and removes an export of `@isograph/runtime`, and `AGENTS.md` lets the execution plan grow only with the owner's approval. It also changes what an author can select. It changes no core library: `libs/isograph-runtime` is not in the list of `AGENTS.md`.

## Decisions needed before the build

The owner decides:

- Who goes through the layers of a declared type? The answer depends on what the function of a field that declares `Cell` returns. [enum-block-prs.md](./enum-block-prs.md) lists that question for [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md), and item 1 of "Not decided" in [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided) is the same question.
  - The member function of the runtime does, with the layers as its argument, and the function of a field keeps returning a `ConstructedField` that decides the structure itself. This file is written with this option. A member then has its layers in the plan, and a field with a function has them in its function.
  - The runtime does, for a member and for a field with a function alike, and the function of a field returns the value of its declared type. Then `field_target` takes the layers off for every field with `to`, the layers are a fact of the step and not of `SelectMember`, and `selectMember(name)` keeps one parameter. Changes 2, 5, 10 and 11 change, the plan gets a key or a call for the layers of a step, the `iso` overload and `read_type` change for a field with a function, and `latestRecord`, `readField` and `readLinks` go away or change. `constructInLayers` and `readInLayers` stay as written, because that design calls them.
- Do the braces go through a second `Array`? A test on `i2` asserts that they do not.
  - They go through every `Array` and `Cell` at the outside. This file is written with this option, which gives items 3 and 4 of "What changes for an author".
  - They end at a second `Array`, as today. Then `member_layers` has that condition, change 8 and the first compiler test fall away, and `mental-model.md` keeps its sentence that only one level of `Array` is taken off.
- Does `constructLatest` become an export of `@isograph/runtime`? `~/code/pico/plan-iso/i2/known-bugs.md` has a line for the two copies of today, in the GraphQL plugin and in the presidents demo.
  - It does not, and the runtime gets the function in `cell.ts` without an export. This file is written with this option, which adds a third copy and the second line of change 17.
  - It does. Then `index.ts` exports it, `crates/graphql_plugin/src/constructLatest.ts` is deleted, `readField.ts`, `readLinks.ts` and `latestRecord.ts` import it from the runtime, and the second line of change 17 falls away.
- Do the braces go through a `Cell` or an `Array` that stands inside an enum layer of a member, as in `shelter: Option<Cell<Pet>>`?
  - They do not, and they end there after [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md). This file is written with this option.
  - They do. Then the step of a variant gets the layers of its payload, as in `selectVariant('Option.Some', ['Cell'])`, which calls the two functions of this PR, and the `ReaderMatch` of that PR continues inside those layers. It belongs to whichever of the two PRs lands second.

Built as written:

- The label is `not behavior-preserving`, because every generated plan changes, `selectListMember` is removed, and items 1 to 5 of "What changes for an author" hold.
- The layers are in `SelectableFunction::SelectMember`, as the list is in `SelectListMember` today. The other place is a function on the result of `field_type`, with which `SelectableFunction` keeps `Copy`.
- `MemberLayer` is an enum of its own. `Layer` of [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md) is not on `i2`, is `pub(crate)` and has a variant for an enum.
- The compiler finds `Array` and `Cell` with `OpaqueBuiltIn::of_entity`, so it gets no static `CELL`.
- The compiler always writes the second argument of `selectMember`, and the parameter has no default.
- This PR adds no check for a `match` on a member with a `Cell`. Change 3 of [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) builds the check for a `match` on a `Cell`.
- `constructLatest` of the runtime keeps nothing, as the function of the plugin does. It runs the nested plan again when the cell holds the same record again, and on every item when the cell holds a later list. Items 3 and 4 of "Not decided" in [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided) have the two questions.
- The demo is `SillyPet.mood`. A struct of `entities.iso` gets its value from a response that `normalizedCache.ts` copies through JSON, so it cannot hold a cell. The cell of `mood` never changes in the demo, and the first runtime test changes one.
- The names `MemberLayer`, `member_layers`, `constructInLayers` and `readInLayers` and the strings `'Array'` and `'Cell'` are proposals of this file.
