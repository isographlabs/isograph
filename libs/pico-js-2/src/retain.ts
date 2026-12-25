import { assertIdle, setActivity } from './activity';
import { assertNoWriteBatch } from './batch';
import { callSchedulerIfRequested, queueForCleanupIfUnneeded } from './cleanup';
import { addNecessity, removeNecessity } from './necessity';
import type { MutableDerivedNode, MutableRetain } from './nodes';
import { pull } from './pull';
import type { DerivedNode, Retain } from './types';

/**
 * Computes `node` and keeps it computed until the retain is released. After
 * each write or batch that changed the value of the node, Pico calls `onChange`
 * once with the new value.
 *
 * Contract: called outside computations, write batches and `onChange`
 * callbacks. `onChange` does not throw, and calls nothing in Pico except
 * `readDerivedNode`.
 */
export function retainDerivedNode<TValue>(
  node: DerivedNode<TValue>,
  onChange?: (value: TValue) => void,
): Retain<TValue> {
  assertIdle();
  assertNoWriteBatch();
  const mutableNode = node as MutableDerivedNode;
  setActivity('Computing');
  pull(mutableNode);
  setActivity('Idle');
  const next = mutableNode.firstRetain;
  const retain = {
    node: mutableNode,
    onChange,
    status: 'Held',
    previousRetain: undefined,
    nextRetain: next,
  } as MutableRetain;
  if (next !== undefined) {
    next.previousRetain = retain;
  }
  mutableNode.firstRetain = retain;
  if (onChange !== undefined) {
    addNecessity(mutableNode);
  }
  callSchedulerIfRequested();
  return retain as Retain<TValue>;
}

/**
 * Releases `retain`. The value stays cached until the scheduler or a write
 * frees it.
 *
 * Contract: called once for each retain, outside computations and `onChange`
 * callbacks.
 */
export function releaseRetain<TValue>(retain: Retain<TValue>): void {
  assertIdle();
  const mutableRetain = retain as MutableRetain;
  if (mutableRetain.status === 'Released') {
    throw new Error('The retain was already released.');
  }
  mutableRetain.status = 'Released';
  const { node, previousRetain: previous, nextRetain: next } = mutableRetain;
  if (previous === undefined) {
    node.firstRetain = next;
  } else {
    previous.nextRetain = next;
  }
  if (next !== undefined) {
    next.previousRetain = previous;
  }
  if (mutableRetain.onChange !== undefined) {
    removeNecessity(node);
  }
  queueForCleanupIfUnneeded(node);
  callSchedulerIfRequested();
}
