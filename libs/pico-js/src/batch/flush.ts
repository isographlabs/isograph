import { disposeMarkedUnneededNodes } from '../disposal/cleanup';
import { markedUnneededCount } from '../graph/marking';
import type { MutableDerivedNode } from '../graph/nodes';
import { refreshNodesInFlushQueue } from '../graph/refresh';
import { FLUSH_IDLE, FLUSH_RUNNING } from '../state';
import { notifyRetainsOfChangedNodes } from './notifications';

type FlushState = typeof FLUSH_IDLE | typeof FLUSH_RUNNING;

export let flushState: FlushState = FLUSH_IDLE;

/**
 * Guarantee: every `onChange` runs after the flush has refreshed every node
 * on the flush queue, in the order of each node's first recompute that
 * changed its value.
 *
 * Internal invariant: an `onChange` writes nothing, so it puts no node on the
 * flush queue and no node on the marked-unneeded list.
 */
export function refreshQueuedNodesAndNotifyCallbacks(
  flushQueue: Array<MutableDerivedNode<unknown>>,
): void {
  flushState = FLUSH_RUNNING;
  refreshNodesInFlushQueue(flushQueue);
  if (markedUnneededCount > 0) {
    disposeMarkedUnneededNodes();
  }
  notifyRetainsOfChangedNodes();
  flushState = FLUSH_IDLE;
}
