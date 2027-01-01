import { expect, test, vi } from 'vitest';
import { getParentRecordKey } from '../../core/cache';
import type { FragmentReference } from '../../core/FragmentReference';
import type { DataId, TypeName } from '../../core/IsographEnvironment';
import type { LogFunction } from '../../core/logging';
import { wrapResolvedValue } from '../../core/PromiseWrapper';
import { readButDoNotEvaluate } from '../../core/read';
import type { ReaderLinkedField, ReaderScalarField } from '../../core/reader';
import { callSubscriptions } from '../../core/subscribe';
import { createIsographEnvironment } from '../../react/createIsographEnvironment';

test('reads distinguish missing and null fields and records', async () => {
  const root = { __typename: 'Index' as TypeName, __link: 'catalog' as DataId };
  const first = { __typename: 'Document' as TypeName, __link: 'a' as DataId };
  const second = { ...first, __link: 'b' as DataId };
  const rank: ReaderScalarField = {
    kind: 'Scalar',
    fieldName: 'rank',
    alias: null,
    isFallible: false,
    arguments: [['start', { kind: 'Variable', name: 'start' }]],
    isUpdatable: false,
  };
  const linked = (fieldName: string): ReaderLinkedField => ({
    kind: 'Linked',
    fieldName,
    alias: null,
    arguments: null,
    condition: null,
    isFallible: false,
    isUpdatable: false,
    refetchQueryIndex: null,
    selections: [],
  });
  const record = {
    first,
    second,
    [getParentRecordKey(rank, { start: 0 })]: null,
    [getParentRecordKey(rank, { start: 1 })]: 7,
  };
  const data = {
    Query: { __ROOT: {} },
    Index: { catalog: record },
    Document: { a: null },
  };
  const log = vi.fn<LogFunction>();
  const environment = createIsographEnvironment(data, vi.fn(), null, log);
  function read(field: ReaderScalarField | ReaderLinkedField, start = 0) {
    const fragment: FragmentReference<
      { data: object; parameters: { start: number } },
      unknown
    > = {
      kind: 'FragmentReference',
      root,
      variables: { start },
      networkRequest: wrapResolvedValue(undefined),
      readerArtifactKind: 'EagerReaderArtifact',
      fieldName: field.fieldName,
      readerWithRefetchQueries: wrapResolvedValue({
        kind: 'ReaderWithRefetchQueries',
        nestedRefetchQueries: [],
        readerArtifact: {
          kind: 'EagerReaderArtifact',
          fieldName: field.fieldName,
          readerAst: [field],
          resolver: () => null,
          hasUpdatable: false,
        },
      }),
    };
    return readButDoNotEvaluate(environment, fragment, {
      suspendIfInFlight: false,
      throwOnNetworkError: false,
    }).item;
  }

  await expect(async () => read(rank, 2)).rejects.toBeInstanceOf(Promise);
  expect(log).toHaveBeenCalledWith({
    kind: 'DoneReading',
    root,
    fieldName: 'rank',
    response: {
      kind: 'MissingData',
      reason: 'No value for rank____start___2 on root catalog',
      recordLink: root,
    },
  });
  record[getParentRecordKey(rank, { start: 2 })] = 0;
  callSubscriptions(
    environment,
    new Map([[root.__typename, new Set([root.__link])]]),
  );
  expect(read(rank, 0)).toEqual({ rank: null });
  expect(read(rank, 1)).toEqual({ rank: 7 });
  expect(read(rank, 2)).toEqual({ rank: 0 });
  await expect(async () => read(linked('third'))).rejects.toBeInstanceOf(
    Promise,
  );
  expect(log).toHaveBeenCalledWith({
    kind: 'DoneReading',
    root,
    fieldName: 'third',
    response: {
      kind: 'MissingData',
      reason: 'No link for third on root catalog. Link is undefined',
      recordLink: root,
    },
  });
  expect(read(linked('first'))).toEqual({ first: null });
  await expect(async () => read(linked('second'))).rejects.toBeInstanceOf(
    Promise,
  );
  expect(log).toHaveBeenCalledWith({
    kind: 'DoneReading',
    root,
    fieldName: 'second',
    response: {
      kind: 'MissingData',
      reason: 'Missing data for second on root catalog',
      recordLink: second,
      nestedReason: {
        kind: 'MissingData',
        reason: 'No record for root b',
        recordLink: second,
      },
    },
  });
  expect(data).toEqual({
    Query: { __ROOT: {} },
    Index: {
      catalog: {
        first,
        second,
        rank____start___0: null,
        rank____start___1: 7,
        rank____start___2: 0,
      },
    },
    Document: { a: null },
  });
});
