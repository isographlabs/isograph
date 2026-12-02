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

export function storeSourceValueAndFindDependentsToMark<TValue>(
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
 * A source write makes its direct readers DIRTY. Readers farther up the
 * graph become MAYBE_DIRTY. Queue the first node with a callback on each
 * path. If its value changes, its refresh queues the next affected callbacks.
 */
export function markDependentsOfWrittenSource(
  initialQueue: Array<MutableDerivedNode<unknown>> | undefined,
  first: SourceEdge,
): Array<MutableDerivedNode<unknown>> | undefined {
  let queue = initialQueue;
  // Keep one lazy reader in a local. A single chain needs no stack.
  // When several lazy readers have dependents, save the other branches.
  let pendingLazyBranches: Array<MutableDerivedNode<unknown>> | undefined;
  let firstLazyBranch: MutableDerivedNode<unknown> | undefined;
  let beyondCallbackStack: Array<MutableDerivedNode<unknown>> | undefined;
  let edge: SourceEdge | undefined = first;
  while (edge !== undefined) {
    const node = edge.dependent;
    edge = edge.nextDependentEdge;
    const status = node.status;
    if (status === CLEAN) {
      node.status = DIRTY;
      if (node.callbackState === HAS_CALLBACK) {
        queue = queueNodeWithCallback(queue, node);
        const firstDependent = node.firstDependent;
        if (
          firstDependent !== undefined &&
          firstDependent !== node.firstKnownMarkedDependentEdge
        ) {
          (beyondCallbackStack ??= []).push(node);
        }
      } else if (node.firstDependent !== undefined) {
        if (firstLazyBranch !== undefined) {
          (pendingLazyBranches ??= []).push(firstLazyBranch);
        }
        firstLazyBranch = node;
      } else if (node.firstRetain === undefined) {
        recordMarkedUnneededNode(node);
      }
    } else if (status === MAYBE_DIRTY) {
      // Internal invariant: a `MAYBE_DIRTY` node marked its dependents when it
      // left `CLEAN`, or has a callback and went on the flush queue then. One with
      // `MARKED_BEYOND` loses the bit and is marked again by the walk through
      // lazy nodes. It goes on the flush queue if it has a callback, and the walk
      // goes on through it if it is lazy.
      node.status = DIRTY;
      if ((node.traversalFlags & MARKED_BEYOND) !== NO_FLAGS) {
        node.traversalFlags &= ~MARKED_BEYOND;
        if (node.callbackState === HAS_CALLBACK) {
          queue = queueNodeWithCallback(queue, node);
        } else if (node.firstDependent !== undefined) {
          if (firstLazyBranch !== undefined) {
            (pendingLazyBranches ??= []).push(firstLazyBranch);
          }
          firstLazyBranch = node;
        }
      }
    }
  }
  if (firstLazyBranch !== undefined) {
    return markTransitiveDependentsMaybeDirty(
      queue,
      firstLazyBranch,
      pendingLazyBranches,
      beyondCallbackStack,
    );
  }
  if (beyondCallbackStack !== undefined) {
    markReadersBeyondQueuedCallbacks(beyondCallbackStack);
  }
  return queue;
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

function recordMarkedUnneededNode(node: MutableDerivedNode<unknown>): void {
  markedUnneeded[markedUnneededCount] = node;
  markedUnneededCount += 1;
}

/**
 * Internal invariant: the first `markedUnneededCount` entries of
 * `markedUnneeded` are the nodes that marking took out of `CLEAN` while they
 * were unneeded, and every later entry is `undefined`. `markedUnneededCount`
 * is 0 when an outermost operation returns.
 */
export const markedUnneeded: Array<MutableDerivedNode<unknown> | undefined> =
  [];

export let markedUnneededCount = 0;

/**
 * Follow lazy readers until each path reaches a node with a callback.
 * Queue that node for refresh. Collect its readers for marking beyond the
 * callback after this walk finishes.
 */
export function markTransitiveDependentsMaybeDirty(
  initialQueue: Array<MutableDerivedNode<unknown>> | undefined,
  firstLazyBranch: MutableDerivedNode<unknown>,
  initialLazyStack: Array<MutableDerivedNode<unknown>> | undefined,
  initialBeyondCallbackStack: Array<MutableDerivedNode<unknown>> | undefined,
): Array<MutableDerivedNode<unknown>> | undefined {
  let queue = initialQueue;
  let pendingLazyBranches = initialLazyStack;
  let beyondCallbackStack = initialBeyondCallbackStack;
  let marked: MutableDerivedNode<unknown> | undefined = firstLazyBranch;
  while (marked !== undefined) {
    let dependentEdge = marked.firstDependent;
    while (dependentEdge !== undefined) {
      const dependent = dependentEdge.dependent;
      dependentEdge = dependentEdge.nextDependentEdge;
      switch (dependent.status) {
        case CLEAN:
          dependent.status = MAYBE_DIRTY;
          dependent.traversalFlags &= ~MARKED_BEYOND;
          if (dependent.callbackState === HAS_CALLBACK) {
            queue = queueNodeWithCallback(queue, dependent);
            const firstDependent = dependent.firstDependent;
            if (
              firstDependent !== undefined &&
              firstDependent !== dependent.firstKnownMarkedDependentEdge
            ) {
              (beyondCallbackStack ??= []).push(dependent);
            }
          } else if (dependent.firstDependent !== undefined) {
            if (dependentEdge === undefined) {
              // Last sibling: follow its readers directly.
              dependentEdge = dependent.firstDependent;
            } else {
              // Finish the siblings first, then visit this reader's branch.
              (pendingLazyBranches ??= []).push(dependent);
            }
          } else if (dependent.firstRetain === undefined) {
            recordMarkedUnneededNode(dependent);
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
                (pendingLazyBranches ??= []).push(dependent);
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
    marked =
      pendingLazyBranches === undefined ? undefined : pendingLazyBranches.pop();
  }
  if (beyondCallbackStack !== undefined) {
    markReadersBeyondQueuedCallbacks(beyondCallbackStack);
  }
  return queue;
}

/**
 * A queued callback node may keep its value. Mark its readers MAYBE_DIRTY so
 * a nested read can verify them. If the callback node changes, its refresh
 * queues the readers that need to run.
 */
function markReadersBeyondQueuedCallbacks(
  beyondCallbackStack: Array<MutableDerivedNode<unknown>>,
): void {
  let marked = beyondCallbackStack.pop();
  while (marked !== undefined) {
    let dependentEdge = marked.firstDependent;
    const stop = marked.firstKnownMarkedDependentEdge;
    if (dependentEdge !== stop) {
      marked.firstKnownMarkedDependentEdge = dependentEdge;
      while (dependentEdge !== stop) {
        const dependent = dependentEdge!.dependent;
        dependentEdge = dependentEdge!.nextDependentEdge;
        if (dependent.status === CLEAN) {
          dependent.status = MAYBE_DIRTY;
          dependent.traversalFlags |= MARKED_BEYOND;
          const firstDependent = dependent.firstDependent;
          if (firstDependent !== undefined) {
            if (firstDependent !== dependent.firstKnownMarkedDependentEdge) {
              beyondCallbackStack.push(dependent);
            }
          } else if (dependent.firstRetain === undefined) {
            recordMarkedUnneededNode(dependent);
          }
        }
      }
    }
    marked = beyondCallbackStack.pop();
  }
}

/**
 * A callback node changed during the flush. Its direct readers now need
 * recomputing. A reader marked only through this callback (MARKED_BEYOND)
 * still needs its callbacks queued. Follow its lazy readers until the
 * next callback on each path, which will propagate its own change in turn.
 *
 * Every direct reader was already marked by the write. A reader reached
 * earlier without crossing a callback already has its callbacks queued.
 */
export function markDependentsOfChangedDerivedNode(
  flushQueue: Array<MutableDerivedNode<unknown>>,
  node: MutableDerivedNode<unknown>,
): void {
  node.firstKnownMarkedDependentEdge = undefined;
  let pendingLazyBranches: Array<MutableDerivedNode<unknown>> | undefined;
  let firstLazyBranch: MutableDerivedNode<unknown> | undefined;
  let edge = node.firstDependent;
  while (edge !== undefined) {
    const dependent = edge.dependent;
    edge = edge.nextDependentEdge;
    switch (dependent.status) {
      case MAYBE_DIRTY:
        dependent.status = DIRTY;
        if ((dependent.traversalFlags & MARKED_BEYOND) !== NO_FLAGS) {
          dependent.traversalFlags &= ~MARKED_BEYOND;
          if (dependent.callbackState === HAS_CALLBACK) {
            flushQueue.push(dependent);
          } else if (dependent.firstDependent !== undefined) {
            if (firstLazyBranch !== undefined) {
              (pendingLazyBranches ??= []).push(firstLazyBranch);
            }
            firstLazyBranch = dependent;
          }
        }
        break;
      case CLEAN:
      case DIRTY:
      case UNCOMPUTED:
        break;
    }
  }
  if (firstLazyBranch !== undefined) {
    // The walk appends to flushQueue in place. Its return value is the
    // same queue whenever the caller supplies one.
    markTransitiveDependentsMaybeDirty(
      flushQueue,
      firstLazyBranch,
      pendingLazyBranches,
      undefined,
    );
  }
}

export function markMaybeDirtyDependentsDirty(
  first: Edge<MutableDerivedNode<unknown>> | undefined,
): void {
  let edge = first;
  while (edge !== undefined) {
    const node = edge.dependent;
    edge = edge.nextDependentEdge;
    if (node.status === MAYBE_DIRTY) {
      node.status = DIRTY;
    }
  }
}

/**
 * Keep the allocated array for the next write without retaining the nodes.
 */
export function clearMarkedUnneededNodes(): void {
  for (let index = 0; index < markedUnneededCount; index += 1) {
    markedUnneeded[index] = undefined;
  }
  markedUnneededCount = 0;
}
