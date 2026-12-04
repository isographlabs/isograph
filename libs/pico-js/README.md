---
slug: /
---

# Introduction to Pico

Pico is a TypeScript signals library for computing values from changing inputs. A source holds a value you can write. A derived node computes a value from the sources or other derived nodes it reads. Pico records those dependencies so a later read can reuse the cached result when the inputs are unchanged.

[Puchi](../puchi/README.md) wraps Pico with callable signals, callback-style batches, and error handling.

In the <a href="https://isograph.dev/demos/pico/" target="_self">Pico Explorer</a>, you can edit a source and watch what happens to the nodes that depend on it. The <a href="https://isograph.dev/demos/" target="_self">performance demos</a> let you run the same workloads with Pico and other signals libraries.

## Priorities

pico-js prioritizes speed over convenience. The caller decides when a source value has changed and writes the new value. A computation can return its previous result when the new result is equivalent, letting pico-js skip dependent work with a `===` check. Before using Pico, read the [contracts your code must satisfy](./docs/contracts.md).

## Getting started

Install the build from Isograph’s main branch. The functions in both examples are named exports of `@isograph/pico`.

```sh
npm install @isograph/pico@main
```

### Double a number

```ts
const number = createSourceNode(2);
const doubled = createDerivedNode(function computeDouble(caller) {
  return 2 * readSource(caller, number);
});
```

Creating `doubled` calls neither `computeDouble` nor `logLabel`, the callback below.

### Log the next change

```ts
function logLabel(value: number) {
  console.log(value);
}

const subscription = retainDerivedNode(doubled, logLabel);
// computeDouble runs and returns 4. Pico caches 4 without calling logLabel.

writeSource(number, 3); // computeDouble returns 6. logLabel prints 6.
releaseRetain(subscription);
```

## API

The [Pico API reference](./docs/api.md) lists each function, its return value, and where you can call it. [Disposing nodes](./docs/disposing-nodes.md) explains when Pico drops cached results and how to customize cleanup. See [Advanced usage](./docs/advanced-usage.md) for examples of reusing results, switching dependencies, and grouping writes.

## Guarantees

Under the correctness contracts, every tracked computation, top-level read, and change callback receives current values. A cached node reruns when it needs a fresh result and one of its direct sources received a write or one of its derived inputs changed value. Writing the same value to a source still counts as a write. A change callback runs at most once per update or batch, after all affected nodes with callbacks are up to date.

The [design](./docs/design.md) explains invalidation and recomputation. The [performance notes](./docs/performance.md) describe the cost of those operations, and the [correctness proof](./docs/correctness.md) establishes when reads return current values.
