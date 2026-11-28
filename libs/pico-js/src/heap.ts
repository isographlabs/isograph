import { engineCounters } from './counters';
import { type IN_ADJUST_HEAP, type MutableDerivedNode } from './nodes';

/*
 * The recompute heap is Incremental's (src/recompute_heap.ml): an array of
 * buckets indexed by height, each a doubly linked list threaded through the
 * nodes' `heapPrevious` and `heapNext`, with a lower bound below which every
 * bucket is empty. Insert, remove, and move take constant time and allocate
 * nothing once the array covers the heights in use.
 *
 * A bucket is circular, so its head's `heapPrevious` is its tail: a node joins
 * its bucket at the tail and the minimum is taken from the head, and the nodes
 * of one height are recomputed in the order they joined the heap. A node on
 * the heap is in the bucket of its current height: a raise moves it at once.
 */

const buckets: Array<MutableDerivedNode<unknown> | undefined> = [];
let heapLength = 0;
let heightLowerBound = 0;

export function isOnHeap(node: MutableDerivedNode<unknown>): boolean {
  return node.heapNext !== undefined;
}

export function heapIsEmpty(): boolean {
  return heapLength === 0;
}

function link(node: MutableDerivedNode<unknown>, height: number): void {
  while (buckets.length <= height) {
    buckets.push(undefined);
  }
  const head = buckets[height];
  if (head === undefined) {
    node.heapPrevious = node;
    node.heapNext = node;
    buckets[height] = node;
  } else {
    const tail = head.heapPrevious!;
    tail.heapNext = node;
    node.heapPrevious = tail;
    node.heapNext = head;
    head.heapPrevious = node;
  }
}

function unlink(node: MutableDerivedNode<unknown>, height: number): void {
  const next = node.heapNext!;
  if (next === node) {
    buckets[height] = undefined;
  } else {
    const previous = node.heapPrevious!;
    previous.heapNext = next;
    next.heapPrevious = previous;
    if (buckets[height] === node) {
      buckets[height] = next;
    }
  }
  node.heapPrevious = undefined;
  node.heapNext = undefined;
}

/** Contract: `node` is necessary and not on the heap. */
export function addToHeap(node: MutableDerivedNode<unknown>): void {
  if (PICO_COUNT) {
    engineCounters.heapInserts += 1;
  }
  const height = node.height;
  if (height < heightLowerBound) {
    heightLowerBound = height;
  }
  link(node, height);
  heapLength += 1;
}

/** Contract: `node` is on the heap. */
export function removeFromHeap(node: MutableDerivedNode<unknown>): void {
  if (PICO_COUNT) {
    engineCounters.heapRemoves += 1;
  }
  unlink(node, node.height);
  heapLength -= 1;
}

/** Removes and returns a node of the least height, or `undefined` if the heap is empty. */
export function removeMinFromHeap(): MutableDerivedNode<unknown> | undefined {
  if (heapLength === 0) {
    return undefined;
  }
  let head = buckets[heightLowerBound];
  while (head === undefined) {
    heightLowerBound += 1;
    head = buckets[heightLowerBound];
  }
  removeFromHeap(head);
  return head;
}

/** Whether a node on the heap has a height from `from` to `to`, both included. */
export function heapHasHeightIn(from: number, to: number): boolean {
  if (heapLength === 0) {
    return false;
  }
  const last = to < buckets.length ? to : buckets.length - 1;
  for (
    let height = from > heightLowerBound ? from : heightLowerBound;
    height <= last;
    height += 1
  ) {
    if (buckets[height] !== undefined) {
      return true;
    }
  }
  return false;
}

/*
 * The adjust-heights heap is Incremental's (src/adjust_heights_heap.ml), with
 * an array per height in place of a list through the nodes, and the bit
 * `IN_ADJUST_HEAP` in place of the node's height in that heap. A node is put
 * in the bucket of the height it had before the adjustment, so the walk takes
 * the nodes in topological order and raises each of them once.
 */

const adjustBuckets: Array<Array<MutableDerivedNode<unknown>> | undefined> = [];
let adjustLength = 0;
let adjustLowerBound = 0;

/**
 * Raises `parent`, which has just read `child`, above `child`, and each
 * necessary node above `parent` above each of its derived dependencies, as
 * Incremental's `adjust_heights` does. A node on the recompute heap moves to
 * the bucket of its new height. Throws if the walk reaches `child`, because the
 * edge from `parent` to `child` then closes a cycle.
 *
 * Contract: both nodes are necessary, and `child.height >= parent.height`.
 */
export function adjustHeights(
  child: MutableDerivedNode<unknown>,
  parent: MutableDerivedNode<unknown>,
): void {
  adjustLowerBound = parent.height;
  ensureHeight(child, child, parent);
  while (adjustLength > 0) {
    let bucket = adjustBuckets[adjustLowerBound];
    while (bucket === undefined || bucket.length === 0) {
      adjustLowerBound += 1;
      bucket = adjustBuckets[adjustLowerBound];
    }
    const node = bucket.pop()!;
    adjustLength -= 1;
    node.flags &= ~(2 satisfies typeof IN_ADJUST_HEAP);
    let edge = node.firstDependent;
    while (edge !== undefined) {
      const dependent = edge.dependent;
      if (dependent.height >= 0) {
        ensureHeight(child, node, dependent);
      }
      edge = edge.nextDependent;
    }
  }
}

function ensureHeight(
  originalChild: MutableDerivedNode<unknown>,
  child: MutableDerivedNode<unknown>,
  parent: MutableDerivedNode<unknown>,
): void {
  if (parent === originalChild) {
    clearAdjustHeap();
    throw new Error('pico-js: a read made the graph of derived nodes cyclic');
  }
  const previous = parent.height;
  if (child.height < previous) {
    return;
  }
  if ((parent.flags & (2 satisfies typeof IN_ADJUST_HEAP)) === 0) {
    parent.flags |= 2 satisfies typeof IN_ADJUST_HEAP;
    let bucket = adjustBuckets[previous];
    if (bucket === undefined) {
      while (adjustBuckets.length < previous) {
        adjustBuckets.push(undefined);
      }
      bucket = [];
      adjustBuckets[previous] = bucket;
    }
    bucket.push(parent);
    adjustLength += 1;
  }
  if (PICO_COUNT) {
    engineCounters.heightRaises += 1;
  }
  parent.height = child.height + 1;
  if (parent.heapNext !== undefined) {
    if (PICO_COUNT) {
      engineCounters.heapMoves += 1;
    }
    unlink(parent, previous);
    link(parent, parent.height);
  }
}

function clearAdjustHeap(): void {
  adjustBuckets.forEach((bucket) => {
    bucket?.forEach((node) => {
      node.flags &= ~(2 satisfies typeof IN_ADJUST_HEAP);
    });
    if (bucket !== undefined) {
      bucket.length = 0;
    }
  });
  adjustLength = 0;
}
