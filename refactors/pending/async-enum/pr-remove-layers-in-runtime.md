# `@isograph/runtime` gets `removeLayers`, with which a generated plan computes the value of a block

behavior-preserving addition

This PR is not built. It starts from `i2` at commit 03d9d70091, which has PR 2524: the value at a field whose type starts with `Cell` is a `ReadonlyCell`, also when the field has braces. The algorithm of this file has run outside of the repository, against the `cell.ts` of `i2`, on 40000 random blocks and on the example. That code has `any` where this file has `TLayer` and `unknown`, so no type of this file is checked.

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

type Enum = { readonly kind: string; readonly value: unknown };
type LayerFunctions<TLayer> = {
  readonly of: (value: unknown) => TLayer;
  readonly flatMap: (layer: TLayer, f: (value: unknown) => TLayer) => TLayer;
  readonly collect: (layers: ReadonlyArray<TLayer>) => TLayer;
};
declare const cellFunctions: LayerFunctions<ReadonlyCell<unknown>>;
function enumFunctions(kind: VariantKind): LayerFunctions<Enum>;

function valueOfBlock(block: Block, object: unknown): unknown;
function removeType<TLayer>(
  block: Block,
  index: number,
  layer: LayerFunctions<TLayer>,
  object: unknown,
): TLayer;
function objectWithBlocks(selections: Selections, object: unknown): unknown;
function withBlocks(layers: Layers, value: unknown): unknown;

// libs/isograph-runtime/src/cell.ts
export function flatMapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => ReadonlyCell<U>,
): ReadonlyCell<U>;
export function collectCells<T>(
  cells: ReadonlyArray<ReadonlyCell<T>>,
): ReadonlyCell<ReadonlyArray<T>>;
```

`@isograph/runtime` exports only `removeLayers`. The execution plan and the executor do not change. `removeLayers(block, field)` returns `(input) => field({ ...input, data: valueOfBlock(block, input.data) })`. `field` has the parameter type `never`, with which a step stores its function ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts)), because the `data` that `field` gets is not the `data` that the returned function gets.

### What a `Block` says

In the object that `valueOfBlock` gets, every layer of the type of each field is a value, as the executor built it. A `Cell` layer is a `ReadonlyCell`, and an enum layer is a `{ kind, value }`. The `Block` says which of these layers the types in front remove.

- `typesInFront` has one item for each type in front of the block, in written order. The item of an enum is the `kind` of its variant that holds the value that stays, such as `'Async.Ready'`. `Cell` has no variants, so its item is `'Cell'`.
- `selections` has every alias of the object of the block. `layers` is `null` for a value in which nothing is removed.
- A `Removed` is at a layer that a type in front removes. `block` counts the blocks outwards from the block whose `selections` hold the node, so 0 is that block. `index` is the position in the `typesInFront` of that block. `payload` is for what the cell holds, or for the `value` of the enum.
- A `Variants` is at an enum layer that stays. It has one arm for each variant whose payload has a node.
- An `Object` is at the object of the braces of a field, of an arm of a `match`, of a `when` or of an aliased selection set. At a `when` for another variant the value is `null`.
- A `Block` is at the object of a block after an alias inside this block. In `Cell* Async(*await) { later: Result* { *await age } }` with `Pet.age` of the type `Cell<Async<Result<Number>>>`, the `Cell` of `age` has `block: 1` and `index: 0`, its `Async` has `block: 1` and `index: 1`, and its `Result` has `block: 0` and `index: 0`.

### The value of a block

`valueOfBlock` runs one pass for each type in front, from the first to the last. `layer` is `cellFunctions` for `'Cell'` and `enumFunctions(kind)` for the `kind` of an enum.

```ts
// The pass of the type at `index`. `next` is the pass of the type after it, and
// `(object) => objectWithBlocks(block.selections, object)` after the last type.
const pass = (object: unknown) =>
  layer.flatMap(removeType(block, index, layer, object), (inside) =>
    layer.of(next(inside)),
  );
```

`removeType` takes each layer of the type out of `object` and returns one such layer around the object. The next pass gets the object inside that layer, so the layer of a later type is inside the layer of an earlier one.

- `of(value)` makes a layer around a value. That is `createCell(value)` for `Cell`, and `{ kind, value }` for an enum.
- `flatMap(layer, f)` applies `f`, which returns a layer, to what is inside `layer`. That is `flatMapCell` for `Cell`. For an enum it is `f(layer.value)` if `layer` has the `kind` of the type, and `layer` itself otherwise, so nothing inside another variant is read.
- `collect(layers)` turns an array of layers into one layer around an array. That is `collectCells` for `Cell`. For an enum it is the first layer with another `kind`, and `{ kind, value }` around the array of the values if there is none.

`removeType` visits `object` with its `layers` once, in the same way for `Cell` and for an enum. It counts the `Block` nodes that it is inside, so it knows for each `Removed` whether its `block` is the block of the pass.

- At `null`, the result is `of(value)`.
- At an `Object` and at a `Block`, the result is `collect` of the results of the selections, with the object of their aliases inside. For the object `null` it is `of(null)`.
- At a `Variants` with an arm for the `kind` of the value, the result is the result of the payload of that arm, with a `{ kind, value }` around what is inside. Without such an arm it is `of(value)`.
- At a `Removed` of the type of the pass, the result is `flatMap(value, (inside) => …)` with the result of `payload` for `inside`.
- At a `Removed` of an earlier type of the block of the pass, or of a block around it, an earlier pass has taken the layer out. The result is the result of `payload` for the value.
- At a `Removed` of a later type, or of a block inside, the layer is still there. A cell is `of(value)`, and an enum is visited as a `Variants` with one arm for the `kind` of its item.

`removeLayers` checks nothing. Validation reports a literal in which a type in front removes a layer inside a `Cell` that no `Cell` before that type removes ([pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md#what-is-enforced)), so no pass has to read a cell that a later pass removes.

`objectWithBlocks` returns a new object in which the object at each `Block` is `valueOfBlock` of that block, and `withBlocks` does the same for one value. The passes of the block around have taken out every layer that this block or a block around it removes, also inside the `Block`, so the call for the block inside gets nothing of the block around.

### The two functions for cells

- `flatMapCell(cell, f)` returns a cell that holds what the cell `f(value)` holds, where `value` is what `cell` holds. It is built on `mapCell(cell, f)`, whose value is that inner cell. When `cell` holds a new value, it subscribes to the cell that `f` returns for that value, ends the subscription to the previous one, and then calls the listener.
- `collectCells(cells)` returns a cell that holds the array of what the cells hold, in their order.
- Both subscribe to the cells that they read only while a caller is subscribed to them. Their `getUnsafe` returns the same value until one of those cells holds another value, as `getUnsafe` of `mapCell` does ([cell.ts](../../../libs/isograph-runtime/src/cell.ts)), because `useCell` passes it to `useSyncExternalStore` ([index.ts](../../../libs/isograph-react/src/index.ts)).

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

The `Async` of `favoritePhrase` stays, because `*_` is for it, and the `Result` inside it is removed, so it is a `Variants`. The `Array` and the `Option` have no node.

1. On the record of Makayla, the executor constructs the two fields. Their values are the cells F and N, and both hold `{ kind: 'Async.Pending', value: null }`. The executor calls the function that `removeLayers` returned with `{ favoritePhrase: F, nicknames: N }` as `data`.
2. The pass of `Cell` returns a cell of the object with what F and N hold. `Pet__PetDetails__resolver` gets a `flatMapCell` of that cell as `data`, and the two other passes run on each object that the cell holds. The component calls `useCell(data)`, which subscribes to F and N.
3. Both hold `Pending`. In the pass of `Async`, `nicknames` gives its `Pending`, and `favoritePhrase` gives `Ready` around its `Pending`, because its `Async` stays. `data` holds `{ kind: 'Async.Pending', value: null }`.
4. N holds `Ready(Ok(['Princess']))`, and F still holds `Pending`. `data` holds `{ kind: 'Async.Ready', value: { kind: 'Result.Ok', value: { favoritePhrase: { kind: 'Async.Pending', value: null }, nicknames: ['Princess'] } } }`.
5. F holds `Ready(Ok(Some("Don't bother me!")))`, and `data` holds the value `loaded` above. If F holds `Ready(Err)` instead, `data` holds `{ kind: 'Async.Ready', value: { kind: 'Result.Err', value: null } }`.

## Why

The value of a block changes when a removed cell holds a new value, so it is computed at run time. The compiler knows from the declared types where each removed layer is. The plan carries that knowledge as data, and one function of the runtime reads it, so the executor inspects no value to find a cell or an enum.

## Changes

1. [cell.ts](../../../libs/isograph-runtime/src/cell.ts) gets `flatMapCell` and `collectCells`.
2. The PR adds `libs/isograph-runtime/src/removeLayers.ts` with what the first code block of "What" lists. `SelectionData` gets `export` for it in [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts).
3. [index.ts](../../../libs/isograph-runtime/src/index.ts) gets the line `export { removeLayers } from './removeLayers';`.
4. The PR adds `libs/isograph-runtime/test/removeLayers.test.ts`, and the tests of the two cell functions go into [cell.test.ts](../../../libs/isograph-runtime/test/cell.test.ts).
5. `~/code/pico/plan-iso/i2/known-bugs.md` gets the first statement of "Built as written" about performance as one line under "Runtime and React".

## Tests and demo

Each test of `removeLayers` calls `removeLayers(block, returnData)`.

- For `petDetailsBlock` and two cells that hold `Pending`, the result holds the value of step 3 after `subscribe`, and the values of steps 4 and 5 after each `set`.
- With `name` `Pending` and `age` `Ready(Err)`, a block with `['Async.Ready', 'Result.Ok']` returns `{ kind: 'Async.Pending', value: null }`, and one with `['Result.Ok', 'Async.Ready']` returns `{ kind: 'Result.Err', value: null }`.
- `{ typesInFront: ['Option.Some'], selections: [{ alias: 'name', layers: null }] }` on `{ name: 'Mimi' }` returns `{ kind: 'Option.Some', value: { name: 'Mimi' } }`.
- With an `Object` inside the `Removed` of `pet`, and a cell of `pet` that holds `{ name: N }`, the result holds `{ pet: { name: 'Kiki' } }`, and `{ pet: { name: 'Rezor' } }` after `N.set('Rezor')`.
- For the block with `later` of "What a `Block` says" and a cell of `age` that holds `Pending`, the result holds `{ kind: 'Async.Pending', value: null }`, and `{ kind: 'Async.Ready', value: { later: { kind: 'Result.Err', value: null } } }` after the cell holds `Ready(Err)`.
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

No question of this PR needs the owner before the build.

### Built as written

- This PR is reviewed on its own and lands together with [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), whose generated plan is the first caller of `removeLayers`. `AGENTS.md` asks for a production reader of each new function.
- `Layers` has no node for an `Array`, so `removeLayers` passes an `Array` on as it is and removes no layer of an item. The owner has put the rules for lists aside.
- Each time a removed cell holds a new value, every pass after the pass of the first `Cell` and `objectWithBlocks` run again on the whole object of the block, and each of them builds that object again. A reader therefore gets a new object for every part of `data` at each change, so a component that gets an unchanged part as a prop renders again.
- A response that sets k cells of one block computes its value k times.
- The pass of `Cell` makes a cell for each value that it visits, also for one without a removed cell, and `collectCells` subscribes to each of them. `getUnsafe` of the cell of a block reads each of these cells at each call, and `useCell` calls `getUnsafe` at each render.
