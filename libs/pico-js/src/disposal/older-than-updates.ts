import { cascadeLeft, drainOlderEntries } from './age-drain';
import { cleanupQueue, clearSchedulePending, requestSchedule } from './cleanup';
import { createDerivedNode, type MutableDerivedNode } from '../graph/nodes';
import { updateCount } from './update-counter';

/*
 * A drain is one call of `disposeOlderThanUpdates`. An update is a
 * `writeSource` or an `endWriteBatch` that ends outermost (batch.ts,
 * `endUpdate`). The update count of an entry is the value of `updateCount` at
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

/**
 * Disposes each node whose newest cleanup queue entry is at least `minAge`
 * updates old and that is still unneeded, where an update is a `writeSource`
 * or an `endWriteBatch` that ends outermost. Drains in between do not age an
 * entry. An entry's age counts from the first call of `disposeOlderThanUpdates`
 * after it was queued, so it can be short by the number of updates between its
 * enqueue and that call, and the entry is never freed early. Drops the older
 * entries of every node, and every entry of a node that is needed or
 * `UNCOMPUTED`. Keeps the newer entries, in their order, at the front of the
 * queue. The nodes that its disposals leave unneeded, and the nodes that
 * disposing those leaves unneeded in turn, it disposes in the same call: the
 * age rule applies to the entries that releases, unlinks, and top-level reads
 * queue, not to those that its own disposals queue. Returns the number of
 * entries still queued. When
 * that is not 0, pico-js calls `scheduler.schedule` again at the end of the
 * next outermost operation, so a scheduler that drains once per call never
 * runs while the app is idle.
 *
 * With `budget`, an `IdleDeadline` or a `performance.now()` timestamp, it
 * stops disposing when the budget runs out, but not before its first
 * disposal, and keeps the rest queued: the old entries with their ages, and
 * the entries that its disposals queued with cascade status, so the next
 * drain disposes them whatever `minAge` is. The scan of the whole queue that
 * precedes the disposals is not budgeted.
 *
 * Detects a `disposeNext`, `disposeAll`, or `takeUnneeded` since the last drain
 * that removed the entry at the last boundary, and then treats every entry as
 * queued at the current update count.
 *
 * Contract: `minAge` is an integer. Called outside computations, batches, and
 * `onChange` callbacks.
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
  const queued = drainOlderEntries(
    eligibleEnd,
    positions,
    count,
    marker,
    outOfTime,
  );
  // The cascade entries that the drain did not reach form the first segment,
  // whose count -Infinity makes it old enough for every `minAge`.
  const front = cascadeLeft;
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
    clearSchedulePending();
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
  requestSchedule();
  return queued;
}
