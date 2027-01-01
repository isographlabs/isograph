import { iso } from '@iso';
import { describe, expect, test, vi } from 'vitest';
import {
  garbageCollectEnvironment,
  retainQuery,
  type RetainedQuery,
} from '../core/garbageCollection';
import { getOrCreateCacheForArtifact } from '../core/getOrCreateCacheForArtifact';
import { ROOT_ID, type TypeName } from '../core/IsographEnvironment';
import { wrapResolvedValue } from '../core/PromiseWrapper';
import { readButDoNotEvaluate } from '../core/read';
import { createIsographEnvironment } from '../react/createIsographEnvironment';
import { meNameSuccessorRetainedQuery } from './meNameSuccessor';
import { nodeFieldRetainedQuery } from './nodeQuery';

const getDefaultStore = () => ({
  Query: {
    __ROOT: {
      me: { __link: '0', __typename: 'Economist' },
      you: { __link: '1', __typename: 'Economist' },
      node____id___0: {
        __link: '0',
        __typename: 'Economist',
      },
    },
  },
  Economist: {
    0: {
      __typename: 'Economist',
      id: '0',
      name: 'Jeremy Bentham',
      successor: { __link: '1', __typename: 'Economist' },
    },
    1: {
      __typename: 'Economist',
      id: '1',
      name: 'John Stuart Mill',
      predecessor: { __link: '0', __typename: 'Economist' },
      successor: { __link: '2', __typename: 'Economist' },
    },
    2: {
      __typename: 'Economist',
      id: '2',
      name: 'Henry Sidgwick',
      predecessor: { __link: '1', __typename: 'Economist' },
    },
  },
});

export const meNameField = iso(`
  field Query.meName {
    me {
      name
    }
  }
`)(() => {});

const meNameEntrypoint = iso(`entrypoint Query.meName`);
const meNameRetainedQuery: RetainedQuery = {
  normalizationAst: wrapResolvedValue(
    meNameEntrypoint.networkRequestInfo.normalizationAst,
  ),
  variables: {},
  root: { __link: ROOT_ID, __typename: 'Query' as TypeName },
};

describe('garbage collection', () => {
  test('a retained link to a null record still reads null after collection', () => {
    const store = {
      Query: { __ROOT: { me: { __link: '0', __typename: 'Economist' } } },
      Economist: { 0: null },
    };
    const environment = createIsographEnvironment(store, vi.fn());
    const [, fragment] = getOrCreateCacheForArtifact(
      environment,
      meNameEntrypoint,
      {},
      { shouldFetch: 'No' },
    ).getOrPopulateAndTemporaryRetain();

    garbageCollectEnvironment(environment);

    expect(
      readButDoNotEvaluate(environment, fragment, {
        suspendIfInFlight: false,
        throwOnNetworkError: false,
      }).item,
    ).toEqual({ me: null });
  });

  test('Unreferenced records should be garbage collected', () => {
    const store = getDefaultStore();
    const environment = createIsographEnvironment(
      store,
      null as any,
      null as any,
    );

    expect(store['Economist']?.[1]).not.toBe(undefined);

    // TODO enable babel so we don't have to do this
    retainQuery(environment, meNameRetainedQuery);
    garbageCollectEnvironment(environment);

    expect(store['Economist']?.[1]).toBe(undefined);
  });

  test('Referenced records should not be garbage collected', () => {
    const store = getDefaultStore();
    const environment = createIsographEnvironment(
      store,
      null as any,
      null as any,
    );

    expect(store['Economist']?.[0]).not.toBe(undefined);

    // TODO enable babel so we don't have to do this
    retainQuery(environment, meNameRetainedQuery);
    garbageCollectEnvironment(environment);

    expect(store['Economist']?.[0]).not.toBe(undefined);
  });

  test('Referenced records should not be garbage collected, and this should work with variables', () => {
    const store = getDefaultStore();
    const environment = createIsographEnvironment(
      store,
      null as any,
      null as any,
    );

    expect(store['Economist']?.[0]).not.toBe(undefined);

    retainQuery(environment, nodeFieldRetainedQuery);
    garbageCollectEnvironment(environment);

    expect(store['Economist']?.[0]).not.toBe(undefined);
  });

  test('Referenced records should not be garbage collected, and this should work through multiple levels', () => {
    const store = getDefaultStore();
    const environment = createIsographEnvironment(
      store,
      null as any,
      null as any,
    );

    retainQuery(environment, meNameSuccessorRetainedQuery);
    garbageCollectEnvironment(environment);

    expect(store['Economist']?.[0]).not.toBe(undefined);
    expect(store['Economist']?.[1]).not.toBe(undefined);
    expect(store['Economist']?.[2]).not.toBe(undefined);
  });

  test('ROOT_ID should be garbage collected, if there are no retained queries', () => {
    const store = getDefaultStore();
    const environment = createIsographEnvironment(
      store,
      null as any,
      null as any,
    );
    garbageCollectEnvironment(environment);

    expect(store.Query?.__ROOT).toBe(undefined);
    expect(store['Economist']?.[0]).toBe(undefined);
  });
});
