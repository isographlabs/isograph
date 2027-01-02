# `createCell` and `mapCell` are in `@isograph/runtime`

`@isograph/runtime` exports two functions for cells, next to the types `Cell` and `ReadonlyCell`. The GraphQL plugin and the presidents demo use them.

## The functions

```ts
// libs/isograph-runtime/src/cell.ts
export function createCell<T>(initial: T): Cell<T>;

export function mapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => U,
): ReadonlyCell<U>;
```

- `createCell(initial)` returns a cell that holds `initial`. `set` stores the next value and then calls each listener that was subscribed when `set` began and is still subscribed at its turn.
- `mapCell(cell, f)` returns a cell that holds `f` of the value of `cell`. It subscribes to `cell` only while a caller is subscribed to it. It keeps the last result of `f` and calls `f` again only for another value of `cell`. `getUnsafe` therefore returns the same result until `cell` changes, which React requires.

## The example

```ts
import { createCell, mapCell } from '@isograph/runtime';

const age = createCell(3);
const label = mapCell(age, (age) => `${age} years old`);

const [first] = label.subscribe(console.log);
// first: '3 years old'
age.set(4); // logs '4 years old'
```

## What follows

- `createStoreCell` of the GraphQL store calls `createCell` for each field of each object ([store.ts](../../../crates/graphql_plugin/src/store.ts#L35-L37)), and `constructLatest` of the plugin calls it for the value that it constructed ([constructLatest.ts](https://github.com/isographlabs/isograph/blob/465f2a64a6c026b87f1c487e667d6e60bd6b10c1/crates/graphql_plugin/src/constructLatest.ts#L18-L19)).
- `readField` and `readLinks` of the plugin call `mapCell`, so each reader of a GraphQL field gets a cell of what it selected ([readField.ts](../../../crates/graphql_plugin/src/readField.ts#L19-L22), [readLinks.ts](https://github.com/isographlabs/isograph/blob/465f2a64a6c026b87f1c487e667d6e60bd6b10c1/crates/graphql_plugin/src/readLinks.ts#L33-L40)).
- The presidents demo calls `createCell` for `President.zoom`, the log, the route, the cache of the next page, the result of each request and what it constructs from that result.
- The guide pages "Local updates", "Fetching data", "Pagination" and "Refetching" import `createCell` from `@isograph/runtime`.

## The tests

`libs/isograph-runtime/test/cell.test.ts` has one test for each function. Each test subscribes a listener, calls `set` once, and asserts that the listener was called once with the new value, which `mapCell` has mapped.

[graphqlStore.test.ts](../../../demos/pets/test/graphqlStore.test.ts#L54-L64) shows that `getUnsafe` of a mapped cell returns the same object twice, and that a listener which subscribes during a `set` is not called for it ([graphqlStore.test.ts](../../../demos/pets/test/graphqlStore.test.ts#L129-L140)).
