import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper } from '@isograph/runtime';
import { log } from '../log';
import { createCell } from './cell';
import { fetchDisposable } from './fakeEndpoint';

type CachedRequest = {
  readonly wrapper: PromiseWrapper<unknown>;
  readonly cancel: () => void;
  callers: number;
};

const requests = new Map<string, CachedRequest>();

export const fetchCacheEnabled = createCell(false);

export function setFetchCacheEnabled(enabled: boolean): void {
  requests.clear();
  fetchCacheEnabled.set(enabled);
}

/**
 * With the cache on, all calls with one URL share one request, and its response
 * stays in memory. A request is cancelled when every caller has run its cleanup
 * before the response arrives. A failed response is not kept.
 */
export function fetchWithCache<T>(
  url: string,
): ItemCleanupPair<PromiseWrapper<T>> {
  if (!fetchCacheEnabled.getUnsafe()) {
    return fetchDisposable<T>(url);
  }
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
}

function startRequest(url: string): CachedRequest {
  const [wrapper, cancel] = fetchDisposable<unknown>(url);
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
