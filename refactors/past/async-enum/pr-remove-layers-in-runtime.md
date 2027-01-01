# `@isograph/runtime` gets `removeLayers`, with which a generated plan computes the value of an unwrapped selection set

behavior-preserving addition

This PR is built, as PR 2531.

This PR adds the function `removeLayers` to `@isograph/runtime`, for the compiler. From [pr-unwraps-in-types-and-plans.md](./pr-unwraps-in-types-and-plans.md) on, the compiler writes one call of it into the generated plan for each selection set. No author calls it, and nothing changes for an author with this PR.

```ts
export function removeLayers<TOutput>(
  selectionSetLayers: SelectionSetLayers,
  field: (input: never) => TOutput,
): (input: { readonly data: SelectionData }) => TOutput;
```

The executor calls the returned function with the object of the selection set as `data`. The returned function calls `field` with the value of the selection set as `data`, and returns what `field` returns.

```ts
// field Pet.PetDetails => Cell* Async(*await) Result* { *await nicknames, *_ favoritePhrase }
// The step of `PetDetails` in the generated plan has this function as its `field`.
removeLayers(petDetailsLayers, Pet__PetDetails__resolver);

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
type SelectionSetLayers = {
  readonly unwraps: ReadonlyArray<VariantKind | 'Cell'>;
  readonly selections: Selections;
};
type Selections = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly layers: Layers;
}>;
type Layers =
  | {
      readonly kind: 'Removed';
      readonly selectionSet: number;
      readonly index: number;
      readonly payload: Layers;
    }
  | { readonly kind: 'Variants'; readonly arms: ReadonlyArray<Arm> }
  | { readonly kind: 'Object'; readonly selections: Selections }
  | { readonly kind: 'SelectionSet'; readonly selectionSetLayers: SelectionSetLayers }
  | null;
type Arm = { readonly kind: VariantKind; readonly payload: Layers };

type Enum = { readonly kind: string; readonly value: unknown };
type LayerFunctions<TLayer> = {
  readonly of: (value: unknown) => TLayer;
  readonly flatMap: (layer: TLayer, f: (value: unknown) => TLayer) => TLayer;
  readonly collect: (
    layers: ReadonlyArray<TLayer>,
    f: (values: ReadonlyArray<unknown>) => unknown,
  ) => TLayer;
};
declare const cellFunctions: LayerFunctions<ReadonlyCell<unknown>>;
declare const noLayer: LayerFunctions<unknown>;
function enumFunctions(kind: VariantKind): LayerFunctions<Enum>;

function valueOfSelectionSet(selectionSetLayers: SelectionSetLayers, object: unknown): unknown;
function removeType<TLayer>(
  selectionSetLayers: SelectionSetLayers,
  index: number,
  layer: LayerFunctions<TLayer>,
  object: unknown,
): TLayer;

// libs/isograph-runtime/src/cell.ts
export function flatMapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => ReadonlyCell<U>,
): ReadonlyCell<U>;
export function collectCells<T>(
  cells: ReadonlyArray<ReadonlyCell<T>>,
): ReadonlyCell<ReadonlyArray<T>>;
```

`@isograph/runtime` exports only `removeLayers`. The execution plan and the executor do not change. `removeLayers(selectionSetLayers, field)` returns `(input) => field({ ...input, data: valueOfSelectionSet(selectionSetLayers, input.data) })`. `field` has the parameter type `never`, with which a step stores its function ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts)), because the `data` that `field` gets is not the `data` that the returned function gets.

### What `SelectionSetLayers` say

In the object that `valueOfSelectionSet` gets, every layer of the type of each field is a value, as the executor built it. A `Cell` layer is a `ReadonlyCell`, and an enum layer is a `{ kind, value }`. The `SelectionSetLayers` say which of these layers the unwraps remove.

- `unwraps` has one item for each unwrap, in written order. The item of an enum is the `kind` of its variant that holds the value that stays, such as `'Async.Ready'`. `Cell` has no variants, so its item is `'Cell'`.
- `selections` has every alias of the object of the selection set. `layers` is `null` for a value in which nothing is removed.
- A `Removed` is at a layer that an unwrap removes. `selectionSet` counts the selection sets with an unwrap outwards from the selection set whose `selections` hold the node, so 0 is that selection set. `index` is the position in the `unwraps` of that selection set. `payload` is for what the cell holds, or for the `value` of the enum.
- A `Variants` is at an enum layer that stays. It has one arm for each variant whose payload has a node.
- An `Object` is at the object of the braces of a field, of an arm of a `match`, of a `when` or of an aliased selection set. At a `when` for another variant the value is `null`.
- A `SelectionSet` is at the object of a selection set after an alias that has unwraps of its own. In `Cell* Async(*await) { later: Result* { *await age } }` with `Pet.age` of the type `Cell<Async<Result<Number>>>`, the `Cell` of `age` has `selectionSet: 1` and `index: 0`, its `Async` has `selectionSet: 1` and `index: 1`, and its `Result` has `selectionSet: 0` and `index: 0`.

### The value of an unwrapped selection set

`valueOfSelectionSet` runs one pass for each unwrap, from the first to the last. `layer` is `cellFunctions` for `'Cell'` and `enumFunctions(kind)` for the `kind` of an enum.

```ts
// The pass of the type at `index`. `next` is the pass of the type after it, and
// `(object) => removeType(selectionSetLayers, index, noLayer, object)` after the last type.
const pass = (object: unknown) =>
  layer.flatMap(removeType(selectionSetLayers, index, layer, object), (inside) =>
    layer.of(next(inside)),
  );
```

`removeType` takes each layer of the type out of `object` and returns one such layer around the object. The next pass gets the object inside that layer, so the layer of a later type is inside the layer of an earlier one.

- `of(value)` makes a layer around a value. That is `createCell(value)` for `Cell`, and `{ kind, value }` for an enum.
- `flatMap(layer, f)` applies `f`, which returns a layer, to what is inside `layer`. That is `flatMapCell` for `Cell`. For an enum it is `f(layer.value)` if `layer` has the `kind` of the type, and `layer` itself otherwise, so nothing inside another variant is read.
- `collect(layers, f)` turns an array of layers into one layer around `f` of the array of their values. That is `mapCell(collectCells(layers), f)` for `Cell`. For an enum it is the first layer with another `kind`, and `{ kind, value: f(values) }` if there is none.

`removeType` visits `object` with its `layers` once, in the same way for `Cell` and for an enum. It counts the `SelectionSet` nodes that it is inside, so it knows for each `Removed` whether its `selectionSet` is that of the pass.

- At `null`, the result is `of(value)`.
- At an `Object` and at a `SelectionSet`, the result is `collect` of the results of the selections, with the object of their aliases inside. For the object `null` it is `of(null)`.
- At a `Variants` with an arm for the `kind` of the value, the result is the result of the payload of that arm, with a `{ kind, value }` around what is inside. Without such an arm it is `of(value)`.
- At a `Removed` of the type of the pass, the result is `flatMap(value, (inside) => …)` with the result of `payload` for `inside`.
- At a `Removed` of an earlier unwrap of the pass, or of an unwrap further out, an earlier pass has taken the layer out. The result is the result of `payload` for the value.
- At a `Removed` of a later unwrap, or of an unwrap further in, the layer is still there. A cell is `of(value)`, and an enum is visited as a `Variants` with one arm for the `kind` of its item.

`removeLayers` checks nothing. Validation reports a literal in which an unwrap removes a layer inside a `Cell` that no `Cell` before that unwrap removes ([pr-entry-validation.md](./pr-entry-validation.md#what-is-enforced)), so no pass has to read a cell that a later pass removes.

The last pass has `noLayer`, whose functions put nothing around a value. It returns a new object in which the object at each `SelectionSet` is `valueOfSelectionSet` of that selection set. The passes of the selection set around have taken out every layer that an unwrap of this selection set or an unwrap further out removes, also inside the `SelectionSet`, so the call for the inner selection set gets no layer that an outer unwrap removes.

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
const result = { kind: 'Removed', selectionSet: 0, index: 2, payload: null };
const petDetailsLayers = {
  unwraps: ['Cell', 'Async.Ready', 'Result.Ok'],
  selections: [
    {
      alias: 'favoritePhrase',
      layers: {
        kind: 'Removed',
        selectionSet: 0,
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
        selectionSet: 0,
        index: 0,
        payload: { kind: 'Removed', selectionSet: 0, index: 1, payload: result },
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

The value of an unwrapped selection set changes when a removed cell holds a new value, so it is computed at run time. The compiler knows from the declared types where each removed layer is. The plan carries that knowledge as data, and one function of the runtime reads it, so the executor inspects no value to find a cell or an enum.

## Changes

1. [cell.ts](../../../libs/isograph-runtime/src/cell.ts) gets `flatMapCell` and `collectCells`.
2. The PR adds `libs/isograph-runtime/src/removeLayers.ts` with what the first code block of "What" lists. `SelectionData` gets `export` for it in [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts).
3. [index.ts](../../../libs/isograph-runtime/src/index.ts) gets the line `export { removeLayers } from './removeLayers';`.
4. The PR adds `libs/isograph-runtime/test/removeLayers.test.ts`, and the tests of the two cell functions go into [cell.test.ts](../../../libs/isograph-runtime/test/cell.test.ts).
5. `~/code/pico/plan-iso/i2/known-bugs.md` gets the first statement of "Built as written" about performance as one line under "Runtime and React".

## Tests and demo

Each test of `removeLayers` calls `removeLayers(selectionSetLayers, returnData)`.

- For `petDetailsLayers` and two cells that hold `Pending`, the result holds the value of step 3 after `subscribe`, and the values of steps 4 and 5 after each `set`.
- With `name` `Pending` and `age` `Ready(Err)`, a selection set with the unwraps `['Async.Ready', 'Result.Ok']` gives `{ kind: 'Async.Pending', value: null }`, and one with `['Result.Ok', 'Async.Ready']` gives `{ kind: 'Result.Err', value: null }`.
- `{ unwraps: ['Option.Some'], selections: [{ alias: 'name', layers: null }] }` on `{ name: 'Mimi' }` returns `{ kind: 'Option.Some', value: { name: 'Mimi' } }`.
- With an `Object` inside the `Removed` of `pet`, and a cell of `pet` that holds `{ name: N }`, the result holds `{ pet: { name: 'Kiki' } }`, and `{ pet: { name: 'Rezor' } }` after `N.set('Rezor')`.
- For the selection set with `later` of "What `SelectionSetLayers` say" and a cell of `age` that holds `Pending`, the result holds `{ kind: 'Async.Pending', value: null }`, and `{ kind: 'Async.Ready', value: { later: { kind: 'Result.Err', value: null } } }` after the cell holds `Ready(Err)`.
- `flatMapCell` ends the subscription to the previous inner cell when the outer cell holds a new value.
- `collectCells` returns the same array from `getUnsafe` twice, and a new one after a `set`.

No demo changes, because no generated plan calls the function before [pr-unwraps-in-types-and-plans.md](./pr-unwraps-in-types-and-plans.md).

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

- This PR is reviewed on its own and lands together with [pr-unwraps-in-types-and-plans.md](./pr-unwraps-in-types-and-plans.md), whose generated plan is the first caller of `removeLayers`. `AGENTS.md` asks for a production reader of each new function.
- `Layers` has no node for an `Array`, so `removeLayers` passes an `Array` on as it is and removes no layer of an item. The owner has put the rules for lists aside.
- Each time a removed cell holds a new value, every pass after the pass of the first `Cell` runs again on the whole object of the selection set, and each of them builds that object again. A reader therefore gets a new object for every part of `data` at each change, so a component that gets an unchanged part as a prop renders again.
- A response that sets k cells of one selection set computes its value k times.
- The pass of `Cell` makes a cell for each value that it visits, also for one without a removed cell, and `collectCells` subscribes to each of them. `getUnsafe` of the cell around a selection set reads each of these cells at each call, and `useCell` calls `getUnsafe` at each render.
