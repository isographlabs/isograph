# Pico versus a static-deps Pico

Status: speculative. Nothing here is planned or built.

This doc compares Pico (`libs/pico-js`), where a derived node's dependencies are whatever its computation read on its last run, with a static-deps engine, where each node's dependencies are fixed when the node is created, as a load plan already fixes them (`parentRecord` and `selects`, `libs/isograph-runtime/src/loadPlan.ts`). It builds on `refactors/past/runtime/construction.md`, `loadPlan.ts`, `demos/presidents/src`, and the [earlier Pico cell design](https://github.com/isographlabs/isograph/blob/6437186b4a/refactors/pending/runtime/mutable-state.md). References to `mutable-state.md` below refer to that revision.

Upstream isograph has no dependency graph. The reader walk records every record it visits (`../isograph/libs/isograph-react/src/core/read.ts:155-158`), and `callSubscriptions` re-reads each fragment subscription whose visited records overlap the records a response wrote (`core/subscribe.ts:63-109`). Upstream dependencies are therefore read-time dependencies at record granularity.

Measurements cited below come from `../pico/plan-iso/pico/` and `../pico/pico-js-artifacts/results/`. The heap figures were measured for this doc (method under "Memory").

## The two shapes

```ts
// from demos/presidents/src/User.tsx (sketch, not built): Avatar's plan node as a Pico derived node. Each read links
// an edge, which the next run reuses by position (libs/pico-js/src/graph/read.ts).
const avatar = createDerivedNode((caller) =>
  Avatar({ data: { avatarUrl: readDerived(caller, avatarUrlNode) }, parameters: {}, self: readDerived(caller, userNode) }),
);
```

```ts
// from libs/isograph-runtime/src/planPropagation.ts (sketch, not built). Static deps for a load plan. The compiler emits
// the dependents of each node once per plan; every instance of the plan shares them. Index order is already a
// topological order, because a node refers only to earlier nodes (loadPlan.ts, LoadPlan).
export type PlanDependents = {
  /** Node i's dependents are dependents[start[i]] up to dependents[start[i + 1]]; each is greater than i. */
  readonly start: Int32Array;
  readonly dependents: Int32Array;
};

const CURRENT = 0;
const INVALID = 1;

/** One constructed instance of a plan: what loadEntrypoint's `values` and `cleanups` are today, plus one byte per node. */
type PlanInstance = {
  readonly values: unknown[];
  readonly cleanups: CleanupFn[];
  readonly state: Uint8Array; // CURRENT or INVALID
};

/** Reconstructs each invalid node from `from` on, in index order. A node whose new value is `===` its old one invalidates nothing. */
function propagate(plan: LoadPlan, deps: PlanDependents, instance: PlanInstance, from: number, variables: Variables): void {
  for (let index = from; index < plan.length; index += 1) {
    if (instance.state[index] === CURRENT) continue;
    instance.state[index] = CURRENT;
    const previous = instance.values[index];
    instance.cleanups[index]();
    const [value, cleanup] = constructNode(plan, instance.values, index, variables); // loadEntrypoint's loop body
    instance.values[index] = value;
    instance.cleanups[index] = cleanup;
    if (value === previous) continue;
    for (let edge = deps.start[index]; edge < deps.start[index + 1]; edge += 1) {
      instance.state[deps.dependents[edge]] = INVALID;
    }
  }
}
```

The sketch needs no read tracking, no heights, no `MAYBE_DIRTY`, no verification walk, and no cleanup queue. One forward pass from the lowest invalid index is glitch-free, because every input of a node is final before the pass reaches the node. The sketch cleans up a node before the nodes that depend on it, which reverses `loadEntrypoint`'s cleanup order; a real version would first clean up every node the pass will reconstruct, in reverse index order.

## 1. What static deps buy

### Read tracking

`readSource` stores `dependentsStatus`, loads the edge cursor, compares the edge's dependency, and stores the cursor (`libs/pico-js/src/graph/read.ts:763-801`); `readDerived` does the same plus a `firstKnownMarkedDependentEdge` check. With a stable read set this is all v0 pays: the operation counts in `pico-js-performance.md` (Operation counts) show 0.0 million edge-list operations for the current engine's lineage on every stable-dependency workload. The per-read cost is small in absolute terms: a whole update with four tracked reads took 22.7 ns (`failed-experiments.md`, deferred reads).

The only measurement of declared dependencies is draft #1029 (`../pico/pico-js-artifacts/results/dependency-arrays/specialized/summary.txt`). It put `reads`/`mayRead` on top of v0's scheduler and edges, so it measures the declared API running on v0's engine; no engine without tracking was built. Each figure below is how much longer the declared version took than inline reads, with the recorded interval:

- On 1, 4 and 16 fixed sources it took +1.7% (-4.2 to +7.1), -0.2% (-2.0 to +1.4) and -8.1% (-9.9 to -6.1).
- On a 12-node derived chain it took +39.3% (+37.8 to +41.0), on conditional reads through `mayRead` +27.6% (+23.2 to +32.3), and on a projection with 100 subscribers +4.9% (+4.3 to +5.5).

The best measured gain from skipping per-read bookkeeping is 8% at 16 fixed inputs. An engine with no edge objects at all would do better on that case; nobody has measured one.

### Memory

The measurement used Node 24.18 (no pointer compression; Chrome compresses pointers, which roughly halves these sizes), the production build, 200,000 retained nodes, and `heapUsed` after two forced collections. Three runs gave identical figures. A source node takes 56 B. A derived node with its closure takes 224 B before its first run. Each edge a run links, to a source or to a derived node, takes 64 B.

Static edges live once per plan in `PlanDependents`, so a plan instance pays one value slot and one state byte per node and nothing per edge. The friend item plan (`demos/presidents/src/__isograph/User/friends/load_plan.ts`) has 5 nodes and 7 edges (4 `parentRecord`, 3 `selects`). As Pico nodes, one friend costs about 5 × 224 + 7 × 64 = 1,568 B on Node; as a static instance it costs a 5-slot array and 5 bytes. That difference scales with list length and with pagination.

### Order and heights

Index order is free and fixed, so a static plan needs no height field and no raise. Pico v0 needs no heights either: it marks, then pulls, and verification in read order gives glitch-freedom. Heights paid only for an eager ordered flush: N1 saved 9.4% on the 1,000-reader cutoff and cost 26.4% on creating and releasing 100 observers; an earlier ordered flush saved about 95% on a 100-node eager chain and cost 41% on the same churn (`failed-experiments.md`, Scheduling).

### Engine size

Pico's `src` is 2,152 lines (1,191 in `graph/`). The sketch above, plus `constructNode` extracted from `loadEntrypoint`, is about 30 lines.

## 2. What static deps cost

### Conditional and data-dependent reads

Of the three derived cells in `mutable-state.md`, one has a fixed read set:

```ts
// from refactors/pending/runtime/mutable-state.md (demos/presidents/src/friends.tsx, User.tsx)
derivedDisposable(() => [...record.json().friendIds, ...pages().flat()]); // ids: always json, pages. Static.
derivedDisposable(() => {
  const loaded = state(); // hasBeenFriendedInSession: the second cell's identity is data, known only once the record loads
  return loaded.kind === 'Ok' && loaded.value !== null && loaded.value.hasBeenFriendedInSession();
});
derivedDisposable(() => list.items().filter(({ value }) => value.hasBeenFriendedInSession()).length); // friendedCount: one read per item
```

A static engine expresses the second as a bind (a node whose value is a node) and the third as a list join, as `../pico/plan-iso/pico/pico-js-dependency-arrays.md` (Joins) designs them. Each costs one or two extra nodes, a height raise when the target is taller, and an API the user writes by hand. #1029's conditional case, the cheapest of these forms, was 27.6% slower than v0.

### User-written computations outside the plan

Cells are created in field bodies at run time. The compiler sees `selects`; it does not see what a field body's derived cell reads. Declaring those reads is a hand encoding plus a lint rule (`../pico/plan-iso/pico/future-improvements.md`, "a lint rule that enforces hoisted dependency declarations"), and an undeclared read is either stale or needs the A9 fallback.

### Item plans

A list field constructs one plan instance per key at run time (`keyedItems`, mutable-state.md decision 9). The edge from the list's keys to its instances, and from the instances to the list's value, appears and disappears with the data. No plan fixes it.

### Mutable cells and subscriptions

`keyedCells` and `acquireUser` create sources at run time, and `useCell` subscribes at mount. Both are runtime-created nodes with runtime-created dependents. A static engine handles a source fine; it cannot know at creation which derived cells will read it.

### Equality cutoffs

The forward pass supports a `===` cutoff per node (the `continue` in `propagate`). In a plan it almost never fires: fields return fresh `PromiseWrapper`s, components and selection-set objects, and `FieldInput` has no `previous`. A reconstructed node therefore invalidates every node after it on its path to the entrypoint's field, and the components on that path change identity. This is the reason mutable-state.md decision 3 holds construct-once.

## Is iso already static?

The user's claim is that a field's data is its whole selection set, read unconditionally because fragments are materialized, so iso already has static deps. Getters are the stated exception.

At plan granularity it holds. `loadEntrypoint` builds `data` from every select before it calls the field and passes `self` whether the field reads it or not (`loadPlan.ts`, `selectionData`, `earlierValue`). A field cannot read a subset of its selection set, so read-time edges between plan nodes would equal the static edges on every run.

It does not hold for anything that changes after construction, because every such value sits behind a container the field reads later:

- Getters (`refactors/past/runtime/fragment-getters.md`, parked) would make plan reads conditional. The construction model materializes, so this exception does not apply today.
- For a `PromiseWrapper` input, the plan edge carries the wrapper, whose identity never changes. `readPromise` in render or a `chainDisposable` continuation reads its content later. Settling is not a write (mutable-state.md decision 5), so no edge of either kind carries it.
- For a cell, the field receives a `Source` or `Derived`. The reads happen later inside Pico computations and depend on values (the two examples above).
- For a component input, the field calls the component in render, and React tracks what that render reads.

The plan's edges are static because they carry no change. Every input whose value changes is read through a container, later, and often conditionally.

## 3. Hybrids

### Static heights from the plan, read-time edges for invalidation

The user proposed this hybrid. Its two halves apply to disjoint nodes. Plan nodes read every select unconditionally, so a read-time edge set equals the static one; tracking them costs the per-read bookkeeping and 64 B per edge per instance and records nothing new. The nodes whose read-time edges differ from any declaration are the cells, and cells have no plan index, so they get no static height. Plan indexes also stop being heights across plan instances: an item instance's nodes sit after the list field's inputs and before its value, so a height for them is a pair (instance depth, index) or a raise. Finally, v0 needs no heights; the measured gains from heights came with 26% to 41% churn costs. The hybrid reduces to the next one.

### Static edges from the plan, dynamic edges inside a node

This is mutable-state.md as written: the plan is static and constructed once, and fields build Pico cells with read-time edges. Plan edges carry no change, so the static half needs no engine at all today.

### Per-plan static graphs linked dynamically

`keyedItems` already does this: each item is a plan instance, and a Pico derived cell over the keys links them. Pagination appends keys, so loading a page is a write to that one link.

### Which shape fits each part

- The load plan model has static edges in a fixed order, and needs no engine while construct-once holds.
- Mutable state needs dynamic edges, because two of its three derived cells read data-dependent sets.
- Store integration (`refactors/past/runtime/store-integration.md`) did not exist when this was written. If it holds that a store change destroys and re-calls constructors, plan edges start carrying change, and the static forward pass above is the propagator. A schema field that reads store records follows links, and the links it follows depend on data, so record reads stay read-time dependencies, as upstream's visited-record sets are.
- Pagination uses per-plan static graphs linked dynamically, through `keyedItems`.
- Parameters (`refactors/past/runtime/parameters-and-context.md`) did not exist when this was written. A plan instance's variables are fixed by `loadEntrypoint(plan, variables)`, so a changed variable produces a new instance under a new key and adds no edge.

## 4. Held position

- Pico stays dynamic. No static-deps Pico is built. The values that change in i2 are cells, and two of the three in the mutable-state demo read data-dependent sets; the static encoding of those needs joins, and the only measurement of declared reads on conditional and chained graphs was 28% and 39% slower. The best measured static gain was 8% at 16 fixed inputs.
- Plan nodes are never Pico derived nodes, with static or dynamic edges. This is a correctness constraint. A field constructor starts fetches and returns a cleanup; a Pico computation must be pure (`libs/pico-js/docs/contracts.md`), Pico reruns it on any input change, and Pico disposal drops a cached value without calling anything (`libs/pico-js/docs/disposing-nodes.md`). A plan node in Pico would refetch on rerun and leak its cleanup on disposal.
- If store integration makes plan edges carry change, propagation is the static forward pass over compiler-emitted `PlanDependents`, outside Pico. Every plan read is unconditional, so tracking buys nothing there, and static edges save 64 B per edge per instance plus the Pico node per plan node.
- The static-heights, read-time-edges hybrid is rejected for the reasons in section 3: its halves cover disjoint nodes, and v0 needs no heights.

## Experiment that would confirm it

One command, in the style of #1029's harness and `../pico/pico-js-artifacts/results/batch-cutoff32/METHODS.md`: fresh-process pairs in alternating order, outputs verified equal before timing, paired 95% intervals, and counters for recomputes, edge links and unlinks. Engine A is v0 at the current `libs/pico-js`. Engine B is `propagate` over `PlanDependents`. Engine C is the dependency-arrays design (`reads`, `mayRead`, bind, list join) on #1029's branch.

1. The first case constructs and tears down K = 10, 100 and 1,000 instances of the friend plan, on A (one Pico derived node per plan node, reading its selects and parent) and on B, and records time and retained heap. The held position predicts that B saves about 1.5 KB per instance on Node and constructs faster.
2. The second case writes node 0 of one instance and propagates, with and without a `===` result at node 1, on A and B. The held position predicts B no slower, and equal work in the cutoff variant.
3. The third case runs the mutable-state cells with N = 10, 100 and 1,000 rows on A and C: it flips one row's flag with `friendedCount` observed, appends a page of 2 ids, and loads a row whose user was already friended. The held position predicts no replicated C win of 5% or more.

Case 3 decides whether Pico stays dynamic. Cases 1 and 2 decide the propagator only if store integration makes plan edges carry change.
