import type { MutableDerivedNode } from './nodes';

/**
 * Raises `node` above `height`, and every node above it as far as needed.
 *
 * The walk visits nodes in the order of the heights that they had before, so
 * each node is raised to its final height before its dependents are visited.
 */
export function raiseAbove(node: MutableDerivedNode, height: number): void {
  if (node.height > height) {
    return;
  }
  const raised = new Set([node]);
  const byPreviousHeight: Array<Array<MutableDerivedNode> | undefined> = [];
  const lowest = node.height;
  byPreviousHeight[lowest] = [node];
  node.height = height + 1;
  for (let index = lowest; index < byPreviousHeight.length; index += 1) {
    for (const dependency of byPreviousHeight[index] ?? []) {
      let edge = dependency.firstDependent;
      while (edge !== undefined) {
        const dependent = edge.dependent;
        if (dependent.height <= dependency.height) {
          if (!raised.has(dependent)) {
            raised.add(dependent);
            (byPreviousHeight[dependent.height] ??= []).push(dependent);
          }
          dependent.height = dependency.height + 1;
        }
        edge = edge.nextDependent;
      }
    }
  }
}
