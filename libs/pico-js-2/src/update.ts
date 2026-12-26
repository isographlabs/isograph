import { assertIdle, setActivity } from './activity';
import { enterWriteBatch, isWriteBatchOpen, leaveWriteBatch } from './batch';
import { callSchedulerIfRequested, freeMarkedUnneeded } from './cleanup';
import { markDependentsDirty } from './marking';
import type { MutableSourceNode } from './nodes';
import { changedNodes, refreshQueuedNodes } from './pull';
import type { SourceNode } from './types';

/** The sources that were written in the open batch. */
const writtenSources: Array<MutableSourceNode> = [];

/**
 * Replaces the value of `source`. Outside a batch, it also refreshes the nodes
 * that callbacks need and calls the callbacks, before it returns.
 *
 * Contract: called outside computations and `onChange` callbacks.
 */
export function writeSource<TValue>(
  source: SourceNode<TValue>,
  value: NoInfer<TValue>,
): void {
  assertIdle();
  const mutableSource = source as MutableSourceNode;
  mutableSource.value = value;
  if (isWriteBatchOpen()) {
    writtenSources.push(mutableSource);
  } else {
    markDependentsDirty(mutableSource);
    update();
  }
}

/**
 * Opens a write batch. The writes of a batch are one update, which runs when
 * the outermost batch ends.
 *
 * Contract: ended by one `endWriteBatch`, before the program yields. Until
 * then, only sources are written and retains released.
 */
export function startWriteBatch(): void {
  assertIdle();
  enterWriteBatch();
}

export function endWriteBatch(): void {
  assertIdle();
  if (leaveWriteBatch() === 0) {
    let source = writtenSources.pop();
    while (source !== undefined) {
      markDependentsDirty(source);
      source = writtenSources.pop();
    }
    update();
  }
}

/** Contract: the dependents of every written source are marked. */
function update(): void {
  setActivity('Computing');
  refreshQueuedNodes();
  freeMarkedUnneeded();
  if (changedNodes.length > 0) {
    setActivity('Notifying');
    callOnChanges();
  }
  setActivity('Idle');
  callSchedulerIfRequested();
}

function callOnChanges(): void {
  for (const node of changedNodes) {
    let retain = node.firstRetain;
    while (retain !== undefined) {
      retain.onChange?.(node.value);
      retain = retain.nextRetain;
    }
  }
  changedNodes.length = 0;
}
