import type { AnyNode, MutableDerivedNode } from './nodes';

/*
 * A node is necessary if it has a retain with an `onChange`, if a necessary
 * node lists it in its reads, or if it is the link of a necessary join. No
 * write can change that, so every update refreshes these nodes.
 *
 * Every other node is lazy, and is refreshed when something reads it. That
 * includes the target of a join. Only the join knows whether it still needs its
 * target, after it has read its link.
 */

/** Contract: `node` is `Clean`, and so is everything that it reads. */
export function addNecessity(node: MutableDerivedNode): void {
  node.necessaryCount += 1;
  if (node.necessaryCount === 1) {
    forEachFixedDependency(node, addNecessity);
  }
}

export function removeNecessity(node: MutableDerivedNode): void {
  node.necessaryCount -= 1;
  if (node.necessaryCount === 0) {
    forEachFixedDependency(node, removeNecessity);
  }
}

function forEachFixedDependency(
  node: MutableDerivedNode,
  visit: (dependency: MutableDerivedNode) => void,
): void {
  const count = node.kind === 'Join' ? 1 : node.edges.length;
  for (let index = 0; index < count; index += 1) {
    const dependency: AnyNode = node.edges[index]!.dependency;
    if (dependency.kind !== 'Source') {
      visit(dependency);
    }
  }
}
