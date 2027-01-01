import { expect, test, vi } from 'vitest';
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
import type {
  ReaderAst,
  ReaderLinkedField,
  ReaderScalarField,
} from '../../core/reader';
import { createIsographEnvironment } from '../../react/createIsographEnvironment';

test('a read follows both links to a shared record in a cycle', () => {
  const root: StoreLink = {
    __typename: 'Folder' as TypeName,
    __link: '1' as DataId,
  };
  const document: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const data = {
    Query: { __ROOT: {} },
    Folder: { '1': { label: 'Root', left: document, right: document } },
    Document: { '1': { label: 'Draft', parent: root } },
  };
  const environment = createIsographEnvironment(data, vi.fn());
  const label: ReaderScalarField = {
    kind: 'Scalar',
    fieldName: 'label',
    alias: null,
    arguments: null,
    isFallible: false,
    isUpdatable: false,
  };
  const through = (
    fieldName: string,
    selections: ReaderAst<unknown>,
  ): ReaderLinkedField => ({
    kind: 'Linked',
    fieldName,
    selections,
    alias: null,
    arguments: null,
    condition: null,
    refetchQueryIndex: null,
    isFallible: false,
    isUpdatable: false,
  });
  const fragment: FragmentReference<UnknownTReadFromStore, unknown> = {
    kind: 'FragmentReference',
    root,
    fieldName: 'Folder.labels',
    readerArtifactKind: 'EagerReaderArtifact',
    readerWithRefetchQueries: wrapResolvedValue({
      kind: 'ReaderWithRefetchQueries',
      readerArtifact: {
        kind: 'EagerReaderArtifact',
        fieldName: 'Folder.labels',
        readerAst: [
          through('left', [label]),
          through('right', [through('parent', [label])]),
        ],
        resolver: ({ data }) => data,
        hasUpdatable: false,
      },
      nestedRefetchQueries: [],
    }),
    variables: {},
    networkRequest: wrapResolvedValue(undefined),
  };
  const result = readButDoNotEvaluate(environment, fragment, {
    suspendIfInFlight: false,
    throwOnNetworkError: false,
  });
  expect(result.item).toEqual({
    left: { label: 'Draft' },
    right: { parent: { label: 'Root' } },
  });
  expect(result.encounteredRecords).toEqual(
    new Map([
      [root.__typename, new Set([root.__link])],
      [document.__typename, new Set([document.__link])],
    ]),
  );
});
