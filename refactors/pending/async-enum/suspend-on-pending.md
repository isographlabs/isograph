# A component suspends on `Pending` and throws the error of `Err`

These three PRs put a promise into `Async.Pending` and the error into `Result.Err`, and add two functions to `@isograph/react` that a component calls on a plain value. One throws the promise of a `Pending` value, so that a `Suspense` boundary shows its fallback. The other throws the error of an `Err` value, so that an error boundary shows it. The selection set and the execution plan do not change. Nothing here is built, and nothing has run. A statement about React says whether it is read from the source (`react-dom.development.js` of react-dom 18.3.1) or from the docs. The owner has made none of the choices in [Not decided](#not-decided), and the doc is written with the first option of each. The names `suspend`, `orThrow`, `Promise` and `Error` are placeholders.

## The code today

- `Pending` and `Err` declare no payload ([built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso#L5-L34)), and both have `value: null` in `types.ts` ([Async](../../../demos/pets/src/__isograph/types.ts#L10-L20), [Result](../../../demos/pets/src/__isograph/types.ts#L68-L78)).
- A provided built-in entity such as `String` is a variant of `OpaqueBuiltIn` ([built_in.rs](../../../crates/iso_types/src/built_in.rs#L25-L32)) and has a TypeScript type through `native_type` ([native_type.rs](../../../crates/typescript_artifacts/src/native_type.rs#L16-L24)).
- A cell of the GraphQL store makes one `Pending` object when it is created and holds it until the first write. `writeError` takes no argument, and `clearError` sets the same `Pending` object again ([store.ts](../../../crates/graphql_plugin/src/store.ts#L36-L65)). `fetch.ts` calls `clearError` before a request ([fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L125)) and drops the reason of a failed request ([fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L150-L156)).
- The response cache of the presidents demo returns a `PromiseWrapper` ([fetchCache.ts](../../../demos/presidents/src/data-layer/fetchCache.ts#L13-L15)). `loaded` makes a cell from it, with one `Pending` object for each call, and drops `result.error` ([latestRecord.ts](../../../demos/presidents/src/data-layer/latestRecord.ts#L10-L33)). A cancelled request never settles ([fakeEndpoint.ts](../../../demos/presidents/src/data-layer/fakeEndpoint.ts#L31)), and a failed response is not kept ([fetchCache.ts](../../../demos/presidents/src/data-layer/fetchCache.ts#L36)).
- A call of a `fn` returns the value of its plan at once ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L299-L317)). An arm of a `match` gives the object of its selection set in place of the payload, so `Pending => {}` gives `{ kind: 'Async.Pending', value: {} }` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L214-L224)).
- `useCell` passes `cell.getUnsafe` to `useSyncExternalStore` as `getSnapshot` ([index.ts](../../../libs/isograph-react/src/index.ts#L12-L26)). Both demos use React 18.3.1 ([pets](../../../demos/pets/package.json#L19), [presidents](../../../demos/presidents/package.json#L17)), which exports no `use` (source), and `@isograph/react` accepts React 18 and 19 ([package.json](../../../libs/isograph-react/package.json#L24)).
- `AsyncResult` of `@isograph/react` has `value: unknown` in `Pending`. The pagination hooks pass a `Pending` value on unchanged and put `{ retry }` into `Err` ([asyncResult.ts](../../../libs/isograph-react/src/asyncResult.ts#L1-L24)).
- `readPromise` of `@isograph/runtime` throws the promise or the error of a `PromiseWrapper` ([PromiseWrapper.ts](../../../libs/isograph-runtime/src/PromiseWrapper.ts#L69-L80)). No demo calls it, and no demo has a `Suspense` element or an error boundary.

## The declarations

```iso
entity Error @readonly @provided @description("The value that a failed operation threw.")
entity Promise @readonly @provided @description("A promise that resolves when a pending value has been replaced.")
enum Async<T> @readonly @description(
  "A value that can still be loading. It is `Ready` with a value of type `T`, or `Pending` with a promise."
) {
  Pending(Promise)
  Ready(T)
}
enum Result<T> @readonly @description(
  "The result of an operation that can fail. It is `Ok` with a value of type `T`, or `Err` with the error."
) {
  Err(Error)
  Ok(T)
}
```

```ts
type Async<T> =
  | { kind: 'Async.Pending'; value: Promise<void> }
  | { kind: 'Async.Ready'; value: T };
type Result<T> =
  | { kind: 'Result.Err'; value: unknown }
  | { kind: 'Result.Ok'; value: T };
```

- `types.ts` keeps the `readonly` and the brand of today. `Error` and `Promise` are provided built-in entities. Each one is a new variant of `OpaqueBuiltIn` and of `NativeType`, and `typescript_entity_type` writes `unknown` and `Promise<void>` for them.
- No value in an iso literal is a `Promise` or an `Error`, so a literal can no longer write `Async.Pending` or `Result.Err` as a value. A search found no literal that does.
- An arm `Pending => {}` or `Err => {}` selects on `Promise` or `Error` in place of `Unit`. Its value stays the object of the arm, so a value that went through a `match` has no promise and no error.
- In [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), the sentences "`Err` holds no value" and "It never holds a promise" and the two types with `value: null` change.

## The functions

```ts
// libs/isograph-react/src/suspend.ts
export function suspend<T>(
  value:
    | { readonly kind: 'Async.Pending'; readonly value: PromiseLike<unknown> }
    | { readonly kind: 'Async.Ready'; readonly value: T },
): T;
// libs/isograph-react/src/orThrow.ts
export function orThrow<T>(
  value:
    | { readonly kind: 'Result.Err'; readonly value: unknown }
    | { readonly kind: 'Result.Ok'; readonly value: T },
): T;
```

- `suspend` throws `value.value` for `Pending` and returns `value.value` for `Ready`. `orThrow` throws `value.value` for `Err` and returns `value.value` for `Ok`. `libs/isograph-react/src/index.ts` exports both, and no other file of the library changes.
- Neither function is a hook, and neither calls `use`. Each takes a plain value, so a component calls it on any part of what `useCell` returned, at any depth, and for `Async` and `Result` in any order.
- The parameter types are written out, as `AsyncResult` is, because the library cannot import the `types.ts` of a project. It has not been run whether TypeScript infers `T` through the brand of a project's `Async<T>`, and whether it rejects a value from a `match` arm.
- React treats a thrown object with a function `then` as a suspension. It calls `then` on the object, shows the fallback of the nearest `Suspense` boundary, and renders the children of the boundary again when the promise settles (source: `throwException`, `attachPingListener` and `attachSuspenseRetryListeners`, and `throwException` of 19.3.1 has the same test). The docs describe only `use` with a promise that is the same object in each render, and do not mention a thrown promise.

## Who makes the promise and who resolves it

The code that replaces a `Pending` value in a cell resolves the promise of that value in the same synchronous call. A callback of a promise runs after that call, so the cell holds the new value when React renders.

- In a cell of the GraphQL store, `createStoreCell` makes the `Pending` object with a new promise and keeps the function that resolves it. `write` and `writeError` set the new value and then resolve the promise. `clearError` sets a new `Pending` object with a new promise. Every read between two of these calls returns the same object, and `mapAsyncResult` passes it on unchanged ([mapAsyncResult.ts](../../../crates/graphql_plugin/src/mapAsyncResult.ts#L3-L12)).
- In the presidents demo, the response cache keeps returning a `PromiseWrapper`. `loaded` makes the `Pending` object once for each call, and its promise is `wrapper.promise.then(update, update)`, where `update` sets the cell. The request settles it. Two fields that share one cached request have two cells, two `Pending` objects and two promises.
- A call of a `fn` makes no promise. The `Pending` values in what it returns come from the fields of its plan. In the GraphQL plugin, the request that the first step of the plan sends later calls `write` or `writeError`.
- A block, once the PR of [pr-blocks-in-types-and-plans.md](../../past/async-enum/pr-blocks-in-types-and-plans.md) is built, makes no promise and no error. A block that is `Pending` holds the `Pending` object of the first layer that it removed and that is `Pending`, in the order in which the block reads its layers. A block that is `Err` holds the `Err` object of the first such layer. When that promise resolves and another layer is still `Pending`, the block holds the object of that layer, and the function throws its promise.
- React calls `getSnapshot` in each render and after each commit, and compares the results with `Object.is` (source: `updateSyncExternalStore` and `updateStoreInstance`). If `getUnsafe` made a new `Pending` object at each read, React would render again after each commit without an end. Each cell above, and the cell of a block, therefore returns the same object until a value has changed.
- A field goes from one `Pending` value to another only when its record changes to another source, such as another cell of the store. Those two values are different objects today as well, so the promise adds no new object to `data`. The component then renders with the second value, and the function throws the second promise. React keeps a set of the promises that it listens to and calls `then` on each new one (source: `pingCache` and `retryCache`), so a second promise does not keep it waiting.

## The pets demo, from the first render to the second

`PetDetails` is the value of the nested `fn` `loadDetails`, so its request starts at a click. Today the component returns `<p>Loading…</p>` and `<p>The request failed.</p>` itself ([PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx#L10-L37)), and `ShowMore` renders `<Details />` without a boundary ([ShowMore.tsx](../../../demos/pets/src/ShowMore.tsx#L15-L21)). After the change, the file is this:

```tsx
export const PetDetails = iso(`
  field Pet.PetDetails => {
    nicknames
    favoritePhrase
  }
`)(({ data }) => {
  return function PetDetailsComponent() {
    // data: { nicknames: ReadonlyCell<Async<Result<ReadonlyArray<string>>>>; favoritePhrase: ReadonlyCell<Async<Result<Option<string>>>> }
    const nicknames = orThrow(suspend(useCell(data.nicknames))); // ReadonlyArray<string>
    const favoritePhrase = orThrow(suspend(useCell(data.favoritePhrase))); // Option<string>
    return …;
  };
});
```

The elements keep their form, with `nicknames.join(', ')` and `favoritePhrase.value ?? 'None'`. `ShowMore` renders `<Details />` inside `<Suspense fallback={<p>Loading…</p>}>` inside `<RequestErrorBoundary>`, a class component in `RequestErrorBoundary.tsx` whose `getDerivedStateFromError` makes it show `<p>The request failed.</p>`. `HomePage` and `PetPage` keep their `match` on `pet(id)`, whose `Pending` has no promise.

1. The user clicks "Show more" on the page of Makayla. `loadDetails()` sends the request and constructs both fields, whose store cells hold `Pending` with the promises P1 and P2.
2. React renders `PetDetailsComponent`. `useCell(data.nicknames)` returns the `Pending` object, and `suspend` throws P1. React calls `P1.then` and shows `<p>Loading…</p>`. The render is not committed, so the effect in which `useSyncExternalStore` subscribes does not run (source: `mountSyncExternalStore` passes `subscribeToStore` to `mountEffect`). The component is subscribed to no cell.
3. The response arrives. `write` sets the cell of `nicknames` to `Ready(Ok(…))` and resolves P1, and does the same for `favoritePhrase` and P2 ([fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L81-L97)). The changed cells call no function of React.
4. The callback of P1 runs, and React renders `PetDetailsComponent` as for the first time. Both calls of `useCell` return `Ready(Ok(…))`, the component returns its elements, React commits them, and `useCell` subscribes.

The resolved promise makes React render again, and the changed cell does not. It was not read in the source whether a component that was committed before it suspended keeps its subscription. It does not need one, because the promise resolves in both cases. `useCell` does not change. The component needs two properties of a cell. `getUnsafe` returns the current value without a subscription, and it returns the same object until a value has changed. The cell of a block has both ([enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#the-value-of-a-block-at-run-time) and [pr-remove-layers-in-runtime.md](../../past/async-enum/pr-remove-layers-in-runtime.md)), so a component whose declaration has `Cell*` in front calls `useCell(data)` once and the functions on the keys of the object. The promise does not cover one case. A record above the `Pending` value is replaced while the component has never been committed, and the old source is never written, as for a cancelled request of the presidents demo. The cell of that record then holds a new value, and nothing renders the component.

## The error, and the presidents demo

- `writeError(error: unknown)` of the GraphQL store sets `Ready(Err(error))`. `fetch.ts` passes the reason of the rejected promise, which is what `graphqlFetch` threw or `new Error('The GraphQL request failed.')` ([fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L139-L141)). `loaded` puts `result.error` into `Err`.
- `orThrow` throws that value, and the nearest error boundary receives it in `getDerivedStateFromError`. The boundary renders its fallback in place of the component, which is then subscribed to nothing, and it renders its children again only when the app resets its state (docs: a boundary is a class component whose `render` chooses by its own state).
- A retry is another call of the `fn`. In the GraphQL plugin, `clearError` then replaces `Ready(Err(error))` with a new `Pending` object, and the error is gone from the store. In the presidents demo, the call constructs the field again, with a new cell and a new request.

Today `FunFact` returns the three states itself, and its "Try again" button calls `load` ([RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx#L52-L74)). After the change, the iso literal of `RevealFunFact` is the same, and `FunFact` is `return <p>{orThrow(suspend(useCell(funFact)))}</p>;`. `ErrorBoundary.tsx` in `application/components` is a class component that passes the error and its function `reset` to `fallback`, and `reset` calls `onReset` and clears the error. `Birthplace` changes in the same way. `RevealFunFactComponent` renders `FunFact` with `state.funFact`, a `ReadonlyCell<Async<Result<string>>>`:

```tsx
<ErrorBoundary
  onReset={load}
  fallback={(error, reset) => (
    <>
      <p>The fun fact did not load. {String(error)}</p>
      <button type="button" className="step" onClick={reset}>
        Try again
      </button>
    </>
  )}
>
  <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
    <FunFact funFact={state.funFact} />
  </Suspense>
</ErrorBoundary>
```

## The differences from upstream

- Upstream throws inside its read, and the options `suspendIfInFlight` and `throwOnNetworkError` of the hook decide it ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L91-L121)). Here the component calls a function on one value. The reason is that the type of each field says whether it loads and whether it can fail.
- Upstream makes a new promise at each throw, which resolves at the next change of the record that lacked a value ([cache.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/cache.ts#L135-L149)). Here the source of the `Pending` value makes one promise. The reason is that the function gets a plain value and has no cell to subscribe to.
- Upstream has one `networkRequest` for a fragment and throws its promise or its error ([maybeUnwrapNetworkRequest.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/react/maybeUnwrapNetworkRequest.ts#L4-L17)). Here each `Pending` value has its promise and each `Err` value its error. The reason is the same as for the first difference.

## The PRs

1. `Err` holds the error. The PR changes `built_ins.iso`, `built_in.rs`, `native_type.rs`, `iso_type_alias.rs`, `store.ts`, `fetch.ts` and `latestRecord.ts`, the generated files, the tests that list the built-in names or build an `Err`, and the pages `mental-model.md`, `fields.md`, `isograph-rules.md`, `plugins/graphql.md` and `plugins/graphql-reference.md`. It deletes the line about `Err` in `known-bugs.md`. It depends on no other PR. It changes a built-in enum, so the owner approves it.
2. `Pending` holds a promise. The PR changes the same files without `fetch.ts`, and the tests that build a `Pending`. It depends on no other PR, and the owner approves it.
3. The PR adds the two functions with their tests in `libs/isograph-react/test`, changes both demos as above, and updates the pages `loadable-fields.md`, `plugins/graphql.md`, `plugins/graphql-reference.md` and `presidents-demo.md`. It depends on PRs 1 and 2. `@isograph/react` is a core library, so the owner approves it.

## Not decided

These seven choices are independent of each other. The doc is written with the first option of each.

1. Where is the promise? It is the payload of `Pending`, and `built_ins.iso` declares it. Or it is a property next to `value` that only the TypeScript type has. Then `built_ins.iso` stays as it is, and the compiler writes the type of `Pending` as a special case.
2. What does the promise hold? It holds nothing, resolves when its `Pending` value has been replaced, and never rejects. Or it holds the value of `Ready` and rejects with the error. Then `Pending` declares `Promise<T>`, React 19 can read the value with `use`, and a block has to make a promise of its own, because the promise of one field does not hold the value of the block.
3. What does `Err` hold? It holds the value that the source caught, with the type `unknown`. Or it holds an `Error` object, and each source wraps a value that is none. Or it holds a value of a second type parameter, which [result-with-one-type-parameter.md](../../past/async-enum/result-with-one-type-parameter.md) removed, and every field declares the type of its error.
4. How many layers does one call remove? One function for each enum removes one layer of that enum. Or one function removes one layer of either enum, as in `unwrap(unwrap(card))`. Or one function removes every `Async` and `Result` layer around the first other value, as in `unwrap(card)`. A component can then no longer suspend on an `Async<Result<T>>` and keep the `Result`.
5. Which package has the functions? It is `@isograph/react`. Or it is `@isograph/runtime`, where `readPromise` is. Then the PR changes no core library, and the runtime gets a function that only React gives a meaning to.
6. What does a block hold that is `Pending` or `Err` because of several layers? The block has the value of the first such layer, which is the same object. Or the block makes a value of its own, whose promise resolves when the block is no longer `Pending`, and whose error can hold all errors. React then renders a suspended component once and not once for each field. The block has to subscribe to its values while no reader does, and it needs a cleanup.
7. What makes React render a component that threw a promise? Only that promise does, and the case that it does not cover becomes a line in `known-bugs.md`. Or the cleanup of the field that made the promise resolves it too. Then `loaded` returns a cleanup, and `readField` makes a promise for each construction, because a cell of the store has no cleanup. Or the next change of the cell does too. Then the function is `suspend(cell, value)` and subscribes at the throw, as `onNextChangeToRecord` of upstream does.

These questions are open as well.

- The owner chooses the names of the two functions, the two entities and the two files. The owner said `unwrap`.
- Does `Option` get a function, and what does that function do for `None`, which holds nothing to throw?
- Can `latest` of the pagination hooks be passed to the functions? Today its `Pending` has the type `unknown`, and its `Err` holds `{ retry }` and not the error.
- Who makes the promise after [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md), which removes `writeError` and `clearError`? The PRs above are written against the store of today. What a cell of the GraphQL store holds before its first write decides it, and "Built as written" of that file has it.
