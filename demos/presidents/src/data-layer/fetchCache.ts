import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import { log } from '../log';
import { fetchDisposable } from './fakeEndpoint';

type CachedRequest = {
  readonly wrapper: PromiseWrapper<unknown>;
  readonly cancel: CleanupFn;
  callers: number;
};

export type ResponseCache = {
  readonly fetch: <T>(url: string) => ItemCleanupPair<PromiseWrapper<T>>;
};

export const ResponseCache = iso(`
  entity ResponseCache
`)<ResponseCache>();

/** Each call sends its own request. */
export const noCache: ResponseCache = { fetch: fetchDisposable };

/**
 * All calls with one URL share one request, and its response stays in memory.
 * A request is cancelled when every caller has run its cleanup before the
 * response arrives. A failed response is not kept.
 */
export function createGetOrCreateCache(
  send: ResponseCache['fetch'] = fetchDisposable,
): ResponseCache {
  const requests = new Map<string, CachedRequest>();

  function startRequest(url: string): CachedRequest {
    const [wrapper, cancel] = send<unknown>(url);
    const request = { wrapper, cancel, callers: 0 };
    requests.set(url, request);
    wrapper.promise.catch(() => forget(url, request));
    return request;
  }

  function forget(url: string, request: CachedRequest): void {
    if (requests.get(url) === request) {
      requests.delete(url);
    }
  }

  return {
    fetch<T>(url: string): ItemCleanupPair<PromiseWrapper<T>> {
      const cached = requests.get(url);
      if (cached != null) {
        log('request-cached', url);
      }
      const request = cached ?? startRequest(url);
      request.callers++;
      return [
        request.wrapper as PromiseWrapper<T>,
        function cleanup() {
          request.callers--;
          if (request.callers === 0 && request.wrapper.result == null) {
            request.cancel();
            forget(url, request);
          }
        },
      ];
    },
  };
}
