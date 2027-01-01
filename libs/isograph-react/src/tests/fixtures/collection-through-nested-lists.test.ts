import { expect, test, vi } from 'vitest';
import type { LinkedParentRecordKey } from '../../core/cache';
import type { NormalizationAst } from '../../core/entrypoint';
import {
  garbageCollectEnvironment,
  retainQuery,
} from '../../core/garbageCollection';
import type {
  FragmentReference,
  UnknownTReadFromStore,
} from '../../core/FragmentReference';
import type {
  DataId,
  StoreLink,
  TypeName,
} from '../../core/IsographEnvironment';
import { wrapResolvedValue } from '../../core/PromiseWrapper';
import { readButDoNotEvaluate } from '../../core/read';
import { getMutableStoreRecordProxy } from '../../core/optimisticProxy';
import { createIsographEnvironment } from '../../react/createIsographEnvironment';

test('collection retains only records reachable through nested lists', () => {
  const root: StoreLink = {
    __typename: 'Page' as TypeName,
    __link: '1' as DataId,
  };
  const first: StoreLink = {
    __typename: 'Item' as TypeName,
    __link: 'a' as DataId,
  };
  const second = { ...first, __link: 'b' as DataId };
  const data = {
    Query: { __ROOT: {} },
    Page: { '1': { rows: [[first, null], null, [], [second]] } },
    Item: { a: { value: 1 }, b: { value: 2 }, c: { value: 3 } },
  };
  const environment = createIsographEnvironment(data, vi.fn());
  const selections = [
    {
      kind: 'Linked',
      fieldName: 'rows',
      concreteType: 'Item',
      arguments: null,
      alias: null,
      condition: null,
      refetchQueryIndex: null,
      isFallible: false,
      isUpdatable: false,
      selections: [
        {
          kind: 'Scalar',
          fieldName: 'value',
          arguments: null,
          alias: null,
          isFallible: false,
          isUpdatable: false,
        },
      ],
    },
  ] as const;
  const fragment: FragmentReference<UnknownTReadFromStore, unknown> = {
    kind: 'FragmentReference',
    root,
    fieldName: 'Page.rows',
    readerArtifactKind: 'EagerReaderArtifact',
    readerWithRefetchQueries: wrapResolvedValue({
      kind: 'ReaderWithRefetchQueries',
      readerArtifact: {
        kind: 'EagerReaderArtifact',
        fieldName: 'Page.rows',
        readerAst: selections,
        resolver: ({ data }) => data,
        hasUpdatable: false,
      },
      nestedRefetchQueries: [],
    }),
    variables: {},
    networkRequest: wrapResolvedValue(undefined),
  };
  const read = () =>
    readButDoNotEvaluate(environment, fragment, {
      suspendIfInFlight: false,
      throwOnNetworkError: false,
    }).item;
  retainQuery(environment, {
    root,
    normalizationAst: wrapResolvedValue<NormalizationAst>({
      kind: 'NormalizationAst',
      selections,
    }),
    variables: {},
  });
  garbageCollectEnvironment(environment);
  expect(read()).toEqual({
    rows: [[{ value: 1 }, null], null, [], [{ value: 2 }]],
  });
  expect(data).toEqual({
    Page: { '1': { rows: [[first, null], null, [], [second]] } },
    Item: { a: { value: 1 }, b: { value: 2 } },
  });

  getMutableStoreRecordProxy(environment.store, root)[
    'rows' as LinkedParentRecordKey
  ] = [[], [second, second]];
  garbageCollectEnvironment(environment);
  expect(read()).toEqual({ rows: [[], [{ value: 2 }, { value: 2 }]] });
  expect(data).toEqual({
    Page: { '1': { rows: [[], [second, second]] } },
    Item: { b: { value: 2 } },
  });
});
