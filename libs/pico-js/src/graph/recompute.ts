import { addToCleanupQueue } from '../disposal/cleanup';
import { CHANGED, CLEAN, UNCHANGED } from '../state';
import {
  type Edge,
  removeEdgeFromDerivedDependents,
  unlinkRemainingSourceDependencies,
} from './edges';
import {
  markDependentsOfChangedDerivedNode,
  markMaybeDirtyDependentsDirty,
} from './marking';
import type { MutableDerivedNode } from './nodes';

/**
 * The first run starts with empty dependency lists. Every edge it creates
 * belongs to this run, so there are no old edges to unlink.
 */
export function computeInitialDerivedValue<TValue>(
  node: MutableDerivedNode<TValue>,
): TValue {
  const value = node.computation(node, undefined);
  node.status = CLEAN;
  node.value = value;
  return value;
}

export function recomputeValueAndMarkDependents<TValue>(
  node: MutableDerivedNode<TValue>,
): TValue {
  const previous = node.value;
  const value = rerunComputationAndUpdateDependencies(node, previous);
  if (value === previous) {
    return previous;
  }
  node.value = value;
  // A reader marked `MAYBE_DIRTY` now has a confirmed change to a direct
  // input. Its next refresh can skip verification and rerun immediately.
  markMaybeDirtyDependentsDirty(node.firstDependent);
  return value;
}

function rerunComputationAndUpdateDependencies<TValue>(
  node: MutableDerivedNode<TValue>,
  previous: TValue,
): TValue {
  // Reuse the source and derived dependency lists in read order. Each
  // last*Dependency marks the end of the part used by this computation.
  // Reset both cursors to start before the first edge. As reads arrive, reuse
  // the next edge (retargeting it if the input changed) or append a new edge
  // when needed. The cursor then points to the edge for that read.
  node.lastSourceDependency = undefined;
  node.lastDerivedDependency = undefined;
  const value = node.computation(node, previous);
  // If the previous run read sources A then B, its list has two edges.
  // If this run reads only A, lastSourceDependency points to the edge for A.
  // Only the edge for B needs to be unlinked.
  unlinkUnreadDependencies(node);
  node.status = CLEAN;
  return value;
}

/**
 * Unlink the edges after the last read in each dependency list. If the
 * computation read no inputs of that kind, unlink the whole list.
 */
function unlinkUnreadDependencies(node: MutableDerivedNode<unknown>): void {
  const lastSource = node.lastSourceDependency;
  if (lastSource === undefined) {
    const first = node.firstSourceDependency;
    if (first !== undefined) {
      unlinkRemainingSourceDependencies(first);
      node.firstSourceDependency = undefined;
    }
  } else if (lastSource.nextDependencyEdge !== undefined) {
    unlinkRemainingSourceDependencies(lastSource.nextDependencyEdge);
    lastSource.nextDependencyEdge = undefined;
  }
  const lastDerived = node.lastDerivedDependency;
  if (lastDerived === undefined) {
    const first = node.firstDerivedDependency;
    if (first !== undefined) {
      unlinkRemainingDerivedDependencies(first);
      node.firstDerivedDependency = undefined;
    }
  } else if (lastDerived.nextDependencyEdge !== undefined) {
    unlinkRemainingDerivedDependencies(lastDerived.nextDependencyEdge);
    lastDerived.nextDependencyEdge = undefined;
  }
}

function unlinkRemainingDerivedDependencies(
  first: Edge<MutableDerivedNode<unknown>>,
): void {
  let edge: Edge<MutableDerivedNode<unknown>> | undefined = first;
  do {
    removeEdgeFromDerivedDependents(edge);
    const dependency = edge.dependency;
    if (
      dependency.firstDependent === undefined &&
      dependency.firstRetain === undefined
    ) {
      addToCleanupQueue(dependency);
    }
    edge = edge.nextDependencyEdge;
  } while (edge !== undefined);
}

/**
 * A downstream node with a callback can be waiting for this result. If it
 * changes, `markDependentsOfChangedDerivedNode` queues those readers for refresh. Returning
 * `CHANGED` tells `refreshNodeAndRecordChange` to record this node for notification.
 */
export function recomputeAndQueueAffectedDependents(
  flushQueue: Array<MutableDerivedNode<unknown>>,
  node: MutableDerivedNode<unknown>,
): typeof CHANGED | typeof UNCHANGED {
  const previous = node.value;
  const value = rerunComputationAndUpdateDependencies(node, previous);
  if (value === previous) {
    return UNCHANGED;
  }
  node.value = value;
  if (node.firstDependent !== undefined) {
    markDependentsOfChangedDerivedNode(flushQueue, node);
  }
  return CHANGED;
}
