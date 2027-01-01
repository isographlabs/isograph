# `readAsync` suspends a component on `Async.Pending`

This is built, as [PR 2548](https://github.com/isographlabs/isograph/pull/2548), [PR 2549](https://github.com/isographlabs/isograph/pull/2549) and [PR 2550](https://github.com/isographlabs/isograph/pull/2550).

`readAsync(value)` takes an `Async<T>`, returns the payload of `Ready`, and throws the promise that `Pending` holds, so that React shows the fallback of the nearest `Suspense`. The promise never rejects. It resolves when the cell of the field or of the unwrap that the `Async` comes from gets another value.

## `InfalliblePromise<T>`

An `InfalliblePromise<T>` is a promise that never rejects. A promise that can fail is an `InfalliblePromise<Result<T>>`.

```iso
entity InfalliblePromise<T> @readonly @provided @description(
  "A promise that resolves with a value of the type `T`. It never rejects."
)
```

```ts
// libs/isograph-runtime/src/InfalliblePromise.ts
declare const infalliblePromiseBrand: unique symbol;

export type InfalliblePromise<T> = Promise<T> & {
  readonly [infalliblePromiseBrand]: true;
};
```

An ordinary `Promise<T>` is not assignable to it.

## `Async<T>`

```iso
enum Async<T> @readonly @unwrappable @description(
  "A value that can still be loading. It is `Ready` with a value of type `T`, or `Pending` with a promise to wait for."
) {
  Pending(InfalliblePromise<Unit>)
  Ready(T)
}
```

The promise resolves with `null`, the value of `Unit`. It does not resolve with a `T`, because one `Pending` can stand for several unwrapped fields.

## `mapCell` makes the promise

```ts
// libs/isograph-runtime/src/cell.ts
export type NextChange = () => InfalliblePromise<null>;

export function mapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T, nextChange: NextChange) => U,
): ReadonlyCell<U>;
```

`nextChange()` returns the promise of the next change of `cell`. No other code makes or resolves such a promise. `loaded` of the presidents demo uses it in this way:

```ts
// demos/presidents/src/data-layer/latestRecord.ts
export function loaded<R>(
  wrapper: PromiseWrapper<R>,
): ReadonlyCell<Async<Result<R>>> {
  const result = createCell(wrapper.result);
  if (wrapper.result == null) {
    const update = () => result.set(wrapper.result);
    wrapper.promise.then(update, update);
  }
  return mapCell(result, asyncResult);
}
```

`asyncResult(result, nextChange)` returns `{ kind: 'Async.Pending', value: nextChange() }` while `result` is `null`.

- All calls of `nextChange` for one value return the same promise.
- A `set` with the value that `cell` holds does not resolve the promise.
- At the change, `mapCell` first calls its function with the new value and then resolves the promise. The mapped value and its promise are replaced together, so no `Pending` in the mapped cell has a promise that is already resolved.
- `nextChange()` subscribes to `cell`, and the subscription ends at the change. If the function calls `nextChange` for the new value too, it subscribes again. If `cell` lives longer than the page, the page's subscription therefore stays until the function no longer calls `nextChange`.

The cells of the GraphQL plugin end their subscriptions in the cleanup of the page, because the store lives longer. The second value that `cellOf` returns ends every subscription to the store that was made through its cell, and `readField` and `readLinks` call it in their cleanup:

```ts
// crates/graphql_plugin/src/cellOf.ts
export function cellOf(
  store: GraphQLStore,
  field: GraphQLField,
  id: DataId | null,
  args: GraphQLArgumentValues,
): ItemCleanupPair<StoreCell>;
```

## An unwrap makes the promise of its `Pending`

The value of `Cell* Result* Async* { favoritePet { name } }` is a cell. Its `Pending` has the promise of the next change of this cell, and not the promise of `name`. If Mimi becomes the favorite pet while the name of Makayla is missing, the promise resolves.

```ts
// The unwraps in the generated plan
unwraps: [
  cellFunctions,
  enumFunctions('Result.Ok'),
  enumFunctions('Async.Ready', 'Async.Pending'),
]

// libs/isograph-runtime/src/removeLayers.ts
export function enumFunctions(
  kind: VariantKind,
  promiseKind?: VariantKind,
): UnwrapFunctions<unknown>;
```

The compiler passes `promiseKind` for an enum whose other variant has the payload `InfalliblePromise<Unit>`. It does not look at the name of the enum.

`LayerFunctions` has the new function `map`. The `map` of `cellFunctions` is a `mapCell`, and passes its `nextChange` on to the unwraps further in. The `map` of `enumFunctions` puts `nextChange()` into the variant `promiseKind`. Without a cell around the value, the promise of the field stays in the value.

## `readAsync`

```ts
// libs/isograph-runtime/src/readAsync.ts
export type Async<T> =
  | { readonly kind: 'Async.Pending'; readonly value: InfalliblePromise<null> }
  | { readonly kind: 'Async.Ready'; readonly value: T };

export function readAsync<T>(value: Async<T>): T;
```

The `Async<T>` in the `types.ts` of a project is assignable to this one. `readAsync` is no hook.

TypeScript infers these types:

- `readAsync` returns `string` for `Async<string>`, and `Result<ReadonlyArray<string>>` for `Async<Result<ReadonlyArray<string>>>`.
- `readAsync(useCell(cell))` returns `Result<Option<string>>` for a `ReadonlyCell<Async<Result<Option<string>>>>`.
- A `Result`, an `Option` and the value of an arm `Pending => {}` are type errors.

## Example

[PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx) of the pets demo is the value of the nested `fn` `loadDetails`, so its request starts at a click. Its iso literal does not change, and its component reads three cells:

```tsx
const details = useCell(data.details);
const checkIns = useCell(data.checkIns);
const owners = useCell(data.owners);
if (details.kind === 'Result.Err') {
  return <p>The request failed.</p>;
}
const { nicknames, favoritePhrase, root } = readAsync(details.value);
const loadedCheckIns = readAsync(checkIns);
const loadedOwners = readAsync(owners);
```

[ShowMore.tsx](../../../demos/pets/src/ShowMore.tsx) renders `<Suspense fallback={<p>Loading…</p>}><Details /></Suspense>`. `*_` keeps the `Async` of `favoritePhrase`, so the component checks its `kind`, and its paragraph shows `Loading…` by itself if only the phrase is missing.

1. The user clicks "Show more" on the page of Makayla. `useCell(data.details)` returns `Ok` with a `Pending`, and `readAsync` throws its promise. React shows `Loading…`. The component was never committed, so it is subscribed to no cell.
2. The response arrives. `sendRequest` writes all fields of the response and then notifies the cells. The cell of `details` gets another value, and the promise resolves.
3. React renders the component again. Each `readAsync` returns, React commits the elements, and `useCell` subscribes.

If the request fails, the fields stay missing, and the page shows `Loading…` until a later response has them.

## Where the promise does not resolve

- An `Async` that an unwrapped cell still contains has the promise of its field. This is the `Async` that `*_` keeps, the one of `name` in `Cell* { name }`, and the one of a list or of a member of a struct that a page reads as a whole. If the cell changes for another reason, this promise does not resolve.
- A page waits for the promise that its first render threw. If a component inside it suspends, and the nearest `Suspense` is around the page, React renders the page again only when the promise of this inner component resolves. If the page gets another pet in the meantime, it shows the fallback until then.

## Iso literals

- A literal cannot write `Async.Pending` as a value. `Async.Pending` without a payload gets the error `` `Async.Pending` takes one value, so it is written `Async.Pending(<value>)`. ``, and a literal has no value of the type `InfalliblePromise<Unit>`, because it is opaque. No literal in the repository writes one today.
- An arm `Pending => { … }` selects on `InfalliblePromise<Unit>`, where it selected on `Unit` before. The value of the arm is still the object of its braces, so `Pending => {}` gives `{ kind: 'Async.Pending', value: {} }` without the promise, and `readAsync` does not accept it.
- `Result.Err` holds nothing, as before. A literal writes it and matches it as before.
- A project or a schema with a type `InfalliblePromise` of its own gets the error ``Entity `InfalliblePromise` is defined more than once.``

`AsyncResult` of `@isograph/react` keeps `value: unknown` in `Pending`, because [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L30-L71) passes the value of an arm `Pending => {}` to a pagination hook. `readAsync` therefore does not accept `latest` of these hooks.

## The difference from upstream

Upstream throws a promise that resolves at the next change of the record that lacks a value ([cache.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/cache.ts#L135-L149)), and makes it at the throw. Here the promise is a part of the value, because `readAsync` receives a plain value and no cell.

## The PRs

None of these PRs changes `@isograph/react`, disposable state, `react-disposable-state` or `pico-js`. Each one depends on the one before it.

1. `InfalliblePromise<T>` is a built-in type and a type of `@isograph/runtime`.

   ```rust
   pub enum OpaqueBuiltIn { Array, Boolean, Cell, InfalliblePromise, Number, Root, String, Unit }
   pub(crate) enum NativeType { String, Number, Boolean, Array, Cell, InfalliblePromise, Null }
   ```

2. `Async.Pending` holds a promise. This PR adds `nextChange` to `mapCell` and `promiseKind` to `enumFunctions`. The GraphQL plugin makes the promise in `cellOf.ts` and, for a list of objects, in `readLinks.ts`. The presidents demo makes it in `latestRecord.ts`. The examples in `unwrapping.md` and the component of `PetDetails` check the `kind` where they used `?.`.

   ```rust
   pub enum LayerType {
       Cell,
       Enum(EnumLayerType),
   }

   pub struct EnumLayerType {
       pub entity: EntityName,
       /// The variant whose payload is the type parameter.
       pub variant: VariantName,
       /// The other variant, if its payload is an `InfalliblePromise<Unit>`.
       pub promise_variant: Option<VariantName>,
   }
   ```

3. `@isograph/runtime` exports `readAsync` and its type `Async`. `PetDetails` uses it, and `ShowMore` has the `Suspense`.
