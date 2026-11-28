# pico-js design

pico-js keeps a graph of source nodes and derived nodes. The graph's edges connect each derived node to the nodes its computation read on its latest run. A write invalidates the nodes that depend on the written source, without computing anything. A read recomputes lazily, and only what it needs. A node with a callback, which is a node with a retain that has an `onChange`, and every derived node below it, is brought up to date at the end of each update, in order of height, so that its callback can run. The examples use the README's graph, without the computation counter.

```ts
const a = createSourceNode(1);
const b = createSourceNode(2);
const useA = createSourceNode(true);

const sum = createDerivedNode(
  (callingNode) => readSource(callingNode, a) + readSource(callingNode, b),
);
const doubled = createDerivedNode(
  (callingNode) => readDerived(callingNode, sum) * 2,
);
const chosen = createDerivedNode((callingNode) =>
  readSource(callingNode, useA)
    ? readSource(callingNode, a)
    : readSource(callingNode, b),
);

const doubledRetain = retainDerivedNode(doubled);
retainDerivedNode(chosen);
// sum is 3, doubled is 6, and chosen is 1
```

Each example starts from this state unless it says otherwise.

## Invalidate upward

`writeSource(a, 10)` stores 10 and walks from `a` to the nodes that depend on it, directly or transitively. It runs no computation. A node that read `a` directly is marked `DIRTY`, which means it must recompute before its value is used, because a source it read was written. A write is not compared with the old value. Every other node on the way is marked `MAYBE_DIRTY`, which means a dependency might have changed, so its cached value might be out of date. `sum` and `chosen` read `a`, so they become `DIRTY`. `doubled` reads `sum`, so it becomes `MAYBE_DIRTY`. A write to `b` instead would mark `sum` `DIRTY` and `doubled` `MAYBE_DIRTY`, and leave `chosen` alone.

The walk stops at a node that is already marked, because marking already walked from that node, and at a necessary node, which goes on the recompute heap instead (see "Necessary nodes and the recompute heap"). A node that read the source directly and is already `MAYBE_DIRTY` is upgraded to `DIRTY`, and the walk does not go further from it. Starting from the initial state, take `writeSource(a, 10)` followed by `writeSource(b, 3)` with no read in between. The second write reaches `sum`, which is already `DIRTY`, and stops there.

## Lazily recompute

A node is brought up to date only when something reads it, and then only as far as needed. The exception is a necessary node, which "Necessary nodes and the recompute heap" describes. A node whose cached value is known to be current is `CLEAN`. A read of a `CLEAN` node returns the cached value.

A read of a `DIRTY` node recomputes it. `readDerivedNode(chosen)` after `writeSource(a, 10)` runs the computation of `chosen`, which returns 10 and makes `chosen` `CLEAN`.

A read of a `MAYBE_DIRTY` node first brings its derived dependencies up to date, one at a time in the order the node read them. This check is called verification. It stops at the first derived dependency that changed, and then recomputes the node. A derived dependency changed if its recompute returned a value not `===` to its previous value. If none changed, the node becomes `CLEAN` without running. `readDerivedNode(doubled)` after `writeSource(a, 10)` brings `sum` up to date first. `sum` is `DIRTY`, so it recomputes to 12. Its value changed, so `doubled` recomputes to 24.

Now start from `a` at 10, `b` at 2, `sum` at 12, and `doubled` at 24, all `CLEAN`. `writeSource(a, 11)` and then `writeSource(b, 1)` mark `sum` `DIRTY` and `doubled` `MAYBE_DIRTY`. `readDerivedNode(doubled)` recomputes `sum`, which returns 12 again. The value did not change, so `doubled` becomes `CLEAN` without running. A value that did not change stops the propagation like this, and this is a cutoff.

## Necessary nodes and the recompute heap

A derived node with at least one retain that `retainDerivedNode` made with an `onChange` is a node with a callback. A derived node is necessary if it has a callback or a necessary node read it in its last run, and unnecessary otherwise. This is Jane Street Incremental's necessity. Each derived node counts the edges to it from necessary nodes, and a node becomes necessary or unnecessary when that count changes or when it gets its first callback or loses its last one, together with the part of the graph below it whose necessity changes with it. Every derived node below a necessary node is necessary, and every node above an unnecessary node is unnecessary. An unnecessary node is lazy, which means it recomputes only when something reads it.

A necessary node has a height, one more than the tallest derived node it read, or 0 if it read only sources. Heights only rise while a node stays necessary, and a node drops its height when it becomes unnecessary. A read by a necessary node of a node at least as tall raises the reader and the necessary nodes above it, as Incremental's `adjust_heights` does. If that walk reaches the node that was read, the read closed a cycle, and `adjustHeights` throws an `Error`. A cycle breaks a contract, and the README says what pico-js does with one.

A write puts each necessary reader of the source on the recompute heap, an array of buckets by height, and marks each unnecessary reader as "Invalidate upward" describes. The marking above an unnecessary node meets only unnecessary nodes. The flush takes a node of the least height off the heap and recomputes it, until the heap is empty. If the value changed, the node's necessary dependents go on the heap and its unnecessary dependents are marked `DIRTY`, with `MAYBE_DIRTY` above them. If the value did not change, nothing above the node is visited, however many dependents it has.

Retain `doubled` with a callback. `doubled` and `sum` become necessary, with heights 1 and 0. `writeSource(a, 10)` puts `sum` on the heap and marks `chosen` `DIRTY`. The flush recomputes `sum` to 12, which puts `doubled` on the heap, recomputes `doubled` to 24, and the callback logs 24. With `writeSource(a, 1)`, `sum` recomputes to 3 and `doubled` is not visited.

### Reads during the flush

A computation in the flush can read a node that the flush has not reached. A read by a necessary node of a necessary node lower than the flush's height returns its value, which is final. A read of a necessary node that is on the heap, or that has a node on the heap between the flush's height and its own, first runs a limited walk: a post-order walk over the nodes below it that are on the heap or at least as tall as the flush's height, which recomputes each node on the heap when it reaches it. A read by a necessary node of an unnecessary node first makes that node and the unnecessary nodes below it necessary, which puts each that is not `CLEAN` on the heap, and then reads it as a necessary node. A lazy `CLEAN` node above a necessary node on the heap can be out of date, so a pull of it as a lazy node before it becomes necessary would read a stale value.

### When callbacks run

Callbacks run after the heap is empty, for every node with a callback whose recompute changed its value, in the order of those recomputes. A node recomputes at most once per flush, so each callback runs once per update that changed its node's value, and reads the values of the whole update.

Computations and callbacks must not throw, so the flush has no path for a throw and does not restore its state after one. After a throw reaches pico-js, its state is unspecified.

Callbacks never run at the moment a node's value changes. Retain `doubled` with a callback, as in "Necessary nodes and the recompute heap", and retain `sum` with the callback `() => console.log(readDerivedNode(doubled))`. `writeSource(a, 10)` puts `sum` on the recompute heap. The flush recomputes `sum` to 12, which puts `doubled` on the heap, and recomputes `doubled` to 24 before it calls any callback, so the callback of `sum` logs 24. Running callbacks after the heap is empty means each callback reads the values of the whole update, and the flush has recorded every node with a callback whose value changed before any callback runs.

## Dynamic dependencies

A node depends on what its computation read on its latest run, so its dependencies can change from one run to the next. After `writeSource(useA, false)`, the next read of `chosen` recomputes it, and it reads `useA` and then `b`, where it read `a` before. A write to `a` no longer reaches `chosen`, and a write to `b` does.

## Batches

Marking is cheap and the flush is not, so a batch separates them. A write inside a batch marks at once and puts necessary readers on the recompute heap, and the flush waits for the end of the outermost batch. Starting from the initial state, with a callback on `doubled`, a batch that writes 10 to `a` and 20 to `b` puts `sum` on the heap once, and the flush recomputes it once, to 30. Batches nest, and the flush runs in the `endWriteBatch` call that closes the outermost batch. Inside a batch, the caller writes, releases, and opens nested batches, and does not read or retain a derived node, so no computation runs until the flush. A read inside a batch breaks that contract, and its result is unspecified: a read of a lazy `CLEAN` node above a necessary node on the heap returns the lazy node's cached value, and a read of a necessary node can run the limited walk, which recomputes nodes before the flush. A release inside a batch that makes a node on the heap unnecessary takes it off the heap, and it stays `DIRTY` for a later read.

## Other documents

[Disposing nodes](./disposing-nodes.md) describes when pico-js disposes a cached node, [performance](./performance.md) describes the data structures and techniques that make the algorithm fast, and [correctness](./correctness.md) proves that no computation, top-level read, or change callback receives a stale value.
