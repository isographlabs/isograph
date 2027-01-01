import { expect, test, vi } from 'vitest';
import {
  subscribeToAnyChange,
  type ScalarParentRecordKey,
} from '../../core/cache';
import type {
  FragmentReference,
  UnknownTReadFromStore,
} from '../../core/FragmentReference';
import type { DataId, TypeName } from '../../core/IsographEnvironment';
import { registerLogger } from '../../core/logging';
import { getMutableStoreRecordProxy } from '../../core/optimisticProxy';
import { wrapResolvedValue } from '../../core/PromiseWrapper';
import { readButDoNotEvaluate } from '../../core/read';
import type { ReaderAst } from '../../core/reader';
import { callSubscriptions, subscribe } from '../../core/subscribe';
import { createIsographEnvironment } from '../../react/createIsographEnvironment';

test('subscriptions report read and callback errors and continue delivery', () => {
  const root = { __typename: 'Item' as TypeName, __link: '1' as DataId };
  const count = 'count' as ScalarParentRecordKey;
  const record = { count: 1 };
  const data = { Query: { __ROOT: {} }, Item: { '1': record } };
  const environment = createIsographEnvironment(data, vi.fn());
  const readerAst: ReaderAst<unknown> = [
    {
      kind: 'Scalar',
      fieldName: count,
      alias: null,
      arguments: null,
      isFallible: false,
      isUpdatable: false,
    },
  ];
  const fragment: FragmentReference<UnknownTReadFromStore, unknown> = {
    kind: 'FragmentReference',
    root,
    fieldName: 'Item.count',
    readerArtifactKind: 'EagerReaderArtifact',
    readerWithRefetchQueries: wrapResolvedValue({
      kind: 'ReaderWithRefetchQueries',
      nestedRefetchQueries: [],
      readerArtifact: {
        kind: 'EagerReaderArtifact',
        fieldName: 'Item.count',
        readerAst,
        resolver: ({ data }) => data,
        hasUpdatable: false,
      },
    }),
    variables: {},
    networkRequest: wrapResolvedValue(undefined),
  };
  const events: Array<string> = [];
  const removeLogger = registerLogger(environment, (message) => {
    if (message.kind === 'ErrorEncounteredInWithErrorHandling') {
      events.push(String(message.error));
      throw new Error('Reporting failed.');
    }
  });
  const before = readButDoNotEvaluate(environment, fragment, {
    suspendIfInFlight: false,
    throwOnNetworkError: false,
  });
  getMutableStoreRecordProxy(environment.store, root)[count] = 2;
  const stop = subscribe(
    environment,
    before,
    fragment,
    () => {
      throw new Error('Selected callback failed.');
    },
    readerAst,
  );
  expect(events.splice(0)).toEqual(['Error: Selected callback failed.']);
  const stopAny = subscribeToAnyChange(environment, () =>
    events.push('delivered'),
  );
  Object.defineProperty(record, count, {
    get() {
      throw new Error('Read failed.');
    },
  });
  const changed = new Map([[root.__typename, new Set([root.__link])]]);
  callSubscriptions(environment, changed);
  expect(events.splice(0)).toEqual(['Error: Read failed.', 'delivered']);
  expect(() =>
    subscribe(environment, before, fragment, vi.fn(), readerAst),
  ).toThrow('Read failed.');
  expect(environment.subscriptions.size).toBe(2);
  stop();
  stopAny();
  removeLogger();
  subscribeToAnyChange(environment, () => {
    throw new Error('Listener failed.');
  });
  subscribeToAnyChange(environment, () => events.push('delivered'));
  callSubscriptions(environment, changed);
  expect(events).toEqual(['delivered']);
});
