import { queueForCleanupIfUnneeded } from './cleanup';
import { linkEdge, unlinkEdge } from './edges';
import { raiseAbove } from './heights';
import { markAboveMaybeDirty, markDependentsDirty } from './marking';
import {
  createEdge,
  type AnyNode,
  type ComputedNode,
  type Edge,
  type JoinNode,
  type MutableDerivedNode,
} from './nodes';
import { forEachQueued, takeLowest } from './queue';

/**
 * During an update, a node at or above this height can be `Clean` although a
 * queued node below it is still going to change. `Infinity` means that every
 * status is right.
 */
let unsettledHeight = Infinity;

/** The node that the running update took from the queue last. */
let refreshing: MutableDerivedNode | undefined;

/** The nodes with an `onChange` that changed in the running update. */
export const changedNodes: Array<MutableDerivedNode> = [];

/**
 * Refreshes the queued nodes in the order of their heights. When it takes a
 * node, every necessary node below that node has its final value.
 */
export function refreshQueuedNodes(): void {
  unsettledHeight = 0;
  refreshing = takeLowest();
  while (refreshing !== undefined) {
    if (unsettledHeight !== Infinity) {
      unsettledHeight = refreshing.height;
    }
    // After `markAboveQueuedNodes`, another node can have read this node.
    if (refreshing.status !== 'Clean') {
      refresh(refreshing);
    }
    refreshing = takeLowest();
  }
  unsettledHeight = Infinity;
}

/** Brings `node` up to date and returns its value. */
export function pull(node: AnyNode): unknown {
  if (node.kind !== 'Source') {
    if (node.height >= unsettledHeight) {
      markAboveQueuedNodes();
    }
    if (node.status !== 'Clean') {
      refresh(node);
    }
  }
  return node.value;
}

/**
 * A join reads a node that the order of heights has not reached yet. This
 * makes every status right, so the rest of the update can read any node. It
 * costs a visit to every node above the queued nodes.
 */
function markAboveQueuedNodes(): void {
  unsettledHeight = Infinity;
  if (refreshing !== undefined) {
    markAboveMaybeDirty(refreshing);
  }
  forEachQueued(markAboveMaybeDirty);
}

function refresh(node: MutableDerivedNode): void {
  if (node.kind === 'Join') {
    refreshJoin(node);
  } else {
    refreshComputed(node);
  }
}

function refreshComputed(node: ComputedNode): void {
  const edges = node.edges;
  const values = new Array<unknown>(edges.length);
  for (let index = 0; index < edges.length; index += 1) {
    values[index] = pull(edges[index]!.dependency);
  }
  // A dependency that changed has marked this node `Dirty`.
  if (node.status === 'MaybeDirty') {
    node.status = 'Clean';
    return;
  }
  if (node.status === 'Uncomputed') {
    linkEdges(node);
  }
  storeValue(node, node.compute(values, node.value));
}

function refreshJoin(join: JoinNode): void {
  // Only a join can close a cycle, because every other node is created after
  // the nodes that it reads.
  if (join.status === 'Following') {
    throw new Error('A join depends on itself.');
  }
  const status = join.status;
  join.status = 'Following';
  const target = pull(join.edges[0]!.dependency) as AnyNode;
  // The target is pulled before it is linked. Until then, nodes above this join
  // can still have edges that are out of date, and a raise that follows such an
  // edge could come back to the target.
  const value = pull(target);
  if (status === 'Uncomputed') {
    join.edges.push(createEdge(target, join));
    linkEdges(join);
  } else {
    moveTargetEdge(join, join.edges[1]!, target);
  }
  storeValue(join, value);
}

/** Contract: every dependency is `Clean`, and `node` has no dependent. */
function linkEdges(node: MutableDerivedNode): void {
  let height = 0;
  for (const edge of node.edges) {
    linkEdge(edge);
    if (edge.dependency.kind !== 'Source') {
      height = Math.max(height, edge.dependency.height);
    }
  }
  node.height = height + 1;
}

function moveTargetEdge(join: JoinNode, edge: Edge, target: AnyNode): void {
  const previous = edge.dependency;
  if (previous === target) {
    return;
  }
  unlinkEdge(edge);
  edge.dependency = target;
  linkEdge(edge);
  if (target.kind !== 'Source') {
    raiseAbove(join, target.height);
  }
  if (previous.kind !== 'Source') {
    queueForCleanupIfUnneeded(previous);
  }
}

function storeValue(node: MutableDerivedNode, value: unknown): void {
  node.status = 'Clean';
  if (value === node.value) {
    return;
  }
  node.value = value;
  markDependentsDirty(node);
  if (node.necessaryCount > 0 && node.firstRetain !== undefined) {
    changedNodes.push(node);
  }
}
