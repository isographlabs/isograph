import { FLUSH_IDLE } from '../state';
import {
  markedUnneededCount,
  markDependentsOfWrittenSource,
  storeSourceValueAndFindDependentsToMark,
} from '../graph/marking';
import type {
  MutableDerivedNode,
  MutableSourceNode,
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
  if (firstPendingSource !== CLOSED_BATCH) {
    // Each entry keeps the value paired with its source at this call. The
    // batch erases the value type because different sources can share a batch.
    const pending = source as MutableSourceNode<unknown>;
    if (firstPendingSource === pending) {
      firstPendingValue = value;
    } else if (firstPendingSource === undefined) {
      firstPendingSource = pending;
      firstPendingValue = value;
    } else {
      (otherWrites ??= new Map()).set(pending, value);
    }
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

// CLOSED_BATCH means no batch is open. undefined means the open batch has no writes.
const CLOSED_BATCH = Symbol('closed batch');

let firstPendingSource:
  | MutableSourceNode<unknown>
  | undefined
  | typeof CLOSED_BATCH = CLOSED_BATCH;

let firstPendingValue: unknown;

let otherWrites: Map<MutableSourceNode<unknown>, unknown> | undefined;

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
  if (firstPendingSource !== CLOSED_BATCH)
    throw new Error('A write batch is already open.');
  firstPendingSource = undefined;
}

/** Publish the last write to each source, refresh the graph, then notify subscribers. */
export function endWriteBatch(): void {
  const source = firstPendingSource;
  if (source === CLOSED_BATCH) return;
  firstPendingSource = CLOSED_BATCH;
  let queue: Array<MutableDerivedNode<unknown>> | undefined;
  if (source !== undefined) {
    const firstDependentToMark = storeSourceValueAndFindDependentsToMark(
      source,
      firstPendingValue,
    );
    firstPendingValue = undefined;
    if (firstDependentToMark !== undefined)
      queue = markDependentsOfWrittenSource(undefined, firstDependentToMark);
    if (otherWrites !== undefined) {
      for (const [other, value] of otherWrites) {
        const edge = storeSourceValueAndFindDependentsToMark(other, value);
        if (edge !== undefined)
          queue = markDependentsOfWrittenSource(queue, edge);
      }
      otherWrites = undefined;
    }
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
  if (firstPendingSource === CLOSED_BATCH && flushState === FLUSH_IDLE) {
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
