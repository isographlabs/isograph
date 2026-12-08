---
slug: /
---

# Introduction to Pico

Pico is a TypeScript signals library for computing values from changing inputs. A source holds a value you can write. A derived node computes a value from the sources or other derived nodes it reads. Pico records those dependencies so a later read can reuse the cached result when the inputs are unchanged.

[Puchi](../puchi/README.md) makes Pico easier to use at some cost to performance. For example, you can read a source with `price()` because Puchi tracks the current computation for you.

In the <a href="https://isograph.dev/pico/demos/play/" target="_self">Pico Explorer</a>, you can edit a source and watch what happens to the nodes that depend on it. The <a href="https://isograph.dev/pico/demos/" target="_self">performance demos</a> let you run the same workloads with Pico and other signals libraries.

## Priorities

pico-js prioritizes speed over convenience. The caller decides when a source value has changed and writes the new value. A computation can return its previous result when the new result is equivalent, letting pico-js skip dependent work with a `===` check. Before using Pico, read the [contracts your code must satisfy](./docs/contracts.md).

## Getting started

Install Pico with `npm install @isograph/pico@main`. The examples use named exports from `@isograph/pico`.

`@isograph/pico/development` serves the same API with the field names of the source, for debugging. `@isograph/pico` shortens those names to keep bundles small.

The two builds are separate copies of Pico: each has its own batch and scheduler, and a node created by one has field names the other does not read. An app uses one build throughout. To debug with `@isograph/pico/development`, alias `@isograph/pico` to it in your bundler, so that libraries that import Pico get the same build.

### Read a cached value

```ts
const number = createSourceNode(2);
const doubled = createDerivedNode(function computeDouble(caller) {
  return 2 * readSource(caller, number);
});
```

When a computation first calls `readDerived(caller, doubled)`, `computeDouble` runs and returns `4`. A second read returns the cached `4` without running `computeDouble` again.

```ts
writeSource(number, 3);
```

The write marks `doubled` dirty. The next read runs `computeDouble` and returns `6`. Further reads reuse `6` while the input stays unchanged and the value remains cached.

### React to a change

Creating `doubled` does not call `logLabel`. Retaining it registers `logLabel` for future changes.

```ts
function logLabel(value: number) {
  console.log(value);
}

const subscription = retainDerivedNode(doubled, logLabel); // Nothing is logged.
writeSource(number, 4); // logLabel prints 8.
releaseRetain(subscription);
```

## API

The [Pico API reference](./docs/api.md) lists each function, its return value, and where you can call it. [Disposing nodes](./docs/disposing-nodes.md) explains when Pico drops cached results and how to customize cleanup. See [Advanced usage](./docs/advanced-usage.md) for examples of reusing results, switching dependencies, and grouping writes.

## Guarantees

Under the correctness contracts, every tracked computation, top-level read, and change callback receives current values. A cached node reruns when it needs a fresh result and one of its direct sources received a write or one of its derived inputs changed value. Writing the same value to a source still counts as a write. A change callback runs at most once per update or batch, after all affected nodes with callbacks are up to date.

The [design](./docs/design.md) explains invalidation and recomputation. The [performance notes](./docs/performance.md) describe the cost of those operations, and the [correctness proof](./docs/correctness.md) establishes when reads return current values.
