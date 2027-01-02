/**
 * What Pico is doing. `Computing` lasts from the first computation of an
 * operation to the last one. If a computation throws, the activity stays
 * `Computing`, so later calls throw instead of returning values of a graph that
 * is only partly updated. If an `onChange` throws, the activity stays
 * `Notifying`, which allows only reads and cleanups.
 */
let activity: Activity = 'Idle';

type Activity = 'Idle' | 'Computing' | 'Notifying';

/** Returns the activity before the change. */
export function setActivity(next: Activity): Activity {
  const previous = activity;
  activity = next;
  return previous;
}

export function assertNotComputing(): void {
  if (activity === 'Computing') {
    throw new Error(
      'Pico was called from a computation, or an earlier computation threw.',
    );
  }
}

export function assertIdle(): void {
  assertNotComputing();
  if (activity === 'Notifying') {
    throw new Error(
      'An onChange callback can only read, or an earlier onChange callback threw.',
    );
  }
}
