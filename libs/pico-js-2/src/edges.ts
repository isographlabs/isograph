import type { Edge } from './nodes';

/** Adds `edge` to the dependents of its dependency. */
export function linkEdge(edge: Edge): void {
  const next = edge.dependency.firstDependent;
  edge.previousDependent = undefined;
  edge.nextDependent = next;
  if (next !== undefined) {
    next.previousDependent = edge;
  }
  edge.dependency.firstDependent = edge;
}

export function unlinkEdge(edge: Edge): void {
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
