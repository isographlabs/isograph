import type { ItemCleanupPair } from '@isograph/disposable-types';
import { type PromiseWrapper, wrapPromise } from '@isograph/runtime';
import { log } from '../log';
import { responses, terms } from './responses';

/** The arguments are those of https://relay.dev/graphql/connections.htm. */
function connection(first: number, after: string | null) {
  const edges = terms.map((node) => ({
    cursor: btoa(`term:${node.number}`),
    node,
  }));
  const start = edges.findIndex(({ cursor }) => cursor === after) + 1;
  const page = edges.slice(start, start + first);
  const cursorAt = (index: number) => {
    const edge = page.at(index);
    return edge == null
      ? { kind: 'Option.None', value: null }
      : { kind: 'Option.Some', value: edge.cursor };
  };
  return {
    edges: page,
    pageInfo: {
      hasNextPage: start + first < edges.length,
      hasPreviousPage: start > 0,
      startCursor: cursorAt(0),
      endCursor: cursorAt(-1),
    },
  };
}

const randomDelayMs = (): number => Math.random() * 1300;

/**
 * The caller states the type of the response, as with `fetch`. The wrapper of a
 * cancelled request never settles.
 */
export function fetchDisposable<T>(
  url: string,
): ItemCleanupPair<PromiseWrapper<T>> {
  log('request-start', url);
  let ended = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const promise = new Promise<T>((resolve, reject) => {
    timer = setTimeout(() => {
      ended = true;
      try {
        // One request in ten fails, to show “Try again” and “Retry”.
        const canFail = /^\/(fun-fact|facts)\?|[?&]after=/.test(url);
        if (canFail && Math.random() < 0.1) {
          throw new Error('The request failed.');
        }
        const query = new URLSearchParams(url.split('?')[1]);
        const body = url.startsWith('/terms?')
          ? connection(Number(query.get('first')), query.get('after'))
          : responses[url];
        if (body == null) throw new Error(`There is no response for ${url}.`);
        log('request-end', url);
        resolve(body as T);
      } catch (error) {
        log('request-failed', url);
        reject(error);
      }
    }, randomDelayMs());
  });
  return [
    wrapPromise(promise),
    function cancel() {
      clearTimeout(timer);
      if (!ended) {
        ended = true;
        log('request-cancelled', url);
      }
    },
  ];
}
