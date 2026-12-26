import { markedUnneeded } from './cleanup';
import type { AnyNode, MutableDerivedNode } from './nodes';
import { enqueue } from './queue';

/**
 * Marks the dependents of a node whose value changed, and the lazy nodes above
 * them. Each necessary node that the walk reaches goes on the update queue, and
 * the walk stops there. The nodes above it are marked when its value changes.
 */
export function markDependentsDirty(node: AnyNode): void {
  let edge = node.firstDependent;
  while (edge !== undefined) {
    const dependent = edge.dependent;
    if (dependent.status === 'Clean') {
      dependent.status = 'Dirty';
      if (dependent.necessaryCount > 0) {
        enqueue(dependent);
      } else {
        markAboveMaybeDirty(dependent);
      }
    } else if (dependent.status === 'MaybeDirty') {
      dependent.status = 'Dirty';
    }
    edge = edge.nextDependent;
  }
}

/** Marks the lazy nodes above `node`, and queues the next necessary nodes. */
export function markAboveMaybeDirty(node: MutableDerivedNode): void {
  let edge = node.firstDependent;
  if (edge === undefined && node.firstRetain === undefined) {
    markedUnneeded.push(node);
  }
  while (edge !== undefined) {
    const dependent = edge.dependent;
    if (dependent.status === 'Clean') {
      dependent.status = 'MaybeDirty';
      if (dependent.necessaryCount > 0) {
        enqueue(dependent);
      } else {
        markAboveMaybeDirty(dependent);
      }
    }
    edge = edge.nextDependent;
  }
}
