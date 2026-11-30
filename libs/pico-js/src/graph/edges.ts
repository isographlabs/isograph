import type { MutableDerivedNode } from './nodes';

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
 *   `nextDependency` to visit each input of that kind.
 * - From `count`, start at `count.firstDependent` and follow `nextDependent`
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
export type Edge<TDependency> = {
  /** For `total → pricePerItem`, the input being read: `pricePerItem`. */
  dependency: TDependency;
  /** The derived node doing the reading: `total`. */
  readonly dependent: MutableDerivedNode<unknown>;
  /** The next input of the same kind read by `total`. */
  nextDependency: Edge<TDependency> | undefined;
  /** The preceding edge in the list of computations that read `pricePerItem`. */
  previousDependent: Edge<TDependency> | undefined;
  /** The following edge in that same list. */
  nextDependent: Edge<TDependency> | undefined;
};

export type SourceEdge = Edge<{ firstDependent: SourceEdge | undefined }>;

// Linking and unlinking are intentionally monomorphized for performance.
// Each firstDependent access sees only sources or only derived nodes.
export function linkSourceEdge(edge: SourceEdge): void {
  const dependency = edge.dependency;
  const head = dependency.firstDependent;
  edge.previousDependent = undefined;
  edge.nextDependent = head;
  if (head !== undefined) {
    head.previousDependent = edge;
  }
  dependency.firstDependent = edge;
}

export function linkDerivedEdge(edge: Edge<MutableDerivedNode<unknown>>): void {
  const dependency = edge.dependency;
  const head = dependency.firstDependent;
  edge.previousDependent = undefined;
  edge.nextDependent = head;
  if (head !== undefined) {
    head.previousDependent = edge;
  }
  dependency.firstDependent = edge;
}

/**
 * Unlinking preserves `nextDependency` so traversal can continue through the removed edge.
 */
export function unlinkSourceEdge(edge: SourceEdge): void {
  const previous = edge.previousDependent;
  const next = edge.nextDependent;
  if (previous === undefined) {
    edge.dependency.firstDependent = next;
  } else {
    previous.nextDependent = next;
  }
  if (next !== undefined) {
    next.previousDependent = previous;
  }
}

/**
 * Unlinking preserves `nextDependency` so traversal can continue through the removed edge.
 */
export function unlinkDerivedEdge(
  edge: Edge<MutableDerivedNode<unknown>>,
): void {
  const dependency = edge.dependency;
  const next = edge.nextDependent;
  if (dependency.beyondStop === edge) {
    dependency.beyondStop = next;
  }
  const previous = edge.previousDependent;
  if (previous === undefined) {
    dependency.firstDependent = next;
  } else {
    previous.nextDependent = next;
  }
  if (next !== undefined) {
    next.previousDependent = previous;
  }
}

/**
 * Moves `edge` strictly before `edge.dependency.beyondStop` so `edge`'s
 * dependent can become `CLEAN` while preserving the `beyondStop` invariant.
 *
 * Contract: `edge.dependency.beyondStop !== undefined`.
 */
export function moveBeforeBeyondStop(
  edge: Edge<MutableDerivedNode<unknown>>,
): void {
  const dependency = edge.dependency;
  if (edge === dependency.beyondStop) {
    dependency.beyondStop = edge.nextDependent;
  }
  const previous = edge.previousDependent;
  if (previous !== undefined) {
    const next = edge.nextDependent;
    previous.nextDependent = next;
    if (next !== undefined) {
      next.previousDependent = previous;
    }
    const head = dependency.firstDependent!;
    edge.previousDependent = undefined;
    edge.nextDependent = head;
    head.previousDependent = edge;
    dependency.firstDependent = edge;
  }
}

export function unlinkAllSources(first: SourceEdge): void {
  let edge: SourceEdge | undefined = first;
  do {
    unlinkSourceEdge(edge);
    edge = edge.nextDependency;
  } while (edge !== undefined);
}
