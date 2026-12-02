import { SCHEDULE_PENDING, DEFAULT_IDLE, DEFAULT_SCHEDULED } from '../state';
import {
  cleanupQueue,
  clearPendingCleanupRequest,
  scheduleStatus,
} from './cleanup';
import { drainReachedTimeLimit } from './age-drain';
import { disposeOlderThanUpdates } from './older-than-updates';

/**
 * `scheduler.schedule` is called with no arguments at the end of an outermost
 * operation after the cleanup queue went from empty to non-empty, or after a
 * `disposeOlderThanUpdates` that left entries. A `writeSource` to a source that
 * has no dependents, or that no computation read since the source was created
 * or last written, returns before that call. `schedule` may call `disposeAll`
 * synchronously. The default calls `disposeOlderThanUpdates(2)` once per call
 * of `schedule`, with the time of a `requestIdleCallback` callback where that
 * exists and of a 5 ms `setTimeout` task elsewhere, and requests another
 * callback or task only when that drain ran out of time before an old entry.
 * Assigning `scheduler.schedule` replaces the default.
 *
 * Contract: after a call, the scheduler calls `disposeNext` until it returns
 * false, calls `disposeAll`, or calls `disposeOlderThanUpdates` once.
 */
export const scheduler: { schedule: () => void } = {
  schedule: scheduleCleanupDuringIdleTime,
};

function scheduleCleanupDuringIdleTime(): void {
  if (defaultScheduleStatus === DEFAULT_SCHEDULED) {
    return;
  }
  defaultScheduleStatus = DEFAULT_SCHEDULED;
  if (typeof requestIdleCallback === 'function') {
    requestIdleCallback(disposeOldNodesWithinTimeBudget);
  } else {
    setTimeout(disposeOldNodesWithinTimeBudget, 0);
  }
}

/**
 * One drain with the idle period's time, or 5 ms in a `setTimeout` task,
 * which passes no deadline. A drain disposes at least one old entry before it
 * checks the time, so each callback that a cut-off requests makes progress. A
 * drain that leaves only young entries requests nothing: the next outermost
 * operation calls `schedule` again.
 */
function disposeOldNodesWithinTimeBudget(deadline?: IdleDeadline): void {
  defaultScheduleStatus = DEFAULT_IDLE;
  if (cleanupQueue.length === 0) {
    return;
  }
  // The returned count includes young nodes. Only a drain that set drainReachedTimeLimit
  // left eligible work for another idle callback.
  disposeOlderThanUpdates(
    DEFAULT_MIN_AGE,
    deadline ?? performance.now() + TIMEOUT_DISPOSAL_MS,
  );
  if (drainReachedTimeLimit) {
    clearPendingCleanupRequest();
    scheduleCleanupDuringIdleTime();
  }
}

const DEFAULT_MIN_AGE = 2;

const TIMEOUT_DISPOSAL_MS = 5;

let defaultScheduleStatus: DefaultScheduleStatus = DEFAULT_IDLE;

type DefaultScheduleStatus = typeof DEFAULT_IDLE | typeof DEFAULT_SCHEDULED;

export function scheduleCleanupIfRequested(): void {
  if (scheduleStatus === SCHEDULE_PENDING) {
    clearPendingCleanupRequest();
    scheduler.schedule();
  }
}
