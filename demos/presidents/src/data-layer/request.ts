import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper, ReadonlyCell } from '@isograph/runtime';
import { createCell } from './cell';
import { fetchWithCache } from './fetchCache';

/** A request that can be sent again after it failed. */
export type Request<T> = {
  readonly latest: ReadonlyCell<PromiseWrapper<T>>;
  readonly retry: () => void;
};

export function sendRequest<T>(url: string): ItemCleanupPair<Request<T>> {
  let [wrapper, cancel] = fetchWithCache<T>(url);
  const latest = createCell(wrapper);
  return [
    {
      latest,
      retry() {
        cancel();
        [wrapper, cancel] = fetchWithCache<T>(url);
        latest.set(wrapper);
      },
    },
    () => cancel(),
  ];
}
