export const UNCOMPUTED = 0;
export const DIRTY = 1;
export const MAYBE_DIRTY = 2;
export const CLEAN = 3;

export const DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY = 0;
export const DEPENDENTS_KNOWN_TO_BE_ALL_DIRTY = 1;

export const NO_CALLBACK = 0;
export const HAS_CALLBACK = 1;

export const NO_FLAGS = 0;
/**
 * A bit of `traversalFlags`, read only while the node is `MAYBE_DIRTY`: marking reached
 * the node only beyond a node with a callback that it put on the flush queue, so a
 * node with a callback above it may be `MAYBE_DIRTY` and on no flush queue.
 */
export const MARKED_BEYOND = 1;
/**
 * During a newest-first cleanup scan, this bit marks nodes already seen so
 * older queue entries can be dropped. The scan clears it before disposal.
 */
export const SCAN_SEEN = 2;
export const ALL_TRAVERSAL_FLAGS = 3; // MARKED_BEYOND | SCAN_SEEN

export const CHANGED = 0;
export const UNCHANGED = 1;

export const FLUSH_IDLE = 0;
export const FLUSH_RUNNING = 1;

export const SCHEDULE_NOT_PENDING = 0;
export const SCHEDULE_PENDING = 1;

export const DISPOSE_FROM_CLEANUP_QUEUE = 0;
export const DISPOSE_MARKED = 1;

export const DEFAULT_IDLE = 0;
export const DEFAULT_SCHEDULED = 1;
