import { expect, test } from 'vitest';
import {
  createBaseStoreLayer,
  readFromStore,
  type DataId,
  type LinkedParentRecordKey,
  type ListDepth,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreRecord,
  type StoreSelection,
  type StoreSelections,
  type TypeName,
} from '@isograph/store';

test('a read follows both links to a shared record in a cycle', () => {
  const root: StoreLink = {
    __typename: 'Folder' as TypeName,
    __link: '1' as DataId,
  };
  const document: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const labelKey = 'label' as ScalarParentRecordKey;
  const left = 'left' as LinkedParentRecordKey;
  const right = 'right' as LinkedParentRecordKey;
  const parent = 'parent' as LinkedParentRecordKey;
  const rootRecord: StoreRecord = {};
  rootRecord[labelKey] = 'Root';
  rootRecord[left] = document;
  rootRecord[right] = document;
  const documentRecord: StoreRecord = {};
  documentRecord[labelKey] = 'Draft';
  documentRecord[parent] = root;
  const layer = createBaseStoreLayer({
    [root.__typename]: {
      [root.__link]: rootRecord,
    },
    [document.__typename]: {
      [document.__link]: documentRecord,
    },
  });

  const label: StoreSelection = {
    kind: 'StoreSelection.Scalar',
    key: labelKey,
    listDepth: 0 as ListDepth,
  };
  const through = (
    key: LinkedParentRecordKey,
    selections: StoreSelections,
  ): StoreSelection => ({
    kind: 'StoreSelection.Linked',
    key,
    listDepth: 0 as ListDepth,
    selections,
  });
  const result = readFromStore(layer, root, [
    through(left, [label]),
    through(right, [through(parent, [label])]),
  ]);
  expect(result.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { left: { label: 'Draft' }, right: { parent: { label: 'Root' } } },
  });
  expect(
    [...result.encounteredRecords].map(([type, ids]) => ({
      type,
      ids: [...ids],
    })),
  ).toEqual([
    { type: 'Folder', ids: ['1'] },
    { type: 'Document', ids: ['1'] },
  ]);
});
