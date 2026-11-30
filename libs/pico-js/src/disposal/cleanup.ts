import {
  UNCOMPUTED,
  CLEAN,
  SCHEDULE_NOT_PENDING,
  SCHEDULE_PENDING,
  DISPOSE_FROM_CLEANUP_QUEUE,
  DISPOSE_MARKED,
} from '../state';
import { unlinkAllSources, unlinkDerivedEdge } from '../graph/edges';
import {
  clearMarkedUnneeded,
  markedUnneeded,
  markedUnneededCount,
} from '../graph/marking';
import type { MutableDerivedNode } from '../graph/nodes';

/**
 * The same node can be queued more than once and can become needed again
 * before disposal. Each queue entry must be checked when it is drained.
 * An unneeded node with a cached value belongs here or on the current write's
 * marked-unneeded list. A tracked read can briefly hold it between pulling
 * its value and linking its new dependent.
 */
export const cleanupQueue: Array<MutableDerivedNode<unknown>> = [];

type ScheduleStatus = typeof SCHEDULE_NOT_PENDING | typeof SCHEDULE_PENDING;

/** A pending request runs at the end of the outermost operation. */
export let scheduleStatus: ScheduleStatus = SCHEDULE_NOT_PENDING;

export function addToCleanupQueue(node: MutableDerivedNode<unknown>): void {
  if (cleanupQueue.length === 0) {
    scheduleStatus = SCHEDULE_PENDING;
  }
  cleanupQueue.push(node);
}

export function requestSchedule(): void {
  scheduleStatus = SCHEDULE_PENDING;
}

export function clearSchedulePending(): void {
  scheduleStatus = SCHEDULE_NOT_PENDING;
}

/**
 * Pops one entry off the cleanup queue and disposes its node if the node is
 * still unneeded and not `UNCOMPUTED`. Disposing a node puts each of its
 * derived dependencies that becomes unneeded on the cleanup queue. Returns
 * whether the cleanup queue is non-empty.
 *
 * Contract: called outside computations, batches, and `onChange` callbacks.
 */
export function disposeNext(): boolean {
  const node = cleanupQueue.pop();
  if (
    node !== undefined &&
    node.firstRetain === undefined &&
    node.firstDependent === undefined &&
    node.status !== UNCOMPUTED
  ) {
    disposeNode(node, DISPOSE_FROM_CLEANUP_QUEUE, undefined);
  }
  if (cleanupQueue.length > 0) {
    return true;
  }
  scheduleStatus = SCHEDULE_NOT_PENDING;
  return false;
}

/**
 * Disposes every unneeded node on the cleanup queue, and each node that a
 * disposal leaves unneeded.
 *
 * Guarantee: after `disposeNext` returns false, and after `disposeAll`
 * returns, the cleanup queue is empty and no scheduler call is pending.
 *
 * Contract: as `disposeNext`.
 */
export function disposeAll(): void {
  while (true) {
    const node = cleanupQueue.pop();
    if (node === undefined) {
      scheduleStatus = SCHEDULE_NOT_PENDING;
      return;
    }
    if (
      node.firstRetain === undefined &&
      node.firstDependent === undefined &&
      node.status !== UNCOMPUTED
    ) {
      disposeNode(node, DISPOSE_FROM_CLEANUP_QUEUE, undefined);
    }
  }
}

type DisposalKind = typeof DISPOSE_FROM_CLEANUP_QUEUE | typeof DISPOSE_MARKED;

/**
 * During a drain, push dependencies directly to the cleanup queue so the
 * drain cannot schedule itself again. During marking, dispose newly unneeded
 * dirty dependencies in the same pass and queue clean ones for later.
 */
export function disposeNode(
  node: MutableDerivedNode<unknown>,
  kind: DisposalKind,
  initialStack: Array<MutableDerivedNode<unknown>> | undefined,
): Array<MutableDerivedNode<unknown>> | undefined {
  let stack = initialStack;
  const firstSource = node.firstSourceDependency;
  if (firstSource !== undefined) {
    unlinkAllSources(firstSource);
  }
  let edge = node.firstDerivedDependency;
  while (edge !== undefined) {
    unlinkDerivedEdge(edge);
    const dependency = edge.dependency;
    if (
      dependency.firstDependent === undefined &&
      dependency.firstRetain === undefined
    ) {
      if (kind === DISPOSE_MARKED) {
        if (dependency.status === CLEAN) {
          addToCleanupQueue(dependency);
        } else {
          (stack ??= []).push(dependency);
        }
      } else {
        cleanupQueue.push(dependency);
      }
    }
    edge = edge.nextDependency;
  }
  node.firstSourceDependency = undefined;
  node.lastSourceDependency = undefined;
  node.firstDerivedDependency = undefined;
  node.lastDerivedDependency = undefined;
  node.beyondStop = undefined;
  node.status = UNCOMPUTED;
  node.value = undefined;
  return stack;
}

/**
 * Internal invariant: a dependency that a disposal here leaves unneeded is
 * disposed too if it is not `CLEAN`, because the same write marked it. If it
 * is `CLEAN`, it goes on the cleanup queue with its value.
 */
export function disposeMarked(): void {
  let stack: Array<MutableDerivedNode<unknown>> | undefined;
  for (let index = 0; index < markedUnneededCount; index += 1) {
    let node: MutableDerivedNode<unknown> | undefined = markedUnneeded[index];
    while (node !== undefined) {
      if (
        node.firstRetain === undefined &&
        node.firstDependent === undefined &&
        node.status !== UNCOMPUTED &&
        node.status !== CLEAN
      ) {
        stack = disposeNode(node, DISPOSE_MARKED, stack);
      }
      node = stack?.pop();
    }
  }
  clearMarkedUnneeded();
}
