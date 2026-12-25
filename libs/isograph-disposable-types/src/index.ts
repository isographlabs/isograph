export type CleanupFn = () => void;
export type ItemCleanupPair<T> = readonly [T, CleanupFn];
export type Factory<T> = () => ItemCleanupPair<T>;

type ItemsOf<T extends ReadonlyArray<ItemCleanupPair<unknown>>> = {
  [I in keyof T]: T[I] extends ItemCleanupPair<infer V> ? V : never;
};

export function joinCleanups<
  const T extends ReadonlyArray<ItemCleanupPair<unknown>>,
>(...pairs: T): ItemCleanupPair<ItemsOf<T>> {
  return joinCleanupsOfArray(pairs) as ItemCleanupPair<ItemsOf<T>>;
}

/** `joinCleanups` for a list, which can be too long for a call's arguments. */
export function joinCleanupsOfArray<T>(
  pairs: ReadonlyArray<ItemCleanupPair<T>>,
): ItemCleanupPair<ReadonlyArray<T>> {
  const items = pairs.map(([item]) => item);
  const dispose: CleanupFn = () => {
    let error: unknown;
    pairs.reduceRight((_, [, cleanup]) => {
      try {
        cleanup();
      } catch (e) {
        error ??= e;
      }
      return undefined;
    }, undefined);
    if (error !== undefined) {
      throw error;
    }
  };
  return [items, dispose];
}

export * from './CacheItem';
export * from './ParentCache';
