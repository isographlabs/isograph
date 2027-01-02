import { assertNotComputing } from './activity';
import { unlinkEdge } from './edges';
import type { MutableDerivedNode } from './nodes';

/**
 * Computed nodes that had no dependent and no retain when they were added.
 * Every computed node without a dependent and without a retain is here or in
 * `markedUnneeded`. A node can be here twice, and can be needed again.
 */
const cleanupQueue: Array<MutableDerivedNode> = [];

let scheduleState: 'Idle' | 'Requested' = 'Idle';

/** Nodes that the running update marked and that nothing needs. */
export const markedUnneeded: Array<MutableDerivedNode> = [];

/**
 * Pico calls `schedule` at the end of an operation that put the first node on
 * the cleanup queue. Assigning `scheduler.schedule` replaces the default, which
 * calls `disposeAll` when the program is idle.
 *
 * Contract: after a call, the scheduler calls `disposeAll`, or calls
 * `disposeNext` until it returns false.
 */
export const scheduler: { schedule: () => void } = {
  schedule: () => {
    if (typeof requestIdleCallback === 'function') {
      requestIdleCallback(() => disposeAll());
    } else {
      setTimeout(disposeAll, 0);
    }
  },
};

export function callSchedulerIfRequested(): void {
  if (scheduleState === 'Requested') {
    scheduleState = 'Idle';
    scheduler.schedule();
  }
}

/**
 * Frees one node of the cleanup queue, if nothing needs it. Returns whether the
 * queue still holds a node.
 */
export function disposeNext(): boolean {
  assertNotComputing();
  const node = cleanupQueue.pop();
  if (node !== undefined && node.status !== 'Uncomputed' && isUnneeded(node)) {
    freeNode(node, cleanupQueue);
  }
  if (cleanupQueue.length > 0) {
    return true;
  }
  scheduleState = 'Idle';
  return false;
}

/** Frees every computed node that no retained node depends on. */
export function disposeAll(): void {
  while (disposeNext()) {}
}

export function queueForCleanup(node: MutableDerivedNode): void {
  if (cleanupQueue.length === 0) {
    scheduleState = 'Requested';
  }
  cleanupQueue.push(node);
}

export function queueForCleanupIfUnneeded(node: MutableDerivedNode): void {
  if (isUnneeded(node)) {
    queueForCleanup(node);
  }
}

/**
 * Frees the nodes that this update marked and that nothing needs. Without this,
 * each later write would visit them until the scheduler runs.
 */
export function freeMarkedUnneeded(): void {
  let node = markedUnneeded.pop();
  while (node !== undefined) {
    if (isUnneeded(node)) {
      freeNode(node, markedUnneeded);
    }
    node = markedUnneeded.pop();
  }
}

function isUnneeded(node: MutableDerivedNode): boolean {
  return node.firstDependent === undefined && node.firstRetain === undefined;
}

/**
 * Drops the value and the edges of `node`. A dependency that this leaves
 * unneeded goes on the cleanup queue if it is `Clean`, and on `markedQueue`
 * otherwise.
 */
function freeNode(
  node: MutableDerivedNode,
  markedQueue: Array<MutableDerivedNode>,
): void {
  for (const edge of node.edges) {
    unlinkEdge(edge);
    const dependency = edge.dependency;
    if (dependency.kind !== 'Source' && isUnneeded(dependency)) {
      if (dependency.status !== 'Clean') {
        markedQueue.push(dependency);
      } else {
        queueForCleanup(dependency);
      }
    }
  }
  if (node.kind === 'Join') {
    node.edges.pop();
  }
  node.status = 'Uncomputed';
  node.value = undefined;
}
