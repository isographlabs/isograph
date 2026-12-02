import { UNCOMPUTED, DISPOSE_FROM_CLEANUP_QUEUE } from '../state';
import {
  cleanupQueue,
  clearPendingCleanupRequest,
  disposeNode,
  requestCleanupScheduling,
} from './cleanup';
import type { DerivedNode, MutableDerivedNode } from '../graph/nodes';

/**
 * Empties the cleanup queue and returns the node of each entry whose node is
 * still unneeded and not `UNCOMPUTED`, oldest entry first. A node with several
 * entries appears once per entry. pico-js no longer holds a taken node for
 * disposal: it queues the node again only when the node becomes unneeded again
 * after it is needed, or on a top-level read while it is unneeded.
 *
 * Contract: called outside computations, batches, and `onChange` callbacks.
 */
export function takeUnneeded(): ReadonlyArray<DerivedNode<unknown>> {
  const taken = cleanupQueue.filter(isUnneededComputedNode);
  cleanupQueue.length = 0;
  clearPendingCleanupRequest();
  return taken;
}

function isUnneededComputedNode(node: MutableDerivedNode<unknown>): boolean {
  return (
    node.firstRetain === undefined &&
    node.firstDependent === undefined &&
    node.status !== UNCOMPUTED
  );
}

/**
 * Disposes `node` if it is unneeded and not `UNCOMPUTED`, and returns whether
 * it did. The dependencies that the disposal leaves unneeded go on the cleanup
 * queue.
 *
 * Contract: called outside computations, batches, and `onChange` callbacks.
 */
export function disposeIfUnneeded(node: DerivedNode<unknown>): boolean {
  const mutableNode = node as MutableDerivedNode<unknown>;
  if (!isUnneededComputedNode(mutableNode)) {
    return false;
  }
  const wasEmpty = cleanupQueue.length === 0;
  disposeNode(mutableNode, DISPOSE_FROM_CLEANUP_QUEUE, undefined);
  if (wasEmpty && cleanupQueue.length > 0) {
    requestCleanupScheduling();
  }
  return true;
}
