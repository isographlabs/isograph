import {
  pendingCascadeCount,
  disposeEligibleCleanupEntries,
} from './age-drain';
import {
  cleanupQueue,
  clearPendingCleanupRequest,
  requestCleanupScheduling,
} from './cleanup';
import { createDerivedNode, type MutableDerivedNode } from '../graph/nodes';
import { updateCount } from './update-counter';

/**
 * Disposes unneeded nodes whose newest cleanup entry is at least minAge
 * updates old. Age starts at the first drain that sees an entry. A write
 * or batch commit advances the update count. Repeated drains do not.
 * Disposing a node can leave its inputs unneeded; these are eligible immediately.
 *
 * An optional idle deadline or performance.now() timestamp limits disposal.
 * The queue scan always finishes, and the first eligible disposal always
 * runs. Unfinished entries keep their ages for the next drain. If another
 * disposal strategy removed the boundary marker between drains, the
 * remaining entries start aging again at the current update count.
 *
 * Returns the number of entries still queued. When entries remain, request
 * another scheduler call at the end of the next outermost operation.
 * Call outside computations, batches, and callbacks, with an integer minAge.
 */
export function disposeOlderThanUpdates<
  TDeadline extends { timeRemaining(): number },
>(minAge: number, budget?: TDeadline | number): number {
  const length = cleanupQueue.length;
  const now = updateCount;
  let count = boundaryCount;
  if (count > 0 && cleanupQueue[positions[count - 1] as number] !== marker) {
    count = 0;
  }
  let eligibleEnd = minAge <= 0 ? length : 0;
  if (minAge > 0) {
    for (let index = count - 1; index >= 0; index -= 1) {
      if (now - (updates[index] as number) >= minAge) {
        eligibleEnd = positions[index] as number;
        break;
      }
    }
  }
  marker ??= createDerivedNode(() => undefined) as MutableDerivedNode<unknown>;
  const outOfTime =
    budget === undefined
      ? undefined
      : typeof budget === 'number'
        ? () => performance.now() >= budget
        : () => budget.timeRemaining() <= 0;
  const queued = disposeEligibleCleanupEntries(
    eligibleEnd,
    positions,
    count,
    marker,
    outOfTime,
  );
  // The cascade entries that the drain did not reach form the first segment,
  // whose count -Infinity makes it old enough for every `minAge`.
  const front = pendingCascadeCount;
  let next = 0;
  for (let index = 0; index < count; index += 1) {
    const position = positions[index] as number;
    if (position > front) {
      positions[next] = position;
      updates[next] = updates[index] as number;
      next += 1;
    }
  }
  if (front > 0) {
    for (let index = next; index > 0; index -= 1) {
      positions[index] = positions[index - 1] as number;
      updates[index] = updates[index - 1] as number;
    }
    positions[0] = front;
    updates[0] = -Infinity;
    next += 1;
  }
  if (queued === 0) {
    boundaryCount = 0;
    clearPendingCleanupRequest();
    return 0;
  }
  if (next > 0 && positions[next - 1] === queued) {
    // Every queued entry is below an existing boundary.
    boundaryCount = next;
  } else if (next > 0 && updates[next - 1] === now) {
    // A drain with no update since the previous boundary extends that segment.
    positions[next - 1] = queued;
    boundaryCount = next;
  } else {
    positions[next] = queued;
    updates[next] = now;
    boundaryCount = next + 1;
  }
  requestCleanupScheduling();
  return queued;
}

/*
 * A drain is one call of `disposeOlderThanUpdates`. An update is a
 * `writeSource` or a batch commit (batch.ts,
 * `countUpdateAndScheduleCleanupIfIdle`). The update count of an entry is the value of `updateCount` at
 * the first drain after the entry was queued, and its age is the current
 * `updateCount` minus that. An entry queued before some updates that end
 * before that drain is judged younger than it is by their number, never older.
 *
 * Internal invariant: `positions[0]` to `positions[boundaryCount - 1]` are
 * positive and non-decreasing, and `updates[0]` to `updates[boundaryCount - 1]`
 * are increasing. When `boundaryCount > 0` and the queue holds `marker` at index
 * `positions[boundaryCount - 1]`, every entry below `positions[i]` was queued
 * before a drain at which `updateCount` was at most `updates[i]`, and the
 * entries above the marker were queued after the last drain. Entries are
 * appended only at the end, and `disposeNext`, `disposeAll`, and `takeUnneeded`
 * remove entries only from the end, so no entry below the marker moves while
 * the marker stays.
 */
const positions: Array<number> = [];

const updates: Array<number> = [];

let boundaryCount = 0;

/**
 * An `UNCOMPUTED` node that a drain puts at its boundary. A disposal skips an
 * `UNCOMPUTED` node, and nothing else queues this node, so it stays at its
 * index until a call removes it together with every entry above it.
 */
let marker: MutableDerivedNode<unknown> | undefined;
