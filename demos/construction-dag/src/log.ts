// The demo's log: the fake fetch and the fields write to it. Each entry is stamped with the milliseconds since this
// module was evaluated, which is when the script started.
import type { ItemCleanupPair } from '@isograph/disposable-types';

const start = performance.now();

export function log(message: string): void {
  const ms = Math.round(performance.now() - start);
  console.log(`[${String(ms).padStart(5)} ms] ${message}`);
}

/**
 * Logs that the field `name` is constructed, then constructs it with `construct`. The returned cleanup logs that the
 * field is destroyed, then runs the cleanup `construct` returned.
 */
export function logged<T>(
  name: string,
  construct: () => ItemCleanupPair<T>,
): ItemCleanupPair<T> {
  log(`construct ${name}`);
  const [value, cleanup] = construct();
  return [
    value,
    function destroy() {
      log(`destroy ${name}`);
      cleanup();
    },
  ];
}
