import type { MutableDerivedNode } from './nodes';

/**
 * The necessary nodes that the running update has to refresh, in one linked
 * list for each height. A node that was raised while it waited is in the list
 * of its earlier height, and moves when `takeLowest` reaches that list.
 */
const buckets: Array<MutableDerivedNode | undefined> = [];

/** Every list below this height is empty. */
let lowestHeight = 0;

/** Contract: `node` left `Clean` just now, so it is not in the queue. */
export function enqueue(node: MutableDerivedNode): void {
  const height = node.height;
  while (buckets.length <= height) {
    buckets.push(undefined);
  }
  node.nextQueued = buckets[height];
  buckets[height] = node;
  if (height < lowestHeight) {
    lowestHeight = height;
  }
}

export function takeLowest(): MutableDerivedNode | undefined {
  while (lowestHeight < buckets.length) {
    const node = buckets[lowestHeight];
    if (node === undefined) {
      lowestHeight += 1;
      continue;
    }
    buckets[lowestHeight] = node.nextQueued;
    node.nextQueued = undefined;
    if (node.height === lowestHeight) {
      return node;
    }
    enqueue(node);
  }
  return undefined;
}

/**
 * Calls `visit` for each queued node. `visit` may queue nodes that are higher
 * than its argument, and is then called for these nodes too.
 */
export function forEachQueued(visit: (node: MutableDerivedNode) => void): void {
  for (let height = 0; height < buckets.length; height += 1) {
    let node = buckets[height];
    while (node !== undefined) {
      visit(node);
      node = node.nextQueued;
    }
  }
}
