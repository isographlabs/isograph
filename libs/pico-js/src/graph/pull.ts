import {
  UNCOMPUTED,
  DIRTY,
  MAYBE_DIRTY,
  CLEAN,
  DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY,
  HAS_CALLBACK,
  CHANGED,
  UNCHANGED,
} from '../state';
import { markFromChange, markMaybeDirtyDependentsDirty } from './marking';
import type {
  CallingNode,
  DerivedNode,
  MutableDerivedNode,
  MutableSourceNode,
  SourceNode,
} from './nodes';
import { addToCleanupQueue } from '../disposal/cleanup';
import {
  type Edge,
  type SourceEdge,
  linkDerivedEdge,
  linkSourceEdge,
  moveBeforeBeyondStop,
  unlinkAllSources,
  unlinkDerivedEdge,
  unlinkSourceEdge,
} from './edges';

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
  mutableSource.dependentsStatus = DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY;
  const last = mutableCallingNode.lastSourceDependency;
  const next =
    last === undefined
      ? mutableCallingNode.firstSourceDependency
      : last.nextDependency;
  if (next !== undefined) {
    if (next.dependency !== mutableSource) {
      unlinkSourceEdge(next);
      next.dependency = mutableSource;
      linkSourceEdge(next);
    }
    mutableCallingNode.lastSourceDependency = next;
  } else if (last === undefined || last.dependency !== mutableSource) {
    const edge: SourceEdge = {
      dependency: mutableSource,
      dependent: mutableCallingNode,
      nextDependency: undefined,
      previousDependent: undefined,
      nextDependent: undefined,
    };
    linkSourceEdge(edge);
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
 * Contract: called only while the computation of `callingNode` runs.
 */
export function readDerived<TValue>(
  callingNode: CallingNode,
  node: DerivedNode<TValue>,
): TValue {
  const mutableCallingNode = callingNode as MutableDerivedNode<unknown>;
  const mutableNode = node as MutableDerivedNode<TValue>;
  const value = pull(mutableNode);
  const last = mutableCallingNode.lastDerivedDependency;
  const next =
    last === undefined
      ? mutableCallingNode.firstDerivedDependency
      : last.nextDependency;
  if (next !== undefined) {
    if (next.dependency !== mutableNode) {
      const previousDependency = next.dependency;
      unlinkDerivedEdge(next);
      next.dependency = mutableNode;
      linkDerivedEdge(next);
      if (
        previousDependency.firstDependent === undefined &&
        previousDependency.firstRetain === undefined
      ) {
        addToCleanupQueue(previousDependency);
      }
    } else if (mutableNode.beyondStop !== undefined) {
      // The calling node becomes `CLEAN` when its computation returns, so its
      // reused edge must lie strictly before `beyondStop`.
      moveBeforeBeyondStop(next);
    }
    mutableCallingNode.lastDerivedDependency = next;
  } else if (last === undefined || last.dependency !== mutableNode) {
    const edge: Edge<MutableDerivedNode<unknown>> = {
      dependency: mutableNode,
      dependent: mutableCallingNode,
      nextDependency: undefined,
      previousDependent: undefined,
      nextDependent: undefined,
    };
    linkDerivedEdge(edge);
    if (last === undefined) {
      mutableCallingNode.firstDerivedDependency = edge;
    } else {
      last.nextDependency = edge;
    }
    mutableCallingNode.lastDerivedDependency = edge;
  }
  return value;
}

/**
 * Guarantee: a pull of a `DIRTY` or `MAYBE_DIRTY` node with a callback during the
 * refreshes of the running flush refreshes it at once, so the reader sees its
 * new value, and its `onChange` runs in the flush after every node on the
 * flush queue is refreshed.
 */
export function pull<TValue>(node: MutableDerivedNode<TValue>): TValue {
  switch (node.status) {
    case CLEAN:
      return node.value;
    case DIRTY:
      return node.callbackState === HAS_CALLBACK
        ? pullWithCallback(node)
        : recompute(node);
    case MAYBE_DIRTY:
      return node.callbackState === HAS_CALLBACK
        ? pullWithCallback(node)
        : pullMaybeDirty(node);
    case UNCOMPUTED:
      return computeFirst(node);
  }
}

function pullMaybeDirty<TValue>(node: MutableDerivedNode<TValue>): TValue {
  return verify(node) === DIRTY ? recompute(node) : node.value;
}

/**
 * Internal invariant: no pull runs in a batch body, because a computation runs
 * only in a flush or in a top-level read or retain, and neither of those runs
 * in a batch body (their contracts). Outside the refreshes of a flush, a
 * node with a callback that is not `CLEAN` is on no flush queue. Marking left it
 * `MAYBE_DIRTY` with `MARKED_BEYOND` above a node with a callback that kept its
 * value. A pull brings it up to date as a lazy node.
 */
function pullWithCallback<TValue>(node: MutableDerivedNode<TValue>): TValue {
  const queue = refreshQueue;
  if (queue !== undefined) {
    refreshQueued(queue, node);
    return node.value;
  }
  return node.status === DIRTY ? recompute(node) : pullMaybeDirty(node);
}

function verify(
  root: MutableDerivedNode<unknown>,
): typeof DIRTY | typeof CLEAN {
  let verifyStack: Array<Edge<MutableDerivedNode<unknown>>> | undefined;
  let node: MutableDerivedNode<unknown> = root;
  let edge = node.firstDerivedDependency;
  while (true) {
    if (edge !== undefined) {
      const dependency = edge.dependency;
      // `node` may become `CLEAN` with this edge kept, so this edge must lie
      // strictly before `dependency.beyondStop`.
      if (dependency.beyondStop !== undefined) {
        moveBeforeBeyondStop(edge);
      }
      if (
        dependency.status === MAYBE_DIRTY &&
        dependency.callbackState !== HAS_CALLBACK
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
      if (dependency.status !== CLEAN) {
        pull(dependency);
      }
      if (node.status !== DIRTY) {
        edge = edge.nextDependency;
        continue;
      }
      if (node === root) {
        return DIRTY;
      }
      recompute(node);
    } else {
      // Internal invariant: a write to a source dependency of a `MAYBE_DIRTY` node
      // makes the node `DIRTY`, so a `MAYBE_DIRTY` node whose derived dependencies are
      // all unchanged becomes `CLEAN`.
      node.status = CLEAN;
    }
    while (true) {
      if (node === root) {
        return CLEAN;
      }
      edge =
        verifyStack !== undefined &&
        verifyStack.length > 0 &&
        verifyStack[verifyStack.length - 1]!.dependency === node
          ? verifyStack.pop()!
          : node.firstDependent!;
      node = edge.dependent;
      if (node.status !== DIRTY) {
        break;
      }
      if (node === root) {
        return DIRTY;
      }
      recompute(node);
    }
    edge = edge.nextDependency;
  }
}

/**
 * Defined only during the refresh phase of a flush. A nested pull can add
 * changed nodes to that same flush.
 */
let refreshQueue: Array<MutableDerivedNode<unknown>> | undefined;

/**
 * Internal invariant: no flush runs inside another, because no `onChange`
 * writes or ends a batch. One module-level array therefore serves every
 * flush. The flush clears each entry of the array before it calls the
 * `onChange` callbacks of the entry's node, and `changedCount` is 0 outside a
 * flush. The list has no duplicates: a refresh that changes a node's value
 * leaves the node `CLEAN`, every node below it is `CLEAN` by C, and no write
 * runs during a flush, so no later refresh of the same flush finds the node
 * out of `CLEAN`.
 */
const changedNodes: Array<MutableDerivedNode<unknown> | undefined> = [];
let changedCount = 0;

/**
 * Refreshes each node on the flush queue, and records each node whose refresh
 * changed its value for its `onChange`.
 *
 * Internal invariant: marking puts a node on the flush queue each time it
 * takes the node out of `CLEAN`, and a pull refreshes a node on the flush
 * queue at once. A node is on the flush queue twice when a recompute made it
 * `CLEAN` after its first entry and a later marking put it there again, and
 * `refreshWithCallback` skips the later entry because the node is `CLEAN`.
 */
export function refreshFlushQueue(
  flushQueue: Array<MutableDerivedNode<unknown>>,
): void {
  refreshQueue = flushQueue;
  // An index walks the array, because a refresh appends to it during the
  // walk.
  for (let index = 0; index < flushQueue.length; index += 1) {
    refreshQueued(flushQueue, flushQueue[index]!);
  }
  refreshQueue = undefined;
}

function refreshQueued(
  flushQueue: Array<MutableDerivedNode<unknown>>,
  node: MutableDerivedNode<unknown>,
): void {
  const result = refreshWithCallback(flushQueue, node);
  if (result === CHANGED) {
    changedNodes[changedCount] = node;
    changedCount += 1;
  }
}

/**
 * Calls the `onChange` of each retain of each node whose refresh changed its
 * value, in the order of each node's first refresh that changed it.
 */
export function callOnChanges(): void {
  for (let index = 0; index < changedCount; index += 1) {
    const node = changedNodes[index]!;
    changedNodes[index] = undefined;
    // Contract: no computation or `onChange` retains or releases, so the
    // retain list is the one the node had when the refresh changed its value.
    const value = node.value;
    let retain = node.firstRetain;
    while (retain !== undefined) {
      if (retain.onChange !== undefined) {
        retain.onChange(value);
      }
      retain = retain.nextRetain;
    }
  }
  changedCount = 0;
}

type RefreshResult = typeof CHANGED | typeof UNCHANGED;

/**
 * Internal invariant: a node that lost its last callback
 * after marking put it on the flush queue is skipped by the flush. The node
 * stays `DIRTY` or `MAYBE_DIRTY`, and the drop marked its dependents, so a
 * tracked read or a top-level read recomputes the node as a lazy node.
 */
function refreshWithCallback(
  flushQueue: Array<MutableDerivedNode<unknown>>,
  node: MutableDerivedNode<unknown>,
): RefreshResult {
  if (node.callbackState !== HAS_CALLBACK) {
    return UNCHANGED;
  }
  switch (node.status) {
    case DIRTY:
      return recomputeWithCallback(flushQueue, node);
    case MAYBE_DIRTY:
      return verify(node) === DIRTY
        ? recomputeWithCallback(flushQueue, node)
        : UNCHANGED;
    // Internal invariant: a `CLEAN` node on the flush queue was recomputed after
    // marking put it there, by a pull or by an earlier entry of the same node.
    // A node that reaches this switch has a callback, so it is retained and never
    // `UNCOMPUTED`.
    case CLEAN:
    case UNCOMPUTED:
      return UNCHANGED;
  }
}

/**
 * Internal invariant: the dependents of a node with a callback on the flush queue
 * are not `CLEAN`, and marking left some of them `MAYBE_DIRTY` with
 * `MARKED_BEYOND`, so a changed value marks them through `markFromChange`,
 * which clears that bit on them and puts each node with a callback it marks on the
 * flush queue that the flush is walking.
 */
function recomputeWithCallback(
  flushQueue: Array<MutableDerivedNode<unknown>>,
  node: MutableDerivedNode<unknown>,
): RefreshResult {
  const previous = node.value;
  const value = rerun(node, previous);
  if (value === previous) {
    return UNCHANGED;
  }
  node.value = value;
  if (node.firstDependent !== undefined) {
    markFromChange(flushQueue, node);
  }
  return CHANGED;
}

/**
 * Internal invariant: an `UNCOMPUTED` node has empty dependency lists and both
 * cursors `undefined`, and only the reads of its own computation append to its
 * lists, so each cursor ends at the tail of its list and `trim` would unlink
 * nothing.
 */
function computeFirst<TValue>(node: MutableDerivedNode<TValue>): TValue {
  const value = node.computation(node, undefined);
  node.status = CLEAN;
  node.value = value;
  return value;
}

function recompute<TValue>(node: MutableDerivedNode<TValue>): TValue {
  const previous = node.value;
  const value = rerun(node, previous);
  if (value === previous) {
    return previous;
  }
  node.value = value;
  // Internal invariant: the dependents of a lazy node, and of a node with a callback
  // on no flush queue, are already `MAYBE_DIRTY` or `DIRTY`. A `MAYBE_DIRTY` dependent
  // now has a dependency whose value changed, so markMaybeDirtyDependentsDirty
  // makes that dependent `DIRTY`.
  markMaybeDirtyDependentsDirty(node.firstDependent);
  return value;
}

function rerun<TValue>(
  node: MutableDerivedNode<TValue>,
  previous: TValue,
): TValue {
  node.lastSourceDependency = undefined;
  node.lastDerivedDependency = undefined;
  const value = node.computation(node, previous);
  trim(node);
  node.status = CLEAN;
  return value;
}

function trim(node: MutableDerivedNode<unknown>): void {
  const lastSource = node.lastSourceDependency;
  if (lastSource === undefined) {
    const first = node.firstSourceDependency;
    if (first !== undefined) {
      unlinkAllSources(first);
      node.firstSourceDependency = undefined;
    }
  } else if (lastSource.nextDependency !== undefined) {
    unlinkAllSources(lastSource.nextDependency);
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

function unlinkDropped(first: Edge<MutableDerivedNode<unknown>>): void {
  let edge: Edge<MutableDerivedNode<unknown>> | undefined = first;
  do {
    unlinkDerivedEdge(edge);
    const dependency = edge.dependency;
    if (
      dependency.firstDependent === undefined &&
      dependency.firstRetain === undefined
    ) {
      addToCleanupQueue(dependency);
    }
    edge = edge.nextDependency;
  } while (edge !== undefined);
}
