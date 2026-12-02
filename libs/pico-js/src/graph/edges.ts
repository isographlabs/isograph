import type { MutableDerivedNode, MutableSourceNode } from './nodes';

/*
 * How dependency edges work
 *
 * The derived node `total` reads `count` and `pricePerItem` to compute their
 * product. Either input can be a source node or a derived node.
 *
 * The edge `total → count` has `edge.dependent === total` and
 * `edge.dependency === count`. Both nodes link to this same edge:
 *
 * - From `total`, start at `total.firstSourceDependency` if `count` is a
 *   source, or `total.firstDerivedDependency` if it is derived. Follow
 *   `nextDependencyEdge` to visit each input of that kind.
 * - From `count`, start at `count.firstDependent` and follow `nextDependentEdge`
 *   to visit each computation that reads `count`.
 *
 * Within each dependency list, Pico reuses edges in read order. Suppose both inputs
 * are sources and `total` reads `count` first. On its next run:
 *
 * - If it reads `count` and `pricePerItem` again, it reuses both edges.
 * - If it reads `count` and a different source, `salePrice`, the second edge
 *   moves from the dependents of `pricePerItem` to the dependents of `salePrice`.
 * - If `count` is zero and `total` returns early, Pico removes the unread
 *   price edge from both lists.
 *
 * Dependency lists are singly linked: recomputation walks forward and trims
 * unused edges from the end. Dependent lists are doubly linked: a new edge
 * goes at the head, and any edge can be removed in constant time.
 *
 * Marking a node `DIRTY` or `MAYBE_DIRTY` preserves its dependency edges.
 * If verification finds no changed input, a `MAYBE_DIRTY` node becomes
 * `CLEAN` with the same edges. Disposal unlinks all its dependency edges.
 */
export interface Edge<TDependency> {
  /** For `total → pricePerItem`, the input being read: `pricePerItem`. */
  dependency: TDependency;
  /** The derived node doing the reading: `total`. */
  readonly dependent: MutableDerivedNode<unknown>;
  /** The next edge from `total` to an input of the same kind. */
  nextDependencyEdge: this | undefined;
  /** The preceding edge in the list of computations that read `pricePerItem`. */
  previousDependentEdge: this | undefined;
  /** The following edge in that same list. */
  nextDependentEdge: this | undefined;
}

/** An edge from a derived node to a source. Its list links also point to source edges. */
export interface SourceEdge extends Edge<MutableSourceNode<unknown>> {
  readonly [sourceEdgeBrand]: true;
}

declare const sourceEdgeBrand: unique symbol;

export function createSourceEdge(
  dependency: MutableSourceNode<unknown>,
  dependent: MutableDerivedNode<unknown>,
): SourceEdge {
  const fields: Omit<SourceEdge, typeof sourceEdgeBrand> = {
    dependency,
    dependent,
    nextDependencyEdge: undefined,
    previousDependentEdge: undefined,
    nextDependentEdge: undefined,
  };
  return fields as SourceEdge;
}

// Linking and unlinking are intentionally monomorphized for performance.
// Each firstDependent access sees only sources or only derived nodes.
export function addEdgeToSourceDependents(edge: SourceEdge): void {
  const dependency = edge.dependency;
  const head = dependency.firstDependent;
  edge.previousDependentEdge = undefined;
  edge.nextDependentEdge = head;
  if (head !== undefined) {
    head.previousDependentEdge = edge;
  }
  dependency.firstDependent = edge;
}

export function addEdgeToDerivedDependents(
  edge: Edge<MutableDerivedNode<unknown>>,
): void {
  const dependency = edge.dependency;
  const head = dependency.firstDependent;
  edge.previousDependentEdge = undefined;
  edge.nextDependentEdge = head;
  if (head !== undefined) {
    head.previousDependentEdge = edge;
  }
  dependency.firstDependent = edge;
}

export function unlinkRemainingSourceDependencies(first: SourceEdge): void {
  let edge: SourceEdge | undefined = first;
  do {
    removeEdgeFromSourceDependents(edge);
    edge = edge.nextDependencyEdge;
  } while (edge !== undefined);
}

/**
 * Unlinking preserves `nextDependencyEdge` so traversal can continue through the removed edge.
 */
export function removeEdgeFromSourceDependents(edge: SourceEdge): void {
  const previous = edge.previousDependentEdge;
  const next = edge.nextDependentEdge;
  if (previous === undefined) {
    edge.dependency.firstDependent = next;
  } else {
    previous.nextDependentEdge = next;
  }
  if (next !== undefined) {
    next.previousDependentEdge = previous;
  }
}

/**
 * Unlinking preserves `nextDependencyEdge` so traversal can continue through the removed edge.
 */
export function removeEdgeFromDerivedDependents(
  edge: Edge<MutableDerivedNode<unknown>>,
): void {
  const dependency = edge.dependency;
  const next = edge.nextDependentEdge;
  if (dependency.firstKnownMarkedDependentEdge === edge) {
    dependency.firstKnownMarkedDependentEdge = next;
  }
  const previous = edge.previousDependentEdge;
  if (previous === undefined) {
    dependency.firstDependent = next;
  } else {
    previous.nextDependentEdge = next;
  }
  if (next !== undefined) {
    next.previousDependentEdge = previous;
  }
}

/**
 * Moves `edge` strictly before `edge.dependency.firstKnownMarkedDependentEdge` so `edge`'s
 * dependent can become `CLEAN` while preserving the `firstKnownMarkedDependentEdge` invariant.
 *
 * Contract: `edge.dependency.firstKnownMarkedDependentEdge !== undefined`.
 */
export function moveEdgeBeforeKnownMarkedDependents(
  edge: Edge<MutableDerivedNode<unknown>>,
): void {
  const dependency = edge.dependency;
  if (edge === dependency.firstKnownMarkedDependentEdge) {
    dependency.firstKnownMarkedDependentEdge = edge.nextDependentEdge;
  }
  const previous = edge.previousDependentEdge;
  if (previous !== undefined) {
    const next = edge.nextDependentEdge;
    previous.nextDependentEdge = next;
    if (next !== undefined) {
      next.previousDependentEdge = previous;
    }
    const head = dependency.firstDependent!;
    edge.previousDependentEdge = undefined;
    edge.nextDependentEdge = head;
    head.previousDependentEdge = edge;
    dependency.firstDependent = edge;
  }
}
