import {
  UNCOMPUTED,
  DIRTY,
  MAYBE_DIRTY,
  CLEAN,
  DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY,
  HAS_CALLBACK,
  MARKED_BEYOND,
  NO_FLAGS,
} from '../state';
import type { Edge, SourceEdge } from './edges';
import type { MutableDerivedNode, MutableSourceNode } from './nodes';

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
 * Keep the allocated array for the next write without retaining the nodes.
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
): SourceEdge | undefined {
  source.value = value;
  if (source.dependentsStatus === DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY) {
    return undefined;
  }
  source.dependentsStatus = DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY;
  return source.firstDependent;
}

/**
 * Marks a write's readers and every node above them. A `CLEAN` reader becomes
 * `DIRTY`, and a `CLEAN` node above becomes `MAYBE_DIRTY`. A node with a callback that this
 * takes out of `CLEAN` goes on the flush queue, unless marking reached it only
 * beyond another node with a callback: such a node is `MAYBE_DIRTY` with
 * `MARKED_BEYOND`, the change of the node with a callback below it puts it on the
 * flush queue, and if that node keeps its value, a read verifies it.
 */
export function markDirtyQueue(
  initialQueue: Array<MutableDerivedNode<unknown>> | undefined,
  first: SourceEdge,
): Array<MutableDerivedNode<unknown>> | undefined {
  let queue = initialQueue;
  // `held` is the latest marked lazy node with dependents, and the stack holds
  // the earlier ones, so a write that reaches one allocates no array.
  // `beyond` holds the nodes with callbacks that have dependents and that this
  // marking put on the flush queue.
  let stack: Array<MutableDerivedNode<unknown>> | undefined;
  let held: MutableDerivedNode<unknown> | undefined;
  let beyond: Array<MutableDerivedNode<unknown>> | undefined;
  let edge: SourceEdge | undefined = first;
  while (edge !== undefined) {
    const node = edge.dependent;
    edge = edge.nextDependent;
    switch (node.status) {
      case CLEAN:
        node.status = DIRTY;
        if (node.callbackState === HAS_CALLBACK) {
          queue = queueNodeWithCallback(queue, node);
          const firstDependent = node.firstDependent;
          if (
            firstDependent !== undefined &&
            firstDependent !== node.beyondStop
          ) {
            (beyond ??= []).push(node);
          }
        } else if (node.firstDependent !== undefined) {
          if (held !== undefined) {
            (stack ??= []).push(held);
          }
          held = node;
        } else if (node.firstRetain === undefined) {
          addMarkedUnneeded(node);
        }
        break;
      // Internal invariant: a `MAYBE_DIRTY` node marked its dependents when it
      // left `CLEAN`, or has a callback and went on the flush queue then. One with
      // `MARKED_BEYOND` loses the bit and is marked again by the walk through
      // lazy nodes. It goes on the flush queue if it has a callback, and the walk
      // goes on through it if it is lazy.
      case MAYBE_DIRTY:
        node.status = DIRTY;
        if ((node.traversalFlags & MARKED_BEYOND) !== NO_FLAGS) {
          node.traversalFlags &= ~MARKED_BEYOND;
          if (node.callbackState === HAS_CALLBACK) {
            queue = queueNodeWithCallback(queue, node);
          } else if (node.firstDependent !== undefined) {
            if (held !== undefined) {
              (stack ??= []).push(held);
            }
            held = node;
          }
        }
        break;
      // Internal invariant: a `DIRTY` node was marked earlier. An `UNCOMPUTED`
      // node has no edge to a dependency, so no list of dependents has it.
      case DIRTY:
      case UNCOMPUTED:
        break;
    }
  }
  return held === undefined && beyond === undefined
    ? queue
    : markMaybeDirtyQueue(queue, held, stack, beyond);
}

/**
 * Marks the `CLEAN` dependents of `held` and of each node on the stack
 * `MAYBE_DIRTY`, putting each one with a callback on the flush queue, and the `CLEAN`
 * dependents of each node on `beyond` `MAYBE_DIRTY` with `MARKED_BEYOND`, putting
 * none on the flush queue. It continues through every node it marks. The
 * walk over `beyond` visits only edges before `beyondStop` and advances
 * `beyondStop` to `firstDependent`.
 */
export function markMaybeDirtyQueue(
  initialQueue: Array<MutableDerivedNode<unknown>> | undefined,
  held: MutableDerivedNode<unknown> | undefined,
  initialStack: Array<MutableDerivedNode<unknown>> | undefined,
  initialBeyond: Array<MutableDerivedNode<unknown>> | undefined,
): Array<MutableDerivedNode<unknown>> | undefined {
  let queue = initialQueue;
  let stack = initialStack;
  let beyond = initialBeyond;
  let marked: MutableDerivedNode<unknown> | undefined = held;
  while (marked !== undefined) {
    let dependentEdge = marked.firstDependent;
    while (dependentEdge !== undefined) {
      const dependent = dependentEdge.dependent;
      dependentEdge = dependentEdge.nextDependent;
      switch (dependent.status) {
        case CLEAN:
          dependent.status = MAYBE_DIRTY;
          dependent.traversalFlags &= ~MARKED_BEYOND;
          if (dependent.callbackState === HAS_CALLBACK) {
            queue = queueNodeWithCallback(queue, dependent);
            const firstDependent = dependent.firstDependent;
            if (
              firstDependent !== undefined &&
              firstDependent !== dependent.beyondStop
            ) {
              (beyond ??= []).push(dependent);
            }
          } else if (dependent.firstDependent !== undefined) {
            if (dependentEdge === undefined) {
              dependentEdge = dependent.firstDependent;
            } else {
              (stack ??= []).push(dependent);
            }
          } else if (dependent.firstRetain === undefined) {
            addMarkedUnneeded(dependent);
          }
          break;
        case MAYBE_DIRTY:
          if ((dependent.traversalFlags & MARKED_BEYOND) !== NO_FLAGS) {
            dependent.traversalFlags &= ~MARKED_BEYOND;
            if (dependent.callbackState === HAS_CALLBACK) {
              queue = queueNodeWithCallback(queue, dependent);
            } else if (dependent.firstDependent !== undefined) {
              if (dependentEdge === undefined) {
                dependentEdge = dependent.firstDependent;
              } else {
                (stack ??= []).push(dependent);
              }
            }
          }
          break;
        // Internal invariant: a lazy node that is not `CLEAN` has no `CLEAN`
        // dependents.
        case DIRTY:
        case UNCOMPUTED:
          break;
      }
    }
    marked = stack === undefined ? undefined : stack.pop();
  }
  if (beyond === undefined) {
    return queue;
  }
  marked = beyond.pop();
  while (marked !== undefined) {
    let dependentEdge = marked.firstDependent;
    const stop = marked.beyondStop;
    if (dependentEdge !== stop) {
      marked.beyondStop = dependentEdge;
      while (dependentEdge !== stop) {
        const dependent = dependentEdge!.dependent;
        dependentEdge = dependentEdge!.nextDependent;
        if (dependent.status === CLEAN) {
          dependent.status = MAYBE_DIRTY;
          dependent.traversalFlags |= MARKED_BEYOND;
          const firstDependent = dependent.firstDependent;
          if (firstDependent !== undefined) {
            if (firstDependent !== dependent.beyondStop) {
              beyond.push(dependent);
            }
          } else if (dependent.firstRetain === undefined) {
            addMarkedUnneeded(dependent);
          }
        }
      }
    }
    marked = beyond.pop();
  }
  return queue;
}

/**
 * Marks the dependents of `node`, a node with a callback whose refresh changed
 * its value. A `MAYBE_DIRTY` direct dependent becomes `DIRTY`. A `MAYBE_DIRTY`
 * node with `MARKED_BEYOND` loses the bit, and the walk treats it as it treats
 * a node it marks. Each node with a callback that this marks goes on
 * `flushQueue`, and the walk does not continue through it: its own refresh
 * marks what is beyond it. A node that is `DIRTY`, or `MAYBE_DIRTY` without
 * `MARKED_BEYOND`, has its dependents with callbacks on a flush queue already,
 * so the walk stops at it. The walk beyond the direct dependents is the walk
 * through lazy nodes of `markMaybeDirtyQueue`, with `flushQueue` as the
 * queue.
 *
 * Internal invariant: no node this walk reaches is `CLEAN`. `node` was not
 * `CLEAN` before its refresh, so by C no dependent of it was `CLEAN`, and
 * during its computation only nodes below it run. The walk continues only
 * through lazy nodes that are not `CLEAN`, which have no `CLEAN` dependents,
 * so it reaches no `CLEAN` node and runs no beyond walk.
 */
export function markFromChange(
  flushQueue: Array<MutableDerivedNode<unknown>>,
  node: MutableDerivedNode<unknown>,
): void {
  node.beyondStop = undefined;
  let stack: Array<MutableDerivedNode<unknown>> | undefined;
  let held: MutableDerivedNode<unknown> | undefined;
  let edge = node.firstDependent;
  while (edge !== undefined) {
    const dependent = edge.dependent;
    edge = edge.nextDependent;
    switch (dependent.status) {
      case MAYBE_DIRTY:
        dependent.status = DIRTY;
        if ((dependent.traversalFlags & MARKED_BEYOND) !== NO_FLAGS) {
          dependent.traversalFlags &= ~MARKED_BEYOND;
          if (dependent.callbackState === HAS_CALLBACK) {
            flushQueue.push(dependent);
          } else if (dependent.firstDependent !== undefined) {
            if (held !== undefined) {
              (stack ??= []).push(held);
            }
            held = dependent;
          }
        }
        break;
      case CLEAN:
      case DIRTY:
      case UNCOMPUTED:
        break;
    }
  }
  if (held !== undefined) {
    markMaybeDirtyQueue(flushQueue, held, stack, undefined);
  }
}

function queueNodeWithCallback(
  queue: Array<MutableDerivedNode<unknown>> | undefined,
  node: MutableDerivedNode<unknown>,
): Array<MutableDerivedNode<unknown>> {
  if (queue === undefined) {
    return [node];
  }
  queue.push(node);
  return queue;
}

export function markMaybeDirtyDependentsDirty(
  first: Edge<MutableDerivedNode<unknown>> | undefined,
): void {
  let edge = first;
  while (edge !== undefined) {
    const node = edge.dependent;
    edge = edge.nextDependent;
    switch (node.status) {
      case MAYBE_DIRTY:
        node.status = DIRTY;
        break;
      case DIRTY:
      case CLEAN:
      case UNCOMPUTED:
        break;
    }
  }
}
