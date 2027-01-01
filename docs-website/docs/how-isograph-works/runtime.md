# Isograph runtime

The runtime is the package `@isograph/runtime`. It constructs the fields that a `fn` literal selects. This page describes the order in which it does that, and what happens when something fails. [Types and fields](../fields.md#what-the-function-receives) describes what the function of a field receives and returns.

## Steps

The compiler generates a list of steps for each record that a literal selects from. When the app calls the function of a `fn` literal, the runtime runs the steps in order. A step calls the function of one field, reads one member of a struct, or creates the function of one `fn` in a selection set.

- A field is constructed after the fields that it selects.
- Two components that select the same field with the same arguments on the same record share one step, so the field is constructed once.
- When a field leads to another record, the runtime runs the steps of that record as soon as the field provides the record.

For ``iso(`fn(id: PetId) => PetPage(id)`)`` in [the introduction](../index.md#starting-the-app), the runtime works in this order:

1. It calls the function of `Root.pet`, which sends the request.
2. It calls the function of `Root.PetPage`, which returns the component of the page. The call of the `fn` literal ends here and returns that component. The app can render it.
3. The response arrives. The runtime reads `name` and `photoUrl` of the pet, and constructs `Avatar` and `PetCard`.

The runtime never waits for a promise. `Root.pet` decides when the steps of the pet run, as [Fetching data](../external-data-sources.md#a-field-that-leads-to-a-record) describes. If the function of `Root.pet` already had the pet, all steps would run during the call.

The function of a field runs once, during construction, and React does not call it. It cannot call hooks. A component that it returns can.

## Cleanups

The function that the app receives from a `fn` literal returns a value and a cleanup. The cleanup runs the cleanups of the `@disposable` fields in the reverse of the order of construction.

A record can arrive after the cleanup ran, if the request was not cancelled. `transpose` from `@isograph/runtime` then runs the cleanups of the fields on that record at once.

A selection with `fn` in front gives a component a function, and each call of that function returns a cleanup too. The cleanup of the page also cleans up the calls that the component has not cleaned up yet.

The runtime keeps nothing between two calls of the function of a `fn` literal. Two calls with the same arguments run all steps twice, so a field that sends a request sends it twice. To keep responses between calls, pass a cache as a [global](../parameters.md#globals).

## Errors during construction

If the function of a field throws while the app calls the function of a `fn` literal, the exception reaches the app. The app receives no cleanup then, so the cleanups of the fields that were already constructed do not run. A field that can fail should put the failure into its value, for example as a `Result.Err`.

If a cleanup throws, the cleanups that would run after it do not run.

## Packages

- `@isograph/runtime` has `applyDirectly`, `brand`, `createCell`, `createLocalStorage`, `mapCell`, `readAsync`, the functions for `PromiseWrapper`, the types of cells and the type `InfalliblePromise`. It does not depend on React.
- `@isograph/react` has `useCell`, `useConnectionSpecPagination`, `useSkipLimitPagination` and `useOneRequestInFlight`.
- `@isograph/disposable-types` has `ItemCleanupPair` and `joinCleanups`.
- `@isograph/react-disposable-state` has the hooks that keep a value with a cleanup in React state.
