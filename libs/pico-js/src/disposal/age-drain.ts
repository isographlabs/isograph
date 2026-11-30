import {
  UNCOMPUTED,
  SCAN_SEEN,
  DISPOSE_FROM_CLEANUP_QUEUE,
  NO_FLAGS,
} from '../state';
import { cleanupQueue, disposeNode } from './cleanup';
import type { MutableDerivedNode } from '../graph/nodes';

/**
 * Whether the last `drainOlderEntries` skipped a disposal because `outOfTime`
 * returned true.
 */
export let cutOff = false;
/**
 * The number of entries that the disposals of the last `drainOlderEntries`
 * queued and it did not reach, which it moved to the front of the queue.
 */
export let cascadeLeft = 0;

/**
 * One drain of `disposeOlderThanUpdates` over the cleanup queue. Scans the
 * whole queue from newest to oldest and keeps the newest entry of each node
 * that is unneeded and not `UNCOMPUTED`, so it drops the older entries of every
 * node and every entry of a needed or `UNCOMPUTED` node, the marker included.
 * Disposes the kept entries below `eligibleEnd`, oldest first, and then each
 * node that these disposals, or the disposals that follow from them, leave
 * unneeded. Before each disposal but the first, it stops if `outOfTime` returns
 * true. It then puts, in order at the front of the queue, the entries that the
 * disposals queued and it did not reach (`cascadeLeft` of them), the kept
 * entries below `eligibleEnd` it did not dispose, the other kept entries, and
 * `marker` when at least one entry is there. Replaces each of `positions[0]` to
 * `positions[count - 1]` by the number of entries before the marker that are
 * below it, which is `cascadeLeft` or less for a position at or below the last
 * disposed entry. Returns the number of entries before the marker.
 *
 * Internal invariant: no node has `SCAN_SEEN` when it starts or returns.
 */
export function drainOlderEntries(
  eligibleEnd: number,
  positions: Array<number>,
  count: number,
  marker: MutableDerivedNode<unknown>,
  outOfTime: (() => boolean) | undefined,
): number {
  const queue = cleanupQueue;
  const length = queue.length;
  // Newest to oldest: keep the newest entry of each unneeded node that is not
  // `UNCOMPUTED`, packed in order at the end of [0, length), and replace each
  // position by the number of kept entries at or above it.
  let write = length;
  let eligibleKept = 0;
  let position = count - 1;
  for (let index = length - 1; index >= 0; index -= 1) {
    while (position >= 0 && (positions[position] as number) > index) {
      positions[position] = length - write;
      position -= 1;
    }
    const node = queue[index] as MutableDerivedNode<unknown>;
    if (
      node.firstRetain !== undefined ||
      node.firstDependent !== undefined ||
      node.status === UNCOMPUTED ||
      (node.traversalFlags & SCAN_SEEN) !== NO_FLAGS
    ) {
      continue;
    }
    node.traversalFlags |= SCAN_SEEN;
    write -= 1;
    queue[write] = node;
    if (index < eligibleEnd) {
      eligibleKept += 1;
    }
  }
  for (let index = write; index < length; index += 1) {
    (queue[index] as MutableDerivedNode<unknown>).traversalFlags &= ~SCAN_SEEN;
  }
  // Oldest first, so a dependency's entry is judged before the disposal of a
  // newer dependent can leave it unneeded. The first disposal runs whatever
  // the budget, so each budgeted drain that has an old entry disposes one.
  const youngStart = write + eligibleKept;
  let next = write;
  let cut = false;
  for (; next < youngStart; next += 1) {
    if (next > write && outOfTime !== undefined && outOfTime()) {
      cut = true;
      break;
    }
    disposeNode(
      queue[next] as MutableDerivedNode<unknown>,
      DISPOSE_FROM_CLEANUP_QUEUE,
      undefined,
    );
  }
  const disposed = next - write;
  // The cascade: the entries those disposals queued after `length`, and the
  // entries that disposing them queues in turn. Nothing else runs during the
  // call, so each of them was queued because a disposal of this call left its
  // node unneeded, and it is disposed if it still is.
  let cascade = length;
  if (!cut) {
    for (; cascade < queue.length; cascade += 1) {
      const node = queue[cascade] as MutableDerivedNode<unknown>;
      if (
        node.firstRetain === undefined &&
        node.firstDependent === undefined &&
        node.status !== UNCOMPUTED
      ) {
        if (outOfTime !== undefined && outOfTime()) {
          cut = true;
          break;
        }
        disposeNode(node, DISPOSE_FROM_CLEANUP_QUEUE, undefined);
      }
    }
  }
  const left = cut ? queue.slice(cascade) : undefined;
  const front = left === undefined ? 0 : left.length;
  const kept = length - write;
  const remaining = kept - disposed;
  queue.copyWithin(front, write + disposed, length);
  if (left !== undefined) {
    for (let index = 0; index < front; index += 1) {
      queue[index] = left[index] as MutableDerivedNode<unknown>;
    }
  }
  queue.length = front + remaining;
  for (let index = 0; index < count; index += 1) {
    positions[index] = front + kept - (positions[index] as number) - disposed;
  }
  if (front + remaining > 0) {
    queue.push(marker);
  }
  cutOff = cut;
  cascadeLeft = front;
  return front + remaining;
}
