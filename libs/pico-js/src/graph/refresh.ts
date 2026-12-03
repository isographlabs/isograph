import {
  UNCOMPUTED,
  DIRTY,
  MAYBE_DIRTY,
  CLEAN,
  HAS_CALLBACK,
  CHANGED,
  UNCHANGED,
} from '../state';
import { recordChangedNode } from '../batch/notifications';
import type { MutableDerivedNode } from './nodes';
import { type Edge, moveEdgeBeforeKnownMarkedDependents } from './edges';
import {
  computeInitialDerivedValue,
  recomputeValueAndMarkDependents,
  recomputeAndQueueAffectedDependents,
} from './recompute';

/**
 * Returns the current value of a derived node. During a flush, reading a node
 * with a callback can refresh it ahead of its turn in the queue. The flush
 * records any change so it can notify the callback after all refreshes finish.
 */
export function getCurrentDerivedValue<TValue>(
  node: MutableDerivedNode<TValue>,
): TValue {
  switch (node.status) {
    case CLEAN:
      return node.value;
    case DIRTY:
      return node.callbackState === HAS_CALLBACK
        ? getCurrentValueForNodeWithCallback(node)
        : recomputeValueAndMarkDependents(node);
    case MAYBE_DIRTY:
      return node.callbackState === HAS_CALLBACK
        ? getCurrentValueForNodeWithCallback(node)
        : getValueAfterVerifyingDependencies(node);
    case UNCOMPUTED:
      return computeInitialDerivedValue(node);
  }
}

function getValueAfterVerifyingDependencies<TValue>(
  node: MutableDerivedNode<TValue>,
): TValue {
  return verifyDerivedDependencies(node) === DIRTY
    ? recomputeValueAndMarkDependents(node)
    : node.value;
}

/**
 * During a flush, use the active queue so this read can record a change
 * and queue downstream nodes that need refreshing. Outside a flush,
 * a node can still be `MAYBE_DIRTY` after an input kept its value. A read
 * verifies that input before deciding whether to rerun the node.
 */
function getCurrentValueForNodeWithCallback<TValue>(
  node: MutableDerivedNode<TValue>,
): TValue {
  const queue = refreshQueue;
  if (queue !== undefined) {
    refreshNodeAndRecordChange(queue, node);
    return node.value;
  }
  return node.status === DIRTY
    ? recomputeValueAndMarkDependents(node)
    : getValueAfterVerifyingDependencies(node);
}

/**
 * Can requestedNode reuse its cached value? A write to a direct source
 * already marks its reader DIRTY. Here the reader is MAYBE_DIRTY, so only
 * its derived inputs need checking.
 *
 * Suppose A read B1, then B2. The outer loop checks A → B1 first. If B1
 * is lazy and MAYBE_DIRTY, the loop starts checking B1's inputs. Once B1
 * is up to date, the inner loop recovers A → B1 to get back to A.
 * A must rerun if either B1 or B2 changed. If A is still MAYBE_DIRTY
 * after checking B1, check B2. If either input marks A DIRTY, stop
 * checking. A's rerun will read the inputs it needs. If both inputs kept
 * their values, A becomes CLEAN and keeps its cached value.
 */
function verifyDerivedDependencies(
  requestedNode: MutableDerivedNode<unknown>,
): typeof DIRTY | typeof CLEAN {
  let savedReaderEdges: Array<Edge<MutableDerivedNode<unknown>>> | undefined;
  let nodeBeingVerified = requestedNode;
  let nextInputEdge = requestedNode.firstDerivedDependency;
  while (true) {
    if (nextInputEdge !== undefined) {
      const derivedInput = nextInputEdge.dependency;
      // This reader may become CLEAN. Keep its edge out of the part of
      // the input's reader list that future writes can skip.
      if (derivedInput.firstKnownMarkedDependentEdge !== undefined) {
        moveEdgeBeforeKnownMarkedDependents(nextInputEdge);
      }
      if (
        derivedInput.status === MAYBE_DIRTY &&
        derivedInput.callbackState !== HAS_CALLBACK
      ) {
        // To get back to A, we need this exact edge and its nextDependencyEdge.
        // Both links below belong to B1's list of reader edges. If both are
        // undefined, A → B1 is the only edge and B1.firstDependent gives it
        // back. If either exists, save A → B1 before descending. This lets
        // a single-reader chain skip every push and pop.
        if (
          nextInputEdge.previousDependentEdge !== undefined ||
          nextInputEdge.nextDependentEdge !== undefined
        ) {
          (savedReaderEdges ??= []).push(nextInputEdge);
        }
        nodeBeingVerified = derivedInput;
        nextInputEdge = derivedInput.firstDerivedDependency;
        continue; // Check B1's own inputs before deciding whether A must run.
      }
      if (derivedInput.status !== CLEAN) {
        // A changed input marks this reader DIRTY. Verification only needs
        // that status, so it discards the value returned by the read.
        getCurrentDerivedValue(derivedInput);
      }
      if (nodeBeingVerified.status !== DIRTY) {
        // No input marked A dirty during the refresh. Check B2.
        nextInputEdge = nextInputEdge.nextDependencyEdge;
        continue;
      }
      if (nodeBeingVerified === requestedNode) {
        // An input changed. The caller recomputes requestedNode and marks
        // its readers DIRTY only if requestedNode's own value changes.
        return DIRTY;
      }
      // Rerun an intermediate reader here so its own readers see any change.
      recomputeValueAndMarkDependents(nodeBeingVerified);
    } else {
      // Every input kept its value, so this node can reuse its cached result.
      nodeBeingVerified.status = CLEAN;
    }

    while (true) {
      if (nodeBeingVerified === requestedNode) {
        return CLEAN;
      }
      // We're at B1. Did the descent from A push A → B1? Any edges saved
      // deeper in the traversal have already been popped, so if we pushed
      // this edge it must be on top, with B1 as its dependency.
      let edgeBackToReader: Edge<MutableDerivedNode<unknown>>;
      if (
        savedReaderEdges !== undefined &&
        savedReaderEdges.length > 0 &&
        savedReaderEdges[savedReaderEdges.length - 1]!.dependency ===
          nodeBeingVerified
      ) {
        // We pushed A → B1 because B1 had multiple reader edges.
        edgeBackToReader = savedReaderEdges.pop()!;
      } else {
        // B1 had one reader edge, so B1.firstDependent gives us A → B1.
        // If the stack has a top entry, it belongs to a reader farther up
        // the chain. Popping it here would skip A.
        edgeBackToReader = nodeBeingVerified.firstDependent!;
      }
      nodeBeingVerified = edgeBackToReader.dependent;
      if (nodeBeingVerified.status !== DIRTY) {
        nextInputEdge = edgeBackToReader.nextDependencyEdge;
        if (nextInputEdge !== undefined) {
          break;
        }
        // The reader's last input kept its value. Finish the reader here
        // before unwinding to its own reader.
        nodeBeingVerified.status = CLEAN;
        continue;
      }
      if (nodeBeingVerified === requestedNode) {
        // A direct input changed. The caller will rerun A and read its inputs.
        return DIRTY;
      }
      // For an intermediate reader, rerun it here. Its value determines
      // whether the next reader up also needs to run.
      recomputeValueAndMarkDependents(nodeBeingVerified);
    }
  }
}

function refreshNodeAndRecordChange(
  flushQueue: Array<MutableDerivedNode<unknown>>,
  node: MutableDerivedNode<unknown>,
): void {
  const result = refreshNodeIfItHasCallback(flushQueue, node);
  if (result === CHANGED) {
    recordChangedNode(node);
  }
}

type RefreshResult = typeof CHANGED | typeof UNCHANGED;

function refreshNodeIfItHasCallback(
  flushQueue: Array<MutableDerivedNode<unknown>>,
  node: MutableDerivedNode<unknown>,
): RefreshResult {
  if (node.callbackState !== HAS_CALLBACK) {
    return UNCHANGED;
  }
  switch (node.status) {
    case DIRTY:
      return recomputeAndQueueAffectedDependents(flushQueue, node);
    case MAYBE_DIRTY:
      return verifyDerivedDependencies(node) === DIRTY
        ? recomputeAndQueueAffectedDependents(flushQueue, node)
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
 * While the flush refreshes A, A's computation can read B before B's turn
 * in the queue. That read refreshes B immediately. If B changes, the pull
 * uses this same queue for B's affected readers and records B for notification.
 * The refresh loop clears this reference before callbacks run.
 */
let refreshQueue: Array<MutableDerivedNode<unknown>> | undefined;

export function refreshNodesInFlushQueue(
  flushQueue: Array<MutableDerivedNode<unknown>>,
): void {
  refreshQueue = flushQueue;
  // Refresh can append downstream callbacks. Read the current length so
  // every queued node has its final value before the first notification.
  for (let index = 0; index < flushQueue.length; index += 1) {
    refreshNodeAndRecordChange(flushQueue, flushQueue[index]!);
  }
  refreshQueue = undefined;
}
