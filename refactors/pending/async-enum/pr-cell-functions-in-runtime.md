# `createCell`, `mapCell` and `flatMapCell` are in `@isograph/runtime`

behavior-preserving addition

This PR splits into three that each land alone: the runtime and the GraphQL plugin (changes 1 to 6), then the presidents demo (change 7) and the guide pages (change 8), which need no PR.

## What

`@isograph/runtime` exports three functions for cells. Today it exports only the types `Cell` and `ReadonlyCell`. The GraphQL plugin and the presidents demo each have a private function that creates a cell, and the plugin has a private `mapCell`. After this PR, both use the functions of the runtime, and their own copies are deleted.

```ts
// libs/isograph-runtime/src/cell.ts
export function createCell<T>(initial: T): Cell<T>;

export function mapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => U,
): ReadonlyCell<U>;

export function flatMapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => ReadonlyCell<U>,
): ReadonlyCell<U>;
```

- `createCell(initial)` returns a cell that holds `initial`. `set` stores the next value and then calls each listener that was subscribed when `set` began and is still subscribed at its turn.
- `mapCell(cell, f)` returns a cell that holds `f` of the value of `cell`. It subscribes to `cell` only while a caller is subscribed to it. `f` runs once for each value of `cell`, so `getUnsafe` returns the same result until `cell` changes, which React requires.
- `flatMapCell(cell, f)` returns a cell that holds the value of the cell `f(cell.getUnsafe())`. Its listeners are called when that inner cell changes and when `cell` changes. Like `mapCell`, it subscribes only while a caller is subscribed, and `f` runs once for each value of `cell`. After `cell` has changed, a change of the previous inner cell calls no listener.

`createStoreCell` of the GraphQL store calls `createCell` for each field of each object, and `constructLatest` of the plugin calls it for the value that it constructed. `readField` and `readLinks` of the plugin call `mapCell`, so each reader of a GraphQL field gets a cell of what it selected. The presidents demo calls `createCell` for `President.zoom`, the log, the route and the result of each request. Only the test of `flatMapCell` calls it in this PR.

The example has the favorite pet of [data-as-one-cell.md](./data-as-one-cell.md), which is Makayla first and Mimi later:

```ts
import { createCell, flatMapCell, mapCell } from '@isograph/runtime';

const makayla = { age: createCell(3) };
const mimi = { age: createCell(5) };

const favoritePet = createCell(makayla);
const age = flatMapCell(favoritePet, (pet) => pet.age);
const label = mapCell(age, (age) => `${age} years old`);

const [first] = label.subscribe(console.log);
// first: '3 years old'
favoritePet.set(mimi); // logs '5 years old'
mimi.age.set(6); // logs '6 years old'
makayla.age.set(4); // logs nothing
```

## Why

The runtime has the types of a cell and no function that creates or derives one. The same function therefore exists in the GraphQL plugin, in the presidents demo and in the guide page that tells an author to write it, and the compiler copies the two files of the plugin into every project that uses GraphQL. One implementation in the runtime replaces these copies. The work of cell-in-front-of-a-selection-set.md comes after this PR.

## Changes

1. [cell.ts](../../../libs/isograph-runtime/src/cell.ts#L14-L19): below `createConstantCell`, add `createCell` with the body of `createWritableCell` ([createWritableCell.ts](../../../crates/graphql_plugin/src/createWritableCell.ts#L3-L21)), and `mapCell` with its comment and body as they are ([mapCell.ts](../../../crates/graphql_plugin/src/mapCell.ts#L3-L24)). Add `flatMapCell` with the signature above. It keeps the inner cell of the last value of `cell`, as `mapCell` keeps `last` ([mapCell.ts](../../../crates/graphql_plugin/src/mapCell.ts#L10-L16)). The body of `createCell` is the one of the plugin and not the one of the demo ([createCell.ts](../../../demos/presidents/src/data-layer/createCell.ts#L9-L12)), because a test of the pets demo asserts that a listener which subscribes during a `set` is not called for it ([graphqlStore.test.ts](../../../demos/pets/test/graphqlStore.test.ts#L129-L140)).
2. [index.ts](../../../libs/isograph-runtime/src/index.ts#L42): replace line 42 with `export { type Cell, createCell, flatMapCell, mapCell, type ReadonlyCell } from './cell';`.
3. `libs/isograph-runtime/test/cell.test.ts`: a new file with the three tests of the section below. No other file of the repository has this name.
4. `crates/graphql_plugin/src`: delete `createWritableCell.ts` and `mapCell.ts`. Import `createCell` from `@isograph/runtime` and call it in [store.ts](../../../crates/graphql_plugin/src/store.ts#L1-L3) (lines 1, 3 and 38) and in [constructLatest.ts](../../../crates/graphql_plugin/src/constructLatest.ts#L2-L3) (lines 2, 3 and 20). Import `mapCell` from `@isograph/runtime` in [readField.ts](../../../crates/graphql_plugin/src/readField.ts#L2-L7) (lines 2 and 7) and in [readLinks.ts](../../../crates/graphql_plugin/src/readLinks.ts#L6-L11) (lines 6 and 11). In each file, the import of the type `ReadonlyCell` and the import of the function become one import. `constructLatest.ts` stays in the plugin.
5. [lib.rs](../../../crates/graphql_plugin/src/lib.rs#L38-L50): remove the entries `createWritableCell` (line 42) and `mapCell` (line 44) from `STORE_FILES`, and change its length from 11 to 9.
6. Generated files. `cargo build --bin isograph`, then `pnpm --filter pets-demo iso compile`: in `demos/pets/src/__isograph/plugins/graphql`, the compile deletes `createWritableCell.ts` and `mapCell.ts` and writes `constructLatest.ts`, `readField.ts`, `readLinks.ts` and `store.ts` again. Then `scripts/regenerate-lsp-fixtures.sh`: it removes the two lines from the `generated-files.expected` of the 50 cases `crates/isograph_cli/tests/fixtures/compile/graphql-*` that have them.
7. The presidents demo: delete [createCell.ts](../../../demos/presidents/src/data-layer/createCell.ts). Import `createCell` from `@isograph/runtime` in [App.tsx](../../../demos/presidents/src/application/App.tsx#L10), [fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L19), [latestRecord.ts](../../../demos/presidents/src/data-layer/latestRecord.ts#L8) and [log.ts](../../../demos/presidents/src/log.ts#L2). The first three import from `@isograph/runtime` already, so `createCell` joins that import.
8. The guide pages that say that the runtime has no such function, or that import one from a file of the author:
   - [local-updates.md](../../../docs-website/docs/local-updates.md#L5-L31): replace the sentence in line 7 and the code block of `src/data/createCell.ts` with the statement that `createCell` from `@isograph/runtime` creates a cell in memory. Keep the three bullets about `getUnsafe`, `set` and `subscribe`. In line 38, import `createCell` from `@isograph/runtime`.
   - [external-data-sources.md](../../../docs-website/docs/external-data-sources.md#L168-L170) (lines 168 to 170 and the last sentence of line 199), [pagination.md](../../../docs-website/docs/pagination.md#L68-L74) (lines 68 to 74 and line 137) and [refetching.md](../../../docs-website/docs/refetching.md#L7) (line 7 and the last part of line 25): import `createCell` from `@isograph/runtime`, and delete the statement that "Local updates" contains `createCell`.
   - [runtime.md](../../../docs-website/docs/how-isograph-works/runtime.md#L41): add `createCell`, `mapCell` and `flatMapCell` to the list of what `@isograph/runtime` has.
9. `~/code/pico/plan-iso/i2/known-bugs.md`, line 90: the bug stays, because both bodies have it. Change its subject to `createCell` of `@isograph/runtime` and its path to `libs/isograph-runtime/src/cell.ts`.

## Tests and demo

The existing tests cover `createCell` and `mapCell` through the GraphQL plugin, because the tests of the pets demo load the files of the plugin from `crates/graphql_plugin/src`. [graphqlStore.test.ts](../../../demos/pets/test/graphqlStore.test.ts#L15-L32) shows that each `set` reaches a subscriber, lines 54 to 64 show that `getUnsafe` of a mapped cell returns the same object twice, and lines 129 to 140 show the listener that subscribes during a `set`. `graphqlPages.test.ts` and `graphqlFixtures.test.ts` run whole pages on these cells, and each `run.expected` stays as it is.

Each new function gets one test in `cell.test.ts`, with one assertion:

- `createCell`: after `cell.set(2)` on `createCell(1)`, the listener has been called once, with `2`.
- `mapCell`: after `set(2)` on the source of `mapCell(source, (value) => value * 2)`, the listener has been called once, with `4`.
- `flatMapCell`: with the cells of the example above, after `favoritePet.set(mimi)`, `makayla.age.set(4)` and `mimi.age.set(6)`, the listener of `age` has been called with `5` and then with `6`.

Both demos show what they show today. `demos/pets` runs on `createCell` and `mapCell` of the runtime through the plugin, and only its generated files change. `demos/presidents` runs on `createCell` of the runtime, and the files of change 7 change. The two bodies of `createCell` differ only for a listener that subscribes during a `set`. In the presidents demo, `useCell` subscribes in an effect, and [latestRecord.ts](../../../demos/presidents/src/data-layer/latestRecord.ts#L40) (lines 40 and 60) subscribes while a field is constructed, to a cell that is not being set.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`. The implementer starts each new binary once with `--help` before the compile.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test -p graphql_plugin && cargo test -p isograph_cli --lib fixtures
pnpm compile-libs && pnpm --filter @isograph/runtime test && pnpm --filter @isograph/react test
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm run lint --deny-warnings && pnpm run format-prettier && ./scripts/check-file-names.sh
target/debug/isograph format --check --config demos/pets/isograph.config.json
cargo build -p isograph_test_plugin_cli && pnpm --filter presidents-demo iso compile
target/debug/isograph-test-plugin format --check --config demos/presidents/isograph.config.json
```

After these commands and the two of change 6, `git status` shows no file that the commit does not contain.

## Depends on

No PR has to be on `i2` first. At commit 884bd6e231, `cell.ts` has `createConstantCell` and no other function, and `index.ts` exports only the two types from it. [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md) changes other lines of `store.ts`, so the two PRs land in either order.

## Approval

The owner approves it. `@isograph/runtime` is not one of the core libraries of "Landing", but the PR adds three exported functions that an author calls, and the APIs for authors do not grow without the owner's approval. A subagent that did not write the PR reviews it first.

## Decisions needed before the build

No item of "Not decided" in [data-as-one-cell.md](./data-as-one-cell.md) blocks this PR. One question is not in that list: does `flatMapCell` land here, where only its test calls it? AGENTS.md says that a new function needs a production reader. The design doc builds the first option, and the PR can be built with it.

- `flatMapCell` lands here. The list of changes is as above.
- `flatMapCell` lands with its first caller. Change 1 then adds two functions, change 2 exports two, the third test is not written, and `runtime.md` lists two.
