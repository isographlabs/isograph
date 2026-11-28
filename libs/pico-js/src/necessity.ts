import { engineCounters } from './counters';
import { addToHeap, isOnHeap, removeFromHeap } from './heap';
import { markMaybeDirtyAbove } from './marking';
import {
  type CLEAN,
  type OBSERVED,
  type UNCOMPUTED,
  type MutableDerivedNode,
} from './nodes';

/**
 * Makes `node` necessary, and each unnecessary derived dependency below it,
 * as Incremental's `became_necessary` does: each derived dependency gains a
 * necessary dependent, becomes necessary first if it was not, and `node` gets
 * a height of one more than its tallest derived dependency, or 0. `node` goes
 * on the recompute heap if it is not `CLEAN`.
 *
 * Contract: `node` is unnecessary.
 */
export function becomeNecessary(node: MutableDerivedNode<unknown>): void {
  if (PICO_COUNT) {
    engineCounters.becameNecessary += 1;
  }
  node.height = 0;
  let edge = node.firstDerivedDependency;
  while (edge !== undefined) {
    const dependency = edge.dependency;
    dependency.necessaryDependents += 1;
    if (dependency.height < 0) {
      becomeNecessary(dependency);
    }
    if (dependency.height >= node.height) {
      node.height = dependency.height + 1;
    }
    edge = edge.nextDependency;
  }
  if (node.status !== (3 satisfies typeof CLEAN)) {
    addToHeap(node);
  }
}

/**
 * Makes `node` unnecessary, as Incremental's `became_unnecessary` does: it
 * drops the node's height, takes it off the recompute heap, and takes a
 * necessary dependent from each derived dependency, making each one left with
 * none and no `onChange` unnecessary too. A node that leaves the heap keeps
 * its status, and the `CLEAN` nodes above it become `MAYBE_DIRTY`, as above any
 * unnecessary node that is not `CLEAN`.
 *
 * Contract: `node` is necessary, has no callback, and has no necessary
 * dependent.
 */
export function becomeUnnecessary(node: MutableDerivedNode<unknown>): void {
  if (PICO_COUNT) {
    engineCounters.becameUnnecessary += 1;
  }
  if (isOnHeap(node)) {
    removeFromHeap(node);
  }
  node.height = -1;
  if (
    node.status !== (3 satisfies typeof CLEAN) &&
    node.status !== (0 satisfies typeof UNCOMPUTED) &&
    node.firstDependent !== undefined
  ) {
    markMaybeDirtyAbove(node, undefined);
  }
  let edge = node.firstDerivedDependency;
  while (edge !== undefined) {
    const dependency = edge.dependency;
    dependency.necessaryDependents -= 1;
    if (
      dependency.necessaryDependents === 0 &&
      dependency.evaluation !== (1 satisfies typeof OBSERVED)
    ) {
      becomeUnnecessary(dependency);
    }
    edge = edge.nextDependency;
  }
}

/**
 * The nodes that lost their last necessary dependent during the running
 * computations, in the order they lost it. Each run settles the entries that
 * its own reads and trim added, after its trim, so a node that a run stops
 * reading at one position and reads at another stays necessary.
 *
 * Internal invariant: the first `pendingCount` entries are in use, and every
 * later entry is `undefined`.
 */
const pending: Array<MutableDerivedNode<unknown> | undefined> = [];
let pendingCount = 0;

export function pendingMark(): number {
  return pendingCount;
}

/** Removes an edge from a necessary dependent to `dependency` from its count. */
export function loseNecessaryDependent(
  dependency: MutableDerivedNode<unknown>,
): void {
  dependency.necessaryDependents -= 1;
  if (
    dependency.necessaryDependents === 0 &&
    dependency.evaluation !== (1 satisfies typeof OBSERVED)
  ) {
    pending[pendingCount] = dependency;
    pendingCount += 1;
  }
}

/**
 * Makes each node of the entries from `from` on that is still necessary,
 * without a callback, and without a necessary dependent unnecessary, and drops those
 * entries.
 */
export function settlePending(from: number): void {
  for (let index = from; index < pendingCount; index += 1) {
    const node = pending[index]!;
    pending[index] = undefined;
    if (
      node.height >= 0 &&
      node.necessaryDependents === 0 &&
      node.evaluation !== (1 satisfies typeof OBSERVED)
    ) {
      becomeUnnecessary(node);
    }
  }
  pendingCount = from;
}
