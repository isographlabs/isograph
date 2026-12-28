import { mapPromiseWrapper, wrapResolvedValue } from '@isograph/runtime';
import { log } from '../log';
import { fetchDisposable } from './fakeEndpoint';
import { createGetOrCreateCache, type ResponseCache } from './fetchCache';

/**
 * Keeps one object for each president and each term, and every response points
 * to these objects. A request for a record that any response contained is
 * answered at once. All other requests are kept by their URL.
 */
export function createNormalizedCache(): ResponseCache {
  // The key is the URL of the record, which contains its type and its ID.
  const records = new Map<string, object>();

  function normalize<T>(response: T): T {
    // The callback gets inner values before the objects that contain them.
    return JSON.parse(JSON.stringify(response), (_key, value: unknown) => {
      if (typeof value !== 'object' || value == null || !('id' in value)) {
        return value;
      }
      const type = 'terms' in value ? 'presidents' : 'terms';
      const url = `/${type}/${String(value.id)}`;
      // The data never changes, so the first object stays.
      const record = records.get(url) ?? value;
      records.set(url, record);
      return record;
    }) as T;
  }

  const requests = createGetOrCreateCache(<T>(url: string) => {
    const [wrapper, cancel] = fetchDisposable<T>(url);
    return [mapPromiseWrapper(wrapper, normalize<T>), cancel];
  });

  return {
    fetch<T>(url: string) {
      const record = records.get(url);
      if (record == null) {
        return requests.fetch<T>(url);
      }
      log('request-cached', url);
      const response = url.startsWith('/terms/')
        ? { kind: 'Option.Some', value: record }
        : record;
      return [wrapResolvedValue(response as T), () => {}];
    },
  };
}
