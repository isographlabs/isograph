import { expect, test } from 'vitest';
import {
  callSubscriptions,
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
  readFromStore,
  subscribe,
  subscribeToAnyChangesToRecord,
  type DataId,
  type LinkedParentRecordKey,
  type ListDepth,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreReadResult,
  type StoreRecord,
  type StoreSelections,
  type StoreSubscriptionState,
  type TypeName,
} from '@isograph/store';

test('a subscription follows a replacement link until released', () => {
  const root: StoreLink = {
    __typename: 'Folder' as TypeName,
    __link: 'home' as DataId,
  };
  const first: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const second: StoreLink = { ...first, __link: '2' as DataId };
  const document = 'document' as LinkedParentRecordKey;
  const title = 'title' as ScalarParentRecordKey;
  const firstRecord: StoreRecord = {};
  firstRecord[title] = 'Draft';
  const secondRecord: StoreRecord = {};
  secondRecord[title] = 'Draft';
  const mutableLayer = createBaseStoreLayer({
    [root.__typename]: {
      [root.__link]: { [document]: first },
    },
    [first.__typename]: {
      [first.__link]: firstRecord,
      [second.__link]: secondRecord,
    },
  });

  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: document,
      listDepth: 0 as ListDepth,
      selections: [
        {
          kind: 'StoreSelection.Scalar',
          key: title,
          listDepth: 0 as ListDepth,
        },
      ],
    },
  ];
  const state: StoreSubscriptionState = {
    store: mutableLayer,
    subscriptions: new Set(),
  };
  const before = readFromStore(mutableLayer, root, selections);
  const notifications: Array<
    { readonly record: unknown } | { readonly selection: StoreReadResult }
  > = [];
  const newDocument = getMutableStoreRecordProxy(mutableLayer, second);
  const releaseRecord = subscribeToAnyChangesToRecord(state, second, () =>
    notifications.push({ record: newDocument[title] }),
  );
  const releaseSelection = subscribe(
    state,
    before,
    root,
    (next) => notifications.push({ selection: next.item }),
    selections,
  );

  function publish(link: StoreLink) {
    callSubscriptions(
      state,
      new Map([[link.__typename, new Set([link.__link])]]),
    );
    return notifications.splice(0);
  }

  getMutableStoreRecordProxy(mutableLayer, root)[document] = second;
  expect(publish(root)).toEqual([]);
  getMutableStoreRecordProxy(mutableLayer, first)[title] = 'Superseded';
  expect(publish(first)).toEqual([]);
  newDocument[title] = 'Published';
  expect(publish(second)).toEqual([
    { record: 'Published' },
    {
      selection: {
        kind: 'StoreReadResult.Success',
        data: { document: { title: 'Published' } },
      },
    },
  ]);
  releaseSelection();
  newDocument[title] = 'Revised';
  expect(publish(second)).toEqual([{ record: 'Revised' }]);
  releaseRecord();
  newDocument[title] = 'Archived';
  expect(before.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { document: { title: 'Draft' } },
  });
  expect(publish(second)).toEqual([]);
  expect(mutableLayer.data).toEqual({
    Folder: { home: { document: { __typename: 'Document', __link: '2' } } },
    Document: { '1': { title: 'Superseded' }, '2': { title: 'Archived' } },
  });
});
