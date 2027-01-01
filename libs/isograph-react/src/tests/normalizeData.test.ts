import { iso } from '@iso';
import { beforeEach, describe, expect, test, vi } from 'vitest';

import {
  createIsographStore,
  ROOT_ID,
  type DataId,
  type TypeName,
} from '../core/IsographEnvironment';
import { normalizeData } from '../core/cache';
import type { NormalizationLinkedField } from '../core/entrypoint';
import { getOrCreateCacheForArtifact } from '../core/getOrCreateCacheForArtifact';
import type { StoreLayer } from '../core/optimisticProxy';
import {
  readButDoNotEvaluate,
  type WithEncounteredRecords,
} from '../core/read';
import { createIsographEnvironment } from '../react/createIsographEnvironment';
import type { Query__subquery__param } from './__isograph/Query/subquery/param_type';

let store: ReturnType<typeof createIsographStore>;
let environment: ReturnType<typeof createIsographEnvironment>;

beforeEach(() => {
  store = createIsographStore();
  const networkFunction = vi.fn().mockRejectedValue(new Error('Fetch failed'));
  environment = createIsographEnvironment(store, networkFunction);
});

export const normalizeUndefinedField = iso(`
  field Query.normalizeUndefinedField {
    me {
      name
    }
  }
`)(() => {});

const normalizeUndefinedFieldEntrypoint = iso(
  `entrypoint Query.normalizeUndefinedField`,
);

function getBaseStoreLayer(node: StoreLayer) {
  if (node.kind === 'BaseStoreLayer') {
    return node;
  }
  return getBaseStoreLayer(node.parentStoreLayer);
}

test('a field name and a field with arguments keep separate values and child records', () => {
  const pet: NormalizationLinkedField = {
    kind: 'Linked',
    fieldName: 'pet',
    arguments: [['n', { kind: 'Literal', value: 1 }]],
    concreteType: 'Pet',
    isFallible: false,
    selections: [
      { kind: 'Scalar', fieldName: 'name', arguments: null, isFallible: false },
    ],
  };
  normalizeData(
    environment,
    getBaseStoreLayer(environment.store),
    [pet, { ...pet, fieldName: 'pet____n___1', arguments: null }],
    { pet____n___l_1: { name: 'Makayla' }, pet____n___1: { name: 'Mimi' } },
    {},
    { __link: ROOT_ID, __typename: 'Query' as TypeName },
    new Map(),
  );

  const firstId = 'Query:__ROOT.["pet",[["n",1]]]';
  const secondId = 'Query:__ROOT.pet____n___1';
  expect(store).toEqual({
    Query: {
      __ROOT: {
        '["pet",[["n",1]]]': { __typename: 'Pet', __link: firstId },
        pet____n___1: { __typename: 'Pet', __link: secondId },
      },
    },
    Pet: { [firstId]: { name: 'Makayla' }, [secondId]: { name: 'Mimi' } },
  });
});

describe('normalize undefined field', () => {
  test('should normalize scalar field to null', () => {
    normalizeData(
      environment,
      getBaseStoreLayer(environment.store),
      normalizeUndefinedFieldEntrypoint.networkRequestInfo.normalizationAst
        .selections,
      {
        me: { __typename: 'Economist', id: '1' },
      },
      {},
      {
        __link: ROOT_ID,
        __typename: normalizeUndefinedFieldEntrypoint.concreteType as TypeName,
      },
      new Map(),
    );
    expect(store).toEqual({
      Economist: {
        '1': {
          id: '1',
          name: null,
        },
      },
      Query: {
        [ROOT_ID]: {
          me: {
            __typename: 'Economist',
            __link: '1',
          },
        },
      },
    });
  });

  test('should normalize linked field to null', () => {
    normalizeData(
      environment,
      getBaseStoreLayer(environment.store),
      normalizeUndefinedFieldEntrypoint.networkRequestInfo.normalizationAst
        .selections,
      {},
      {},
      {
        __link: ROOT_ID,
        __typename: normalizeUndefinedFieldEntrypoint.concreteType as TypeName,
      },
      new Map(),
    );
    expect(store).toEqual({
      Query: {
        [ROOT_ID]: {
          me: null,
        },
      },
    });
  });
});

export const subquery = iso(`
  field Query.subquery($id: ID!) {
    query {
      node(id: $id) {
        id
      }
    }
  }
`)(() => {});

const entrypoint = iso(`entrypoint Query.subquery`);

describe('nested Query', () => {
  test('should be normalized', () => {
    normalizeData(
      environment,
      getBaseStoreLayer(environment.store),
      entrypoint.networkRequestInfo.normalizationAst.selections,
      {
        query: { node____id___v_id: { __typename: 'Economist', id: '1' } },
      },
      { id: '1' },
      { __link: ROOT_ID, __typename: entrypoint.concreteType as TypeName },
      new Map(),
    );

    expect(store).toEqual({
      Economist: {
        '1': {
          __typename: 'Economist',
          id: '1',
        },
      },
      Query: {
        [ROOT_ID]: {
          '["node",[["id","1"]]]': {
            __typename: 'Economist',
            __link: '1',
          },
          query: {
            __link: ROOT_ID,
            __typename: 'Query',
          },
        },
      },
    });
  });

  test('should be read', () => {
    const store = {
      Economist: {
        '1': {
          __typename: 'Economist',
          id: '1',
        },
      },
      Query: {
        __ROOT: {
          '["node",[["id","1"]]]': {
            __typename: 'Economist',
            __link: '1',
          },
          query: {
            __link: ROOT_ID,
            __typename: 'Query',
          },
        },
      },
    };
    const networkFunction = vi
      .fn()
      .mockRejectedValue(new Error('Fetch failed'));
    const environment = createIsographEnvironment(store, networkFunction);
    const [_cacheItem, item, _disposeOfTemporaryRetain] =
      getOrCreateCacheForArtifact(environment, entrypoint, {
        id: '1',
      }).getOrPopulateAndTemporaryRetain();

    const data = readButDoNotEvaluate(environment, item, {
      suspendIfInFlight: true,
      throwOnNetworkError: false,
    });

    expect(data).toStrictEqual({
      encounteredRecords: new Map([
        ['Economist' as TypeName, new Set(['1' as DataId])],
        ['Query' as TypeName, new Set([ROOT_ID])],
      ]),
      item: {
        query: {
          node: {
            id: '1',
          },
        },
      },
    } satisfies WithEncounteredRecords<Query__subquery__param>);
  });
});
