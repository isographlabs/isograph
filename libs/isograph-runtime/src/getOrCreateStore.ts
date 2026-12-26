import type { CleanupFn } from '@isograph/disposable-types';
import type { Store } from './executionPlan';

type Entry = {
  readonly self: unknown;
  readonly args: ReadonlyArray<unknown>;
  readonly value: unknown;
  readonly cleanup: CleanupFn;
  uses: number;
  keepUntil: number;
  timeout: ReturnType<typeof setTimeout> | undefined;
};

// With a longer time, the callback of `setTimeout` runs at once.
const longestTimeoutMs = 2 ** 31 - 1;

/**
 * The returned store shares a value while something uses it. Two uses of one
 * field get one value if `self` is the same by `Object.is` and the arguments
 * are equal.
 *
 * After the last use has ended, the store cleans up the value, at once or
 * `keepUnusedForMs` milliseconds later. A use that starts before then keeps the
 * value. The end of a use by a value that is cleaned up starts no new wait, so
 * what only this value used is cleaned up together with it.
 *
 * With `Infinity`, the store never cleans up. With a finite time, a Node
 * process does not exit while an unused value waits for its cleanup.
 *
 * A store belongs to one project, because the name in `identity` does not
 * contain the project.
 */
export function createGetOrCreateStore({
  keepUnusedForMs = 0,
}: { readonly keepUnusedForMs?: number } = {}): Store {
  const entriesByName = new Map<string, Map<unknown, ReadonlyArray<Entry>>>();
  // While a value is cleaned up, the time before which values have expired.
  let expiredUntil: number | null = null;

  const cleanUp = (
    mutableEntriesBySelf: Map<unknown, ReadonlyArray<Entry>>,
    entry: Entry,
  ): void => {
    const others = mutableEntriesBySelf
      .get(entry.self)!
      .filter((other) => other !== entry);
    if (others.length === 0) {
      mutableEntriesBySelf.delete(entry.self);
    } else {
      mutableEntriesBySelf.set(entry.self, others);
    }
    const previous = expiredUntil;
    // A timer can run slightly before or after its time.
    expiredUntil ??= Math.max(entry.keepUntil, performance.now());
    try {
      entry.cleanup();
    } finally {
      expiredUntil = previous;
    }
  };

  return {
    findOrConstruct(self, name, args, equal, construct) {
      const entriesBySelf =
        entriesByName.get(name) ?? new Map<unknown, ReadonlyArray<Entry>>();
      entriesByName.set(name, entriesBySelf);

      const create = (): Entry => {
        const [value, cleanup] = construct();
        const entry: Entry = {
          self,
          args,
          value,
          cleanup,
          uses: 0,
          keepUntil: 0,
          timeout: undefined,
        };
        entriesBySelf.set(self, [...(entriesBySelf.get(self) ?? []), entry]);
        return entry;
      };
      const entry =
        entriesBySelf.get(self)?.find(
          (candidate) =>
            // The keys 0 and -0 are one key of a `Map`.
            Object.is(candidate.self, self) &&
            equal.every((isEqual, index) =>
              isEqual(candidate.args[index], args[index]),
            ),
        ) ?? create();

      entry.uses++;
      clearTimeout(entry.timeout);
      return [
        entry.value,
        () => {
          entry.uses--;
          const now = performance.now();
          if (expiredUntil == null) {
            entry.keepUntil = now + keepUnusedForMs;
          }
          if (entry.uses > 0) {
            return;
          }
          if (entry.keepUntil <= (expiredUntil ?? now)) {
            cleanUp(entriesBySelf, entry);
          } else if (entry.keepUntil !== Infinity) {
            entry.timeout = setTimeout(
              () => cleanUp(entriesBySelf, entry),
              Math.min(entry.keepUntil - now, longestTimeoutMs),
            );
          }
        },
      ];
    },
  };
}
