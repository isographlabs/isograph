---
slug: /
---

# Introduction to Pico

Pico is a TypeScript signals library for computing values from changing inputs. A source holds a value you can write. A derived node computes a value from the sources or other derived nodes it reads. Pico records those dependencies so a later read can reuse the cached result when the inputs are unchanged.

[Puchi](../puchi/README.md) wraps Pico with callable signals, callback-style batches, and error handling.

In the <a href="https://isograph.dev/demos/pico/" target="_self">Pico Explorer</a>, you can edit a source and watch what happens to the nodes that depend on it. The <a href="https://isograph.dev/demos/" target="_self">performance demos</a> let you run the same workloads with Pico and other signals libraries.

## Priorities

pico-js prioritizes speed over convenience. The caller decides when a source value has changed and writes the new value. A computation can return its previous result when the new result is equivalent, letting pico-js skip dependent work with a `===` check. The [contracts](#contracts) describe what callers must provide.

## Getting started

Install the build from Isograph’s main branch. The functions in both examples are named exports of `@isograph/pico`.

```sh
npm install @isograph/pico@main
```

### Read a cached computation

`doubled` returns twice the value of `number`. A second computation reads `doubled` and appends a unit. Changing the unit reruns only the computation that reads it.

```ts
const number = createSourceNode(2);
const unit = createSourceNode('cm');
const doubled = createDerivedNode(function computeDouble(caller) {
  return 2 * readSource(caller, number);
});
const label = createDerivedNode(function computeLabel(caller) {
  return `${readDerived(caller, doubled)} ${readSource(caller, unit)}`;
});

const subscription = retainDerivedNode(label, function logLabel(value) {
  console.log(value);
});
// computeLabel reads doubled, so computeDouble runs and returns 4.
// computeLabel returns "4 cm". Pico stores the initial label without calling logLabel.
writeSource(unit, 'mm'); // computeLabel reuses the cached 4. logLabel prints "4 mm".
writeSource(number, 3); // computeDouble and computeLabel both rerun. logLabel prints "6 mm".
releaseRetain(subscription);
```

### React to a change

Retaining `total` immediately calls `computeTotal`, which returns `20`. Pico caches that value. The first call to `logTotal` comes when the batch changes the total to `36`.

```ts
const price = createSourceNode(10);
const quantity = createSourceNode(2);
const total = createDerivedNode(function computeTotal(caller) {
  return readSource(caller, price) * readSource(caller, quantity);
});

const subscription = retainDerivedNode(total, function logTotal(value) {
  console.log(value);
}); // computeTotal returns 20. Nothing is logged.

startWriteBatch();
try {
  writeSource(price, 12);
  writeSource(quantity, 3);
} finally {
  endWriteBatch(); // computeTotal returns 36, then logTotal prints 36 before this call returns.
}

releaseRetain(subscription);
writeSource(quantity, 4); // The released subscription receives no further updates.
```

## API

The [Pico API reference](./docs/api.md) lists each function, its return value, and where you can call it. [Disposing nodes](./docs/disposing-nodes.md) explains when Pico drops cached results and how to customize cleanup. See [Advanced usage](./docs/advanced-usage.md) for examples of reusing results, switching dependencies, and grouping writes.

## Contracts

Open one synchronous write batch at a time. Inside it, write sources and release retains. Read nodes and create retains after `endWriteBatch()` returns. The [contracts](./docs/contracts.md) cover computations, callbacks, equality, and cleanup.

## Guarantees

Under the correctness contracts, every tracked computation, top-level read, and change callback receives current values. A cached node reruns when it needs a fresh result and one of its direct sources received a write or one of its derived inputs changed value. Writing the same value to a source still counts as a write. A change callback runs at most once per update or batch, after all affected nodes with callbacks are up to date.

The [design](./docs/design.md) explains invalidation and recomputation. The [performance notes](./docs/performance.md) describe the cost of those operations, and the [correctness proof](./docs/correctness.md) establishes when reads return current values.
