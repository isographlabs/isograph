---
slug: /correctness
---

# pico-js correctness

Under the [correctness contracts](../README.md#contracts-for-correctness), every computation, top-level read, and change callback receives current values. In a flush, each registered `onChange` runs once if its node changed value, after all queued nodes have been refreshed. The proof below follows the functions in `src/`.

## Contract and terms

Computations are synchronous and pure. A computation reads nodes only through `readSource` or `readDerived` with its own `callingNode`. The graph is acyclic. Batch bodies may write, release, or open nested batches. Change callbacks may call only `readDerivedOutsideComputation`. Computations and callbacks return normally.

- `X -> Y` means that X's dependency list holds an edge to Y, so X read Y in its last run.
- Below and above follow edges: Y is below X if there is a path `X -> ... -> Y`.
- A node with a callback is a node with a retain that has an `onChange` (`callbackState === HAS_CALLBACK`), as in the README. Every other node is lazy.
- A node is unrefreshed if it has a callback, is on the flush queue of the running flush, and has not been refreshed since it was put there.
- A step is one engine function call that runs to completion with no computation of another node inside it. The invariants below hold between steps. Inside a running computation of node N, they hold with N counted as not `CLEAN`.

Claim I states that a read cannot return the cached value of a `CLEAN` node while any node below it remains unrefreshed.

## Paths that return a derived value or let a computation continue without recomputing

1. `readDerived` (pull.ts). It calls `pull` before it touches edges, for a new edge, for an edge moved to another node, and for an edge reused by position. Its value is the value of path 2, 3, or 4.
2. `pull` of a `CLEAN` node returns `node.value`.
3. `pull` of a lazy `MAYBE_DIRTY` node: `pullMaybeDirty` returns `node.value` when `verify` returns `CLEAN`.
4. `pull` of a `DIRTY` or `MAYBE_DIRTY` node with a callback: `pullWithCallback`. While the flush refreshes its flush queue (`refreshQueue !== undefined`), it calls `refreshQueued` and returns `node.value`. Otherwise it takes the lazy path.
5. `verify`. It descends into a lazy `MAYBE_DIRTY` dependency, calls `pull` on every other dependency, sets a node `CLEAN` when it has visited every edge of the node, and returns `CLEAN` for the root.
6. `refreshWithCallback` returns `UNCHANGED` without a recompute for a node that has no callback, for a `CLEAN` or `UNCOMPUTED` node, and for a `MAYBE_DIRTY` node that `verify` makes `CLEAN`.
7. `recompute` and `recomputeWithCallback` keep the previous value when the rerun returns a value `===` to it.
8. The refresh walk `refreshFlushQueue` calls `refreshQueued` on each entry in insertion order, including the entries appended during the walk.
9. `readDerivedOutsideComputation` and `retainDerivedNode` (retain.ts) call `pull` and return or keep its value.
10. Reads in an `onChange`: `callOnChanges` runs after `refreshFlushQueue` returns (in `flush`, batch.ts), with `refreshQueue === undefined` and the flush state running. An `onChange` reaches the engine only through `readDerivedOutsideComputation`, so this is path 9, and path 4 takes the lazy branch.
11. First computes and recomputes nested inside any of the above: `computeFirst` and `rerun` run a computation whose reads are path 1.
12. The walk that sets `MARKED_BEYOND`, the loop over `beyond` in `markMaybeDirtyQueue` (marking.ts), which walks only edges before `beyondStop`. It returns no value, but it decides which nodes stay `CLEAN`, so it is where I can fail.

Every path ends in path 2, 3, 4, or 6. Paths 2, 3, and 6 return a cached value. Path 4 during the walk recomputes or verifies first. So I reduces to this: whenever path 2 runs, or path 3 or 5 sets a node `CLEAN`, no unrefreshed node is below that node.

## Invariants

### C: `CLEAN` is closed downward

Every derived dependency of a `CLEAN` node is `CLEAN`. Equivalently, every node above a node that is not `CLEAN` is not `CLEAN`.

An unrefreshed node cannot be `CLEAN`. By C, no node above an unrefreshed node can be `CLEAN` either. This proves I between steps.

C also covers source dependencies. A write to a source marks every reader of the source (`markDirtyQueue`), so a `CLEAN` node has no source dependency written since it last ran.

### BS: `beyondStop` bounds the non-`CLEAN` suffix of dependents

For every derived node D, `D.beyondStop` is either `undefined` or an edge currently in D's dependents list, and every edge from `D.beyondStop` to the end of D's dependents list has a dependent whose status is not `CLEAN`. With C, none of the nodes above those dependents is `CLEAN`, so stopping the walk that sets `MARKED_BEYOND` at `D.beyondStop` (and skipping D when `D.firstDependent === D.beyondStop`) marks nothing less.

### W: a move before `beyondStop` inside a computation stays in effect

An edge placed strictly before `D.beyondStop` inside a computation of node N stays strictly before `D.beyondStop` at least until N becomes `CLEAN`. The walk that sets `MARKED_BEYOND` is the only code that moves `beyondStop` backward to `firstDependent`, and that walk starts only from a write (`writeSource` through `markDirtyQueue`) or from a release (`clearCallbackIfLast` through `markMaybeDirtyQueue`). The contract excludes both inside a computation, and inside the `pull` that a computation's read makes, because a computation does not write or release, and nested computations are computations too.

### L: a lazy node that is not `CLEAN` has no `CLEAN` dependent

This is the lazy case of C. The proof states it separately because the comments in the code rely on it (the `DIRTY` case of `markMaybeDirtyQueue`, and `recompute`).

### M: the dependents of a lazy node that is `DIRTY`, or `MAYBE_DIRTY` without `MARKED_BEYOND`, are in one of those states

Every dependent of a lazy node that is `DIRTY`, or `MAYBE_DIRTY` without `MARKED_BEYOND`, is itself `DIRTY`, or `MAYBE_DIRTY` without `MARKED_BEYOND`. Every node with a callback in one of those two states is on the flush queue of the open batch or of the running flush, and the flush has not refreshed it since marking put it there, because a refresh leaves a node `CLEAN` (F).

M is needed only for the proof about callbacks, and for the claim that a `MAYBE_DIRTY` node with `MARKED_BEYOND` holds a current value once no node below it is unrefreshed.

### F: what a pull leaves behind

After `pull(n)` returns, `n` is `CLEAN`. By cases on `pull`: a `CLEAN` node returns at once; `computeFirst` and `rerun` set `CLEAN`; `verify` returns `CLEAN` only after it set the root `CLEAN`, and returns `DIRTY` only before a `recompute`; during the walk `pullWithCallback` calls `refreshWithCallback` on a node with a callback, which recomputes it, verifies it `CLEAN`, or finds it `CLEAN`. No call that follows the contract reaches a node whose computation is running, because that needs a cycle.

## Proof of C

C holds for the empty graph. Every operation that changes a status, an edge, or a flag keeps it.

### Status changes to `CLEAN`

Three stores set a node `CLEAN`: in `computeFirst`, in `rerun`, and in `verify` when the node's edges are exhausted.

- `rerun` sets `lastSourceDependency` and `lastDerivedDependency` to `undefined` before it runs the computation, so every derived edge that the node keeps after `trim` was moved or reused by a `readDerived` of this run, and `trim` drops the rest. That `readDerived` pulled the dependency, so by F the dependency was `CLEAN` when read. It is still `CLEAN` when the computation returns. A later read in the same computation can change statuses only by marking, and marking starts at a node that is recomputed or refreshed. Such a node is not `CLEAN`. If it were below an earlier dependency D, C applied to D, which was `CLEAN`, would have failed before this step. So no marking reaches D.
- `computeFirst` does not reset either cursor and does not call `trim`. An `UNCOMPUTED` node N enters `computeFirst` with no edges and with both cursors `undefined`. `createDerivedNode` creates it so, and disposal (`disposeNode` and `disposeMarked` in cleanup.ts) unlinks every edge and resets both cursors before it sets `UNCOMPUTED`. No other code makes a node `UNCOMPUTED`. While the computation of N runs, only `readSource` and `readDerived` called with N as `callingNode` write N's dependency lists or N's cursors. The computation reads only through those two functions with the `callingNode` it receives, and does not keep it (the contract of `createDerivedNode`). A nested computation writes the lists of its own node. `unlinkSourceEdge`, `unlinkDerivedEdge`, `linkSourceEdge`, `linkDerivedEdge`, and `moveBeforeBeyondStop` write lists of dependents and never `nextDependency`. No disposal of N runs inside a computation: `disposeNext`, `disposeAll`, `disposeOlderThanUpdates`, and `disposeIfUnneeded` run outside computations (their contract), and `disposeMarked` runs only from `writeSource`, `endWriteBatch`, and `releaseRetain` (through `flushOrQueue` and `flushOrDisposeMarked` in batch.ts), none of which a computation calls. By induction over N's reads, each cursor is `undefined` while its list is empty and otherwise points at the tail of its list, and every edge in the list was appended in this run. At a read, the cursor is `undefined` and the list is empty, so `next` is `firstSourceDependency` or `firstDerivedDependency`, which is `undefined`; or the cursor is the tail, so `next` is its `nextDependency`, which is `undefined`. The read therefore never takes the reuse branch. It either finds the cursor's edge already on the same dependency and changes nothing, or appends a new edge whose `nextDependency` is `undefined` and moves the cursor to it. When the computation returns, each cursor is `undefined` with its list empty, or is the tail of its list, so `trim` would unlink nothing and store nothing new. No computation throws, so every `computeFirst` returns, every edge N keeps was linked by a `readDerived` of this run, and the argument of the first bullet holds for N.
- `verify`: each edge of the node was either descended into (the dependency was set `CLEAN` by `verify` or recomputed, and the ascent resumed with the next edge) or pulled (by F, the dependency is `CLEAN`). The argument of the first bullet shows that the earlier dependencies stay `CLEAN`. If a pull made the node `DIRTY`, `verify` recomputes the node instead of setting it `CLEAN`.

### Status changes away from `CLEAN`

- `markDirtyQueue` for a write. Its first loop sets each `CLEAN` reader of the source `DIRTY`. `markMaybeDirtyQueue` walks from a lazy one through lazy nodes, sets every `CLEAN` node it meets `MAYBE_DIRTY` without `MARKED_BEYOND`, and goes on through the lazy ones. A one with a callback goes on the flush queue and, when `firstDependent !== undefined` and `firstDependent !== beyondStop`, on `beyond`, and the walk that sets `MARKED_BEYOND` walks edges before `beyondStop`, sets every `CLEAN` node it meets `MAYBE_DIRTY` with `MARKED_BEYOND`, and goes on through it. Each walk stops only at a node that is not `CLEAN`, above which nothing is `CLEAN` by C before the step, or at `beyondStop`, at and after which nothing is `CLEAN` by BS and C. After the step, every node above a node that the step took out of `CLEAN` is not `CLEAN`.
- `markFromChange` after the refresh of a node P with a callback changed its value. P was not `CLEAN` before its refresh, so by C no dependent of P was `CLEAN` then. During P's computation only nodes below P run, so no dependent of P becomes `CLEAN`. So under the contract `markFromChange` finds no `CLEAN` node, and its `CLEAN` case does nothing. Its other branches change `MAYBE_DIRTY` to `DIRTY` or clear `MARKED_BEYOND`, which does not change whether a node is `CLEAN`.
- `markMaybeDirtyDependentsDirty` changes only `MAYBE_DIRTY` to `DIRTY`.
- `clearCallbackIfLast` (retain.ts) runs `markMaybeDirtyQueue` from the node, and its walk through lazy nodes marks the node's dependents as the walk of a write does.
- Disposal sets `UNCOMPUTED` only on a node with no dependents.

### Edge changes

- Only `readDerived` links a derived edge or moves one to another dependency, from the running node, which is not `CLEAN`, to a node that `pull` just made `CLEAN` (F). C constrains only the dependencies of `CLEAN` nodes, so an edge from a node that is not `CLEAN` cannot break it, and the running node becomes `CLEAN` only under the rules above.
- `trim`, `unlinkDropped`, and disposal remove edges. Removing an edge cannot break C.

## Proof of BS

The walk that sets `MARKED_BEYOND` records `stop = marked.beyondStop`, skips the node if `marked.firstDependent === stop`, and otherwise sets `marked.beyondStop = marked.firstDependent` and in the same loop visits every edge from `firstDependent` up to `stop` and sets every `CLEAN` dependent among them to `MAYBE_DIRTY`. Every edge at or after `stop` already had a non-`CLEAN` dependent by BS before the loop, so after the loop every edge from `marked.beyondStop` to the end has a non-`CLEAN` dependent. BS can break only if a dependent whose edge is at or after `beyondStop` becomes `CLEAN`, a `CLEAN` dependent is linked at or after `beyondStop`, or `beyondStop` stops pointing to an edge in the list.

- `linkDerivedEdge` prepends every new or moved edge at `dependency.firstDependent`, strictly before `beyondStop`, so no newly linked edge enters `[beyondStop, undefined)`.
- `unlinkDerivedEdge` advances `dependency.beyondStop = edge.nextDependent` whenever `edge === dependency.beyondStop`, so `beyondStop` always stays in the list or becomes `undefined`, and the suffix only shrinks.
- `moveBeforeBeyondStop(edge)` runs only when `dependency.beyondStop !== undefined`. If `edge === dependency.beyondStop`, it advances `dependency.beyondStop = edge.nextDependent` first; if `edge.previousDependent !== undefined`, it moves `edge` to `dependency.firstDependent`. In every position (head or non-head, before, at, or after `beyondStop`), `edge` ends strictly before `dependency.beyondStop` and the suffix `[beyondStop, undefined)` contains only edges from the previous suffix.
- A dependent becomes `CLEAN` by `computeFirst` or `rerun`, which read each kept derived dependency through `readDerived` (see the proof of C). A new or moved edge was prepended by `linkDerivedEdge`, a reused edge had `moveBeforeBeyondStop` called when `beyondStop !== undefined`, and an adjacent duplicate read kept the edge already placed before `beyondStop` earlier in the same run. By W, every kept edge stays strictly before `beyondStop` until the store of `CLEAN`. Or the dependent becomes `CLEAN` by `verify`, which calls `moveBeforeBeyondStop(edge)` whenever `dependency.beyondStop !== undefined` on every edge it visits before setting the node `CLEAN`. `verify` runs no walk that moves `beyondStop` back, so every edge stays strictly before `beyondStop`.
- `markFromChange` resets `node.beyondStop = undefined`, which makes the suffix empty. Disposal (`disposeNode`) sets `node.beyondStop = undefined` on a node with no dependents.

## Proof of M

M breaks only if a lazy node becomes `DIRTY`, or `MAYBE_DIRTY` without `MARKED_BEYOND`, while a dependent is `MAYBE_DIRTY` with `MARKED_BEYOND`, or if a node with a callback enters one of those two states without going on the flush queue.

- The first loops of `markDirtyQueue` and `markFromChange`, and the walk through lazy nodes of `markMaybeDirtyQueue`, which `markFromChange` runs too, set `CLEAN` to `DIRTY` or to `MAYBE_DIRTY` without `MARKED_BEYOND`, or clear `MARKED_BEYOND`. In each case they go on through a lazy node to its dependents and put a one with a callback on the flush queue. A walk stops at a node that is already `DIRTY`, or `MAYBE_DIRTY` without `MARKED_BEYOND`, whose dependents are in one of those states by M.
- `markMaybeDirtyDependentsDirty` sets a node `DIRTY`. Take the first time this breaks M: it is called for the dependents of a lazy node K whose recompute changed its value (in `recompute`), and one dependent J is `MAYBE_DIRTY` with `MARKED_BEYOND`. K's value changed, so a dependency of K changed since K last ran. If that dependency is a source, the write made K `DIRTY`. If it is a node with a callback whose refresh in the flush changed its value, its `markFromChange` made K `DIRTY`, or `MAYBE_DIRTY` without `MARKED_BEYOND`. If it is a lazy node, or a node with a callback that a pull outside the flush recomputed through `recompute` (the lazy branch of `pullWithCallback`), its `markMaybeDirtyDependentsDirty` set K `DIRTY`, and by the choice of the first break that left M intact. So K was `DIRTY`, or `MAYBE_DIRTY` without `MARKED_BEYOND`, and by M its dependent J was in one of those states, not `MAYBE_DIRTY` with `MARKED_BEYOND`. The break cannot happen.
- The walk that sets `MARKED_BEYOND` sets it only on a `CLEAN` node, and by C every node below a `CLEAN` node is `CLEAN`.

## Proof of I for each path

By C, I holds between steps. For each path:

- Path 1, new edge: the value comes from `pull`. By F the node is `CLEAN`, and by C nothing unrefreshed is below it.
- Path 1, edge reused by position or moved: the same, because `readDerived` pulls before it looks at the edge.
- Path 2: by C.
- Path 3: `verify` set the node `CLEAN` under the rule proved for `verify` in the proof of C, so C holds for it.
- Path 4 during the walk: `refreshQueued` refreshes the node at once, and its computation's reads are path 1. Outside the walk no node is unrefreshed, because a batch body makes no reads (contract), and outside a batch and a flush `batchQueue` is `undefined` (`endWriteBatch` and `flushOrQueue` in batch.ts).
- Path 5: each `pull` in `verify` is path 2, 3, or 4. The descent changes no status before `verify` sets a node `CLEAN`.
- Path 6: `refreshWithCallback` returns `UNCHANGED` before its switch for a node that has no callback. That covers a node whose last `onChange` retain was released after marking put it on the flush queue, a release that the contracts allow inside a batch. Such a node stays `DIRTY` or `MAYBE_DIRTY`, `clearCallbackIfLast` marked its dependents, and a later read recomputes or verifies it as a lazy node. A node that reaches the switch has a callback, so it is retained and never disposed, so the `UNCOMPUTED` case cannot occur. The `CLEAN` case returns no value to a reader, and a later read is path 2.
- Path 7: the value is the result of a rerun whose reads are path 1.
- Path 8: each refresh is path 4 or 6. The order of the walk does not matter for I, because a pull of an unrefreshed node refreshes it at once.
- Path 9: outside a flush no node is unrefreshed. `retainDerivedNode` runs outside flushes (contract). `readDerivedOutsideComputation` inside a flush runs only from an `onChange`, which is path 10.
- Path 10: when `callOnChanges` runs, the walk has reached `flushQueue.length`, so every entry was refreshed or skipped, and no node is unrefreshed. An `onChange` read can recompute lazy nodes (path 4, lazy branch), whose `recompute` calls only `markMaybeDirtyDependentsDirty`, which puts nothing on a flush queue. An `onChange` writes nothing (contract). So no node joins a flush queue while callbacks run.
- Path 11: each read of a nested computation is path 1, with the running node counted as not `CLEAN`. A computation runs only on a node that is `DIRTY` or `UNCOMPUTED`. `computeFirst` runs on an `UNCOMPUTED` node, and `recompute` and `recomputeWithCallback` run on a node that its status or `verify` showed to be `DIRTY`. The node keeps that status until `computeFirst` or `rerun` sets it `CLEAN`. A nested refresh's `markFromChange` can reach the running node N through N's edge from its previous run, and both loops of `markFromChange` leave a `DIRTY` or `UNCOMPUTED` node as it is, so that marking changes nothing on N. N's value is current, because each value it read was current when read and, by the argument for `rerun` in the proof of C, did not change afterwards.
- Path 12: proved under C and BS.

## Change callbacks

### Each `onChange` runs after the flush has refreshed every node on the flush queue

`flush` calls `refreshFlushQueue` and then `callOnChanges`. `refreshFlushQueue` returns only when its index reaches `flushQueue.length`, so every entry, including those appended during the walk, has been refreshed. Path 10 shows that nothing is appended while callbacks run. No flush runs inside another, because no `onChange` writes or ends a batch (contract).

### Each `onChange` runs exactly when its node's value changed in the update

- A node is recorded only when `recomputeWithCallback` returns `CHANGED`, that is, when the rerun's value is not `===` to the previous value, and `refreshQueued` records it on the list of changed nodes.
- Each node with a callback is refreshed with a change at most once per flush. After its refresh it is `CLEAN`, so by C every node below it is `CLEAN`. A change in a flush starts only at a node that is not `CLEAN`, because no write happens during a flush, so nothing below it changes again, nothing marks it again, and no second recompute of it runs. `refreshQueued` therefore records a node on the list of changed nodes at most once per flush without a check. The value that `callOnChanges` passes is therefore the value of that one changed recompute.
- No change is missed. A node with a callback whose value changes in the update has a dependency that changed. Following changed dependencies down reaches a written source or a node with a callback whose refresh changed its value. Both mark with a walk through lazy nodes, and by M that walk reaches the node with a callback and puts it on the flush queue, or the node is a direct reader of the written source and goes on the flush queue in the first loop of `markDirtyQueue`. The refresh walk refreshes it through `refreshWithCallback` and `recomputeWithCallback`, never through `recompute`, because a pull of a node with a callback during the refresh walk goes through `refreshQueued`. After the refresh walk, a node with a callback that is not `CLEAN` is `MAYBE_DIRTY` with `MARKED_BEYOND`. A lazy node below it that is `DIRTY`, or `MAYBE_DIRTY` without `MARKED_BEYOND`, would put it in one of those states by M, so no such node is below it, and its value is current, and an `onChange` read of it verifies it `CLEAN` with no recompute that changes it.
- The first compute of a node calls no `onChange`, because `computeFirst` records nothing, and a node gets a callback only after `retainDerivedNode` pulled it.

## The ascent of `verify` finds the right edge

`verify` pushes an edge on `verifyStack` only when the dependency has more than one dependent at descent time. On ascent, it checks whether `verifyStack` is non-empty and its top edge's `dependency` is the current `node`; if so, it pops that edge, and otherwise it takes `node.firstDependent`.

This finds the exact descent edge into `node` because three properties hold throughout the descent:

1. No node on the descent path gains a dependent before ascent passes it. A node gains a dependent only through `readDerived` during a computation. The computations that run during descent are pulls and recomputes of nodes below the last node of the path. Each derived dependency that a path node read before its edge to the next path node was verified unchanged, and no source that the path node read was written since it last ran, because a write makes each reader of the source `DIRTY`, and every path node is `MAYBE_DIRTY`. Because computations are pure, a path node's computation, run now, would reach the next path node and through the path every node below it; a read of a path node by a node below the path would therefore make a cycle, which the contract excludes.
2. No edge on the descent path is unlinked before ascent passes it. An edge `u -> v` on the descent path is removed only by `readDerived` or `trim` of `u`, or by disposal of `u`. No disposal runs during `verify`, and `u` is `MAYBE_DIRTY` and does not recompute until ascent reaches `u`.
3. Every node appears at most once on the descent path, because the graph has no cycles.

A node `v` on the descent path can still lose another dependent `B` during descent: a `DIRTY` node `B` that read `v` on its previous run can be pulled by a node below `v` if `B` switches branches and drops `v` while the lower node switches branches and reads `B` (an acyclic topology inversion). In that case `v` had more than one dependent when descent entered it (so its descent edge was pushed onto `verifyStack`) and only one dependent when ascent reaches it. By induction over the descent path and (3), the top of `verifyStack` has `dependency === node` if and only if descent pushed an edge for `node`. When descent pushed an edge for `node`, ascent pops it even if other dependents of `node` were unlinked during descent. When descent did not push an edge for `node`, `node` had a single dependent at descent time, gained none by (1), and kept its descent edge by (2), so `node.firstDependent` is that edge.

## Disposal strategies

`disposeOlderThanUpdates` (older-than-updates.ts), through `drainOlderEntries` (age-drain.ts), and `takeUnneeded` and `disposeIfUnneeded` (take.ts) read and change the cleanup queue of cleanup.ts. `disposeAll` and `disposeNext` read no state of theirs. `disposeOlderThanUpdates` also reads `updateCount` (update-counter.ts), which `writeSource` and `endWriteBatch` increment. Q is the invariant of nodes.ts that each node that is not `UNCOMPUTED` and is unneeded is on the cleanup queue or on the marked-unneeded list of the running write, except a node that `readDerived` has brought up to date and not yet linked. With `takeUnneeded`, Q also allows a node that a caller has taken and that has not become needed since.

### Q

Every path that makes a node unneeded while it is not `UNCOMPUTED` queues it: `releaseRetain` and `readDerivedOutsideComputation` (retain.ts), the reuse branch of `readDerived` and `unlinkDropped` (pull.ts), `disposeNode` for each dependency it leaves unneeded, and `disposeMarked`, which disposes each such node or queues it if it is `CLEAN` (cleanup.ts). The strategies keep Q:

- `drainOlderEntries` drops an entry only if its node is needed, is `UNCOMPUTED`, or has a newer entry that the same call keeps or disposes. It disposes only nodes that are unneeded, which makes them `UNCOMPUTED`. Disposing a node removes only edges, so it never makes another node needed and never changes another node's status; every node the call kept for disposal is therefore still unneeded when its turn comes. Every dependency a disposal leaves unneeded is queued by `disposeNode`, and the cascade of the same call disposes it if it is still unneeded and not `UNCOMPUTED`, or drops its entry if it is needed again or already disposed. So when the call returns, every node that it left unneeded is `UNCOMPUTED`, and no entry above the marker remains from the call. With a budget, a drain that runs out of time disposes fewer nodes: every old entry it kept and did not dispose stays queued, and every entry its disposals queued that the cascade did not reach stays queued, at the front. Their nodes are unneeded and on the queue, so Q holds.
- `takeUnneeded` drops the entries of needed and `UNCOMPUTED` nodes, and hands the others to the caller, which the extended Q allows.
- `disposeIfUnneeded` disposes only an unneeded node, as `disposeNode` does in `disposeNext`.

A dropped entry of a needed node is safe because Q asks nothing of a needed node, and the path that makes it unneeded again queues it again.

### `SCAN_SEEN` is free during `drainOlderEntries`

Claim: no node has `SCAN_SEEN` (2) outside a call of `drainOlderEntries`, which `disposeOlderThanUpdates` calls, and while a call runs, only that call reads or writes the bit. `disposeOlderThanUpdates` does not touch `traversalFlags` itself.

- No other code reads the bit. The other writes of `traversalFlags` are `|=` and `&= ~` of `MARKED_BEYOND` (marking.ts), which keep every other bit. `createDerivedNode` sets `traversalFlags` to 0 on a new node. `disposeNode` and `disposeMarked` do not write `traversalFlags`.
- Inside the call, the first loop sets the bit on a node only when it keeps an entry of that node, and keeps an entry only of a node that does not have the bit, so each node that has the bit afterwards has exactly one kept entry, in the range `[write, length)`. The second loop visits that range and clears the bit on each node in it. The two loops call no function and run no code of the caller, so nothing else runs between the first set and the last clear. The disposals start after the second loop.
- By induction over calls, starting from `traversalFlags` 0 on every node, no node has the bit when a call starts or after it returns.

### The update boundaries of `disposeOlderThanUpdates`

An update is a call of `writeSource` or `endWriteBatch` that reaches `endUpdate` (batch.ts) with the batch depth 0 and no flush running, the condition under which `scheduleIfOutermost` calls `scheduleIfPending`. `endUpdate` increments `updateCount` there, once per update. A `writeSource` that returns before marking is not an update. A drain is a call of `disposeOlderThanUpdates`. The true update age of an entry is the number of updates that ended after it was queued. The count an entry carries is the value of `updateCount` at the first drain after it was queued, and its judged age is the current `updateCount` minus that count. Updates that end after the entry was queued and before that drain are not in its judged age, so the judged age is the true age minus the number of those updates: short by at most the number of updates between its enqueue and the next drain, never longer. The age rule applies to the entries that releases, unlinks, and top-level reads queue. An entry that a drain's own disposals queue is a cascade entry: the drain that queued it disposes its node in the same call if the node is still unneeded, whatever `minAge` is, and drops it otherwise.

Claim U: whenever `boundaryCount > 0` and the queue holds this strategy's `marker` at index `positions[boundaryCount - 1]`, the positions are positive and non-decreasing, the update counts are increasing, and every entry below `positions[i]` and at or above `positions[i - 1]` (0 for `i` = 0) was queued before a drain at which `updateCount` was `updates[i]`, so its true age is at least the current count minus `updates[i]`. Every entry above the marker was queued after the last drain, so it is judged 0. A call that finds `boundaryCount` 0 or the marker missing judges every entry 0. A drain cut off by its budget can leave one more kind of segment, the cascade segment: the first segment, with count `-Infinity`, holding the entries that its disposals queued and its cascade did not reach. Its entries are exempt from the age rule, as cascade entries are when no budget stops the cascade, and `now - (-Infinity)` makes them eligible at every `minAge`. Each of their nodes had no other entry when the drain ended, because it was needed at the scan, by the dependent whose disposal released it, so the scan dropped its entries; an entry queued after the drain is appended behind the segment and is newer. Every other entry is in an age segment, whose judged age is at most the true age.

`marker` is an `UNCOMPUTED` node that no computation reads and no caller holds, so no path passes it to `addToCleanupQueue`, and only `disposeOlderThanUpdates` puts it on the queue. `disposeNext` and `disposeAll` skip an `UNCOMPUTED` node, `takeUnneeded` filters it out, and `drainOlderEntries` drops it. A reset judges entries younger, never older.

Each operation that changes the queue keeps U:

- An enqueue appends at index `length`. While the marker is in the queue at the last boundary, that boundary is less than `length`, so the new entry is above the marker and judged 0. No other entry moves.
- `disposeNext` and `disposeAll` remove entries from the end, and `takeUnneeded` removes all of them. An entry below the marker can be removed only after the marker, so while the marker is still at the last boundary, every entry below it is where the last drain left it, in the same segment, and its true age has not decreased. Once the marker is removed, it never returns, so the next call finds it missing.
- A comparison of the queue length with the last boundary would not be enough: after a `disposeAll` and enough new entries, the length exceeds the last boundary again, and new entries below it would be judged old. The marker detects this, because only a removal of the marker lets the queue shrink below the boundary.
- An update changes no position and no count. It increments `updateCount`, which raises every judged age by one and every true age by one.
- `disposeOlderThanUpdates` itself, below.

- The eligible end `E` is `positions[i]` for the largest `i` whose count is at least `minAge` updates behind the current count, and 0 when there is none (`length` when `minAge` is 0 or less). The counts increase with `i`, so every entry below `E` is in a segment at least `minAge` updates old, and by U its true age is at least `minAge`.
- `drainOlderEntries` keeps the young entries in their order and maps each position `p` to the number of kept young entries below `p`, so an entry stays in a segment with the same count. Positions that become 0 or less are removed with their counts. The rest stay positive and non-decreasing, and their counts stay increasing.
- With a budget, the first disposal needs no check, and each later disposal, of an old entry or in the cascade, first checks the budget and stops the drain if it ran out. Let K be the kept entries, O of them old, D of the old ones disposed, and C the cascade entries not reached. The queue then holds, oldest first, the C cascade entries, the O - D old entries not disposed, the K - O young entries, and the marker. Each old position `p` maps to C plus the kept entries below `p` minus D. The old entries keep their order, so a position that cut through them still cuts them at the same entry, with the same count, and the O - D remaining old entries keep their judged age, which by U is at most their true age. Positions at C or less are removed, and when C is more than 0, a first boundary at C with count `-Infinity` is added. The counts stay non-decreasing: `-Infinity`, then the old counts in order, then the current count.
- The call then appends a boundary at the number of kept young entries with the current count, because the entries above the old marker were queued before this drain, and puts the marker there. If the last remaining boundary already has the current count, no update ended since that drain, so the two segments have the same count and the call moves that boundary instead, which keeps the counts increasing and bounds the arrays by one boundary per distinct count. The entries that the disposals queue are disposed or dropped by the cascade of the same call, so none of them is left above the marker. When no young entry is kept, the call sets `boundaryCount` to 0 and puts no marker, so the queue never holds only the marker, and an enqueue onto a queue that was emptied still calls `schedule`.

### Schedule calls after `disposeOlderThanUpdates`

Claim S: after a call of `disposeOlderThanUpdates` that returns more than 0, pico-js calls `scheduler.schedule` exactly once at the end of the first outermost operation that follows, and not before it, so a scheduler that drains once per call never drains while the app makes no call into pico-js, and drains at most once more per burst of calls than the updates require.

- `scheduleStatus` (cleanup.ts) becomes pending in two places: `addToCleanupQueue`, when the queue was empty, and `requestSchedule`, which `disposeOlderThanUpdates` calls when it returns more than 0 and `disposeIfUnneeded` calls when it moves the queue from empty to non-empty. It becomes not pending in `clearSchedulePending`, which `scheduleIfPending` (schedule.ts) calls right before the call of `schedule`, which `drain` (schedule.ts) calls before continuing a cut-off drain, and which `takeUnneeded` and `disposeOlderThanUpdates` call when they empty the queue, and in `disposeNext` when it leaves the queue empty, and in `disposeAll`.
- Only `scheduleIfPending` calls `schedule`, and under the contracts it runs only at the end of an outermost operation: `writeSource` and `endWriteBatch` through `endUpdate`, `releaseRetain` through `scheduleIfOutermost`, `readDerivedOutsideComputation` through `scheduleIfNotFlushing` (batch.ts), and `retainDerivedNode` directly (retain.ts), each when no batch is open and no flush runs. No timer or callback of pico-js calls it: the default scheduler's callbacks call `disposeOlderThanUpdates`, which does not call it.
- So between the drain and the next outermost operation, nothing calls `schedule`. That operation finds the status pending, calls `schedule` once, and clears it. Later operations call `schedule` again only after another drain that leaves entries, or after an enqueue onto an empty queue, which calls it under the rule that holds without `disposeOlderThanUpdates`.
- The drain itself is not an outermost operation and does not call `scheduleIfPending`, so it never calls `schedule` from inside the scheduler.
- A drain that empties the queue calls `clearSchedulePending`, as `disposeAll`, `disposeNext`, and `takeUnneeded` do when they empty it, so no schedule call is left pending for an empty queue.
- The default scheduler enforces single-flight (`defaultScheduleStatus` in schedule.ts), skips empty queues in `drain`, and continues after a cut-off by clearing the pending schedule call and calling `defaultSchedule` directly. A drain sets `cutOff` (age-drain.ts) only when it skipped a disposal for its budget, which requires that it made at least one disposal first. The default then requests one more idle callback or `setTimeout` task, and makes no request otherwise, so a drain that leaves only young entries waits for the re-arm. Each drain in a chain of continued callbacks disposes at least one node, unless it finds no eligible entry, and then it is not cut off and the chain ends. Each node is disposed at most once in the chain, because disposal makes it `UNCOMPUTED` and only a computation can make it `CLEAN` again. So a chain has at most E + R + 1 callbacks, where E is the number of eligible entries left at the cut-off and R the number of nodes that the chain's disposals release into its cascades. With R = 0 and no reset of the boundaries in between, the bound is E: then every callback in the chain disposes at least one of the E nodes, and the one that disposes the last of them is not cut off. The chain needs no call into pico-js and runs on the idle callbacks or tasks it requests, but each of them disposes a node, so it does not poll.

### Taken nodes

A node that `takeUnneeded` returns was unneeded and not `UNCOMPUTED` at the take. It keeps its value, its status, and its edges, and pico-js holds no entry for it. The caller may read it, retain it, and pass it to `disposeIfUnneeded`, outside write batches, computations, and change callbacks. A node that becomes needed while the caller holds it is an ordinary needed node: `disposeIfUnneeded` returns `false` for it and changes nothing, and the release or unlink that makes it unneeded again queues it again. A write that marks it while it is unneeded disposes it through `disposeMarked`, after which `disposeIfUnneeded` returns `false`. A taken node that never becomes needed again, and that the caller never passes to `disposeIfUnneeded`, stays cached with its value and edges. That keeps every result correct, because a cached node is brought up to date by every read, but its memory is not freed. `disposeIfUnneeded` disposes only a node with no retain and no dependent, so it keeps "Disposal sets `UNCOMPUTED` only on a node with no dependents" above.

## Outside the contract

The [README](../README.md#contracts-for-correctness) describes known consequences of violating a contract. Once an exception escapes into pico-js, the engine state is unspecified. Three of the documented failure modes follow directly from the code.

- A write inside an `onChange` to a source that a node with a callback depends on reaches `flushOrQueue` (batch.ts) with no batch open, which calls `flush` without looking at the flush state. The nested `flush` refreshes its flush queue, then its `callOnChanges` starts at index 0 of the list of changed nodes. The outer `callOnChanges` cleared that entry before it called the running `onChange`, and `changedCount` is still the outer count, which is at least 1, so the nested loop reads `value` of `undefined` and throws a `TypeError`. A write to a source that no node with a callback depends on returns from `markDirtyQueue` with no flush queue, so `flushOrDisposeMarked` only disposes the unneeded nodes it marked.
- A read inside a write batch reaches `pullWithCallback` with `refreshQueue === undefined`, so it recomputes a node on the flush queue through `recompute`, which leaves it `CLEAN`. `refreshWithCallback` then returns `UNCHANGED` for it. The nodes that marking left above it with `MARKED_BEYOND` are on no flush queue, because only its refresh in the flush would have put them there through `markFromChange`, so the flush calls none of their callbacks either. If the recompute changed the value, `markMaybeDirtyDependentsDirty` sets its direct dependents among them `DIRTY`. Every marking walk stops at a `DIRTY` node without putting it on a flush queue (the `DIRTY` arms of `markDirtyQueue`, `markMaybeDirtyQueue`, and `markFromChange`), so a later write that reaches such a node with a callback neither refreshes it nor calls its callbacks. A pull brings it up to date: a read, which goes through `recompute` and calls no callback, or, in a later flush, the refresh of a node with a callback above it that the write reached through another path, which calls its callbacks.
- A computation that reads its own node, or a node above it, pulls a node that is not `CLEAN` (by C, with the running node counted as not `CLEAN`), and that pull reaches the running node's computation again, so the recursion does not end.
