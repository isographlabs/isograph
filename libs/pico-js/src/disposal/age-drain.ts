import {
  UNCOMPUTED,
  SCAN_SEEN,
  DISPOSE_FROM_CLEANUP_QUEUE,
  NO_FLAGS,
} from '../state';
import { cleanupQueue, disposeNode } from './cleanup';
import type { MutableDerivedNode } from '../graph/nodes';

/**
 * Disposes unneeded nodes whose newest queue entry is older than the age
 * boundary, then any dependencies those disposals leave unneeded. Returns
 * the number of remaining entries, excluding the boundary marker.
 *
 * Each boundary in positions must still refer to the same group of surviving
 * entries after compaction. The backward scan counts entries after each
 * boundary. The final pass converts those counts back into queue indices.
 * All SCAN_SEEN bits are clear on entry and again before disposal begins.
 */
export function disposeEligibleCleanupEntries(
  eligibleEnd: number,
  positions: Array<number>,
  count: number,
  marker: MutableDerivedNode<unknown>,
  outOfTime: (() => boolean) | undefined,
): number {
  const queue = cleanupQueue;
  const originalLength = queue.length;
  // Pack the newest entry for each unneeded node into the tail of the
  // original queue. A backward scan sees the newest duplicate first.
  let firstKept = originalLength;
  let eligibleCount = 0;
  let boundaryIndex = count - 1;
  for (let index = originalLength - 1; index >= 0; index -= 1) {
    while (boundaryIndex >= 0 && (positions[boundaryIndex] as number) > index) {
      positions[boundaryIndex] = originalLength - firstKept;
      boundaryIndex -= 1;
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
    firstKept -= 1;
    queue[firstKept] = node;
    if (index < eligibleEnd) {
      eligibleCount += 1;
    }
  }
  for (let index = firstKept; index < originalLength; index += 1) {
    (queue[index] as MutableDerivedNode<unknown>).traversalFlags &= ~SCAN_SEEN;
  }
  // Oldest first, so a dependency's entry is judged before the disposal of a
  // newer dependent can leave it unneeded. The first disposal runs whatever
  // the budget, so each budgeted drain that has an old entry disposes one.
  const firstYoung = firstKept + eligibleCount;
  let nextEligible = firstKept;
  let budgetExpired = false;
  for (; nextEligible < firstYoung; nextEligible += 1) {
    if (nextEligible > firstKept && outOfTime !== undefined && outOfTime()) {
      budgetExpired = true;
      break;
    }
    disposeNode(
      queue[nextEligible] as MutableDerivedNode<unknown>,
      DISPOSE_FROM_CLEANUP_QUEUE,
      undefined,
    );
  }
  const disposedCount = nextEligible - firstKept;
  // Disposing a node can leave its inputs unneeded. disposeNode appends
  // them after the original queue. Follow that growing list in this drain.
  let nextCascade = originalLength;
  if (!budgetExpired) {
    for (; nextCascade < queue.length; nextCascade += 1) {
      const node = queue[nextCascade] as MutableDerivedNode<unknown>;
      if (
        node.firstRetain === undefined &&
        node.firstDependent === undefined &&
        node.status !== UNCOMPUTED
      ) {
        if (outOfTime !== undefined && outOfTime()) {
          budgetExpired = true;
          break;
        }
        disposeNode(node, DISPOSE_FROM_CLEANUP_QUEUE, undefined);
      }
    }
  }
  // Keep unfinished cascade entries first so the next drain can dispose
  // them at any age. Old entries still waiting and then young entries follow.
  const pendingCascade = budgetExpired ? queue.slice(nextCascade) : undefined;
  const pendingCount = pendingCascade === undefined ? 0 : pendingCascade.length;
  const keptCount = originalLength - firstKept;
  const remainingCount = keptCount - disposedCount;
  queue.copyWithin(pendingCount, firstKept + disposedCount, originalLength);
  if (pendingCascade !== undefined) {
    for (let index = 0; index < pendingCount; index += 1) {
      queue[index] = pendingCascade[index] as MutableDerivedNode<unknown>;
    }
  }
  queue.length = pendingCount + remainingCount;
  for (let index = 0; index < count; index += 1) {
    positions[index] =
      pendingCount + keptCount - (positions[index] as number) - disposedCount;
  }
  if (pendingCount + remainingCount > 0) {
    queue.push(marker);
  }
  drainReachedTimeLimit = budgetExpired;
  pendingCascadeCount = pendingCount;
  return pendingCount + remainingCount;
}

/** True if the last drain skipped eligible work because its time budget expired. */
export let drainReachedTimeLimit = false;

/** Nodes left at the front of the queue for disposal regardless of age. */
export let pendingCascadeCount = 0;
