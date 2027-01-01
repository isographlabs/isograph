import { iso } from '@iso';
import { describe, expect, test } from 'vitest';
import { normalizeData } from '../core/cache';
import { check } from '../core/check';
import {
  garbageCollectEnvironment,
  retainQuery,
} from '../core/garbageCollection';
import { getOrCreateCacheForArtifact } from '../core/getOrCreateCacheForArtifact';
import {
  createIsographStore,
  ROOT_ID,
  type BaseStoreLayerData,
  type StoreLink,
  type TypeName,
} from '../core/IsographEnvironment';
import { addNetworkResponseStoreLayer } from '../core/optimisticProxy';
import { wrapResolvedValue } from '../core/PromiseWrapper';
import { readButDoNotEvaluate } from '../core/read';
import { createUpdatableProxy } from '../core/startUpdate';
import { createIsographEnvironment } from '../react/createIsographEnvironment';
import type { Query__boardLabels__param } from './__isograph/Query/boardLabels/param_type';

export const boardLabels = iso(`
  field Query.boardLabels {
    board @updatable {
      __link
      label
    }
  }
`)(() => {});

const entrypoint = iso(`entrypoint Query.boardLabels`);
const { normalizationAst } = entrypoint.networkRequestInfo;

const ROOT: StoreLink = { __link: ROOT_ID, __typename: 'Query' as TypeName };
const A = { __link: 'Query:__ROOT.board.0.0', __typename: 'Square' };
const B = { __link: 'Query:__ROOT.board.0.2', __typename: 'Square' };

const getStore = () => ({
  Query: { __ROOT: { board: [[A, null, B], null] } },
  Square: {
    [A.__link]: { label: 'a' },
    [B.__link]: { label: 'b' },
  },
});

function createEnvironment(store: BaseStoreLayerData) {
  return createIsographEnvironment(store, () => new Promise(() => {}));
}

function getFragmentReference(
  environment: ReturnType<typeof createEnvironment>,
) {
  const [_cacheItem, fragmentReference, _disposeOfTemporaryRetain] =
    getOrCreateCacheForArtifact(
      environment,
      entrypoint,
      {},
      { shouldFetch: 'No' },
    ).getOrPopulateAndTemporaryRetain();
  return fragmentReference;
}

const networkRequestOptions = {
  suspendIfInFlight: false,
  throwOnNetworkError: false,
};

test('a null item in a list is not missing data', () => {
  const store = { Query: { __ROOT: { board: [null] } } };

  expect(
    check(createEnvironment(store), normalizationAst.selections, {}, ROOT),
  ).toEqual({ kind: 'EnoughData' });
});

describe('a list of lists of objects', () => {
  test('is normalized', () => {
    const store = createIsographStore();
    const environment = createEnvironment(store);
    const normalize = (board: (({ label: string } | null)[] | null)[]) =>
      normalizeData(
        environment,
        addNetworkResponseStoreLayer(environment.store),
        normalizationAst.selections,
        { board },
        {},
        ROOT,
        new Map(),
      );
    const a = { label: 'a' };
    const b = { label: 'b' };

    expect(normalize([[a, null, b], null])).toEqual(
      new Map([
        ['Square', new Set([A.__link, B.__link])],
        ['Query', new Set([ROOT_ID])],
      ]),
    );
    expect(store).toEqual(getStore());
    expect(normalize([[a, null, b], null])).toEqual(new Map());
    expect(normalize([[a], [b]])).toEqual(
      new Map([
        ['Square', new Set(['Query:__ROOT.board.1.0'])],
        ['Query', new Set([ROOT_ID])],
      ]),
    );
  });

  test('is normalized if the type of its items is abstract', () => {
    const store = createIsographStore();
    const environment = createEnvironment(store);

    normalizeData(
      environment,
      addNetworkResponseStoreLayer(environment.store),
      normalizationAst.selections.map((node) => ({
        ...node,
        concreteType: null,
      })),
      { board: [[{ __typename: 'Economist', id: '0', label: 'a' }]] },
      {},
      ROOT,
      new Map(),
    );

    expect(store).toEqual({
      Query: {
        __ROOT: { board: [[{ __link: '0', __typename: 'Economist' }]] },
      },
      Economist: { 0: { label: 'a' } },
    });
  });

  test('is read', () => {
    const environment = createEnvironment(getStore());

    expect(
      readButDoNotEvaluate(
        environment,
        getFragmentReference(environment),
        networkRequestOptions,
      ).item,
    ).toEqual({
      board: [
        [{ __link: A, label: 'a' }, null, { __link: B, label: 'b' }],
        null,
      ],
    });
  });

  test('is checked', () => {
    const store = getStore();
    const environment = createEnvironment(store);
    const checkBoard = () =>
      check(environment, normalizationAst.selections, {}, ROOT);

    expect(checkBoard()).toEqual({ kind: 'EnoughData' });
    delete store.Square[B.__link];
    expect(checkBoard()).toEqual({ kind: 'MissingData', record: B });
  });

  test('retains its records during garbage collection', () => {
    const store = getStore();
    store.Square['unreachable'] = { label: 'c' };
    const environment = createEnvironment(store);
    retainQuery(environment, {
      normalizationAst: wrapResolvedValue(normalizationAst),
      variables: {},
      root: ROOT,
    });

    garbageCollectEnvironment(environment);

    expect(store).toEqual(getStore());
  });

  test('can be assigned in startUpdate', () => {
    const store = getStore();
    const environment = createEnvironment(store);
    const data = createUpdatableProxy<Query__boardLabels__param>(
      environment,
      environment.store,
      getFragmentReference(environment),
      networkRequestOptions,
      new Map(),
    );

    data.board = [[data.board[0]![2]!]];

    expect(store.Query.__ROOT.board).toEqual([[B]]);
  });
});
