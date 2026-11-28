import { heapIsEmpty } from './heap';
import { markDependents, markedUnneededCount, storeValue } from './marking';
import type { MutableSourceNode, SourceNode } from './nodes';
import { callOnChanges, runHeap } from './pull';
import { disposeMarked, scheduleIfPending } from './cleanup';

let batchDepth = 0;

const FLUSH_IDLE = 0;
const FLUSH_RUNNING = 1;

type FlushState = typeof FLUSH_IDLE | typeof FLUSH_RUNNING;

let flushState: FlushState = 0 satisfies typeof FLUSH_IDLE;

/**
 * Opens a batch. Each write until the matching `endWriteBatch` marks at once,
 * and the flush of the outermost batch recomputes the necessary nodes on the
 * recompute heap. A nested batch joins the open batch.
 *
 * Contract: each `startWriteBatch` is matched by one `endWriteBatch`, called outside
 * computations and `onChange` callbacks. Between them, the caller writes,
 * releases, and opens nested batches, and does not call `readDerivedNode` or
 * `retainDerivedNode`.
 */
export function startWriteBatch(): void {
  batchDepth += 1;
}

/**
 * Closes a batch. The outermost `endWriteBatch` flushes: it recomputes the
 * nodes on the recompute heap in order of height, then calls the `onChange` of
 * each retain of each node whose value a recompute changed.
 *
 * Contract: as `startWriteBatch`.
 */
export function endWriteBatch(): void {
  batchDepth -= 1;
  if (batchDepth === 0) {
    flushOrDisposeMarked();
  }
  scheduleIfOutermost();
}

/**
 * Stores `value` and marks the dependents of `source`. Outside a batch it
 * flushes before it returns, as a batch of one write does.
 *
 * Contract: called outside computations and `onChange` callbacks.
 */
export function writeSource<TValue>(
  source: SourceNode<TValue>,
  value: TValue,
): void {
  const first = storeValue(source as MutableSourceNode<TValue>, value);
  if (first === undefined) {
    return;
  }
  markDependents(first);
  flushIfOutsideBatch();
  scheduleIfOutermost();
}

/** Outside a batch, flushes, or disposes the nodes marking left unneeded. */
export function flushIfOutsideBatch(): void {
  if (batchDepth === 0) {
    flushOrDisposeMarked();
  }
}

function flushOrDisposeMarked(): void {
  if (!heapIsEmpty()) {
    flush();
  } else if (markedUnneededCount > 0) {
    disposeMarked();
  }
}

/**
 * An outermost operation is a call to `writeSource`, `endWriteBatch`,
 * `retainDerivedNode`, `releaseRetain`, or `readDerivedNode` made with no
 * batch open and no flush running, or the `endWriteBatch` that closes the
 * outermost batch.
 *
 * Internal invariant: a top-level read never runs inside a computation or a
 * batch body (its contract), so a top-level read inside an `onChange` is the
 * only nesting of operations outside a batch, and the flush state covers it.
 */
export function scheduleIfOutermost(): void {
  if (batchDepth === 0 && flushState === (0 satisfies typeof FLUSH_IDLE)) {
    scheduleIfPending();
  }
}

/**
 * `scheduleIfOutermost` for `readDerivedNode`, which runs outside batch bodies
 * (its contract), so only the flush state decides whether it is outermost.
 */
export function scheduleIfNotFlushing(): void {
  if (flushState === (0 satisfies typeof FLUSH_IDLE)) {
    scheduleIfPending();
  }
}

/**
 * Guarantee: every `onChange` runs after the flush has emptied the recompute
 * heap, in the order of the recomputes that changed the nodes' values.
 *
 * Internal invariant: an `onChange` writes nothing, so it puts no node on the
 * recompute heap and none on the marked-unneeded list.
 */
function flush(): void {
  flushState = 1 satisfies typeof FLUSH_RUNNING;
  runHeap();
  if (markedUnneededCount > 0) {
    disposeMarked();
  }
  callOnChanges();
  flushState = 0 satisfies typeof FLUSH_IDLE;
}
