# The GraphQL store caches an error like any other value

not behavior-preserving

This PR splits into two that each land alone: `write` takes a result and `writeError` goes away, which changes no behavior (changes 1, 2, 4, 5 and the type in 7, without the deletion of `clearError` and of its call), and then `clearError` goes away, which is the change of behavior.

## What

A cell of the GraphQL store has one function that changes it, `write`, and it takes the `Result` that the cell then holds. `writeError` and `clearError` go away. `sendRequest` in `fetch.ts` writes `Result.Ok` for each value of a response and `Result.Err` for each field without a value after a failed request. The store builds no `Result` and reads none.

```ts
// crates/graphql_plugin/src/store.ts, before
type StoreCell = ReadonlyCell<Async<Result<unknown>>> & {
  readonly write: (value: unknown) => void;
  readonly writeError: () => void;
  readonly clearError: () => void;
};

// after
type StoreCell = ReadonlyCell<Async<Result<unknown>>> & {
  readonly write: (value: Result<unknown>) => void;
};
```

- A new cell holds `Async.Pending`, as today. `write(result)` sets `Async.Ready` around `result`, unless the cell holds an equal value already.
- `GraphQLStore`, `createGraphQLStore`, `readField` and `readLinks` keep their signatures. A reader gets the cell of the store through `cellOf` and never calls `write`.
- The behavior that changes: today, a call of a `fn` makes each field of its query that has an error pending again before it sends the request. After this PR, such a field keeps `Result.Err` until a response writes it.

The example is the name of Makayla on ``iso(`fn(id: String) => PetPage(id)`)`` with the ID `"1"`, while the server is down and then up:

1. The app calls the `fn`. A step of its plan calls `sendRequest`, and the request fails. `sendRequest` visits the fields of the query without a value and calls `write({ kind: 'Result.Err', value: null })` on the cell of `Query.pet(id: "1")`. The cell holds `Ready(Err)`, `readField` gives that to the page, and the page shows "The request failed. Does the server run at port 4100?"
2. The app calls the `fn` again. Today the cell is `Pending` at once, and the page shows "Loading…". After this PR the cell still holds `Ready(Err)`, and the page still shows the failure.
3. The response arrives. `sendRequest` calls `write({ kind: 'Result.Ok', value: 'Makayla' })` on the cell of the name of the pet `1`, and then `write({ kind: 'Result.Ok', value: '1' })` on the cell of `Query.pet(id: "1")`. The page shows Makayla.

Upstream writes nothing into its store for a failed request and keeps the error in the `PromiseWrapper` of that request (the `catch` in `libs/isograph-react/src/core/makeNetworkRequest.ts`). Here the error is the value of each field without a value since commit 11962750b3, because each field has an `Async<Result<…>>` of its own. This PR does not change that difference.

## Why

[data-as-one-cell.md](./data-as-one-cell.md) says that a store caches an error like any other value and knows nothing about results. Today the store has two functions only for errors, and `clearError` changes the store before a response exists. A call that is cleaned up before its response therefore leaves a page that showed an error pending until another call, which is gap (1) of line 101 of `known-bugs.md`. After this PR, a call changes the store only when its response arrives.

## Changes

1. [store.ts](../../../crates/graphql_plugin/src/store.ts#L7-L16): `StoreCell` becomes the type above. It keeps the comment of line 7 and loses the comments of `writeError` and `clearError`. In `createStoreCell` ([store.ts](../../../crates/graphql_plugin/src/store.ts#L36-L65)), `write` puts its argument into `Async.Ready` as it is and keeps the comparison with `JSON.stringify` (lines 42 to 50). Delete `writeError` (lines 51 to 58) and `clearError` (lines 59 to 63).
2. [fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L86): in lines 86 and 96, `write` gets `{ kind: 'Result.Ok', value }` with the value of today. In lines 152 to 154, `cell.writeError()` becomes `cell.write({ kind: 'Result.Err', value: null })`. Each object is cast to `Result<unknown>`, as `store.ts` casts to `StoreValue` today, and `fetch.ts` imports the type `Result` from `'../../types'`. `visitCellsWithoutValue` (lines 100 to 123) stays, because the failure still uses it.
3. [fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L125): delete line 125, the call of `clearError`.
4. [graphqlStore.test.ts](../../../demos/pets/test/graphqlStore.test.ts#L28-L30): each call of `write` passes `{ kind: 'Result.Ok', value }` with its value of today, cast to `Result<unknown>`. The calls are in lines 29, 30, 47, 48, 73, 76, 83, 96, 99, 122, 123 and 138. No expectation changes.
5. [graphqlRequest.test.ts](../../../demos/pets/test/graphqlRequest.test.ts#L76-L89): the test of the section below replaces this test.
6. [graphqlPages.test.ts](../../../demos/pets/test/graphqlPages.test.ts#L370-L381): the two expectations in lines 375 and 376 are `failed`, and the title says that both pages keep the error until the response. In the test at [lines 515 to 523](../../../demos/pets/test/graphqlPages.test.ts#L515-L523), the expectation in line 522 is `failed`, and the title says that the page keeps its error.
7. Generated files and fixtures. `cargo build --bin isograph`, then `pnpm --filter pets-demo iso compile` writes `store.ts` and `fetch.ts` in `demos/pets/src/__isograph/plugins/graphql` again. `pnpm --filter pets-demo test --update` writes [run.expected](../../../crates/isograph_cli/tests/fixtures/compile/graphql-error-of-one-field/run.expected#L42-L45) again: the page before the response of the second call has `Result.Err` in `count` and `pet`. `scripts/regenerate-lsp-fixtures.sh` changes nothing, because a `generated-files.expected` lists the generated files without their text.
8. [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md#L185-L189): the type in lines 185 to 189 becomes the type above. In line 278, the last sentence says that a field with an error keeps it until a response writes the field. In line 383, delete the last sentence, about a second call that removes an error and is cleaned up.
9. [graphql-store.md](../graphql-store.md#L56-L62): the type in lines 56 to 62 becomes the type above. Line 137 says that the step writes `Result.Err` with `write`. Replace lines 139 and 140 with one bullet: a field with an error keeps it until a response writes the field.
10. `~/code/pico/plan-iso/i2/known-bugs.md`, line 101: the entry has three gaps. Delete gap (1), "A page shows an error, a second call clears it, and the second call is cleaned up before its response: the first page waits forever." The entry then says "two gaps", and gaps (2) and (3) become (1) and (2).

## Tests and demo

The test that fails without this PR replaces "a field with the error of a GraphQL request waits for the next request" in `graphqlRequest.test.ts`. It writes `Result.Err` into the cell of `Query.name`, sends the request `sendName` with a `graphqlFetch` that never answers, and asserts that the cell still equals `failed`. Today the cell equals `pending`. The gap of `known-bugs.md` needed a call that changed the store before its response and was then cleaned up. After this PR no call does that, so the gap cannot occur.

The two tests of change 6 and `run.expected` of `graphql-error-of-one-field` show the same behavior on whole pages, with their new expectations. These tests stay as they are and cover `write` with `Result.Err`: "a page has an error if graphqlFetch rejects", "a page keeps its values if a later request fails", "only the fields without a value have the error of a request" ([graphqlPages.test.ts](../../../demos/pets/test/graphqlPages.test.ts#L332-L368)) and "a page has the error of one request until the response of the other one arrives" (line 504).

`demos/pets` shows the change in these steps: stop the server, open the home page, start the server, go to a pet and then back to the home page. The home page then shows "The request failed. Does the server run at port 4100?" until the response arrives. Today it shows "Loading…" until then. No source file of the demo changes, only the two generated files of change 7. `demos/presidents` does not change.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`. The implementer starts `target/debug/isograph` once with `--help` before the compile.

```sh
cargo test -p graphql_plugin && cargo test -p isograph_cli --lib fixtures
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
target/debug/isograph format --check --config demos/pets/isograph.config.json
```

After these commands and the ones of change 7, `git status` shows no file that the commit does not contain.

## Depends on

- PR 4 of [async-enum-prs.md](./async-enum-prs.md), "Each GraphQL field is an `Async<Result<…>>`". It is on `i2` as commit 11962750b3, and `store.ts` has `Async<Result<unknown>>` since then.
- Not on [pr-cell-functions-in-runtime.md](./pr-cell-functions-in-runtime.md). That PR changes lines 1, 3 and 38 of `store.ts`, and this one changes lines 7 to 16 and 42 to 63, so the two PRs land in either order.
- The work of cell-in-front-of-a-selection-set.md does not need this PR. Only `fetch.ts` calls `write`, `writeError` and `clearError` (lines 86, 96, 125 and 153). `readField.ts` and `readLinks.ts` call `getUnsafe` and `subscribe` of the cell and nothing else.

## Approval

The owner approves it. It is not a core library and it does not grow the plan, the iso syntax or an API for authors, because only generated code calls `StoreCell`. It changes what an app shows after a failed request, and it changes two statements of the design in [graphql-store.md](../graphql-store.md#L139-L140). A subagent that did not write the PR reviews it first.

## Decisions needed before the build

- What does a call of a `fn` do with a field that has an error, before its response arrives? [data-as-one-cell.md](./data-as-one-cell.md) does not say it, and [graphql-store.md](../graphql-store.md#L139) says the second option. This question blocks the PR.
  - The call does nothing with the field. The text of data-as-one-cell.md builds this option, with `write` and no other function, and this file is written with it.
  - The call makes the field pending again, as `clearError` does today. Then `write` takes the whole value of the cell, `Async<Result<unknown>>`, and `fetch.ts` builds `Async.Ready` too. Line 125 of `fetch.ts` writes `Async.Pending` through `visitCellsWithoutValue`. Changes 3, 6, 9 (lines 139 and 140), 10 and the `run.expected` of change 7 are not made, and change 5 only replaces `cell.writeError()` in line 79. The sentences in lines 278 and 383 of `graphql-reference.md` stay, and the label of the PR is `behavior-preserving refactor`.
- What does a cell of the GraphQL store hold before its first write? This is an item of "Not decided" in data-as-one-cell.md.
  - The store knows `Async.Pending`. The code builds this option today, and the PR can be built with it.
  - `cell` takes the first value as an argument. Then `GraphQLStore.cell` has a fifth parameter, which [cellOf.ts](../../../crates/graphql_plugin/src/cellOf.ts#L15), [fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L63-L71) and each call in the tests of the pets demo pass, `write` takes the whole value of the cell, and `store.ts` imports neither `Async` nor `Result`.
- Is the response cache of the presidents demo a store in this sense? This is an item of "Not decided" in data-as-one-cell.md.
  - It is not. data-as-one-cell.md describes only the GraphQL store, and the PR can be built with this option.
  - It is. Then [fetchCache.ts](../../../demos/presidents/src/data-layer/fetchCache.ts#L23-L36) keeps a failed response: line 36 and the second sentence of the comment in lines 23 to 26 are deleted. "Try again" in `RevealFunFact` then gets the same error while the fetch cache is on, and the title of the PR says "stores".
