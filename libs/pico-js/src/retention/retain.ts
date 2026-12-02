import { CLEAN, NO_CALLBACK, HAS_CALLBACK } from '../state';
import {
  scheduleCleanupIfOutsideBatchAndFlush,
  flushQueuedNodesOrDisposeMarkedNodes,
} from '../batch/batch';
import { markTransitiveDependentsMaybeDirty } from '../graph/marking';
import type {
  DerivedNode,
  MutableDerivedNode,
  MutableRetain,
  Retain,
} from '../graph/nodes';
import { addToCleanupQueue } from '../disposal/cleanup';
import { getCurrentDerivedValue } from '../graph/refresh';
import { scheduleCleanupIfRequested } from '../disposal/schedule';

/**
 * Brings `node` up to date, adds a retain to the head of its retain list, and
 * returns the retain. A retained node keeps its value and its edges to its
 * dependencies until its last retain is released. A retain with an
 * `onChange` gives the node a callback.
 *
 * Guarantee: the flush calls `onChange` with the node's value once for each
 * update or batch that changed the node's value, after the flush has
 * refreshed every node on the flush queue. The first recompute of a node does
 * not call `onChange`.
 *
 * Contract: called outside computations, `onChange` callbacks, and write
 * batch bodies, because retaining computes the node. `onChange` does not
 * write, start or end a batch, retain, release, or dispose. It may call
 * `readDerivedOutsideComputation`.
 */
export function retainDerivedNode<TValue>(
  node: DerivedNode<TValue>,
  onChange?: (value: TValue) => void,
): Retain<TValue> {
  const mutableNode = node as MutableDerivedNode<TValue>;
  // Populate the cache before attaching onChange. The retain needs the
  // node to be CLEAN and its dependencies linked, so it discards the value.
  getCurrentDerivedValue(mutableNode);
  const head = mutableNode.firstRetain;
  const retainFields: Omit<MutableRetain<TValue>, keyof Retain<TValue>> = {
    node: mutableNode,
    onChange,
    previousRetain: undefined,
    nextRetain: head,
  };
  const retain = retainFields as MutableRetain<TValue>;
  if (head !== undefined) {
    head.previousRetain = retain;
  }
  mutableNode.firstRetain = retain;
  if (onChange !== undefined) {
    mutableNode.callbackState = HAS_CALLBACK;
  }
  scheduleCleanupIfRequested();
  return retain;
}

/**
 * Releases `retain`. A release that leaves the node unneeded puts the node on
 * the cleanup queue. The node keeps its value and its edges until a disposal,
 * or the marking of a write, reaches it.
 *
 * Contract: called once per retain, outside computations and `onChange`
 * callbacks.
 */
export function releaseRetain<TValue>(retain: Retain<TValue>): void {
  const mutableRetain = retain as MutableRetain<TValue>;
  const mutableNode = mutableRetain.node!;
  mutableRetain.node = undefined;
  const previous = mutableRetain.previousRetain;
  const next = mutableRetain.nextRetain;
  if (previous === undefined) {
    mutableNode.firstRetain = next;
  } else {
    previous.nextRetain = next;
    mutableRetain.previousRetain = undefined;
  }
  if (next !== undefined) {
    next.previousRetain = previous;
    mutableRetain.nextRetain = undefined;
  }
  if (mutableRetain.onChange !== undefined) {
    mutableRetain.onChange = undefined;
    clearCallbackStateIfNoCallbackRetainsRemain(mutableNode);
  }
  // Internal invariant: a retained node is not `UNCOMPUTED`. Retaining pulled
  // it, and no disposal reaches a node with a retain.
  if (
    mutableNode.firstRetain === undefined &&
    mutableNode.firstDependent === undefined
  ) {
    addToCleanupQueue(mutableNode);
  }
  scheduleCleanupIfOutsideBatchAndFlush();
}

/**
 * Internal invariant: a node that loses its last callback while `DIRTY` or
 * `MAYBE_DIRTY` has no `CLEAN` dependents, and its dependents may be
 * `MAYBE_DIRTY` with `MARKED_BEYOND`, waiting for its refresh to put the
 * nodes with callbacks among them on the flush queue. The walk through lazy nodes
 * from the node clears that bit on them, as the dependents of a lazy node that
 * is `DIRTY` or `MAYBE_DIRTY` require, and puts those nodes with callbacks on the
 * flush queue. A node that gets a callback was brought
 * up to date first, so it is `CLEAN`.
 */
function clearCallbackStateIfNoCallbackRetainsRemain(
  node: MutableDerivedNode<unknown>,
): void {
  if (hasOnChangeRetain(node)) {
    return;
  }
  node.callbackState = NO_CALLBACK;
  // The retain kept this node computed until this release.
  if (node.status !== CLEAN) {
    flushQueuedNodesOrDisposeMarkedNodes(
      markTransitiveDependentsMaybeDirty(undefined, node, undefined, undefined),
    );
  }
}

function hasOnChangeRetain(node: MutableDerivedNode<unknown>): boolean {
  let retain = node.firstRetain;
  while (retain !== undefined) {
    if (retain.onChange !== undefined) {
      return true;
    }
    retain = retain.nextRetain;
  }
  return false;
}
