# `readAsync` suspends a component on `Async.Pending`

`readAsync(value)` takes an `Async<T>`, returns the payload of `Ready`, and throws the promise that `Pending` holds, so that React shows the fallback of the nearest `Suspense` boundary. The cell that holds the `Pending` value makes this promise and resolves it at its next change. `Result` and `Option` keep their declarations, and selection sets and execution plans keep their form.

Nothing here is built. The types in this doc were checked with TypeScript 5.6.3. The promises of derived cells were checked in a throwaway test with `mapCell` and `removeLayers` of today. Nothing has run in React.

## The declarations

```iso
entity Promise @readonly @provided @description("A promise that resolves when the cell that holds it changes.")

enum Async<T> @readonly @unwrappable @description(
  "A value that can still be loading. It is `Ready` with a value of type `T`, or `Pending` with a promise."
) {
  Pending(Promise)
  Ready(T)
}
```

`Promise` is a provided built-in entity, as `Cell` is. Its TypeScript type is `CellChange` of `@isograph/runtime`:

```ts
// libs/isograph-runtime/src/cell.ts
declare const cellChangeBrand: unique symbol;
export type CellChange = { readonly [cellChangeBrand]: true };

// types.ts of a project, without the part that makes the type nominal
type Async<T> =
  | { readonly kind: 'Async.Pending'; readonly value: CellChange }
  | { readonly kind: 'Async.Ready'; readonly value: T };
```

At run time, a `CellChange` is a `Promise<void>`. In TypeScript it has no `then`, and no other promise is assignable to it. An author can pass it on and throw it.

## The functions

```ts
// libs/isograph-runtime/src/readAsync.ts
export function readAsync<T>(
  value:
    | { readonly kind: 'Async.Pending'; readonly value: CellChange }
    | { readonly kind: 'Async.Ready'; readonly value: T },
): T;

// libs/isograph-runtime/src/cell.ts
export function createCellWithPromise<T>(
  initial: (changed: CellChange) => T,
): ReadonlyCell<T> & {
  readonly set: (next: (changed: CellChange) => T) => void;
};
```

- `readAsync` is no hook. A component calls it on any `Async` that it has, also on one inside the value of a cell.
- `createCellWithPromise` makes one promise for each value of the cell and passes it to the function that returns this value. `set` resolves the promise of the previous value and sets the next one in the same synchronous call. The callbacks of a promise run after that call, so the cell holds the new value when React renders again.
- `getUnsafe` returns the same object until the next `set`, as `createCell` does.

TypeScript infers these types, with the brand that `types.ts` has today:

- `readAsync` returns `string` for `Async<string>`, and `Result<ReadonlyArray<string>>` for `Async<Result<ReadonlyArray<string>>>`.
- `readAsync(useCell(cell))` returns `Result<Option<string>>` for a `ReadonlyCell<Async<Result<Option<string>>>>`.
- A `Result`, an `Option` and the value of an arm `Pending => {}` are type errors.

## Example

`PetDetails` of the pets demo is the value of the nested `fn` `loadDetails`, so its request starts at a click. Its iso literal does not change:

```tsx
export const PetDetails = iso(`
  field Pet.PetDetails => Cell* Async(*await) Result* {
    *await nicknames
    *_ favoritePhrase
  }
`)(({ data }) => {
  return function PetDetailsComponent() {
    const details = readAsync(useCell(data));
    if (details.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    const { nicknames, favoritePhrase } = details.value;
    const phrase = readAsync(favoritePhrase); // Option<string>
    return (
      <>
        <h2>Nicknames</h2>
        <p>{nicknames.length === 0 ? 'None' : nicknames.join(', ')}</p>
        <h2>Favorite phrase</h2>
        <p>{phrase.value ?? 'None'}</p>
      </>
    );
  };
});
```

[ShowMore.tsx](../../../demos/pets/src/ShowMore.tsx#L20) renders `<Suspense fallback={<p>Loading…</p>}><Details /></Suspense>`.

1. The user clicks "Show more" on the page of Makayla. The store makes a cell for `nicknames` with the promise P1 and one for `favoritePhrase` with the promise P2. Both hold `Pending`.
2. `useCell(data)` returns the `Pending` object of `nicknames`, and `readAsync` throws P1. React shows `Loading…`. The component was never committed, so it is subscribed to no cell.
3. The response arrives. `sendRequest` writes both cells in one synchronous call, which sets them to `Ready(Ok(…))` and resolves P1 and P2.
4. P1 makes React render the component again. Both calls of `readAsync` return, React commits the elements, and `useCell` subscribes.

React 18.3.1 and 19.3.1 treat a thrown object with a function `then` as a suspension (`throwException` in `react-dom`).

## Who makes and resolves the promise

Two places in the repository create an `Async.Pending` outside of tests, and both use `createCellWithPromise` after the change.

- The GraphQL store makes one cell for each field of an object and its arguments ([store.ts](../../../crates/graphql_plugin/src/store.ts#L35-L65)). The cell is `Pending` with its first promise until the first `write` or `writeError`, and each of these resolves it. `clearError`, which [fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L125) calls before a request, sets a new `Pending` with a new promise if the cell holds an error.
- `loaded` of the presidents demo makes one cell for each call from a `PromiseWrapper` ([latestRecord.ts](../../../demos/presidents/src/data-layer/latestRecord.ts#L10-L33)). It sets the cell when the request settles, which resolves the promise. Two fields that share a cached request have two cells and two promises. A cancelled request never settles, so its promise never resolves.

```ts
// demos/presidents/src/data-layer/latestRecord.ts
const cell = createCellWithPromise((changed) => asyncResult(wrapper, changed));
if (wrapper.result == null) {
  const update = () => cell.set((changed) => asyncResult(wrapper, changed));
  wrapper.promise.then(update, update);
}
```

`asyncResult` returns `{ kind: 'Async.Pending', value: changed }` while the wrapper has no result.

## Derived cells

A derived cell makes no promise. Its `Pending` holds the promise of the cell that it reads, and its `getUnsafe` returns the same object until a cell that it reads changes.

- `mapCell`: [readField.ts](../../../crates/graphql_plugin/src/readField.ts#L11-L13) passes a `Pending` value on unchanged. The derived cell changes exactly when the source changes, which resolves the promise.
- A list of objects: [readLinks.ts](../../../crates/graphql_plugin/src/readLinks.ts#L19-L32) passes the `Pending` value on into a cell that it sets inside the `set` of the source. After its cleanup this cell stays `Pending`, although the promise can still resolve.
- The unwraps `Cell* Async* Result*`: the value around the braces is the `Pending` object of the first field in the braces that is `Pending`. When its promise resolves and another field is still `Pending`, the value is the `Pending` object of that field, and `readAsync` throws the next promise.
- The unwraps `Cell* Result* Async*`: the value is `Ok` with the `Pending` object of the first field that is `Pending`. If another field becomes `Err`, the value becomes `Err` before that promise resolves.
- A cell in a cell, such as the name of the pet that a field points to: if the outer cell changes to another pet, the value changes, and the promise of the first pet's name does not resolve.

In the last two cases, a component that suspended before its first commit keeps its fallback until the old promise resolves or a parent renders it again, because it is not subscribed.

## Iso literals

- A literal cannot write `Async.Pending` as a value. `Async.Pending` without a payload gets the error `` `Async.Pending` takes one value, so it is written `Async.Pending(<value>)`. ``, and a literal has no value of the type `Promise`, because it is opaque. No literal in the repository writes one today.
- An arm `Pending => { … }` selects on `Promise`, where it selected on `Unit` before. The value of the arm is still the object of its braces, so `Pending => {}` gives `{ kind: 'Async.Pending', value: {} }` without the promise, and `readAsync` does not accept it.
- `Result.Err` holds nothing, as before. A literal writes it and matches it as before.
- A project or a schema with a type `Promise` of its own gets the error ``Entity `Promise` is defined more than once.``

`AsyncResult` of `@isograph/react` keeps `value: unknown` in `Pending`, because [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L30-L78) passes the value of an arm `Pending => {}` to a pagination hook. `readAsync` therefore does not accept `latest` of these hooks.

## The difference from upstream

Upstream throws a promise that resolves at the next change of the record that lacks a value ([cache.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/cache.ts#L135-L149)), and makes it at the throw. Here the cell makes it together with the value, because `readAsync` receives a plain value and no cell.

## The PRs

None of these PRs changes `@isograph/react`, disposable state, `react-disposable-state` or `pico-js`.

1. `@isograph/runtime` exports `createCellWithPromise` and `CellChange`. The PR changes `cell.ts`, `index.ts` and `cell.test.ts`.

   ```ts
   export type CellChange = { readonly [cellChangeBrand]: true };
   export function createCellWithPromise<T>(initial: (changed: CellChange) => T): ReadonlyCell<T> & { readonly set: (next: (changed: CellChange) => T) => void };
   ```

2. `Promise` is a built-in entity with the TypeScript type `CellChange`. The PR depends on PR 1 and changes `built_ins.iso`, `built_in.rs`, `native_type.rs`, `iso_type_alias.rs`, `imports.rs`, the expected outputs that list the built-in entities, one test in `generate_artifacts.rs` that declares an entity `Promise`, and the lists of built-in types in `mental-model.md`, `fields.md` and `isograph-rules.md`.

   ```rust
   pub enum OpaqueBuiltIn { Array, Boolean, Cell, Number, Promise, Root, String, Unit }
   pub(crate) enum NativeType { String, Number, Boolean, Array, Cell, Null, Promise }
   ```

3. `Async.Pending` holds the promise of its cell. The PR depends on PR 2 and changes `built_ins.iso`, `store.ts`, `latestRecord.ts`, the generated files, the tests and expected outputs that compare a `Pending` value, the copy of `loaded` in `pagination.md`, and the types in `plugins/graphql-reference.md`.

   ```ts
   type Async<T> = { kind: 'Async.Pending'; value: CellChange } | { kind: 'Async.Ready'; value: T };
   ```

4. `@isograph/runtime` exports `readAsync`, and `PetDetails` uses it. The PR depends on PR 3 and adds `readAsync.ts` with a test, changes `index.ts`, `PetDetails.tsx` and `ShowMore.tsx`, and describes `readAsync` in `how-isograph-works/runtime.md`, `isograph-rules.md`, `plugins/graphql.md` and `plugins/graphql-reference.md`.

   ```ts
   export function readAsync<T>(value: { kind: 'Async.Pending'; value: CellChange } | { kind: 'Async.Ready'; value: T }): T;
   ```

[pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md) can land before or after them. Without `clearError`, a cell of the GraphQL store is `Pending` only before its first write and needs only its first promise.

## Not decided

The doc is written with the first option of each choice.

1. What resolves the promise when the value of a derived cell changes before its source does, as in the last two cases of [Derived cells](#derived-cells)?
   - Nothing does, and the two cases are one line in `known-bugs.md`.
   - The cell that the unwraps make has a promise of its own, which resolves at each change of that cell. It then subscribes to its sources while nothing reads it, and nothing ends that subscription if the component never renders again. The runtime also has to find each `Pending` inside the value to replace its promise.
2. How does a cell get its promise?
   - A second function, `createCellWithPromise`, passes it to the function that makes the value. The runtime knows nothing about `Async`, and the `Pending` can be at any depth of the value.
   - `createCell` does this itself, and each of its callers passes a function.
   - A function makes a cell of an `Async` and has `setPending()` and `setReady(value)`. An author then cannot put the promise anywhere else, and the runtime knows the two variants of `Async`.
3. Which package has `readAsync`?
   - `@isograph/runtime` has it, next to `readPromise`, which throws the promise of a `PromiseWrapper`.
   - `@isograph/react` has it, next to `useCell`. Then PR 4 changes a library whose changes the owner approves separately.
4. What are the names? `readAsync`, `createCellWithPromise` and `CellChange` are proposals, and `Promise` is the owner's word for the payload of `Pending`.
