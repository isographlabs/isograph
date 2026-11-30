---
slug: /
---

# pico-js

The TypeScript package `@isograph/pico-js` caches values computed from changing inputs. Each computation records the nodes it reads. When a source changes, pico-js uses those dependencies to decide which results it needs to recompute.

## Priorities

pico-js prioritizes speed over convenience. The caller decides when a source value has changed and writes the new value. A computation can return its previous result when the new result is equivalent, letting pico-js skip dependent work with a `===` check. The [contracts](#contracts) describe what callers must provide. [Puchi](../puchi/README.md) wraps Pico with callable signals, callback-style batches, and error handling.

## Example

`doubled` returns twice the value of `number`. A retain keeps the computed value cached between reads.

```ts
const number = createSourceNode(2);
const doubled = createDerivedNode(
  (callingNode) => 2 * readSource(callingNode, number),
);

const retain = retainDerivedNode(doubled); // Computes 4 for the first time.
readDerivedOutsideComputation(doubled); // 4. The computation did not run again.
readDerivedOutsideComputation(doubled); // 4. The computation did not run again.

writeSource(number, 3); // Marks doubled for recomputation.
readDerivedOutsideComputation(doubled); // 6. The computation ran again.
readDerivedOutsideComputation(doubled); // 6. The computation did not run again.
releaseRetain(retain);
```

`number.value` returns the most recently written value, including writes in an open batch. Inside the computation, `readSource(callingNode, number)` also records the dependency on `number`.

A retain can also register a callback. With the source still at 3, creating this retain brings `doubled` up to date. The callback first runs when the result changes.

```ts
const subscription = retainDerivedNode(doubled, (value) => console.log(value));
writeSource(number, 4); // Recomputes doubled and logs 8 before the write returns.
readDerivedOutsideComputation(doubled); // 8. The computation did not run again.
releaseRetain(subscription);
```

## API

- `createSourceNode(value)` creates a source node.
- `writeSource(source, value)` updates a source.
- `createDerivedNode(computation)` creates a derived node. `computation(callingNode, previous)` returns its value. `previous` has the type `TValue | undefined`. It is `undefined` the first time the node computes, and again the first time it computes after pico-js has disposed it.
- `readSource(callingNode, source)` and `readDerived(callingNode, node)` read a node from inside a computation.
- `readDerivedOutsideComputation(node)` reads a derived node from outside a computation.
- `retainDerivedNode(node, onChange?)` computes the node if it is not up to date, keeps it cached between reads, and returns a retain. `releaseRetain(retain)` releases the retain.
- `startWriteBatch()` and `endWriteBatch()` group updates.
- [Disposing nodes](./docs/disposing-nodes.md) describes when pico-js releases unused cached values and how to customize cleanup.
- `SourceNode<T>.value` gives the current value without recording a dependency. `DerivedNode` and `Retain` are opaque handles. You pass them to the functions above. `CallingNode` is the type of the `callingNode` a computation receives.

## Advanced usage

### Returning the previous value

A computation receives its previous result as its second argument. Returning that same value lets dependents reuse their cached results unless another dependency changed. This matters for operations such as `filter`, which allocate a new array even if all the elements stay the same.

```ts
const numbers = createSourceNode([1, 2, 3, 4]);

const evens = createDerivedNode((callingNode, previous) => {
  const next = readSource(callingNode, numbers).filter((n) => n % 2 === 0);
  return deepEqual(previous, next) ? previous : next;
});
```

`filter` returns a new array every time, so without the check every update to `numbers` would give `evens` a new value. With it, updating `numbers` to `[1, 2, 5, 4]` leaves `evens` as the same `[2, 4]` array, and a node that reads only `evens` does not recompute.

### Changing dependencies

A computation records only the nodes it reads on its most recent run. In this example, `selected` initially depends on `useLeft` and `left`. After the switch, writes to `left` no longer invalidate it.

```ts
const useLeft = createSourceNode(true);
const left = createSourceNode(10);
const right = createSourceNode(20);
const selected = createDerivedNode((callingNode) =>
  readSource(callingNode, useLeft)
    ? readSource(callingNode, left)
    : readSource(callingNode, right),
);
const selection = retainDerivedNode(selected);
writeSource(useLeft, false);
readDerivedOutsideComputation(selected); // 20. The computation ran and now depends on useLeft and right.
writeSource(left, 11);
readDerivedOutsideComputation(selected); // 20. The computation did not run again.
releaseRetain(selection);
```

### Nodes with parameters

A computation receives only `callingNode` and `previous`. For a value that depends on a parameter, create one derived node per parameter value, and look each node up however suits your app. For example, with a map:

```ts
const multipleNodes = new Map<number, DerivedNode<number>>();

function multipleOfNumber(factor: number): DerivedNode<number> {
  let node = multipleNodes.get(factor);
  if (node === undefined) {
    node = createDerivedNode(
      (callingNode) => readSource(callingNode, number) * factor,
    );
    multipleNodes.set(factor, node);
  }
  return node;
}
```

### Retaining nodes

A retain keeps a derived result cached while a caller needs it. A component typically retains on mount and releases on unmount. [Node lifetimes and SSR](./docs/lifetimes.md) covers request-scoped state and cleanup.

### Reacting to changes

The flush runs in two phases. First, pico-js refreshes the affected nodes that have callbacks. Then it calls `onChange` once for each retain whose node changed value. Each callback can read the final value of any derived node. Outside a batch, the flush finishes before `writeSource` returns. Inside a batch, the outermost `endWriteBatch` runs the flush. Releasing a node’s last callback retain makes the node lazy again.

### Grouping updates

pico-js brings nodes with callbacks up to date once, for all the updates between `startWriteBatch()` and the matching `endWriteBatch()`, and runs their callbacks once. Batches can nest. Only the `endWriteBatch` that closes the outermost batch does this:

```ts
startWriteBatch();
writeSource(number, 5);
startWriteBatch();
writeSource(number, 6);
endWriteBatch(); // no flush: the outer batch is still open
endWriteBatch(); // flushes both writes
```

Inside a batch, write sources, release retains, and open nested batches. Do not read derived nodes, retain them, or run cleanup there (see "Contracts").

## Contracts

pico-js does not check these contracts at run time.

### Contracts for correctness

These rules define the supported API. The failure descriptions below refer to the current implementation. A future release may behave differently. Where no outcome is specified, callers cannot rely on the result.

- Computations must be synchronous and pure, and read other nodes only through `readSource` and `readDerived`, called with the `callingNode` the computation received. pico-js reruns a computation only when something it read that way has changed, or after it has disposed the node, so a computation that reads anything else keeps returning its cached value after that other state changes. A read with a `callingNode` that a computation kept after it returned, or that belongs to another node, records the dependency on that `callingNode`'s node. The computation that made the read keeps its cached value when the read node changes, and the other node recomputes the next time it is read. If that other node's computation is running, the behavior is unspecified. An asynchronous computation's value is the promise it returns. Its reads after an `await` are reads with a `callingNode` kept after the computation returned, so they record dependencies of its own node, and a change to what they read makes the node recompute the next time it is read.
- A computation must not call anything else in pico-js. `readDerivedOutsideComputation` inside a computation returns the node's value without recording a dependency, as a read of state outside pico-js does. If it took the cleanup queue from empty to non-empty, it calls `schedule` while the computation runs, except during a flush, where the call into pico-js that ran the flush calls `schedule` before it returns. If a `schedule` called while the computation runs disposes nodes, the behavior is unspecified. The behavior of a write, a batch, a retain, a release, or a disposal inside a computation is unspecified.
- Computations and change callbacks must not throw. If your code can throw, wrap it in `try`/`catch` inside the computation or callback, so nothing throws into pico-js. After a throw reaches pico-js, its state is unspecified. [Puchi](../puchi/README.md#errors) provides constructors that catch exceptions inside the computation and return them as values.
- The graph must not have cycles. A computation that reads its own node, or a node that depends on its node, recurses until the call stack overflows and throws a `RangeError`. After that, pico-js's state is unspecified.
- A change callback may call `readDerivedOutsideComputation` and must not do anything else with pico-js. A write inside a callback to a source that no node with a callback depends on, directly or through other nodes, does what that write does outside a callback: it marks the nodes that depend on the source and runs no computation, and the flush goes on calling callbacks. A write to a source that a node with a callback depends on starts a nested flush, which brings the nodes with callbacks that the write reached up to date and then throws a `TypeError` before it calls any callback, whether or not a value changed. After that throw, pico-js's state is unspecified. A batch inside a callback does the same at its `endWriteBatch`, for the sources written in it. The behavior of a retain or a release inside a callback is unspecified. Compute a value that can be computed from the graph in a derived node, not in a source that a callback writes. To reset a value when another changes, keep the raw value in the source and compute the effective value in a derived node:

  ```ts
  const query = createSourceNode('a');
  const requested = createSourceNode({ page: 3, query: 'a' });
  const page = createDerivedNode((callingNode) => {
    const { page, query: requestedFor } = readSource(callingNode, requested);
    return requestedFor === readSource(callingNode, query) ? page : 1;
  });
  ```

  Starting work outside the graph from a callback, for example a fetch, is fine, and the `writeSource` from its response runs outside the flush. A write that must follow a change can be deferred with `queueMicrotask(() => writeSource(...))`, which runs after the flush returns.

- Release each retain exactly once. The behavior of a second release of the same retain is unspecified. A retain that is never released keeps its node and everything the node depends on cached for good.
- Do not read derived nodes inside a write batch, and do not call `retainDerivedNode` there, because retaining computes the node, which is a read. Inside a batch, write sources, release retains, and open nested batches. The `endWriteBatch` that closes the outermost batch brings the nodes with callbacks up to date. A read or a retain inside a batch brings the node up to date as a top-level read does, and calls `schedule` inside the batch if it took the cleanup queue from empty to non-empty. If the batch's writes changed a node with a callback that the read brings up to date, the flush calls no callback for that change. The flush also calls no callback for a node with a callback that depends on the read node and that the batch's writes reach only through nodes with callbacks. If the read changed the value of a node with a callback, each node with a callback that reads that node directly keeps its old value after the flush and is on no flush queue. Marking stops at such a node, so a later update that reaches it brings it up to date and calls its callbacks only if the flush refreshes a node with a callback that depends on it and that the update reached through another source. Otherwise the node keeps its old value, and its callbacks do not run on any later update, until something reads it. A node with a callback above it that an update reaches only through it is not brought up to date by that update either. A top-level read of the node, or a read through a lazy node outside a flush, brings it up to date without calling its callbacks, and the updates after that read call them again. If that read changes the node's value, the read leaves the nodes with callbacks that read the node directly in the same state.
- Call `endWriteBatch` exactly once for each `startWriteBatch`. If the code between them can throw, call `endWriteBatch` in a `finally`. A missing `endWriteBatch` leaves the batch open, so the flush does not run and no callback runs until the outermost batch's `endWriteBatch`. An extra `endWriteBatch` lowers the batch depth below zero. Until `startWriteBatch` calls raise it above zero again, every write flushes at once, even inside a batch, and `writeSource`, `releaseRetain`, and `endWriteBatch` call `schedule` only while the depth is exactly zero. pico-js also counts an update for `disposeOlderThanUpdates` only while the depth is exactly zero.
- A write batch must not span an `await`. Requests using the same module share its batch state. Another request’s writes can join an open batch and its callbacks can be delayed. See [server requests](./docs/lifetimes.md#server-requests).
- pico-js compares values with `===` and counts `===`-equal values as identical. A recompute whose result is `===` to the previous value keeps the previous value, the nodes that depend on the node do not recompute on its account, and no callback runs. A computation whose result depends on the sign of zero breaks this contract. A node that reads `x` and returns `1 / x` keeps `Infinity` when `x` recomputes from `0` to `-0`. `NaN` is never `===` to itself, so a node whose value is `NaN` counts as changed on every recompute: the nodes that depend on it recompute, and its callbacks run, after every update that recomputes it.
- Do not mutate values after passing them to pico-js or reading them from it. A value changed in place is still `===` to itself, so nodes that depend on it can keep results computed from its old contents.
- Keep chains of nodes that each read the next to at most 1,000 nodes. The first compute of such a chain recurses through the computations, and so does a recompute of a chain whose nodes each read a written source directly, and a read of a chain of nodes with callbacks that verifies them, so a longer chain can overflow the call stack, which throws a `RangeError`. After that, pico-js's state is unspecified. In Node 24.12 with the default stack size, with nodes that each read the node below and one source and add the two, a first compute threw at 1,358 nodes in a new process and at 1,757 nodes after the engine's code was optimized, and a recompute of a chain whose nodes all read the written source threw at 1,757 to 1,867 nodes. With nodes with callbacks that each read the node below and add 1, over a bottom node that keeps its value, a top-level read after a write, which only verifies the chain and runs no computation, threw at 2,308 nodes. A computation that uses more stack between its reads lowers these limits. A chain of lazy nodes that a write reaches only through the node at its bottom verifies and recomputes with explicit stacks, and a chain of 200,000 such nodes did not overflow.

### Contracts for performance

These practices reduce unnecessary work. They do not affect correctness.

- Only update a source when its value changed, for example by checking `deepEqual(current, next)` before calling `writeSource`. `writeSource` does not compare values, so an update with the same value marks the nodes that depend on the source, and its direct dependents recompute, usually to the same result. A second write before any computation reads the source again marks nothing.
- When a computation's result is structurally equal to its previous value, return the previous value (`previous`), so that `===` sees no change. A new but equal value counts as a change, so the nodes that depend on the node recompute, and its callbacks run, although nothing changed.

## Guarantees

Under the correctness contracts, every tracked computation, top-level read, and change callback receives current values. After its first run, a cached node recomputes only if a dependency changed or pico-js disposed the node. A change callback runs at most once per update or batch, after all affected nodes with callbacks are up to date.

The [design](./docs/design.md) explains invalidation and recomputation. The [performance notes](./docs/performance.md) describe the cost of those operations, and the [correctness proof](./docs/correctness.md) establishes when reads return current values.
