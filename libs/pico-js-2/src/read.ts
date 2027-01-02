import { assertNotComputing, setActivity } from './activity';
import { assertNoWriteBatch } from './batch';
import { callSchedulerIfRequested, queueForCleanup } from './cleanup';
import type { MutableDerivedNode } from './nodes';
import { pull } from './pull';
import type { DerivedNode } from './types';

/**
 * Brings `node` up to date and returns its value. The value stays cached until
 * the scheduler or a write frees it, unless something retains the node.
 *
 * Contract: called outside computations and write batches.
 */
export function readDerivedNode<TValue>(node: DerivedNode<TValue>): TValue {
  assertNotComputing();
  assertNoWriteBatch();
  const mutableNode = node as MutableDerivedNode;
  const statusBefore = mutableNode.status;
  const activityBefore = setActivity('Computing');
  const value = pull(mutableNode);
  setActivity(activityBefore);
  if (statusBefore === 'Uncomputed') {
    queueForCleanup(mutableNode);
  }
  callSchedulerIfRequested();
  return value as TValue;
}
