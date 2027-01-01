# `removeLayers` is in `@isograph/runtime`

behavior-preserving addition

The PR does not split. `flatMapCell` and `collectCells` have their only caller in `removeLayers`, and no generated plan calls `removeLayers` before PR 5 of track B.

## What

`removeLayers(block, field)` wraps the function of a step whose `data` is the selection set of a block. It computes the value of the block from the object that the executor built, and calls `field` with that value as `data`. This is PR 4 of track B of [enum-block-prs.md](./enum-block-prs.md). It builds the section "The value of a block" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), which this file calls the main doc, and the section "Run time" of [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md). Nothing in this file is built, and nothing has run. The line numbers are those of commit 9cda7d7d11 on `i2`.

`@isograph/runtime` gets one export, `removeLayers`. The execution plan gets no kind of step and no field of a step, and the executor does not change. The types below and the two cell functions are not exported from the package.

```ts
// libs/isograph-runtime/src/removeLayers.ts
export function removeLayers<TInput, TOutput>(
  block: Block,
  field: (input: TInput) => TOutput,
): (input: TInput) => TOutput;
function valueOfBlock(block: Block, object: SelectionData): unknown;

type VariantKind = `${string}.${string}`;
type Block = {
  readonly enums: ReadonlyArray<VariantKind | 'Cell'>;
  readonly selections: Selections;
};
type Selections = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly layers: Layers;
}>;
type Layers =
  | {
      readonly kind: 'Removed';
      readonly block: number;
      readonly index: number;
      readonly payload: Layers;
    }
  | { readonly kind: 'Variants'; readonly arms: ReadonlyArray<Arm> }
  | { readonly kind: 'List'; readonly item: Layers }
  | { readonly kind: 'Object'; readonly selections: Selections }
  | { readonly kind: 'Block'; readonly block: Block }
  | null;
type Arm = { readonly kind: VariantKind; readonly payload: Layers };

// libs/isograph-runtime/src/cell.ts
export function flatMapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => ReadonlyCell<U>,
): ReadonlyCell<U>;
export function collectCells<T>(
  cells: ReadonlyArray<ReadonlyCell<T>>,
): ReadonlyCell<ReadonlyArray<T>>;
```

A `Block` says what one block removes, and a `Layers` says where the removed layers are in the value at one alias.

- `enums` has one entry for each item in front of the block, in written order. The entry of an enum is the `kind` of its variant that holds the value that stays, such as `'Async.Ready'`. `Cell` has no such variant, so its entry is `'Cell'`.
- `selections` has every alias of the object of the block. `layers` is `null` for a value without a removed layer, for a `_` and for the value of a nested `fn`.
- `Removed` is at a value whose layer a block removes. `block` counts the blocks outwards from the block whose `selections` hold the node, so 0 is that block, and `index` is the entry in the `enums` of the block that it counts to. The value is a `{ kind, value }` for an enum entry and a `ReadonlyCell` for `'Cell'`, and `payload` is for what is inside.
- `Variants` is at an enum value that stays. It has an arm for each variant with a removed layer in its payload. `List` is at an array, and `item` is for each item. `Object` is at the object of the braces of a field, of an arm, of a `when` or of an aliased selection set without an item in front. `Block` is at the object of a block inside the block.
- No node is at a `Cell` that stays, because a layer can move into a cell and never out of one. The `layers` are `null` there.

`valueOfBlock(block, object)` handles the entries of `enums` from the first to the last.

1. It walks `object` along `selections` and `layers`. At a `Removed` of an enum entry, it reads the `kind` of the value. If that is the `kind` of the entry, the walk goes on in `value` with `payload`. Otherwise it records the value for that entry and ends there, because a layer inside that value does not exist. At a `Variants` it goes on in `value` with the arm of the current `kind`, if there is one. At a `List` it visits each item, at an `Object` each selection, and it ends at the `null` that a `when` gives for another variant.
2. At a `Block` it walks the selections of the inner block and then computes the value of that block by these steps. A value that is recorded for an entry of an outer block goes on to the outer block.
3. If a value is recorded for an entry, the entry with the lowest `index` counts, because the layer of the first item is decided first. The layer of that entry is the value that was recorded first for it, in the order of the aliases, such as `{ kind: 'Result.Err', value: null }`. Each enum entry before it is a `{ kind, value }` with the `kind` of `enums` around it.
4. At a `'Cell'`, it takes the cell at each `Removed` of this entry that the walk reaches. If it reaches none, the layer is `createConstantCell` of what the later entries give. Otherwise the layer is `flatMapCell(collectCells(cells), (values) => …)`. The function does this step again on the object in which each of these cells is replaced by its value, so a second `Cell` layer of one field and a cell inside a removed cell are reached in the next round. The entries after the `'Cell'` are handled inside the function, on the current values.
5. If nothing is recorded, the innermost value is a new object in which each `Removed` value is replaced by what is inside it. Each enum entry is one `{ kind, value }` around it, the first outside, so an entry without a `Removed` still gives the block its layer.

The entries before the first `'Cell'` are decided once, and no cell is read for them. The entries after it are decided again for each array that the collected cell holds. The cell of a block subscribes to nothing until a caller subscribes to it.

- `flatMapCell(cell, f)` returns a cell that holds what the cell `f(value)` holds, for the current value of `cell`. It subscribes to `cell` and to that inner cell only while a caller is subscribed to it. When `cell` holds a new value, it calls `f` once, subscribes to the new inner cell, ends the subscription to the previous one, and then calls each listener.
- `collectCells(cells)` returns a cell that holds the array of what the cells hold, in their order. It subscribes to the cells only while a caller is subscribed to it. Each `set` of one cell gives a new array and one call of each listener.
- `getUnsafe` of both returns the same value until a cell that it reads holds another value, because `useCell` passes `getUnsafe` to `useSyncExternalStore` ([index.ts](../../../libs/isograph-react/src/index.ts#L12-L26)).

One example from start to end is `PetCard`. PR 5 of track B generates this `Block` from the literal.

```tsx
// Pet.name: Cell<Async<Result<String>>>
// Pet.favoritePhrase: Cell<Async<Result<Option<String>>>>
// Pet.age: Cell<Async<Result<Number>>>
export const PetCard = iso(`
  field Pet.PetCard => Cell* Async(*await) Result(*catch) {
    *catch *await name
    *catch *await favoritePhrase
    later: Async(*awaitLater) Result(*catchLater) {
      *catchLater *awaitLater age
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<
    Result<{
      readonly favoritePhrase: Option<string>;
      readonly later: Async<Result<{ readonly age: number }>>;
      readonly name: string;
    }>
  >
>;

// name and favoritePhrase
const result = { kind: 'Removed', block: 0, index: 2, payload: null };
const asyncResult = { kind: 'Removed', block: 0, index: 1, payload: result };
const cell = { kind: 'Removed', block: 0, index: 0, payload: asyncResult };
// age: the field removes its cell, and `later` removes its Async and its Result
const laterResult = { kind: 'Removed', block: 0, index: 1, payload: null };
const laterAsync = {
  kind: 'Removed',
  block: 0,
  index: 0,
  payload: laterResult,
};
const laterCell = { kind: 'Removed', block: 1, index: 0, payload: laterAsync };
const later = {
  enums: ['Async.Ready', 'Result.Ok'],
  selections: [{ alias: 'age', layers: laterCell }],
};
const petCardBlock = {
  enums: ['Cell', 'Async.Ready', 'Result.Ok'],
  selections: [
    { alias: 'favoritePhrase', layers: cell },
    { alias: 'later', layers: { kind: 'Block', block: later } },
    { alias: 'name', layers: cell },
  ],
};
```

1. The executor builds `{ favoritePhrase: F, later: { age: A }, name: N }` for the record of Makayla, in which F, A and N are the cells of the three fields, and each holds `Pending`. It calls `removeLayers(petCardBlock, Pet__PetCard)` with this object as `data`.
2. The first entry is `'Cell'`. The walk takes F, A and N, so `PetCard` gets `flatMapCell(collectCells([F, A, N]), …)` as `data`. `useCell(data)` subscribes, and `collectCells` subscribes to the three cells.
3. On the three values, the walk records the `Pending` of `age` for entry 0 of `later`, and the `Pending` of `favoritePhrase` and of `name` for entry 1 of the field. No value is a cell, so the layer of `'Cell'` in this round is a constant cell, and `data` holds `{ kind: 'Async.Pending', value: null }`.
4. The store sets N to `Ready(Ok('Makayla'))`. `favoritePhrase` is still `Pending`, so `data` holds a `Pending`. The store sets F to `Ready(Ok(None))`. Nothing is recorded for the field, and `data` holds `Ready(Ok({ favoritePhrase: { kind: 'Option.None', value: null }, later: { kind: 'Async.Pending', value: null }, name: 'Makayla' }))`.
5. The store sets A to `Ready(Err)`. The walk records it for entry 1 of `later`, so `later` is `{ kind: 'Async.Ready', value: { kind: 'Result.Err', value: null } }`. The field stays `Ready(Ok(…))` with a new object.
6. The store sets N to `Ready(Err)`. `data` holds `{ kind: 'Async.Ready', value: { kind: 'Result.Err', value: null } }`.

The order of the items decides which layer is decided first. While `name` is `Pending` and `favoritePhrase` is `Ready(Err)`, `Async(*await) Result(*catch)` gives `Pending`, and `Result(*catch) Async(*await)` gives `{ kind: 'Result.Err', value: null }`. With `*await age` inside `later`, the `Async` of `age` has `block: 1`, so the field is `Pending` while `age` is `Pending`, and `later` does not wait for `age`.

## Why

The compiler knows from the declared types where each removed layer is, and the executor never inspects a value to find one. The plan therefore carries that knowledge as data, and one function of the runtime reads it. The function is reviewed and tested on its own, with plain objects and cells, before a generated plan calls it.

## Changes

1. [cell.ts](../../../libs/isograph-runtime/src/cell.ts#L14-L19): `flatMapCell` and `collectCells` are added below `createConstantCell`. [index.ts](../../../libs/isograph-runtime/src/index.ts#L42) does not export them.
2. The PR adds `libs/isograph-runtime/src/removeLayers.ts` with `removeLayers`, `valueOfBlock` and the five types. No other file of the repository has this name. It imports `SelectionName` and `SelectionData` from [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L135), whose line 135 gets `export` for it, and `createConstantCell`, `flatMapCell` and `collectCells` from `./cell`. The function that `removeLayers` returns reads `input.data`, which is the object of the selection set, and calls `field` with a copy of `input` whose `data` is `valueOfBlock(block, input.data)`.
3. [index.ts](../../../libs/isograph-runtime/src/index.ts#L1-L18): one line `export { removeLayers } from './removeLayers';` after the export from `./executionPlan`.
4. The PR adds `libs/isograph-runtime/test/removeLayers.test.ts`. The two tests of the cell functions go into `libs/isograph-runtime/test/cell.test.ts`, which [pr-cell-functions-in-runtime.md](./pr-cell-functions-in-runtime.md) adds, and which this PR adds if that PR is not on `i2`.
5. No file of a crate, of a demo or of a fixture changes, and no generated file. No page under `docs-website/docs` changes, because no author calls the function. `~/code/pico/plan-iso/i2/known-bugs.md` gets one line under "Runtime and React": "`valueOfBlock` walks the whole value of a block after each change of one cell, and returns a new object for a part that did not change. A list of n pets with one write for each pet walks n times n items. `libs/isograph-runtime/src/removeLayers.ts`". The PR deletes no line.

## Tests and demo

Each test calls `removeLayers` with a `field` that returns its `data`.

- For `petCardBlock` and cells that hold `Pending`, the result holds `{ kind: 'Async.Pending', value: null }` after `subscribe`, and the values of steps 4 to 6 after each `set`.
- With the two enum entries in the other order, `name` `Pending` and `favoritePhrase` `Ready(Err)`, the result holds `{ kind: 'Result.Err', value: null }`.
- A block without `'Cell'` returns a plain value and no cell.
- An entry without a `Removed` gives its layer: `{ enums: ['Option.Some'], selections: [{ alias: 'name', layers: null }] }` on `{ name: 'Mimi' }` gives `{ kind: 'Option.Some', value: { name: 'Mimi' } }`.
- A `List` whose items are `Option` values removed by the block gives `None` if one item is `None`, and `Some` with an empty array for an empty list.
- A `Removed` with `block: 1` inside a `Block` is recorded for the outer block, and the inner block is not `Pending` for it.
- A `Variants` with an arm for `Option.Some` leaves a `None` at its alias and goes on in a `Some`.
- `flatMapCell` subscribes to its cells only while a caller is subscribed, and ends the subscription to the previous inner cell when the outer cell holds a new value.
- `collectCells` returns the same array from `getUnsafe` twice, and a new one after a `set`.

No demo changes, because no generated plan calls the function before PR 5 of track B. That PR changes both demos.

## Checks

```sh
pnpm compile-libs && pnpm --filter @isograph/runtime test && pnpm --filter @isograph/react test
pnpm --filter presidents-demo typecheck && pnpm --filter pets-demo typecheck
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

- No PR of track B and no PR of track A. `createConstantCell` is on `i2`.
- PR 3 of [data-as-one-cell.md](./data-as-one-cell.md#the-prs), after which `FieldInput.data` is the object of the selection set. It is not on `i2`: `runPlan` puts the object into a constant cell ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L349-L353)). If this PR lands first, `removeLayers` reads `input.data.getUnsafe()`, and that PR changes the line and keeps `createConstantCell`.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It adds an export of `@isograph/runtime` that a generated plan calls, and the execution plan does not grow without the owner's approval. `libs/isograph-runtime` is no core library of `AGENTS.md`.

## Decisions needed before the build

The owner decides:

- Does this PR land on its own? `AGENTS.md` asks for a production reader of each new function, and `removeLayers` has its first one in PR 5 of track B.
  - It lands on its own, as [enum-block-prs.md](./enum-block-prs.md) lists it. This file is written with this option.
  - Its changes become changes of PR 5 of track B, and this file is deleted.
- What does `valueOfBlock` do at a `List` for a `'Cell'` entry? It is item 1 of "Not decided" in [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#not-decided), and the owner has put lists aside. It does not block this PR, and it blocks PR 5 of track B.
  - The walk of step 4 visits each item, as the walk of step 1 does, so a block collects the cell of each item. This file is written with this option, because it is the rule of the section "Lists" of the main doc for a starred enum.
  - The owner states another rule. Then step 4 and the test of a `List` change.

Built as written:

- `valueOfBlock` keeps no result for a part of the value that did not change. The line for `known-bugs.md` in change 5 states the cost.
- If two removed layers of one enum have different variants that do not hold the value that stays, the one that the walk records first counts, in the order of the aliases. `Async`, `Result` and `Option` have one such variant each. [enum-block-declaration.md](./enum-block-declaration.md#not-decided) decides it for an enum of a project.
- `flatMapCell` and `collectCells` are not exported from `@isograph/runtime`, because only `removeLayers` calls them.
- The names `collectCells`, `valueOfBlock`, the entry `'Cell'` and the five types are proposals.
