import { expect, test, vi } from 'vitest';
import type { ScalarParentRecordKey } from '../../core/cache';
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
import type { LogFunction } from '../../core/logging';
import {
  addOptimisticNetworkResponseStoreLayer,
  getMutableStoreRecordProxy,
} from '../../core/optimisticProxy';
import { createIsographEnvironment } from '../../react/createIsographEnvironment';

test('reads follow optimistic layers and stop at a deleted record', () => {
  const root: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const title = 'title' as ScalarParentRecordKey;
  const size = 'size' as ScalarParentRecordKey;
  const log = vi.fn<LogFunction>();
  const data = {
    Query: { __ROOT: {} },
    Document: { '1': { title: 'Draft', size: 4 } },
  };
  const environment = createIsographEnvironment(data, vi.fn(), null, log);
  const fragment: FragmentReference<UnknownTReadFromStore, unknown> = {
    kind: 'FragmentReference',
    root,
    fieldName: 'Document.details',
    readerArtifactKind: 'EagerReaderArtifact',
    readerWithRefetchQueries: wrapResolvedValue({
      kind: 'ReaderWithRefetchQueries',
      readerArtifact: {
        kind: 'EagerReaderArtifact',
        fieldName: 'Document.details',
        readerAst: [title, size].map((fieldName) => ({
          kind: 'Scalar',
          fieldName,
          alias: null,
          arguments: null,
          isFallible: false,
          isUpdatable: false,
        })),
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
  const layer = addOptimisticNetworkResponseStoreLayer(environment.store);
  environment.store = layer;
  getMutableStoreRecordProxy(layer, root)[title] = null;
  expect(read()).toEqual({ title: null, size: 4 });
  layer.data[root.__typename] = { [root.__link]: null };
  expect(read()).toBeNull();

  const top = addOptimisticNetworkResponseStoreLayer(layer);
  environment.store = top;
  getMutableStoreRecordProxy(top, root)[title] = 'Restored';
  let suspended: unknown;
  try {
    read();
  } catch (error) {
    suspended = error;
  }
  expect(suspended).toBeInstanceOf(Promise);
  expect(log).toHaveBeenCalledWith({
    kind: 'DoneReading',
    fieldName: fragment.fieldName,
    root,
    response: {
      kind: 'MissingData',
      reason: 'No value for size on root 1',
      recordLink: root,
    },
  });
  expect(data).toEqual({
    Query: { __ROOT: {} },
    Document: { '1': { title: 'Draft', size: 4 } },
  });
  expect(layer.data).toEqual({ Document: { '1': null } });
  expect(top.data).toEqual({ Document: { '1': { title: 'Restored' } } });
});
