import { engineCounters } from './counters';
import {
  adjustHeights,
  heapHasHeightIn,
  isOnHeap,
  removeFromHeap,
  removeMinFromHeap,
} from './heap';
import { markDependents, markMaybeDirtyDependentsDirty } from './marking';
import {
  becomeNecessary,
  loseNecessaryDependent,
  pendingMark,
  settlePending,
} from './necessity';
import {
  type MAYBE_DIRTY,
  type CLEAN,
  type DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY,
  type DIRTY,
  type OBSERVED,
  type ON_CHANGE_QUEUED,
  type UNCOMPUTED,
  type WALK_VISITED,
  type CallingNode,
  type DerivedNode,
  type MutableDerivedNode,
  type MutableEdge,
  type MutableSourceNode,
  type SourceNode,
} from './nodes';
import { addToCleanupQueue } from './cleanup';
import { linkEdge, unlinkAll, unlinkEdge } from './edges';

/**
 * Returns the value of `source` and records it as a dependency of
 * `callingNode`.
 *
 * Contract: called only while the computation of `callingNode` runs.
 */
export function readSource<TValue>(
  callingNode: CallingNode,
  source: SourceNode<TValue>,
): TValue {
  const mutableCallingNode = callingNode as MutableDerivedNode<unknown>;
  const mutableSource = source as MutableSourceNode<TValue>;
  // A write records that every node in the source's dependents list is
  // `DIRTY`, so the next write skips marking. The calling node is `CLEAN` in
  // that list once this computation finishes, so the read clears the record.
  mutableSource.dependentsStatus =
    0 satisfies typeof DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY;
  const last = mutableCallingNode.lastSourceDependency;
  const next =
    last === undefined
      ? mutableCallingNode.firstSourceDependency
      : last.nextDependency;
  if (next !== undefined) {
    if (next.dependency !== mutableSource) {
      unlinkEdge(next);
      next.dependency = mutableSource;
      next.nextDependent = undefined;
      linkEdge(next);
    }
    mutableCallingNode.lastSourceDependency = next;
  } else if (last === undefined || last.dependency !== mutableSource) {
    const edge: MutableEdge<MutableSourceNode<unknown>> = {
      dependency: mutableSource,
      dependent: mutableCallingNode,
      nextDependency: undefined,
      previousDependent: undefined,
      nextDependent: undefined,
    };
    linkEdge(edge);
    if (last === undefined) {
      mutableCallingNode.firstSourceDependency = edge;
    } else {
      last.nextDependency = edge;
    }
    mutableCallingNode.lastSourceDependency = edge;
  }
  return mutableSource.value;
}

/**
 * Brings `node` up to date, returns its value, and records it as a dependency
 * of `callingNode`.
 *
 * A necessary calling node first makes an unnecessary `node` necessary, then
 * reads it as a necessary node (`readNecessary`), and after linking the edge
 * raises itself above `node` if it is not above it.
 *
 * Contract: called only while the computation of `callingNode` runs.
 */
export function readDerived<TValue>(
  callingNode: CallingNode,
  node: DerivedNode<TValue>,
): TValue {
  const mutableCallingNode = callingNode as MutableDerivedNode<unknown>;
  const mutableNode = node as MutableDerivedNode<TValue>;
  const necessary = mutableCallingNode.height >= 0;
  let value: TValue;
  if (necessary) {
    if (mutableNode.height < 0) {
      becomeNecessary(mutableNode as unknown as MutableDerivedNode<unknown>);
    }
    value = readNecessary(mutableNode);
  } else {
    value = pull(mutableNode);
  }
  const last = mutableCallingNode.lastDerivedDependency;
  const next =
    last === undefined
      ? mutableCallingNode.firstDerivedDependency
      : last.nextDependency;
  if (next !== undefined) {
    if (next.dependency !== mutableNode) {
      const previousDependency = next.dependency;
      unlinkEdge(next);
      next.dependency = mutableNode;
      next.nextDependent = undefined;
      linkEdge(next);
      if (necessary) {
        mutableNode.necessaryDependents += 1;
        loseNecessaryDependent(previousDependency);
      }
      if (
        previousDependency.firstDependent === undefined &&
        previousDependency.firstRetain === undefined
      ) {
        addToCleanupQueue(previousDependency);
      }
    }
    mutableCallingNode.lastDerivedDependency = next;
  } else if (last === undefined || last.dependency !== mutableNode) {
    const edge: MutableEdge<MutableDerivedNode<unknown>> = {
      dependency: mutableNode,
      dependent: mutableCallingNode,
      nextDependency: undefined,
      previousDependent: undefined,
      nextDependent: undefined,
    };
    linkEdge(edge);
    if (last === undefined) {
      mutableCallingNode.firstDerivedDependency = edge;
    } else {
      last.nextDependency = edge;
    }
    mutableCallingNode.lastDerivedDependency = edge;
    if (necessary) {
      mutableNode.necessaryDependents += 1;
    }
  }
  if (necessary && mutableNode.height >= mutableCallingNode.height) {
    adjustHeights(
      mutableNode as unknown as MutableDerivedNode<unknown>,
      mutableCallingNode,
    );
  }
  return value;
}

/** Brings `node` up to date and returns its value. */
export function pull<TValue>(node: MutableDerivedNode<TValue>): TValue {
  if (node.height >= 0) {
    return readNecessary(node);
  }
  switch (node.status) {
    case 3 satisfies typeof CLEAN:
      return node.value;
    case 1 satisfies typeof DIRTY:
      return recompute(node);
    case 2 satisfies typeof MAYBE_DIRTY:
      return verify(node) === (1 satisfies typeof DIRTY)
        ? recompute(node)
        : node.value;
    case 0 satisfies typeof UNCOMPUTED:
      return computeFirst(node);
  }
}

/**
 * The height the flush is recomputing: the height of the node the flush took
 * from the recompute heap last. 0 outside a flush.
 *
 * Internal invariant: while the flush recomputes at height `flushHeight`,
 * every necessary node lower than `flushHeight` that is not on the recompute
 * heap has its final value for the flush, and a node lower than `flushHeight`
 * is on the heap only while the read that made it necessary runs.
 */
let flushHeight = 0;

/**
 * Returns the value of the necessary `node`, after a limited walk from it if
 * the node is on the recompute heap or a node on the heap may be below it:
 * one with a height from `flushHeight` to one less than the node's.
 */
function readNecessary<TValue>(node: MutableDerivedNode<TValue>): TValue {
  const mutableNode = node as unknown as MutableDerivedNode<unknown>;
  if (
    isOnHeap(mutableNode) ||
    heapHasHeightIn(flushHeight, mutableNode.height - 1)
  ) {
    limitedWalk(mutableNode);
  }
  return node.value;
}

/**
 * The edges a running limited walk descended through, from the root of the
 * outermost walk, and the nodes the running walks visited. Internal
 * invariant: the entries past each count are `undefined`.
 */
const walkStack: Array<MutableEdge<MutableDerivedNode<unknown>> | undefined> =
  [];
let walkStackCount = 0;
const walkVisited: Array<MutableDerivedNode<unknown> | undefined> = [];
let walkVisitedCount = 0;
let walkDepth = 0;

function visit(node: MutableDerivedNode<unknown>): void {
  if (PICO_COUNT) {
    engineCounters.limitedWalkNodes += 1;
  }
  node.flags |= 4 satisfies typeof WALK_VISITED;
  walkVisited[walkVisitedCount] = node;
  walkVisitedCount += 1;
}

/**
 * Recomputes each node on the recompute heap below `root`, and `root`, in post
 * order: it descends into each derived dependency that it has not visited and
 * that is on the heap or at least `flushHeight` high, and recomputes a node on
 * the heap after every dependency it descended into. A change puts the
 * changed node's necessary dependents on the heap, and the walk reaches those
 * below `root` after the changed node. Afterwards `root` and every node below
 * it hold their final values for the flush.
 *
 * Internal invariant: a node the running walks visited is final or is on the
 * path from the root of a running walk to the node that walk is at. A
 * computation that a walk runs reads only nodes below the node it recomputes,
 * so a walk inside it meets no node on a path, and skipping a visited node
 * skips only final nodes.
 */
function limitedWalk(root: MutableDerivedNode<unknown>): void {
  if (PICO_COUNT) {
    engineCounters.limitedWalks += 1;
  }
  walkDepth += 1;
  const base = walkStackCount;
  if ((root.flags & (4 satisfies typeof WALK_VISITED)) === 0) {
    visit(root);
  }
  let node = root;
  let edge = root.firstDerivedDependency;
  while (true) {
    if (edge !== undefined) {
      const dependency = edge.dependency;
      if (
        (dependency.flags & (4 satisfies typeof WALK_VISITED)) === 0 &&
        (isOnHeap(dependency) || dependency.height >= flushHeight)
      ) {
        visit(dependency);
        walkStack[walkStackCount] = edge;
        walkStackCount += 1;
        node = dependency;
        edge = dependency.firstDerivedDependency;
        continue;
      }
      edge = edge.nextDependency;
      continue;
    }
    if (isOnHeap(node)) {
      removeFromHeap(node);
      recomputeNecessary(node);
    }
    if (walkStackCount === base) {
      break;
    }
    walkStackCount -= 1;
    const up = walkStack[walkStackCount]!;
    walkStack[walkStackCount] = undefined;
    node = up.dependent;
    edge = up.nextDependency;
  }
  walkDepth -= 1;
  if (walkDepth === 0) {
    clearWalkVisited();
  }
}

function clearWalkVisited(): void {
  for (let index = 0; index < walkVisitedCount; index += 1) {
    walkVisited[index]!.flags &= ~(4 satisfies typeof WALK_VISITED);
    walkVisited[index] = undefined;
  }
  walkVisitedCount = 0;
}

/**
 * Recomputes the nodes on the recompute heap in order of height, and records
 * each node with a callback whose value changed for its `onChange`.
 */
export function runHeap(): void {
  let node = removeMinFromHeap();
  while (node !== undefined) {
    flushHeight = node.height;
    recomputeNecessary(node);
    node = removeMinFromHeap();
  }
  flushHeight = 0;
}

/**
 * Recomputes the necessary `node`, which the flush or a limited walk has just
 * taken off the recompute heap, and marks its dependents if its value
 * changed. A `MAYBE_DIRTY` node, which became necessary in the running read,
 * becomes `CLEAN`: every derived dependency that changed since its last
 * recompute made it `DIRTY`, and every derived dependency is final.
 */
function recomputeNecessary(node: MutableDerivedNode<unknown>): void {
  switch (node.status) {
    case 1 satisfies typeof DIRTY: {
      const previous = node.value;
      const value = rerun(node, previous);
      // A dependency the run read after its change put the node back on the
      // heap through the edge of the previous run.
      if (isOnHeap(node)) {
        removeFromHeap(node);
      }
      if (value === previous) {
        return;
      }
      node.value = value;
      if (
        node.evaluation === (1 satisfies typeof OBSERVED) &&
        (node.flags & (1 satisfies typeof ON_CHANGE_QUEUED)) === 0
      ) {
        node.flags |= 1 satisfies typeof ON_CHANGE_QUEUED;
        changedNodes[changedCount] = node;
        changedCount += 1;
      }
      if (node.firstDependent !== undefined) {
        markDependents(node.firstDependent);
      }
      return;
    }
    case 2 satisfies typeof MAYBE_DIRTY:
      if (PICO_COUNT) {
        engineCounters.verifications += 1;
      }
      node.status = 3 satisfies typeof CLEAN;
      return;
    case 0 satisfies typeof UNCOMPUTED:
      computeFirst(node);
      return;
    case 3 satisfies typeof CLEAN:
      return;
  }
}

function verify(
  root: MutableDerivedNode<unknown>,
): typeof DIRTY | typeof CLEAN {
  if (PICO_COUNT) {
    engineCounters.verifications += 1;
  }
  let verifyStack: Array<MutableEdge<MutableDerivedNode<unknown>>> | undefined;
  let node: MutableDerivedNode<unknown> = root;
  let edge = node.firstDerivedDependency;
  while (true) {
    if (edge !== undefined) {
      const dependency = edge.dependency;
      if (
        dependency.status === (2 satisfies typeof MAYBE_DIRTY) &&
        dependency.height < 0
      ) {
        // Internal invariant: a dependency with one dependent has one edge back
        // to that dependent, so only an edge into a dependency with several
        // dependents is pushed onto the verify stack.
        if (
          edge.previousDependent !== undefined ||
          edge.nextDependent !== undefined
        ) {
          (verifyStack ??= []).push(edge);
        }
        node = dependency;
        edge = dependency.firstDerivedDependency;
        continue;
      }
      pull(dependency);
      if (node.status !== (1 satisfies typeof DIRTY)) {
        edge = edge.nextDependency;
        continue;
      }
      if (node === root) {
        return 1 satisfies typeof DIRTY;
      }
      recompute(node);
    } else {
      // Internal invariant: a write to a source dependency of a `MAYBE_DIRTY` node
      // makes the node `DIRTY`, so a `MAYBE_DIRTY` node whose derived dependencies are
      // all unchanged becomes `CLEAN`.
      node.status = 3 satisfies typeof CLEAN;
    }
    while (true) {
      if (node === root) {
        return 3 satisfies typeof CLEAN;
      }
      const only = node.firstDependent!;
      edge = only.nextDependent === undefined ? only : verifyStack!.pop()!;
      node = edge.dependent;
      if (node.status !== (1 satisfies typeof DIRTY)) {
        break;
      }
      if (node === root) {
        return 1 satisfies typeof DIRTY;
      }
      recompute(node);
    }
    edge = edge.nextDependency;
  }
}

/**
 * Internal invariant: no flush runs inside another, because no `onChange`
 * writes or ends a batch. One module-level array therefore serves every
 * flush. The flush clears each entry of the array before it calls the
 * `onChange` callbacks of the entry's node, and `changedCount` is 0 outside a
 * flush. The list has no duplicates, because a node on it has the bit
 * `ON_CHANGE_QUEUED`.
 */
const changedNodes: Array<MutableDerivedNode<unknown> | undefined> = [];
let changedCount = 0;

/**
 * Calls the `onChange` of each retain of each node whose recompute in the
 * flush changed its value, in the order of those recomputes.
 */
export function callOnChanges(): void {
  for (let index = 0; index < changedCount; index += 1) {
    const node = changedNodes[index]!;
    changedNodes[index] = undefined;
    node.flags &= ~(1 satisfies typeof ON_CHANGE_QUEUED);
    // Contract: no computation or `onChange` retains or releases, so the
    // retain list is the one the node had when the recompute changed its
    // value.
    const value = node.value;
    let retain = node.firstRetain;
    while (retain !== undefined) {
      if (retain.onChange !== undefined) {
        retain.onChange(value);
      }
      retain = retain.next;
    }
  }
  changedCount = 0;
}

/**
 * Internal invariant: an `UNCOMPUTED` node has empty dependency lists and both
 * cursors `undefined`, and only the reads of its own computation append to its
 * lists, so each cursor ends at the tail of its list and `trim` would unlink
 * nothing. The computation's own reads reuse no edge, so they add no entry to
 * the list of nodes that lost their last necessary dependent, and each run
 * inside it settles the entries it added, so `settlePending` would settle
 * nothing.
 */
function computeFirst<TValue>(node: MutableDerivedNode<TValue>): TValue {
  const value = node.computation(node, undefined);
  node.status = 3 satisfies typeof CLEAN;
  node.value = value;
  return value;
}

/**
 * Internal invariant: `node` is unnecessary, so its dependents are
 * unnecessary, and not `CLEAN`. A `MAYBE_DIRTY` dependent now has a dependency
 * whose value changed, so markMaybeDirtyDependentsDirty makes it `DIRTY`.
 */
function recompute<TValue>(node: MutableDerivedNode<TValue>): TValue {
  const previous = node.value;
  const value = rerun(node, previous);
  if (value === previous) {
    return previous;
  }
  node.value = value;
  markMaybeDirtyDependentsDirty(node.firstDependent);
  return value;
}

function rerun<TValue>(
  node: MutableDerivedNode<TValue>,
  previous: TValue,
): TValue {
  if (PICO_COUNT) {
    engineCounters.recomputes += 1;
  }
  node.lastSourceDependency = undefined;
  node.lastDerivedDependency = undefined;
  const from = pendingMark();
  const value = node.computation(node, previous);
  trim(node as unknown as MutableDerivedNode<unknown>);
  settlePending(from);
  node.status = 3 satisfies typeof CLEAN;
  return value;
}

/**
 * Removes the edges past the last read of the run. A necessary node's dropped
 * derived edges are taken from their dependencies' counts, and the run settles
 * the dependencies left with none after the trim.
 */
function trim(node: MutableDerivedNode<unknown>): void {
  const lastSource = node.lastSourceDependency;
  if (lastSource === undefined) {
    unlinkAll(node.firstSourceDependency);
    node.firstSourceDependency = undefined;
  } else if (lastSource.nextDependency !== undefined) {
    unlinkAll(lastSource.nextDependency);
    lastSource.nextDependency = undefined;
  }
  const lastDerived = node.lastDerivedDependency;
  if (lastDerived === undefined) {
    const first = node.firstDerivedDependency;
    if (first !== undefined) {
      unlinkDropped(first);
      node.firstDerivedDependency = undefined;
    }
  } else if (lastDerived.nextDependency !== undefined) {
    unlinkDropped(lastDerived.nextDependency);
    lastDerived.nextDependency = undefined;
  }
}

function unlinkDropped(first: MutableEdge<MutableDerivedNode<unknown>>): void {
  const necessary = first.dependent.height >= 0;
  let edge: MutableEdge<MutableDerivedNode<unknown>> | undefined = first;
  while (edge !== undefined) {
    unlinkEdge(edge);
    const dependency = edge.dependency;
    if (necessary) {
      loseNecessaryDependent(dependency);
    }
    if (
      dependency.firstDependent === undefined &&
      dependency.firstRetain === undefined
    ) {
      addToCleanupQueue(dependency);
    }
    edge = edge.nextDependency;
  }
}
