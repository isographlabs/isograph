import { expect, test, vi } from 'vitest';
import {
  subscribeToAnyChangesToRecord,
  type ScalarParentRecordKey,
} from '../../core/cache';
import type { FragmentReference } from '../../core/FragmentReference';
import type { DataId, TypeName } from '../../core/IsographEnvironment';
import {
  addOptimisticNetworkResponseStoreLayer,
  addOptimisticUpdaterStoreLayer,
  getMutableStoreRecordProxy,
  getStoreRecordProxy,
  revertOptimisticStoreLayerAndMaybeReplace,
} from '../../core/optimisticProxy';
import { wrapResolvedValue } from '../../core/PromiseWrapper';
import { readButDoNotEvaluate } from '../../core/read';
import type { ReaderAst, StartUpdate } from '../../core/reader';
import { createStartUpdate } from '../../core/startUpdate';
import { subscribe } from '../../core/subscribe';
import { createIsographEnvironment } from '../../react/createIsographEnvironment';

test('rolling back optimistic layers replays updates and notifies subscribers in order', () => {
  const document = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const size = 'size' as ScalarParentRecordKey;
  const data = { Query: { __ROOT: {} }, Document: { '1': { size: 4 } } };
  const environment = createIsographEnvironment(data, vi.fn());
  const first = addOptimisticNetworkResponseStoreLayer(environment.store);
  getMutableStoreRecordProxy(first, document)[size] = 6;
  const second = addOptimisticUpdaterStoreLayer(first, (layer) => {
    const record = getMutableStoreRecordProxy(layer, document);
    record[size] = Number(record[size]) + 1;
  });
  environment.store = second;

  type DocumentSize = {
    readonly data: { readonly size: number };
    readonly parameters: object;
    readonly startUpdate: StartUpdate<{ size: number }>;
  };
  const readerAst: ReaderAst<DocumentSize> = [
    {
      kind: 'Scalar',
      fieldName: size,
      alias: null,
      arguments: null,
      isFallible: false,
      isUpdatable: true,
    },
  ];
  const fragment: FragmentReference<DocumentSize, unknown> = {
    kind: 'FragmentReference',
    root: document,
    fieldName: 'Document.size',
    readerArtifactKind: 'EagerReaderArtifact',
    readerWithRefetchQueries: wrapResolvedValue({
      kind: 'ReaderWithRefetchQueries',
      nestedRefetchQueries: [],
      readerArtifact: {
        kind: 'EagerReaderArtifact',
        fieldName: 'Document.size',
        readerAst,
        resolver: ({ data }) => data,
        hasUpdatable: true,
      },
    }),
    variables: {},
    networkRequest: wrapResolvedValue(undefined),
  };
  const options = { suspendIfInFlight: false, throwOnNetworkError: false };
  const initial = readButDoNotEvaluate(environment, fragment, options);
  const notifications: Array<
    { readonly record: unknown } | { readonly selection: object }
  > = [];
  subscribe(
    environment,
    initial,
    fragment,
    (next) => notifications.push({ selection: next.item }),
    readerAst,
  );
  subscribeToAnyChangesToRecord(environment, document, () => {
    notifications.push({
      record: getStoreRecordProxy(environment.store, document)?.[size],
    });
  });

  const update = createStartUpdate(environment, fragment, options);
  update(({ updatableData }) => {
    updatableData.size *= 2;
  });
  update(({ updatableData }) => {
    updatableData.size -= 3;
  });
  expect(notifications.splice(0)).toEqual([
    { selection: { size: 14 } },
    { record: 14 },
    { selection: { size: 11 } },
    { record: 11 },
  ]);
  revertOptimisticStoreLayerAndMaybeReplace(environment, first, null);
  expect(notifications.splice(0)).toEqual([
    { selection: { size: 7 } },
    { record: 7 },
  ]);
  revertOptimisticStoreLayerAndMaybeReplace(environment, second, null);
  expect(initial.item).toEqual({ size: 7 });
  expect(notifications).toEqual([{ selection: { size: 5 } }, { record: 5 }]);
});
