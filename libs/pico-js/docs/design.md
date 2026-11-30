---
slug: /design
---

# pico-js design

Each derived node keeps edges to the sources and derived nodes its computation read on its last run. Writing to a source marks its dependents. A later read refreshes only the nodes it needs. For a node with a change callback, pico-js also checks the value at the end of the update so it can notify the caller.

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

The walk stops at a node that is already marked, because marking already walked from that node or put it on the flush queue (see "Nodes with callbacks"), except at a node that is `MAYBE_DIRTY` with `MARKED_BEYOND` (see "Marking past a node on the flush queue"). A node that read the source directly and is already `MAYBE_DIRTY` is upgraded to `DIRTY`, and the walk does not go further from it. Starting from the initial state, take `writeSource(a, 10)` followed by `writeSource(b, 3)` with no read in between. The second write reaches `sum`, which is already `DIRTY`, and stops there.

## Lazily recompute

A read of a `CLEAN` node returns its cached value. Other reads may need to recompute the node or verify its dependencies. The flush uses the same rules when it refreshes nodes with callbacks.

A read of a `DIRTY` node recomputes it. `readDerivedOutsideComputation(chosen)` after `writeSource(a, 10)` runs the computation of `chosen`, which returns 10 and makes `chosen` `CLEAN`.

A read of a `MAYBE_DIRTY` node first brings its derived dependencies up to date, one at a time in the order the node read them. This check is called verification. It stops at the first derived dependency that changed, and then recomputes the node. A derived dependency changed if its recompute returned a value not `===` to its previous value. If none changed, the node becomes `CLEAN` without running. `readDerivedOutsideComputation(doubled)` after `writeSource(a, 10)` brings `sum` up to date first. `sum` is `DIRTY`, so it recomputes to 12. Its value changed, so `doubled` recomputes to 24.

Suppose `a` is 10 and `b` is 2. Both `sum` (12) and `doubled` (24) are `CLEAN`. Writing 11 to `a` and 1 to `b` marks `sum` as `DIRTY` and `doubled` as `MAYBE_DIRTY`. Reading `doubled` recomputes `sum`, which still returns 12. Verification then marks `doubled` as `CLEAN` without running its computation. The unchanged result cuts off propagation.

## Nodes with callbacks

A node with a callback has at least one retain with an `onChange` function. When marking first reaches such a node and takes it out of `CLEAN`, pico-js queues it for the flush. A second walk marks its dependents `MAYBE_DIRTY` so later reads will verify them, but leaves callbacks reached only through that walk off the queue. At the end of the update, the flush refreshes each queued node. If one needs the value of another queued node, the read refreshes that dependency first.

Retain `doubled` with a callback, `retainDerivedNode(doubled, (value) => console.log(value))`. `writeSource(a, 10)` marks `sum` `DIRTY`, and when marking reaches `doubled` it makes `doubled` `MAYBE_DIRTY` and puts it on the flush queue. The flush recomputes `sum` to 12 and `doubled` to 24, and the callback logs 24.

If the refresh of a node on the flush queue changed its value, pico-js marks its dependents `DIRTY`, and each node with a callback that this reaches joins the same flush queue. If its value did not change, the nodes above it stay `MAYBE_DIRTY`, the nodes with callbacks among them stay off the flush queue, and a read verifies each of them without running it. A node on the flush queue stops no marking and no verification. It saves the nodes above it only from recomputing on its account, and a lazy node in its place saves them that too. Give `sum` a callback that does nothing instead, and `doubled` no callback. `writeSource(a, 1)` stores the value `a` already has, puts `sum` on the flush queue, and marks `doubled` `MAYBE_DIRTY`. The flush recomputes `sum` to 3 and does not touch `doubled`. A read of `doubled` finds `sum` unchanged and makes `doubled` `CLEAN` without running it. With `sum` lazy, the same write marks `doubled` `MAYBE_DIRTY`, and the read recomputes `sum` to 3 and makes `doubled` `CLEAN` without running it.

### Marking past a node on the flush queue

Marking starts from a written source with a walk through lazy nodes. That walk takes each `CLEAN` node it reaches to `DIRTY`, or to `MAYBE_DIRTY` without `MARKED_BEYOND`, and goes on through the lazy nodes among them. When it takes a node with a callback out of `CLEAN`, it puts that node on the flush queue and does not go on through it. After the walk through lazy nodes, marking walks past each such node with a callback. This second walk marks each `CLEAN` node above the node with a callback `MAYBE_DIRTY` with the `MARKED_BEYOND` bit, goes on through every node it marks, lazy or with a callback, and puts none of them on the flush queue. After marking, no node above a node on the flush queue is `CLEAN`.

A node that is `MAYBE_DIRTY` with `MARKED_BEYOND` waits for the refresh of the node on the flush queue below it. If that refresh changes the value, `markFromChange` marks that node's dependents with a walk through lazy nodes: a `CLEAN` dependent becomes `DIRTY`, a dependent with `MARKED_BEYOND` becomes `DIRTY` and loses the bit, the walk goes on through lazy nodes and clears the bit on each `MAYBE_DIRTY` node with `MARKED_BEYOND` that it reaches, and each node with a callback that it marks joins the flush queue. If the refresh keeps the value, the nodes with `MARKED_BEYOND` stay `MAYBE_DIRTY` with current values, and a read verifies them without running them. A later write whose walk through lazy nodes reaches a `MAYBE_DIRTY` node with `MARKED_BEYOND` clears the bit and goes on through it, because that write can change the node through a path that no node on the flush queue is on.

A refresh in the flush can read a node with a callback that is still on the flush queue, directly or through the nodes it depends on. The pull of a node with a callback that is `DIRTY` or `MAYBE_DIRTY`, while the flush refreshes its flush queue, refreshes that node at once, appends the nodes with callbacks that its change marks to the running flush's queue, and adds the node to the list of changed nodes if its value changed. So every computation in the flush reads current values, whatever the order of the flush queue. Outside the flush's refreshes, a node with a callback that is not `CLEAN` is on no flush queue that a read can reach. Marking left it `MAYBE_DIRTY` with `MARKED_BEYOND` above a node on the flush queue that kept its value, and a pull brings it up to date as a lazy node.

### Skipping repeated walks past a node

A node on the flush queue that keeps its value still costs the walk past it. A projection that keeps its value on most writes and has N dependents with callbacks would have all N dependents visited on every such write, although after the first walk none of them is `CLEAN`. Each derived node therefore keeps a `beyondStop` boundary pointer into its list of dependents, which prepends new and moved edges at `firstDependent`. Every edge from `beyondStop` to the end of the list has a dependent that is not `CLEAN`. Every derived dependency of a `CLEAN` node is `CLEAN`, so no node above those dependents is `CLEAN` either. When the walk that sets `MARKED_BEYOND` visits a node, it walks only the prefix of edges before `beyondStop` and advances `beyondStop` to `firstDependent`, skipping the node when `firstDependent === beyondStop`.

A dependent becomes `CLEAN` only when its computation returns, after it read the node through `readDerived`, or when verification makes it `CLEAN`, after verification visited the dependent's edge to the node. A dependent joins the node's dependents only through `readDerived`. Every edge whose dependent may become `CLEAN` is placed strictly before `beyondStop`:

- `linkDerivedEdge` prepends every new or moved edge at `firstDependent`, strictly before `beyondStop`.
- `readDerived` calls `moveBeforeBeyondStop` on a reused edge when `beyondStop` is not `undefined`, moving the edge to `firstDependent` and advancing `beyondStop` if the edge was the boundary.
- `verify` calls `moveBeforeBeyondStop` on each edge it visits when `dependency.beyondStop` is not `undefined`.

`unlinkDerivedEdge` advances `beyondStop` to `edge.nextDependent` when unlinking the boundary edge itself, `markFromChange` resets `beyondStop` to `undefined` so dependents recomputing after a value change skip `moveBeforeBeyondStop`, and disposal resets `beyondStop` to `undefined`. A derived node keeps its 12 fields, with `beyondStop` alongside `firstDependent` and no tail pointer.

Because only dependents that became `CLEAN` since the last beyond walk sit before `beyondStop`, if k of N dependents rerun or verify between two writes that leave the node unchanged, the second write walks only those k edges instead of all N. A move before `beyondStop` made inside a computation stays in effect until the computation returns, because the walk that advances `beyondStop` to `firstDependent` starts only from a write or a release, and neither runs inside a computation. [Correctness](./correctness.md) proves that the engine gives no stale read with `beyondStop`.

### When callbacks run

Callbacks run last, for every node on the flush queue whose value changed, and only after the flush has refreshed every node on the flush queue. They never run at the moment the value of a node on the flush queue changes. Retain `doubled` with a callback, as in "Nodes with callbacks", and retain `sum` with the callback `() => console.log(readDerivedOutsideComputation(doubled))`. `writeSource(a, 10)` puts `sum` on the flush queue and marks `doubled` `MAYBE_DIRTY` with `MARKED_BEYOND`, without putting `doubled` on the flush queue. The flush recomputes `sum` to 12, and only then marks `doubled` `DIRTY` and appends it to the flush queue behind `sum`. The flush refreshes `doubled` to 24 before it calls any callback, and the callback of `sum` then logs 24. Running callbacks after every refresh means each callback reads the values of the whole update, and the flush has recorded every node with a callback whose value changed before any callback runs.

## Dynamic dependencies

A computation can take a different branch on each run. After `writeSource(useA, false)`, the next read of `chosen` replaces its dependency on `a` with a dependency on `b`. Writes to `b` then invalidate `chosen`. Writes to `a` leave it alone.

## Batches

Marking is cheap and the flush is not, so a batch separates them. A write inside a batch marks at once and puts nodes with callbacks on the flush queue, and the flush waits for the end of the outermost batch. Starting from the initial state, with a callback on `doubled`, a batch that writes 10 to `a` and 20 to `b` puts `doubled` on the flush queue once, because the second write finds `sum` already `DIRTY`. The flush brings the nodes on the flush queue up to date once, and `sum` recomputes once, to 30. Batches nest, and the flush runs in the `endWriteBatch` call that closes the outermost batch. Inside a batch, the caller writes, releases, and opens nested batches, and does not read or retain a derived node, so no computation runs until the flush. A read in the batch recomputes a node on the flush queue as a lazy node, and the flush then finds it `CLEAN` and calls no callback for the change (the README lists the full result).

## Other documents

[Disposing nodes](./disposing-nodes.md) describes when pico-js disposes a cached node, [performance](./performance.md) describes the data structures and techniques that make the algorithm fast, and [correctness](./correctness.md) proves that no computation, top-level read, or change callback receives a stale value.
