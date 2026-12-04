import {
  FLUSH_IDLE,
  DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY,
  DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY,
} from '../state';
import {
  markedUnneededCount,
  markDependentsOfWrittenSource,
  storeSourceValueAndFindDependentsToMark,
} from '../graph/marking';
import type {
  MutableDerivedNode,
  MutableSourceNode,
  PendingWriteStatus,
  SourceNode,
} from '../graph/nodes';
import { disposeMarkedUnneededNodes } from '../disposal/cleanup';
import { refreshQueuedNodesAndNotifyCallbacks, flushState } from './flush';
import { scheduleCleanupIfRequested } from '../disposal/schedule';
import { incrementUpdateCount } from '../disposal/update-counter';

/** Stage a write in the open batch, or publish it immediately when no batch is open. */
export function writeSource<TValue>(
  source: SourceNode<TValue>,
  value: TValue,
): void {
  if (pendingCount !== CLOSED_BATCH) {
    const pending = source as MutableSourceNode<unknown>;
    const status = pending.dependentsStatus;
    let index;
    if (status <= DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY) {
      index = pendingCount++;
      // No dependent runs during a batch. Keep the original status in the
      // low bit and use the remaining bits for this source's array position.
      pending.dependentsStatus = ((index + 1) * 2 +
        status) as PendingWriteStatus;
      sources[index] = pending;
    } else {
      index = Math.floor(status / 2) - 1;
    }
    values[index] = value;
    return;
  }
  const firstDependentToMark = storeSourceValueAndFindDependentsToMark(
    source as MutableSourceNode<TValue>,
    value,
  );
  if (firstDependentToMark === undefined) return;
  flushQueuedNodesOrDisposeMarkedNodes(
    markDependentsOfWrittenSource(undefined, firstDependentToMark),
  );
  countUpdateAndScheduleCleanupIfIdle();
}

// A nonnegative count tracks distinct sources staged in the open batch.
const CLOSED_BATCH = -1;
let pendingCount = CLOSED_BATCH;
const sources: Array<MutableSourceNode<unknown> | undefined> = [];
const values: Array<unknown> = [];

export function flushQueuedNodesOrDisposeMarkedNodes(
  queue: Array<MutableDerivedNode<unknown>> | undefined,
): void {
  if (queue !== undefined) {
    refreshQueuedNodesAndNotifyCallbacks(queue);
  } else if (markedUnneededCount > 0) {
    disposeMarkedUnneededNodes();
  }
}

function countUpdateAndScheduleCleanupIfIdle(): void {
  if (flushState === FLUSH_IDLE) {
    incrementUpdateCount();
    scheduleCleanupIfRequested();
  }
}

/** Open one synchronous write batch. Callers must not nest batches or read or retain nodes inside one. */
export function startWriteBatch(): void {
  if (pendingCount !== CLOSED_BATCH)
    throw new Error('A write batch is already open.');
  pendingCount = 0;
}

/** Publish the last write to each source, refresh the graph, then notify subscribers. */
export function endWriteBatch(): void {
  const count = pendingCount;
  if (count === CLOSED_BATCH) return;
  pendingCount = CLOSED_BATCH;
  let queue: Array<MutableDerivedNode<unknown>> | undefined;
  for (let index = 0; index < count; index += 1) {
    const source = sources[index]!;
    const value = values[index];
    sources[index] = undefined;
    values[index] = undefined;
    source.dependentsStatus =
      (source.dependentsStatus & 1) === 0
        ? DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY
        : DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY;
    const edge = storeSourceValueAndFindDependentsToMark(source, value);
    if (edge !== undefined) queue = markDependentsOfWrittenSource(queue, edge);
  }
  // Reuse the first 256 cleared slots after a larger batch. Both arrays
  // discard slots beyond that limit before subscribers run.
  if (count > 256) {
    sources.length = 256;
    values.length = 256;
  }
  flushQueuedNodesOrDisposeMarkedNodes(queue);
  countUpdateAndScheduleCleanupIfIdle();
}

/**
 * An outermost operation is a call to `writeSource`, `endWriteBatch`,
 * `retainDerivedNode`, `releaseRetain`, or `readDerivedOutsideComputation` made with no
 * batch open and no flush running, or the `endWriteBatch` that commits the writes.
 *
 * Internal invariant: a top-level read never runs inside a computation or a
 * batch body (its contract), so a top-level read inside an `onChange` is the
 * only nesting of operations outside a batch, and the flush state covers it.
 */
export function scheduleCleanupIfOutsideBatchAndFlush(): void {
  if (pendingCount === CLOSED_BATCH && flushState === FLUSH_IDLE) {
    scheduleCleanupIfRequested();
  }
}

/**
 * Top-level reads are forbidden in batch bodies. An onChange callback can
 * still read during a flush.
 */
export function scheduleCleanupIfNotFlushing(): void {
  if (flushState === FLUSH_IDLE) {
    scheduleCleanupIfRequested();
  }
}
