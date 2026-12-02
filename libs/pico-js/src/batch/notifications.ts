import type { MutableDerivedNode } from '../graph/nodes';

/** Called once for each callback node whose recomputation changed its value. */
export function recordChangedNode(node: MutableDerivedNode<unknown>): void {
  changedNodes[changedCount] = node;
  changedCount += 1;
}

/**
 * Nodes whose callbacks are due after the current flush. Each changed node
 * becomes `CLEAN` during refresh, so a later queue entry for it cannot add it
 * again. Callbacks finish before another flush can reuse this array.
 */
const changedNodes: Array<MutableDerivedNode<unknown> | undefined> = [];

let changedCount = 0;

/**
 * Calls the `onChange` of each retain of each node whose refresh changed its
 * value, in the order of each node's first refresh that changed it.
 */
export function notifyRetainsOfChangedNodes(): void {
  for (let index = 0; index < changedCount; index += 1) {
    const node = changedNodes[index]!;
    // The array survives the flush. Release its reference before notifying.
    changedNodes[index] = undefined;
    // Contract: no computation or `onChange` retains or releases, so the
    // retain list is the one the node had when the refresh changed its value.
    const value = node.value;
    let retain = node.firstRetain;
    while (retain !== undefined) {
      if (retain.onChange !== undefined) {
        retain.onChange(value);
      }
      retain = retain.nextRetain;
    }
  }
  changedCount = 0;
}
