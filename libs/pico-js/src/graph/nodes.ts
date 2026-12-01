import {
  UNCOMPUTED,
  type DIRTY,
  type MAYBE_DIRTY,
  type CLEAN,
  type DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY,
  DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY,
  NO_CALLBACK,
  type HAS_CALLBACK,
  type MARKED_BEYOND,
  type SCAN_SEEN,
  NO_FLAGS,
  type ALL_TRAVERSAL_FLAGS,
} from '../state';
import type { Edge, SourceEdge } from './edges';

/**
 * Internal invariants of a derived node whose computation is not running:
 * - `UNCOMPUTED`: `value` is `undefined`, both dependency lists are empty, and
 *   the node has no dependents.
 * - `DIRTY`: `value` is the value of the last recompute, and no dependent is
 *   `CLEAN`. A lazy node has `MAYBE_DIRTY` or `DIRTY` dependents. A node
 *   with a callback is on the flush queue of the open batch or of the running flush.
 *   Only inside `markDirtyQueue`, or inside `markMaybeDirtyQueue` for a
 *   release, can a node with a callback that the marking has just put on the flush
 *   queue have `CLEAN` dependents, until the marking's walk that sets
 *   `MARKED_BEYOND` runs.
 * - `MAYBE_DIRTY`: as `DIRTY`. A node with a callback that marking reached only
 *   beyond another node with a callback is also on no flush queue: the change of the
 *   node below it puts it there, and if that node keeps its value, the node's
 *   value is current and a read verifies it.
 * - `CLEAN`: `value` is up to date, and every derived dependency is `CLEAN`.
 */
export type Status =
  | typeof UNCOMPUTED
  | typeof DIRTY
  | typeof MAYBE_DIRTY
  | typeof CLEAN;

/*
 * Public and internal types
 *
 * The public API exposes opaque handles so callers cannot edit the graph
 * directly. Sources also expose a readonly value: writes go through
 * `writeSource` so Pico can invalidate dependents. Internally, Pico casts
 * the same handles to mutable types to access their fields without
 * allocating wrapper objects.
 */
declare const sourceBrand: unique symbol;
export type SourceNode<in out TValue> = {
  /** The most recently written value. Reading this field records no dependency. */
  readonly value: TValue;
  readonly [sourceBrand]: (value: TValue) => TValue;
};

/** A source dependency can be read regardless of which values its writer accepts. */
export type SourceDependency = {
  readonly value: unknown;
  readonly [sourceBrand]: unknown;
};

declare const derivedBrand: unique symbol;
export type DerivedNode<TValue> = { readonly [derivedBrand]: TValue };

declare const retainBrand: unique symbol;
export type Retain<TValue> = { readonly [retainBrand]: TValue };

declare const callingNodeBrand: unique symbol;
export type CallingNode = { readonly [callingNodeBrand]: true };

export type MutableSourceNode<TValue> = SourceNode<TValue> & {
  value: TValue;
  firstDependent: SourceEdge | undefined;
  // A write can skip marking until a read puts a clean reader back on the list.
  dependentsStatus: DependentsStatus;
};

export type MutableDerivedNode<TValue> = DerivedNode<TValue> &
  CallingNode & {
    value: TValue;
    firstRetain: MutableRetain<TValue> | undefined;
    // If (traversalFlags & SCAN_SEEN) !== NO_FLAGS, the cleanup scan has already
    // kept this node's newest queue entry. It skips older entries for this node.
    // If status is MAYBE_DIRTY and (traversalFlags & MARKED_BEYOND) !== NO_FLAGS,
    // marking reached this node only through a dependency with a callback.
    traversalFlags: TraversalFlags;
    // On read, CLEAN reuses the cached value, MAYBE_DIRTY checks its inputs,
    // DIRTY reruns the computation, and UNCOMPUTED computes from scratch.
    status: Status;
    // HAS_CALLBACK while any retain has an onChange callback. A flush
    // refreshes the node before notifying those callbacks of a changed value.
    callbackState: CallbackState;
    firstSourceDependency: SourceEdge | undefined;
    // The most recent source edge used so far in this computation.
    lastSourceDependency: SourceEdge | undefined;
    firstDerivedDependency: Edge<MutableDerivedNode<unknown>> | undefined;
    // The corresponding cursor for reads of derived nodes.
    lastDerivedDependency: Edge<MutableDerivedNode<unknown>> | undefined;
    firstDependent: Edge<MutableDerivedNode<unknown>> | undefined;
    /**
     * When marking past a callback, start at `firstDependent` and stop before
     * this edge. Its dependent and all later dependents are already dirty or
     * maybe dirty. If `beyondStop` is undefined, visit the whole list.
     */
    beyondStop: Edge<MutableDerivedNode<unknown>> | undefined;
    // Method syntax keeps MutableDerivedNode<TValue> assignable to MutableDerivedNode<unknown>.
    computation(callingNode: CallingNode, previous: TValue | undefined): TValue;
  };

/** Retains form a doubly linked list starting at the node’s firstRetain. */
export type MutableRetain<TValue> = Retain<TValue> & {
  node: MutableDerivedNode<TValue> | undefined;
  onChange: OnChange<TValue> | undefined;
  previousRetain: MutableRetain<TValue> | undefined;
  nextRetain: MutableRetain<TValue> | undefined;
};

// The flush queue holds nodes as MutableDerivedNode<unknown>, regardless
// of their value type.
// Extracting a method signature gives the callback a bivariant parameter:
// a number callback can travel through the queue, but Pico calls it only
// with the value of the number node that owns its retain.
type OnChange<TValue> = { onChange(value: TValue): void }['onChange'];

type DependentsStatus =
  | typeof DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY
  | typeof DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY;

/**
 * Internal invariant: a node is `HAS_CALLBACK` exactly while it has a retain with
 * an `onChange`. Marking puts a node with a callback that it takes out of `CLEAN` on
 * the flush queue, unless it reached the node only beyond another node
 * with a callback. Every other node is lazy.
 */
type CallbackState = typeof NO_CALLBACK | typeof HAS_CALLBACK;

type TraversalFlags =
  | typeof NO_FLAGS
  | typeof MARKED_BEYOND
  | typeof SCAN_SEEN
  | typeof ALL_TRAVERSAL_FLAGS;

export function createSourceNode<TValue>(value: TValue): SourceNode<TValue> {
  const source: Omit<MutableSourceNode<TValue>, typeof sourceBrand> = {
    value,
    firstDependent: undefined,
    // A new source has no readers to invalidate.
    dependentsStatus: DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY,
  };
  return source as MutableSourceNode<TValue>;
}

/**
 * Returns an `UNCOMPUTED` derived node.
 *
 * Contract: `computation` is synchronous. `computation` reads other nodes
 * only through `readSource` and `readDerived`, called with the `callingNode`
 * that `computation` receives, and does not keep that `callingNode` for use
 * after it returns. `computation` does not write, start or end a batch, retain,
 * release, dispose, or call `readDerivedOutsideComputation`.
 */
export function createDerivedNode<TValue>(
  computation: (
    callingNode: CallingNode,
    previous: TValue | undefined,
  ) => TValue,
): DerivedNode<TValue> {
  const node: Omit<
    MutableDerivedNode<TValue>,
    keyof DerivedNode<TValue> | keyof CallingNode
  > = {
    // An `UNCOMPUTED` node has no value. Every read of `value` follows a
    // status check that excludes `UNCOMPUTED`, so `value` is read only after a
    // computation stored a `TValue` in it. The type cannot make `value` depend
    // on `status`, and typing it `TValue | undefined` would put a cast at
    // every read.
    value: undefined as TValue,
    firstRetain: undefined,
    traversalFlags: NO_FLAGS,
    status: UNCOMPUTED,
    callbackState: NO_CALLBACK,
    firstSourceDependency: undefined,
    lastSourceDependency: undefined,
    firstDerivedDependency: undefined,
    lastDerivedDependency: undefined,
    firstDependent: undefined,
    beyondStop: undefined,
    computation,
  };
  return node as MutableDerivedNode<TValue>;
}
