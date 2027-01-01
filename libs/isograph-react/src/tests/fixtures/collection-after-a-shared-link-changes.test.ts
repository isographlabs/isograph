import { expect, test, vi } from 'vitest';
import type { LinkedParentRecordKey } from '../../core/cache';
import type { NormalizationAst } from '../../core/entrypoint';
import {
  garbageCollectEnvironment,
  retainQuery,
  unretainQuery,
} from '../../core/garbageCollection';
import type {
  DataId,
  StoreLink,
  TypeName,
} from '../../core/IsographEnvironment';
import { getMutableStoreRecordProxy } from '../../core/optimisticProxy';
import { wrapResolvedValue } from '../../core/PromiseWrapper';
import { createIsographEnvironment } from '../../react/createIsographEnvironment';

test('collection follows a shared link after its target changes', () => {
  const first: StoreLink = {
    __typename: 'Folder' as TypeName,
    __link: '1' as DataId,
  };
  const second = { ...first, __link: '2' as DataId };
  const original: StoreLink = {
    __typename: 'File' as TypeName,
    __link: 'a' as DataId,
  };
  const replacement = { ...original, __link: 'b' as DataId };
  const data = {
    Query: { __ROOT: {} },
    Folder: { '1': { file: original }, '2': { file: original } },
    File: { a: { parent: first } },
  };
  const environment = {
    ...createIsographEnvironment(data, vi.fn()),
    gcBufferSize: 0,
  };
  const normalizationAst = wrapResolvedValue<NormalizationAst>({
    kind: 'NormalizationAst',
    selections: [
      {
        kind: 'Linked',
        fieldName: 'file',
        arguments: null,
        concreteType: 'File',
        isFallible: false,
        selections: [
          {
            kind: 'Linked',
            fieldName: 'parent',
            arguments: null,
            concreteType: 'Folder',
            isFallible: false,
            selections: [],
          },
        ],
      },
    ],
  });
  const firstQuery = { root: first, normalizationAst, variables: {} };
  const secondQuery = { ...firstQuery, root: second };
  retainQuery(environment, firstQuery);
  retainQuery(environment, secondQuery);
  unretainQuery(environment, firstQuery);
  garbageCollectEnvironment(environment);
  expect(data).toEqual({
    Folder: { '1': { file: original }, '2': { file: original } },
    File: { a: { parent: first } },
  });

  getMutableStoreRecordProxy(environment.store, replacement)[
    'parent' as LinkedParentRecordKey
  ] = second;
  getMutableStoreRecordProxy(environment.store, second)[
    'file' as LinkedParentRecordKey
  ] = replacement;
  garbageCollectEnvironment(environment);
  expect(data).toEqual({
    Folder: { '2': { file: replacement } },
    File: { b: { parent: second } },
  });

  unretainQuery(environment, secondQuery);
  garbageCollectEnvironment(environment);
  expect(data).toEqual({});
});
