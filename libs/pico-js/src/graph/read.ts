import { scheduleCleanupIfNotFlushing } from '../batch/batch';
import { addToCleanupQueue } from '../disposal/cleanup';
import { DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY } from '../state';
import type {
  CallingNode,
  DerivedNode,
  MutableDerivedNode,
  MutableSourceNode,
  SourceNode,
} from './nodes';
import {
  type Edge,
  addEdgeToDerivedDependents,
  addEdgeToSourceDependents,
  createSourceEdge,
  moveEdgeBeforeKnownMarkedDependents,
  removeEdgeFromDerivedDependents,
  removeEdgeFromSourceDependents,
} from './edges';
import { getCurrentDerivedValue } from './refresh';

/**
 * Returns the value of `source` and records it as a dependency of
 * `callingNode`.
 *
 * Contract: called only while the computation of `callingNode` runs.
 */
export function readSource<TValue>(
  callingNode: CallingNode,
  source: SourceNode<TValue>,
): TValue {
  const mutableCallingNode = callingNode as MutableDerivedNode<unknown>;
  const mutableSource = source as MutableSourceNode<unknown>;
  // A write records that every node in the source's dependents list is
  // `DIRTY`, so the next write skips marking. The calling node is `CLEAN` in
  // that list once this computation finishes, so the read clears the record.
  mutableSource.dependentsStatus = DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY;
  // On a rerun, reuse the old source edges in read order. If the source at
  // this position changed, move the edge to the new source's list of readers.
  const lastReadEdge = mutableCallingNode.lastSourceDependency;
  const reusableEdge =
    lastReadEdge === undefined
      ? mutableCallingNode.firstSourceDependency
      : lastReadEdge.nextDependencyEdge;
  if (reusableEdge !== undefined) {
    if (reusableEdge.dependency !== mutableSource) {
      removeEdgeFromSourceDependents(reusableEdge);
      reusableEdge.dependency = mutableSource;
      addEdgeToSourceDependents(reusableEdge);
    }
    mutableCallingNode.lastSourceDependency = reusableEdge;
  } else if (
    lastReadEdge === undefined ||
    lastReadEdge.dependency !== mutableSource
  ) {
    const edge = createSourceEdge(mutableSource, mutableCallingNode);
    addEdgeToSourceDependents(edge);
    if (lastReadEdge === undefined) {
      mutableCallingNode.firstSourceDependency = edge;
    } else {
      lastReadEdge.nextDependencyEdge = edge;
    }
    mutableCallingNode.lastSourceDependency = edge;
  }
  return source.value;
}

/**
 * Brings `node` up to date, returns its value, and records it as a dependency
 * of `callingNode`.
 *
 * Contract: called only while the computation of `callingNode` runs.
 */
export function readDerived<TValue>(
  callingNode: CallingNode,
  node: DerivedNode<TValue>,
): TValue {
  const mutableCallingNode = callingNode as MutableDerivedNode<unknown>;
  const mutableNode = node as MutableDerivedNode<TValue>;
  const value = getCurrentDerivedValue(mutableNode);
  // Reuse the next edge in the calling node's derived dependency list. Moving
  // it to another input can leave the old derived input eligible for disposal.
  const lastReadEdge = mutableCallingNode.lastDerivedDependency;
  const reusableEdge =
    lastReadEdge === undefined
      ? mutableCallingNode.firstDerivedDependency
      : lastReadEdge.nextDependencyEdge;
  if (reusableEdge !== undefined) {
    if (reusableEdge.dependency !== mutableNode) {
      const previousDependency = reusableEdge.dependency;
      removeEdgeFromDerivedDependents(reusableEdge);
      reusableEdge.dependency = mutableNode;
      addEdgeToDerivedDependents(reusableEdge);
      if (
        previousDependency.firstDependent === undefined &&
        previousDependency.firstRetain === undefined
      ) {
        addToCleanupQueue(previousDependency);
      }
    } else if (mutableNode.firstKnownMarkedDependentEdge !== undefined) {
      // The calling node becomes `CLEAN` when its computation returns, so its
      // reused edge must lie strictly before `firstKnownMarkedDependentEdge`.
      moveEdgeBeforeKnownMarkedDependents(reusableEdge);
    }
    mutableCallingNode.lastDerivedDependency = reusableEdge;
  } else if (
    lastReadEdge === undefined ||
    lastReadEdge.dependency !== mutableNode
  ) {
    const edge: Edge<MutableDerivedNode<unknown>> = {
      dependency: mutableNode,
      dependent: mutableCallingNode,
      nextDependencyEdge: undefined,
      previousDependentEdge: undefined,
      nextDependentEdge: undefined,
    };
    addEdgeToDerivedDependents(edge);
    if (lastReadEdge === undefined) {
      mutableCallingNode.firstDerivedDependency = edge;
    } else {
      lastReadEdge.nextDependencyEdge = edge;
    }
    mutableCallingNode.lastDerivedDependency = edge;
  }
  return value;
}

/**
 * Top-level read of `node`: brings `node` up to date and returns its value. A
 * recompute links edges as in a tracked read. A node left unneeded goes on the
 * cleanup queue, so the scheduler can dispose it and each dependency that its
 * disposal leaves unneeded.
 *
 * Contract: called outside computations and write batch bodies. Inside an
 * `onChange`, it is allowed.
 */
export function readDerivedOutsideComputation<TValue>(
  node: DerivedNode<TValue>,
): TValue {
  const mutableNode = node as MutableDerivedNode<TValue>;
  const value = getCurrentDerivedValue(mutableNode);
  if (
    mutableNode.firstRetain === undefined &&
    mutableNode.firstDependent === undefined
  ) {
    addToCleanupQueue(mutableNode);
  }
  scheduleCleanupIfNotFlushing();
  return value;
}
