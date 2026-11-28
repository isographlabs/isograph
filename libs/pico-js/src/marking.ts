import { addToHeap, isOnHeap } from './heap';
import {
  type MAYBE_DIRTY,
  type CLEAN,
  type DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY,
  type DIRTY,
  type UNCOMPUTED,
  type MutableDerivedNode,
  type MutableEdge,
  type MutableSourceNode,
} from './nodes';

/**
 * Internal invariant: the first `markedUnneededCount` entries of
 * `markedUnneeded` are the nodes that marking took out of `CLEAN` while they
 * were unneeded, and every later entry is `undefined`. `markedUnneededCount`
 * is 0 when an outermost operation returns.
 */
export const markedUnneeded: Array<MutableDerivedNode<unknown> | undefined> =
  [];
export let markedUnneededCount = 0;

function addMarkedUnneeded(node: MutableDerivedNode<unknown>): void {
  markedUnneeded[markedUnneededCount] = node;
  markedUnneededCount += 1;
}

/**
 * Sets each entry in use to `undefined` and the count to 0, so the array keeps
 * its length and its capacity.
 */
export function clearMarkedUnneeded(): void {
  for (let index = 0; index < markedUnneededCount; index += 1) {
    markedUnneeded[index] = undefined;
  }
  markedUnneededCount = 0;
}

export function storeValue<TValue>(
  source: MutableSourceNode<TValue>,
  value: TValue,
): MutableEdge<MutableSourceNode<unknown>> | undefined {
  source.value = value;
  if (
    source.dependentsStatus ===
    (1 satisfies typeof DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY)
  ) {
    return undefined;
  }
  source.dependentsStatus = 1 satisfies typeof DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY;
  return source.firstDependent;
}

/**
 * Marks the dependents of a written source, or of a derived node whose
 * recompute in the flush changed its value. A necessary dependent becomes
 * `DIRTY` and goes on the recompute heap. An unnecessary `CLEAN` dependent
 * becomes `DIRTY`, and each `CLEAN` node above it becomes `MAYBE_DIRTY`. An
 * unnecessary `MAYBE_DIRTY` dependent becomes `DIRTY`.
 *
 * Internal invariant: every dependent of an unnecessary node is unnecessary,
 * so the walk above an unnecessary dependent meets no necessary node.
 */
export function markDependents<TDependency>(
  first: MutableEdge<TDependency>,
): void {
  // `held` is the latest marked unnecessary node with dependents, and the
  // stack holds the earlier ones, so a write that reaches one allocates no
  // array.
  let stack: Array<MutableDerivedNode<unknown>> | undefined;
  let held: MutableDerivedNode<unknown> | undefined;
  let edge: MutableEdge<TDependency> | undefined = first;
  while (edge !== undefined) {
    const node = edge.dependent;
    edge = edge.nextDependent;
    if (node.height >= 0) {
      node.status = 1 satisfies typeof DIRTY;
      if (!isOnHeap(node)) {
        addToHeap(node);
      }
      continue;
    }
    switch (node.status) {
      case 3 satisfies typeof CLEAN:
        node.status = 1 satisfies typeof DIRTY;
        if (node.firstDependent !== undefined) {
          if (held !== undefined) {
            (stack ??= []).push(held);
          }
          held = node;
        } else if (node.firstRetain === undefined) {
          addMarkedUnneeded(node);
        }
        break;
      // Internal invariant: an unnecessary node that is not `CLEAN` has no
      // `CLEAN` dependent, so a `MAYBE_DIRTY` one needs no walk.
      case 2 satisfies typeof MAYBE_DIRTY:
        node.status = 1 satisfies typeof DIRTY;
        break;
      // Internal invariant: an `UNCOMPUTED` node has no edge to a dependency, so
      // no list of dependents has it.
      case 1 satisfies typeof DIRTY:
      case 0 satisfies typeof UNCOMPUTED:
        break;
    }
  }
  if (held !== undefined) {
    markMaybeDirtyAbove(held, stack);
  }
}

/**
 * Marks each `CLEAN` dependent of `held` and of each node on the stack
 * `MAYBE_DIRTY`, and goes on through each node it marks.
 *
 * Contract: `held` and the nodes on the stack are unnecessary.
 */
export function markMaybeDirtyAbove(
  held: MutableDerivedNode<unknown>,
  initialStack: Array<MutableDerivedNode<unknown>> | undefined,
): void {
  let stack = initialStack;
  let marked: MutableDerivedNode<unknown> | undefined = held;
  while (marked !== undefined) {
    let dependentEdge = marked.firstDependent;
    while (dependentEdge !== undefined) {
      const dependent = dependentEdge.dependent;
      dependentEdge = dependentEdge.nextDependent;
      if (dependent.status === (3 satisfies typeof CLEAN)) {
        dependent.status = 2 satisfies typeof MAYBE_DIRTY;
        if (dependent.firstDependent !== undefined) {
          if (dependentEdge === undefined) {
            dependentEdge = dependent.firstDependent;
          } else {
            (stack ??= []).push(dependent);
          }
        } else if (dependent.firstRetain === undefined) {
          addMarkedUnneeded(dependent);
        }
      }
    }
    marked = stack === undefined ? undefined : stack.pop();
  }
}

export function markMaybeDirtyDependentsDirty(
  first: MutableEdge<MutableDerivedNode<unknown>> | undefined,
): void {
  let edge = first;
  while (edge !== undefined) {
    const node = edge.dependent;
    edge = edge.nextDependent;
    switch (node.status) {
      case 2 satisfies typeof MAYBE_DIRTY:
        node.status = 1 satisfies typeof DIRTY;
        break;
      case 1 satisfies typeof DIRTY:
      case 3 satisfies typeof CLEAN:
      case 0 satisfies typeof UNCOMPUTED:
        break;
    }
  }
}
