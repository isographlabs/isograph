import { expect, test, vi } from 'vitest';
import { mergeObjectsUsingReaderAst } from '../../core/areEqualWithDeepComparison';
import type {
  FragmentReference,
  UnknownTReadFromStore,
} from '../../core/FragmentReference';
import type { DataId, TypeName } from '../../core/IsographEnvironment';
import { wrapResolvedValue } from '../../core/PromiseWrapper';
import { readButDoNotEvaluate } from '../../core/read';
import type { ReaderAst, ReaderScalarField } from '../../core/reader';
import { createIsographEnvironment } from '../../react/createIsographEnvironment';

test('nested list reads preserve nulls, empty lists and unchanged results', () => {
  const root = { __typename: 'Index' as TypeName, __link: 'catalog' as DataId };
  const row = { __typename: 'Row' as TypeName, __link: '1' as DataId };
  const data = {
    Query: { __ROOT: {} },
    Index: {
      catalog: {
        rows: [[row, null], null, [], [row]],
        scores: [[1, null], [], null],
      },
    },
    Row: { '1': { value: 9 } },
  };
  const environment = createIsographEnvironment(data, vi.fn());
  const scalar = (fieldName: string): ReaderScalarField => ({
    kind: 'Scalar',
    fieldName,
    alias: null,
    arguments: null,
    isFallible: false,
    isUpdatable: false,
  });
  const readerAst: ReaderAst<unknown> = [
    {
      kind: 'Linked',
      fieldName: 'rows',
      alias: null,
      arguments: null,
      condition: null,
      refetchQueryIndex: null,
      isFallible: false,
      isUpdatable: false,
      selections: [scalar('value')],
    },
    scalar('scores'),
  ];
  const fragment: FragmentReference<UnknownTReadFromStore, unknown> = {
    kind: 'FragmentReference',
    root,
    fieldName: 'Index.rows',
    readerArtifactKind: 'EagerReaderArtifact',
    readerWithRefetchQueries: wrapResolvedValue({
      kind: 'ReaderWithRefetchQueries',
      nestedRefetchQueries: [],
      readerArtifact: {
        kind: 'EagerReaderArtifact',
        fieldName: 'Index.rows',
        readerAst,
        resolver: ({ data }) => data,
        hasUpdatable: false,
      },
    }),
    variables: {},
    networkRequest: wrapResolvedValue(undefined),
  };
  const read = () =>
    readButDoNotEvaluate(environment, fragment, {
      suspendIfInFlight: false,
      throwOnNetworkError: false,
    }).item;
  const first = read();
  expect(first).toEqual({
    rows: [[{ value: 9 }, null], null, [], [{ value: 9 }]],
    scores: [[1, null], [], null],
  });
  expect(mergeObjectsUsingReaderAst(readerAst, first, read())).toBe(first);
});
