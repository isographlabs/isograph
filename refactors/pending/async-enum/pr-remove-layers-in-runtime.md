# `@isograph/runtime` gets `removeLayers`, with which a generated plan computes the value of a block

behavior-preserving addition

This PR is not built. It starts from the commit of [pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md), which is not built either. From that commit on, the value at a field whose type starts with `Cell` is a `ReadonlyCell`, also when the field has braces, and each value of that cell holds what the plan of the braces built. The code of this PR imports only what is on `i2` at commit 627b1602d1, and the line numbers are those of that commit. Nothing in this file has run.

This PR adds the function `removeLayers` to `@isograph/runtime`, for the compiler. From [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) on, the compiler writes one call of it into the generated plan for each block. No author calls it, and nothing changes for an author with this PR.

```ts
export function removeLayers<TOutput>(
  block: Block,
  field: (input: never) => TOutput,
): (input: { readonly data: SelectionData }) => TOutput;
```

The executor calls the returned function with the object of the selection set as `data`. The returned function calls `field` with the value of the block as `data`, and returns what `field` returns.

```ts
// field Pet.PetDetails => Cell* Async(*await) Result* { *await nicknames, *_ favoritePhrase }
// The step of `PetDetails` in the generated plan has this function as its `field`.
removeLayers(petDetailsBlock, Pet__PetDetails__resolver);

// The `data` that goes in. N and F are the cells that the functions of
// `nicknames` and `favoritePhrase` returned.
const input = { favoritePhrase: F, nicknames: N };

// The `data` that `Pet__PetDetails__resolver` gets is one cell. It holds
// `{ kind: 'Async.Pending', value: null }` while N holds `Pending`, and this
// value after the response.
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

## What

```ts
// libs/isograph-runtime/src/removeLayers.ts, next to `removeLayers`
function valueOfBlock(block: Block, object: SelectionData): unknown;

type VariantKind = `${string}.${string}`;
type Block = {
  readonly typesInFront: ReadonlyArray<VariantKind | 'Cell'>;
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
  | { readonly kind: 'Object'; readonly selections: Selections }
  | { readonly kind: 'Block'; readonly block: Block }
  | null;
type Arm = { readonly kind: VariantKind; readonly payload: Layers };

// libs/isograph-runtime/src/cell.ts
export function createConstantCell<T>(value: T): ReadonlyCell<T>;
export function flatMapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => ReadonlyCell<U>,
): ReadonlyCell<U>;
export function collectCells<T>(
  cells: ReadonlyArray<ReadonlyCell<T>>,
): ReadonlyCell<ReadonlyArray<T>>;
```

`@isograph/runtime` exports only `removeLayers`. The execution plan and the executor do not change. `removeLayers(block, field)` returns `(input) => field({ ...input, data: valueOfBlock(block, input.data) })`.

### What a `Block` says

In the object that `valueOfBlock` gets, every layer of the type of each field is a value, as the executor built it. A `Cell` layer is a `ReadonlyCell`, and an enum layer is a `{ kind, value }`. The `Block` says which of these layers the types in front remove.

- `typesInFront` has one item for each type in front of the block, in written order. The item of an enum is the `kind` of its variant that holds the value that stays, such as `'Async.Ready'`. `Cell` has no variants, so its item is `'Cell'`.
- `selections` has every alias of the object of the block. `layers` is `null` for a value that the function passes on as it is.
- A `Removed` is at a layer that a type in front removes. `block` counts the blocks outwards from the block whose `selections` hold the node, so 0 is that block. `index` is the position in the `typesInFront` of that block. `payload` is for what the cell holds, or for the `value` of the enum.
- A `Variants` is at an enum layer that stays. It has one arm for each variant whose payload has a node.
- An `Object` is at the object of the braces of a field, of an arm of a `match`, of a `when` or of an aliased selection set. At a `when` for another variant the value is `null`.
- A `Block` is at the object of a block after an alias inside this block. In `Cell* Async(*await) { later: Result* { *await age } }` with `Pet.age` of the type `Cell<Async<Result<Number>>>`, the `Cell` of `age` has `block: 1` and `index: 0`, its `Async` has `block: 1` and `index: 1`, and its `Result` has `block: 0` and `index: 0`.
- `Layers` has no node for an `Array`, so the function passes an array on as it is.

`removeLayers` checks nothing. Validation reports a literal in which a type in front removes a layer inside a nested `fn`, or a layer inside a `Cell` that no `Cell` before that type removes ([pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md#what-is-enforced)). So no `Removed` is inside a cell that stays or inside a nested `fn`. Inside the `payload` of a `Removed` of a `'Cell'` item, every `Removed` is of the same item, of a later item of the same block, or of an item of a block inside that block.

### The value of a block

`valueOfBlock(block, object)` returns the object of the block inside one layer for each item of `typesInFront`, the first one outside, as the section ["The value of a block"](./enum-layers-in-selection-sets.md#the-value-of-a-block) of the design doc states it. The function decides the items from the first to the last.

To decide an item, the function visits the values of `object` in the order of `selections`, each with its `layers`. At a `Removed` of an enum item, it goes into `value` only if the value has the `kind` of that item. At a `Variants`, it goes into `value` only if an arm has the `kind` of the value. It visits each selection of an `Object` and of a `Block`.

1. The item is the `kind` of an enum. If the function reaches a `Removed` of this item whose value has another `kind`, the layer of the block is the first such value, and no later item is decided. Otherwise the layer is a `{ kind, value }` with the `kind` of the item, and `value` is what the later items give.
2. The item is `'Cell'`. The function takes the cell at each `Removed` of this item that it reaches. If it reaches none, the layer is `createConstantCell` of what the later items give. Otherwise the layer is `flatMapCell(collectCells(cells), (values) => …)`. The function in that call decides this item again, with each value in the place of its cell, so it also reaches a cell inside the value of a removed cell. The later items are decided inside that function, from the current values.
3. After the last item, the value is a new object with the aliases of `selections`. In it, the value at a `Removed` is what is inside the removed layer, the value at a `Variants` with an arm for its `kind` is a new `{ kind, value }`, and the object at a `Block` is the value of that block by these rules.

The items before the first `'Cell'` are decided once, when the returned function is called, and no cell is read for them. An item whose type removed no layer gives its layer all the same.

### The three functions for cells

- `createConstantCell(value)` returns a cell that always holds `value`.
- `flatMapCell(cell, f)` returns a cell that holds what the cell `f(value)` holds, where `value` is what `cell` holds. When `cell` holds a new value, it subscribes to the cell that `f` returns for that value, ends the subscription to the previous one, and then calls each listener.
- `collectCells(cells)` returns a cell that holds the array of what the cells hold, in their order. Each `set` of one cell gives a new array and one call of each listener.
- The last two subscribe to the cells that they read only while a caller is subscribed to them. Their `getUnsafe` returns the same value until one of those cells holds another value, as `getUnsafe` of `mapCell` does ([cell.ts](../../../libs/isograph-runtime/src/cell.ts#L34-L55)), because `useCell` passes it to `useSyncExternalStore` ([index.ts](../../../libs/isograph-react/src/index.ts#L12-L26)).

### An example from start to end

```tsx
// demos/pets/src/PetDetails.tsx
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

```ts
// shown without the casts to `SelectionName`
const result = { kind: 'Removed', block: 0, index: 2, payload: null };
const petDetailsBlock = {
  typesInFront: ['Cell', 'Async.Ready', 'Result.Ok'],
  selections: [
    {
      alias: 'favoritePhrase',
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
      alias: 'nicknames',
      layers: {
        kind: 'Removed',
        block: 0,
        index: 0,
        payload: { kind: 'Removed', block: 0, index: 1, payload: result },
      },
    },
  ],
};
```

`Cell*` removes the `Cell` of both fields, `*await` removes the `Async` of `nicknames`, and `Result*` removes the `Result` of both. `*_` is for the `Async` of `favoritePhrase`, which stays, because a `*_` is never for a layer whose type is starred. That `Async` is a `Variants`, because the removed `Result` is inside it. The `Array` and the `Option` have no node.

1. On the record of Makayla, the executor constructs the two fields. Their values are the cells F and N, and both hold `{ kind: 'Async.Pending', value: null }`. The executor calls the function that `removeLayers` returned with `{ favoritePhrase: F, nicknames: N }` as `data`.
2. The first item is `'Cell'`. `valueOfBlock` takes F and N, and `Pet__PetDetails__resolver` gets `flatMapCell(collectCells([F, N]), …)` as `data`. The component calls `useCell(data)`, and `collectCells` subscribes to F and N.
3. The `Removed` of `nicknames` with `index: 1` has the `kind` `Async.Pending`, so the layer of the second item is that value, and `data` holds it. The `Variants` of `favoritePhrase` has no arm for `Async.Pending`, so nothing is decided from it.
4. N holds `Ready(Ok(['Princess']))`, and F still holds `Pending`. `data` holds `{ kind: 'Async.Ready', value: { kind: 'Result.Ok', value: { favoritePhrase: { kind: 'Async.Pending', value: null }, nicknames: ['Princess'] } } }`.
5. F holds `Ready(Ok(Some("Don't bother me!")))`, and `data` holds the value `loaded` above. If F holds `Ready(Err)` instead, the function goes into the arm for `Async.Ready` and reaches the `Removed` with `index: 2`, and `data` holds `{ kind: 'Async.Ready', value: { kind: 'Result.Err', value: null } }`.

## Why

The value of a block changes when a removed cell holds a new value, so it is computed at run time. The compiler knows from the declared types where each removed layer is. The plan carries that knowledge as data, and one function of the runtime reads it, so the executor inspects no value to find a cell or an enum.

## Changes

1. [cell.ts](../../../libs/isograph-runtime/src/cell.ts#L14-L55) gets `createConstantCell`, `flatMapCell` and `collectCells`.
2. The PR adds `libs/isograph-runtime/src/removeLayers.ts` with `removeLayers`, `valueOfBlock` and the five types. `SelectionData` gets `export` for it ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L134)).
3. [index.ts](../../../libs/isograph-runtime/src/index.ts#L1-L18) gets the line `export { removeLayers } from './removeLayers';`.
4. The PR adds `libs/isograph-runtime/test/removeLayers.test.ts`, and the tests of the cell functions go into [cell.test.ts](../../../libs/isograph-runtime/test/cell.test.ts).
5. `~/code/pico/plan-iso/i2/known-bugs.md` gets one line under "Runtime and React": "`valueOfBlock` computes the whole value of a block again after each change of one removed cell, and returns a new object for a part that did not change. `libs/isograph-runtime/src/removeLayers.ts`".

## Tests and demo

Each test of `removeLayers` calls `removeLayers(block, returnData)`.

- For `petDetailsBlock` and two cells that hold `Pending`, the result holds `{ kind: 'Async.Pending', value: null }` after `subscribe`, and the values of steps 4 and 5 after each `set`.
- With `name` `Pending` and `age` `Ready(Err)`, a block with `['Async.Ready', 'Result.Ok']` returns `{ kind: 'Async.Pending', value: null }`, and one with `['Result.Ok', 'Async.Ready']` returns `{ kind: 'Result.Err', value: null }`.
- `{ typesInFront: ['Option.Some'], selections: [{ alias: 'name', layers: null }] }` on `{ name: 'Mimi' }` returns `{ kind: 'Option.Some', value: { name: 'Mimi' } }`.
- With an `Object` inside the `Removed` of `pet`, and a cell of `pet` that holds `{ name: N }`, the result holds `{ pet: { name: 'Kiki' } }`, and `{ pet: { name: 'Rezor' } }` after `N.set('Rezor')`.
- A `Removed` with `block: 1` inside a `Block` gives the outer block its layer, and the inner block is not `Pending` for it.
- `flatMapCell` ends the subscription to the previous inner cell when the outer cell holds a new value.
- `collectCells` returns the same array from `getUnsafe` twice, and a new one after a `set`.

No demo changes, because no generated plan calls the function before [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md).

## Checks

```sh
pnpm compile-libs && pnpm --filter @isograph/runtime test
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Decisions needed before the build

### The owner decides

- Does this PR land on its own, or together with the PR that calls `removeLayers`? `AGENTS.md` asks for a production reader of each new function, and the first reader of `removeLayers` is the generated plan of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md).
  - It lands on its own, with tests as its only callers. `i2` then has `removeLayers` and the three cell functions without a production reader until that PR lands, and the review of this PR reads only the runtime function. This file is written with this option.
  - Its changes are changes of that PR. Every function then lands with its reader, one review reads the compiler, the runtime function and the demos together, and the content of this file moves into that file.
- What does `removeLayers` do inside an `Array`? The owner has put lists aside, so this file is written without a node for an `Array`, and the other option is a node `List` whose `item` is for each item, with which a type in front removes a layer of each item and the function visits each item at each change.

### Built as written

- The value of a block with `Cell` in front is computed again as a whole each time one of its removed cells holds a new value. A reader therefore gets a new object for every part of `data` at each change, so a component that gets an unchanged part as a prop renders again.
- Each `set` of a removed cell computes the value once, so a response that sets k cells of one block computes its value k times.
- When a removed cell whose value holds other removed cells gets a new value, `flatMapCell` ends the subscription to each cell inside the previous value and subscribes to each cell inside the new one.
- `getUnsafe` of the cell of a block reads each removed cell at each call, as `mapCell` reads its cell, and `useCell` calls `getUnsafe` at each render.
- `createConstantCell` is a function of its own. The other option is `createCell(value)`, which exists and keeps a set of listeners that nothing calls.
- The three cell functions are not exported from `@isograph/runtime`, because only `removeLayers` calls them.
- `field` has the parameter type `never`, with which a step stores its function ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L267-L286)), because the `data` that `field` gets is not the `data` that the returned function gets.
