# pico-js correctness

This document proves the first guarantee of the README for this engine: if the caller follows the contracts, every computation, top-level read, and change callback receives current values, and each `onChange` runs once for each change of its node's value in a flush, after the recompute heap is empty. The proof is an argument over the code in `src/`. No step depends on a test. Functions are named by file and function.

pico-js uses Incremental's scheme for the necessary nodes: necessity by reference counting, heights, and a recompute heap of buckets by height. The unnecessary nodes keep lazy marking and verification. A read of an unnecessary node by a necessary node makes the node necessary before it reads it, and the section "The read of an unnecessary node" proves that this order reads current values.

## Contract and terms

The proof assumes the contracts for correctness in the README: computations are synchronous and pure and read only through `readSource` and `readDerived` with their `callingNode`; the graph has no cycles; a write batch body writes, releases, and opens nested batches, and does not read a derived node or retain one; an `onChange` calls only `readDerivedNode`; no computation or `onChange` throws; no computation calls anything else in pico-js.

- `X -> Y` means that X's list of derived dependencies holds an edge to Y, so X read Y in its last run. Below and above follow these edges: Y is below X if there is a path `X -> ... -> Y` of one or more edges.
- A node is necessary when its `height` is 0 or more, and unnecessary when it is -1. A node has a callback when `evaluation === OBSERVED`, which is exactly while it has a retain with an `onChange` (`retainDerivedNode` and `unobserveIfLast` in retain.ts), as in the README.
- A node is on the heap when `heapNext !== undefined` (`isOnHeap` in heap.ts).
- A node is running while its computation is on the call stack.
- A node is consistent when no source in its list of source dependencies was written since its last run, and each node in its list of derived dependencies holds the value (`===`) that the run read from it.
- A node is current when its value is the value its computation returns on the current source values, as the oracle of the random test computes it. A consistent node whose derived dependencies are all current is current, because a pure computation that receives the same values takes the same branches and reads the same nodes in the same order.
- A node is settled when it and every node below it are `CLEAN`, current, and not running.
- `h` is `flushHeight` (pull.ts): the height of the node the flush loop `runHeap` took last, and 0 outside `runHeap`.
- A read is a call of `readNecessary` (pull.ts). It is running from its call until it returns. The nodes a read makes necessary are the nodes that the `becomeNecessary` call in `readDerived` just before it makes necessary.
- A step is one engine function call with no computation of another node inside it. The invariants hold between steps, with the exceptions each one names.

The claim (I): every value that `readDerived`, `readDerivedNode`, or `retainDerivedNode` returns or keeps, and every value that `callOnChanges` passes, is current.

## Paths that return a value or let a computation continue

1. `readSource` returns the source's value, which is the value last written, so it is current.
2. `readDerived` from an unnecessary calling node calls `pull`.
3. `readDerived` from a necessary calling node calls `becomeNecessary` on an unnecessary node, then `readNecessary`.
4. `pull` of a necessary node calls `readNecessary`. `pull` of an unnecessary node returns the value of a `CLEAN` node, recomputes a `DIRTY` node (`recompute`), verifies a `MAYBE_DIRTY` node (`verify`, then `recompute` if it returns `DIRTY`), or computes an `UNCOMPUTED` node (`computeFirst`).
5. `readNecessary` returns the node's value, after `limitedWalk` when the node is on the heap or a node on the heap has a height from `h` to one less than the node's.
6. `limitedWalk` and `runHeap` call `recomputeNecessary`, which reruns a `DIRTY` node, makes a `MAYBE_DIRTY` node `CLEAN` without a run, or computes an `UNCOMPUTED` node.
7. `verify` descends into an unnecessary `MAYBE_DIRTY` dependency and calls `pull` on every other dependency.
8. `readDerivedNode` and `retainDerivedNode` (retain.ts) call `pull`.
9. `callOnChanges` passes `node.value` of each node on the list of changed nodes, after `runHeap` returned.

## Invariants

### N: necessity

(a) Every derived dependency of a necessary node is necessary. Equivalently, every dependent of an unnecessary node is unnecessary.

(b) `necessaryDependents` of a node is the number of edges to it from necessary nodes.

(c) A node is necessary if and only if it has a callback or `necessaryDependents > 0`, except for a node on the pending list of `necessity.ts` whose run has not settled it yet. Such a node is necessary with no necessary dependent, and it has no callback.

### H: heights

For every edge `X -> Y` with X necessary, `Y.height < X.height`. The exception is the edge that `readDerived` has just linked, until the `adjustHeights` call at its end returns. Heights of necessary nodes only rise, and a node's height becomes -1 only in `becomeUnnecessary`.

### Q: the recompute heap

(a) A node on the heap is necessary, and it is in the bucket of its current height. `heapLength` is the number of nodes on the heap, and every bucket below `heightLowerBound` is empty.

(b) A necessary node that is not running is on the heap if and only if it is not `CLEAN`.

(c) A node on the heap is `DIRTY`, except a node that a running read made necessary and that its walk has not recomputed yet, which can be `MAYBE_DIRTY` or `UNCOMPUTED`.

(d) A running node is not on the heap, except that a change below it can put it back on the heap through an edge of its previous run. `recomputeNecessary` takes it off when the run returns.

### V: `CLEAN` and `MAYBE_DIRTY` nodes are consistent

Every `CLEAN` node and every `MAYBE_DIRTY` node is consistent.

### L: an unnecessary node that is not `CLEAN` has no `CLEAN` dependent

Every dependent of an unnecessary node that is `DIRTY` or `MAYBE_DIRTY` is `DIRTY` or `MAYBE_DIRTY`. By N(a) those dependents are unnecessary. By contraposition, every unnecessary derived dependency of an unnecessary `CLEAN` node is `CLEAN`.

### E: lazy runs happen only with an empty heap

`recompute`, `verify`, and `computeFirst` of an unnecessary node run only while the heap is empty.

### Z: a node below `h` on the heap

While `runHeap` takes nodes at height `h`, a node on the heap with a height below `h` was made necessary by a running read, and every necessary node above it that is not running is on the heap.

## Proof of E

A lazy run starts from `pull` of an unnecessary node. `pull` is called by `readDerived` from an unnecessary calling node, by `verify`, and by `readDerivedNode` and `retainDerivedNode`. `readDerived` from a necessary calling node never calls `pull`: it calls `becomeNecessary` and `readNecessary`, and `readNecessary` calls only `limitedWalk`, which calls only `recomputeNecessary`. So every lazy run is nested in a top-level read or retain whose chain of calls passes only through unnecessary nodes, `verify`, and `pull` of necessary nodes, which returns at once when the heap is empty (`heapHasHeightIn` returns false on an empty heap, and an empty heap has no node on it). A top-level read or retain runs outside a batch body (contract), so it runs either outside any operation, where the last flush emptied the heap and no write has happened since outside a batch (a write outside a batch flushes before it returns), or in an `onChange`, which `callOnChanges` calls after `runHeap` returned with an empty heap. An `onChange` writes nothing (contract), so the heap stays empty while callbacks run. By induction on the nesting, the heap is empty during every lazy run, because a lazy run calls no code that puts a node on the heap: `markDependents` runs only from `writeSource` and from `recomputeNecessary`, and `becomeNecessary` only from `readDerived` with a necessary caller and from `observe` in retain.ts, which runs after the pull.

## Proof of N

N holds for the empty graph. The sites that change an edge from a necessary node, whether a node has a callback, or a height from or to -1:

- `readDerived` with a necessary caller. A new edge adds 1 to the dependency's count. A moved edge adds 1 to the new dependency and calls `loseNecessaryDependent` on the old one, which subtracts 1 and puts the old one on the pending list if its count is 0 and it has no callback. Before the link, `becomeNecessary` made the dependency necessary if it was not, so the new edge points to a necessary node, which keeps N(a). An edge reused by position, and a repeated read past the end of the list, change no edge.
- `trim` (pull.ts), through `unlinkDropped`, subtracts 1 from each dropped dependency of a necessary node through `loseNecessaryDependent`. `rerun` calls `settlePending` from its mark after `trim`, which makes each pending node unnecessary that is still necessary, has no callback, and has a count of 0. A node read again later in the same run at another position got its 1 back first, so it stays necessary. This is the order of Incremental's `change_child`, which adds the new child before it removes the old one (`src/state.ml:636-663`).
- `computeFirst` calls neither `trim` nor `settlePending`, and both would do nothing. Its node enters it `UNCOMPUTED`, with no edges and both cursors `undefined` (the proof of V), so each read of its computation appends an edge or repeats the last one and never takes the moved-edge branch of `readDerived`, which is the only call of `loseNecessaryDependent` in `readDerived`. The other call is in `trim`, through `unlinkDropped`, and `trim` runs only in `rerun`. So every entry that a call inside the computation adds to the pending list is added by a read of a nested node that `rerun` runs, or by that `rerun`'s `trim`, between its `pendingMark` and its `settlePending`, which settles the entries from its mark and sets `pendingCount` back to it. By induction on the nesting, `pendingCount` is the same when the computation returns as when it started, and the list holds no entry that the computation added.
- `becomeNecessary` (necessity.ts) sets the node's height to 0 or more and adds 1 to each derived dependency's count, making each unnecessary one necessary first. After it, every dependency of the node is necessary, which keeps N(a). It is called on a node that is about to gain an edge from a necessary node (in `readDerived`) or that just got its first callback (`observe`), so N(c) holds for it once the edge is linked, a few statements later in the same `readDerived`, with nothing in between that reads its count except the walk of the same read, which does not change it: the walk recomputes only nodes below it, and their trims change the counts of nodes below them.
- `becomeUnnecessary` (necessity.ts) is called on a necessary node that has no callback and a count of 0, from `settlePending` and from `unobserveIfLast` (retain.ts). It subtracts 1 from each derived dependency's count and makes each one left at 0 and with no callback unnecessary at once, so N(c) holds when it returns. The node has no necessary dependent, so every dependent is unnecessary, which keeps N(a).
- `unobserveIfLast` makes the node unnecessary if its count is 0. `observe` makes it necessary if it was not.
- Disposal unlinks edges only of unneeded nodes. An unneeded node is not retained and has no dependent, so it has no callback and a count of 0, and its edges are from an unnecessary node.

A necessary node's necessity cannot change while it runs. Its count falls only by a trim or a moved edge of a necessary dependent, and its dependents that are not running do not run during its run, because everything that runs inside its computation is below it. A running dependent above it that moved its edge before put it on the pending list, and only that dependent's settle can make it unnecessary, after the dependent's computation returned. A release does not run inside a computation (contract).

## Proof of H

- `becomeNecessary` gives the node a height of one more than its tallest derived dependency, after making each of them necessary, so every edge from the node points down.
- `readDerived` with a necessary caller calls `adjustHeights(dependency, caller)` after the link when the dependency is not lower. `adjustHeights` (heap.ts) is Incremental's `adjust_heights` (`src/adjust_heights_heap.ml:153-203`): it raises the caller above the dependency, then takes the raised nodes in increasing order of their height before the adjustment and raises each necessary dependent of each one above it. A node's dependents had greater heights before the adjustment, by H, so the order is topological and each node is taken once, after every node below it that the adjustment raised. When the adjustment ends, every edge from a necessary node points down again. If it reaches the dependency it started from, the new edge closes a cycle, and `ensureHeight` throws `Error('pico-js: a read made the graph of derived nodes cyclic')`. A cycle is outside the contract (see "Outside the contract").
- Heights change nowhere else. `adjustHeights` only raises, and `becomeUnnecessary` sets -1.

## Proof of Q

(a) `addToHeap` links the node into the bucket of its height, and lowers `heightLowerBound` when the height is below it, as Incremental's `add` does (`src/recompute_heap.ml:132-141`). `ensureHeight` (heap.ts) moves a node on the heap to the bucket of its new height when it raises it. `removeFromHeap` unlinks from the bucket of the node's height. `becomeUnnecessary` takes the node off the heap before it sets its height to -1. `removeMinFromHeap` advances `heightLowerBound` only over empty buckets.

(b) and (c). A necessary node leaves `CLEAN` only in `markDependents` (marking.ts), which sets it `DIRTY` and puts it on the heap if it is not there, and in `becomeNecessary`, which puts a node that is not `CLEAN` on the heap. `markMaybeDirtyAbove` and `markMaybeDirtyDependentsDirty` reach only dependents of unnecessary nodes, which are unnecessary by N(a). A necessary node becomes `CLEAN` only in `recomputeNecessary`, after `limitedWalk` or `runHeap` took it off the heap, and `recomputeNecessary` takes it off again if a change put it back during the run (Q(d)). `becomeNecessary` puts a node on the heap with the status it had as an unnecessary node, which can be `DIRTY`, `MAYBE_DIRTY`, or `UNCOMPUTED`. The walk of the same read recomputes it before the read returns (proof of the walk, below), so outside a running read every node on the heap is `DIRTY`.

(d) A running node was taken off the heap before its run (`removeMinFromHeap`, or `removeFromHeap` in `limitedWalk`). During its run, `markDependents` from a change of a node below it reaches it through an edge of its previous run when that node changed before the run read it.

## Proof of V

V holds for the empty graph. A node's value changes only when it reruns or is disposed, and a source's value only in `writeSource`.

- A write (`storeValue` and `markDependents` in marking.ts) sets every reader of the source `DIRTY`, necessary or not, unless the source's record says that every reader is `DIRTY`. The record is set by a write, after every reader was set `DIRTY`, and cleared by every `readSource` of the source. A reader leaves `DIRTY` only by a rerun, which reads the source and clears the record, or stops reading it and drops the edge. A necessary reader that leaves the heap in `becomeUnnecessary` keeps `DIRTY`. `MAYBE_DIRTY` never follows `DIRTY` without a rerun. So when the record skips the marking, every reader is `DIRTY` already.
- A changed value in `recomputeNecessary` calls `markDependents` on the node's dependents, which makes each necessary dependent `DIRTY`, each unnecessary `CLEAN` one `DIRTY`, and each unnecessary `MAYBE_DIRTY` one `DIRTY`.
- A changed value in `recompute` (an unnecessary node) calls `markMaybeDirtyDependentsDirty`, which makes each `MAYBE_DIRTY` dependent `DIRTY`. By L its dependents are not `CLEAN`.
- `computeFirst` runs on an `UNCOMPUTED` node, which has no dependents. A disposed node has no dependents.

So a change of any node's value leaves none of its dependents `CLEAN` or `MAYBE_DIRTY`, except its running dependents, whose status the end of their run sets. A node becomes `CLEAN` or `MAYBE_DIRTY` only as follows:

- `rerun` and `computeFirst` set `CLEAN` after the computation. Every kept edge was linked or reused by a read of this run. `rerun` sets both cursors to `undefined` before the computation, and `trim` drops the edges past them. `computeFirst` calls no `trim`, and needs none. An `UNCOMPUTED` node enters it with no edges and both cursors `undefined`: `createDerivedNode` creates it so, and disposal (`disposeNode` and `disposeMarked` in cleanup.ts) unlinks every edge and resets both cursors before it sets `UNCOMPUTED`, and no other code sets `UNCOMPUTED`. While the computation runs, only `readSource` and `readDerived` called with its node as `callingNode` write the node's dependency lists or cursors: the computation does not keep its `callingNode` (the contract of `createDerivedNode`), a nested computation writes the lists of its own node, `linkEdge` and `unlinkEdge` write lists of dependents and never `nextDependency`, and no disposal runs inside a computation (`disposeNext` and `disposeAll` by their contract, and `disposeMarked` only from `flushOrDisposeMarked` and `flush` in batch.ts, which run from `writeSource`, `endWriteBatch`, and `releaseRetain`, none of which a computation calls). By induction over the reads, each cursor is `undefined` while its list is empty and otherwise is the tail of its list, so `next` in each read is `undefined`, and the read either finds the cursor's edge on the same node or appends an edge and moves the cursor to it. When the computation returns, each cursor is the tail of its list or `undefined` with the list empty, so `trim` would unlink nothing. The values read do not change before the run returns: for a necessary node, each value read is settled by the read rules below, and a settled node stays settled (Lemma S); for an unnecessary node, E says the heap is empty, so nothing recomputes a necessary node, and a lazy pull recomputes only nodes that are not `CLEAN`, while each node the run read was `CLEAN` when read and nothing marks a `CLEAN` node during a lazy run (`markMaybeDirtyDependentsDirty` changes only `MAYBE_DIRTY`). So the node is consistent.
- `verify` sets `CLEAN` on a `MAYBE_DIRTY` node after it brought every derived dependency up to date and none of them made the node `DIRTY`. The node was consistent, so no dependency changed, and it stays consistent.
- `recomputeNecessary` sets a `MAYBE_DIRTY` node `CLEAN`, and it was consistent.
- `markMaybeDirtyAbove` (marking.ts) sets `CLEAN` nodes `MAYBE_DIRTY`, which were consistent.
- `becomeNecessary` and `becomeUnnecessary` keep the status.

## Proof of L

L holds for the empty graph.

- `markDependents` takes an unnecessary `CLEAN` dependent to `DIRTY` and walks above it with `markMaybeDirtyAbove`, which takes every `CLEAN` node above it to `MAYBE_DIRTY` and goes on through each one it marks. It stops at a node that is not `CLEAN`, which has no `CLEAN` dependent by L. It takes an unnecessary `MAYBE_DIRTY` dependent to `DIRTY`, whose dependents are not `CLEAN` by L.
- `becomeUnnecessary` of a node that is not `CLEAN` calls `markMaybeDirtyAbove` on it. A cascade makes the upper nodes unnecessary first, so a dependent that the walk stops at, and that just became unnecessary, already marked the nodes above it.
- A necessary node that becomes unnecessary while `CLEAN` is outside the premise.
- An unnecessary node becomes `CLEAN` only by a lazy run or by `verify`. A lazy run reads each kept dependency through `pull`, which leaves it `CLEAN` (F below), and `verify` pulls or descends into each one. Neither leaves a dependency below the node `DIRTY` or `MAYBE_DIRTY`.
- An edge from an unnecessary node is linked only by its own run, to a node that the run's `pull` left `CLEAN`, or to a necessary node, which is outside the premise.
- Disposal sets `UNCOMPUTED` only on a node with no dependents.

F: after `pull` of an unnecessary node returns, the node is `CLEAN`. A `CLEAN` node returns at once, `recompute` and `computeFirst` set `CLEAN`, and `verify` returns `CLEAN` only after it set the root `CLEAN` and `DIRTY` only before a `recompute`.

## Proof of Z

A node goes on the heap below `h` only through `becomeNecessary` in a read, or through `markDependents` from the change of a node below `h`, which is itself on the heap below `h` when it is recomputed. A dependent of a node that a read made necessary was unnecessary before that read, unless it is the read's caller, which links its edge only after the read returns. So by induction, every node on the heap below `h` was made necessary by a running read, or is a node that read made necessary too.

Take such a node `e`, made necessary by the read of `D`, and a necessary node `x` above it that is not running. `x` was unnecessary before the read of `D`, because otherwise `e` was necessary by N(a). Every node on a path from `x` down to `e` was unnecessary then for the same reason, so by L each of them was `DIRTY` or `MAYBE_DIRTY`, because `e` was. Either `x` became necessary in the same `becomeNecessary`, which puts a node that is not `CLEAN` on the heap, or `x` became necessary later in a read nested inside the read of `D`. An unnecessary node does not become `CLEAN` while the heap is not empty (E), so `x` was still not `CLEAN` then and went on the heap. `x` leaves the heap only when a walk or `runHeap` takes it. `runHeap` takes nodes in order of height, so it takes `e` first. A walk takes `x` only after it has visited every dependency of `x` that is on the heap or at least `h` high, and by Z itself each node on the path from `x` to `e` is on the heap, so the walk reaches `e` first. Once `e` is recomputed it is off the heap.

## Lemma S: settled nodes stay settled for the rest of the flush

If a necessary node `x` is not on the heap and not running, and no node below `x` is on the heap or running, then `x` is settled, and it stays settled until the flush ends.

`x` is settled: every node below `x` is necessary (N(a)), not running, and not on the heap, so it is `CLEAN` (Q(b)) and consistent (V). By induction from the bottom (H, no cycles), each of them is current, and so is `x`.

It stays settled. A value changes only by a rerun, and a node reruns in the flush only when a walk or `runHeap` takes it off the heap. A node below `x`, or `x`, goes on the heap only through `markDependents` from the change of a node below it, which would have to be on the heap first, or through `becomeNecessary` of a node that is unnecessary, which no node below `x` is, or through a necessity cycle: a node below `x` that becomes unnecessary keeps `CLEAN` (`becomeUnnecessary` keeps the status and marks nothing above a `CLEAN` node), and an unnecessary `CLEAN` node is marked only by a write, which a flush does not run, by a change below it, which does not happen, or by `becomeUnnecessary` of a node below it that is not `CLEAN`, which none is. So when such a node becomes necessary again it is `CLEAN` and stays off the heap. The edges below `x` change only by reruns of nodes below `x`.

## The read rules

Let `N` be the necessary running node, `D` the node it reads, and `h` the flush height. The running nodes form a chain from the node `runHeap` took, each one reading through a walk the next, so each running node is above the next one, and `N` is the lowest. No node below `D` is running, because that would close a cycle through `N -> D`.

### Rule 1: `D` is a source

`readSource` returns the value last written. It is current.

### Rule 2: `D` is necessary, not on the heap, and lower than `h`

`readNecessary` checks `heapHasHeightIn(h, D.height - 1)`, which is false for an empty range. By Z, no node below `D` is on the heap with a height below `h`, and every node below `D` is lower than `D`, so no node below `D` is on the heap. By Lemma S, `D` is settled.

### Rule 3: `D` is necessary, not on the heap, at least `h` high, and no bucket from `h` to `D.height - 1` is occupied

A node below `D` that is on the heap has a height below `D.height` (H). It is not at `h` or above, because those buckets are empty, and not below `h`, by Z. So no node below `D` is on the heap, and by Lemma S `D` is settled. A node on the heap in `D`'s own bucket is not below `D`, so the engine checks `D` itself (`isOnHeap`) and the buckets from `h` to `D.height - 1`.

### Rule 4: `D` is on the heap, or a bucket from `h` to `D.height - 1` is occupied

`readNecessary` runs `limitedWalk(D)`. When the walk returns, `D` is settled (proof of the walk).

### Rule 5: `D` is unnecessary

See "The read of an unnecessary node".

### After the read

`readDerived` links the edge, and if `D.height >= N.height`, `adjustHeights(D, N)` raises `N` and its necessary dependents and moves those on the heap. `N` has read only settled values so far, and they stay settled (Lemma S), so its run stays valid at its new height. The nodes the adjustment moves on the heap stay on it at their new heights. `h` does not change, and a raise only moves a node up, so Z and Rules 2 and 3 hold for the later reads.

## The limited walk

`limitedWalk(root)` (pull.ts) is a post-order walk over derived dependencies with an explicit stack of edges. It descends from a node into a dependency that does not have `WALK_VISITED` and that is on the heap or at least `h` high, and when it has looked at every dependency of a node, it takes the node off the heap and calls `recomputeNecessary` if the node is on the heap. It ends at `root`.

Claim W: when the walk finishes a node `x`, no node below `x` or `x` itself is on the heap or running, so `x` is settled (Lemma S).

By induction on the order in which the walk finishes nodes. Take a dependency `c` of `x`.

- The walk descended into `c` and finished it. By the induction hypothesis `c` was settled then, and by Lemma S it still is.
- `c` had `WALK_VISITED` and the walk did not descend. A visited node is finished or on the path of a running walk from its root to the node that walk is at. Every node on a path is above the node at the end of the path. `x` is on the path of this walk, or `x` is the node a computation of which runs this nested walk, and the walks that contain it have their paths above `x` too. So `c`, which is below `x`, is not on a path, and it is finished and settled.
- `c` is not on the heap and lower than `h`. As in Rule 2, `c` is settled.

So every dependency of `x` is settled before the walk looks at `x` itself. If `x` is not on the heap, it is settled by Lemma S. If it is on the heap, `recomputeNecessary` takes it off and:

- `DIRTY`: `rerun`. Each read of the run follows the read rules, so each value it reads is settled and the run reads current values. When the run returns, `x` is `CLEAN` and current, and `recomputeNecessary` takes it off the heap if a change through an edge of its previous run put it back (Q(d)): every node the run read was settled when read and did not change afterwards, so that change was of a node that the run read after the change, or did not read.
- `MAYBE_DIRTY`: by V the node is consistent, and every derived dependency is settled, so it is current, and `recomputeNecessary` sets it `CLEAN` with no run.
- `UNCOMPUTED`: `computeFirst`, which is the `DIRTY` case with no previous edges.

In each case `x` is then not on the heap, not running, and every node below it is settled, so `x` is settled. A change of `x` puts its necessary dependents on the heap. Those below `root` are above `x`, so they are not finished yet: a finished node has every dependency settled, and `x` was on the heap, not settled, until now. The walk reaches each of them later through the edge it descended, and recomputes it there.

The walk visits each node once per outermost walk, because `WALK_VISITED` stays set until the outermost walk ends (`walkDepth`), and it terminates because the graph has no cycles.

## The read of an unnecessary node

Bringing an unnecessary `D` up to date with the lazy pull first, and then making it and its unnecessary dependencies necessary, gives stale values. A lazy `CLEAN` node above a necessary node that is on the heap is consistent but not current: L allows it, because marking never walks past a necessary node and the necessary node has not been recomputed yet. The lazy pull of a `CLEAN` node returns its value without looking below it. The test "a necessary node that newly reads an unnecessary CLEAN node over a node still on the recompute heap reads its current value" in test/consistency.test.ts builds this case: `N` and `P` read `s` at height 0, `N` before `P` on the heap, and `U` is an unnecessary `CLEAN` node that reads `P`. After the write, the flush takes `N`, which switches to reading `U`, and the lazy pull returns `U`'s value from `P`'s old value. With the lazy pull first, the test fails with that stale read, and the random test fails at seed 41.

`readDerived` (pull.ts) does it in the other order:

1. `becomeNecessary(D)` makes `D` and every unnecessary node below it necessary, gives each a height above its dependencies, and puts each one that is not `CLEAN` on the heap. After it, N(a), H, and Q hold, with `D` waiting for the edge from `N` (N(c)). Each node it put on the heap is below `h` or not; the ones below `h` are covered by Z.
2. `readNecessary(D)` applies Rules 2 to 4 to `D`. If `D` is not `CLEAN`, it is on the heap and Rule 4 walks. If `D` is `CLEAN`, then by L every node it made necessary is `CLEAN`, so none of them is on the heap, and a node on the heap below `D` is a node that was necessary before, at least `h` high by Z. In the example, `U` gets height 1 over `P` at height 0, `P`'s bucket is occupied, and the walk recomputes `P` and then `U`, which `P`'s change put on the heap.
3. The value `readNecessary` returns is the pull. It is settled.

## Change callbacks

### Each `onChange` runs after the heap is empty

`flush` (batch.ts) calls `runHeap`, which returns only when `removeMinFromHeap` returns `undefined`, so the heap is empty. Then `disposeMarked`, then `callOnChanges`. An `onChange` writes nothing (contract), so the heap stays empty while callbacks run, and no flush runs inside another.

### Each `onChange` runs exactly when its node's value changed in the update

- A node with a callback is necessary (N(c)), so by E it never runs lazily. A necessary node reruns only in `recomputeNecessary`, which runs only inside `runHeap`: `limitedWalk` runs only from `readNecessary` with a node on the heap or a bucket occupied, so with a non-empty heap, which by the contracts happens only inside a flush (a batch body makes no reads). So every change of the value of a node with a callback happens in a flush, in `recomputeNecessary`, which records the node when its value is not `===` to the previous value and it does not have `ON_CHANGE_QUEUED`.
- A node reruns at most once per flush. After its rerun it is settled (proof of the walk, and the same argument for `runHeap`, which takes nodes in order of height, so every dependency of the node it takes is lower and settled), and by Lemma S it stays settled, so it is never on the heap again in that flush. So no node changes twice in a flush, and the value `callOnChanges` passes is the value of the one changed rerun, which is current at the end of the flush.
- A rerun that returns a `===` value records nothing, and the node's value did not change.
- The first compute of a node calls no `onChange`: `computeFirst` records nothing, and a node gets a callback only after `retainDerivedNode` pulled it.

### Top-level reads

`readDerivedNode` and `retainDerivedNode` run with an empty heap (proof of E). With an empty heap, Rules 2 and 3 apply with no bucket occupied, so a necessary node is settled. An unnecessary `CLEAN` node is current: by L its unnecessary dependencies are `CLEAN`, its necessary dependencies are settled, it is consistent by V, and by induction from the bottom it is current. For `verify` and the lazy runs: `verify` makes a `MAYBE_DIRTY` node `CLEAN` only after it brought every derived dependency up to date, and by V the node is consistent, so it is current. A retain with an `onChange` pulls first, so the node and, by L, every node below it are `CLEAN` when `observe` makes them necessary, and `becomeNecessary` puts none of them on the heap.

## The ascent of `verify` finds the right edge

`verify` pushes an edge on its stack only when the dependency has more than one dependent, and on the way up it takes the only dependent edge or pops the stack. This is correct only if no node on the descent path gains or loses a dependent before the ascent passes it. A node gains or loses a dependent only through a computation of a node that reads it or read it on its previous run (`readDerived` and `trim`), or through a disposal, and no disposal runs during `verify`. `verify` runs with an empty heap (E), so a pull of a necessary dependency returns at once. The computations that run during the descent are the pulls and recomputes of nodes below the last node of the path, and the recompute of a path node after the ascent has reached it. No node below the path reads a node on the path. Each derived dependency that a path node read before its edge to the next path node was verified unchanged, and no source that the path node read was written since it last ran, because a write makes each reader of the source `DIRTY`, and a path node is `MAYBE_DIRTY`. A computation is pure, so the path node's computation, run now, would read the next path node again, and through the path the nodes below it. A read of a path node by a node below the path would therefore make a cycle, which the contract excludes. So no node on the path gains or loses a dependent before the ascent passes it.

## What the claim needs from each piece

- Rule 2 needs Z. Without the check of `isOnHeap(D)` before the range, a node that a read made necessary below `h` would be read without a walk.
- Rule 3 needs Z and the range check.
- The walk needs post-order and the descent into nodes on the heap below `h`: a node that a read made necessary can be below `h`.
- The read of an unnecessary node needs `becomeNecessary` before `readNecessary`.
- Callbacks need that a necessary node never runs lazily (E) and that a node reruns at most once per flush (Lemma S).
- Trim needs the pending list: without it, a node that a run reads at a new position after it stopped reading it at an old one would become unnecessary and lose its place on the heap in the middle of the run, and N(c) would be restored only by `becomeNecessary` again.

## Outside the contract

The proof covers only callers that follow the contracts. The README lists what the current version does for the violations whose result the code determines, and calls the others unspecified, including every throw into pico-js. No invariant above is claimed after a contract is broken. The listed results below follow from the code as follows.

- A write inside an `onChange` to a source that a necessary node reads puts that node on the heap, and `writeSource` calls `flushIfOutsideBatch`, which calls `flushOrDisposeMarked`, which calls `flush` again (batch.ts), because `batchDepth` is 0 and the heap is not empty. An `endWriteBatch` inside an `onChange` that closes a batch of such writes does the same. A source that a necessary node reads is one that a node with a callback depends on, directly or through other nodes, by N. The second `runHeap` recomputes the nodes on the heap and appends each node with a callback that changed and does not have `ON_CHANGE_QUEUED` to `changedNodes`. The second `callOnChanges` (pull.ts) starts at index 0, which the running `callOnChanges` set to `undefined` before it called the first `onChange`, since `changedCount` is at least 1 while an `onChange` runs. `node.flags &= ~ON_CHANGE_QUEUED` then throws a `TypeError` before any `onChange` of the second flush runs, whether or not a recompute changed a value.
- A write inside an `onChange` to a source that no necessary node reads puts nothing on the heap, because `markDependents` puts only necessary nodes there. `flushIfOutsideBatch` then calls only `disposeMarked`, as after a write outside a flush, and `scheduleIfOutermost` calls nothing while `flushState` is `FLUSH_RUNNING`. A source that a necessary node reads cannot have `DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY` while an `onChange` runs, because the heap is empty, so every necessary reader is `CLEAN`, and a `CLEAN` dependent read the source after the last write, which cleared that status.
- An extra `endWriteBatch` takes `batchDepth` below 0. `flushIfOutsideBatch` and `endWriteBatch` flush only when `batchDepth` is 0, so no write flushes while it is below 0, and a write flushes at once while `startWriteBatch` calls hold it at 0. `scheduleIfOutermost`, which `writeSource`, `endWriteBatch`, and `releaseRetain` call, calls `scheduleIfPending` only when `batchDepth` is 0.
- `scheduleIfPending` (cleanup.ts) sets `scheduleStatus` to `SCHEDULE_NOT_PENDING` before it calls `scheduler.schedule`, and every caller of `scheduleIfPending` and `scheduleIfOutermost` calls it after its update, so a throw from `schedule` leaves the call with its update done. `retainDerivedNode` and `readDerivedNode` call it before they return, so neither returns. `addToCleanupQueue` sets `SCHEDULE_PENDING` only when the queue is empty, and only `disposeNext` returning `false` and `disposeAll` empty it, so pico-js calls `schedule` again only after one of them and a refill.
- A cycle. A computation of an unnecessary node that reads its own node, or a node above it, pulls a node that is not `CLEAN` (by L, with the running node counted as not `CLEAN`), and that pull reaches the running node's computation again, so the recursion does not end and overflows the call stack. A read by a necessary node that closes a cycle reaches `adjustHeights`, which throws when its walk reaches the node that was read. Which of the two happens depends on which nodes are necessary and on the order of the reads.

The behavior is unspecified in these cases:

- A throw from a computation or an `onChange`. No code in `src/` catches a throw. The flush state, `flushHeight`, the walk stack and the visited bits, the recompute heap, the pending list, the list of unneeded nodes, and the list of changed nodes keep the values they had when the throw left pico-js, so what later calls do depends on the point at which the throw left.
- A read or a retain inside a batch body, apart from its call of `schedule`. The heap can hold nodes that the batch's writes put there, which breaks E. A lazy `CLEAN` node above a necessary node on the heap returns its cached value, which L allows to be stale. `readNecessary` runs `limitedWalk` before the flush, and `recomputeNecessary` records changes in `changedNodes`. If the walk empties the heap, the `endWriteBatch` that closes the batch does not call `flush`, so those changes wait in `changedNodes` until a later flush calls their callbacks.
- A write, a batch, a retain, a release, or a disposal inside a computation. A write can start a flush inside a lazy run, which E excludes, or a second flush inside a running one, and a retain or a disposal can call the scheduler or dispose nodes while the computation runs. The result depends on the running update.
- A second release of a retain. `releaseRetain` does not clear the retain's `previous` and `next`, so a second release relinks the retain list from the neighbors the retain had at its first release, which can unlink retains made since then.
