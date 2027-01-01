import { expect, test } from 'vitest';
import {
  addOptimisticNetworkResponseStoreLayer,
  revertOptimisticStoreLayerAndMaybeReplace,
} from '../src/optimisticStoreLayer';
import { createBaseStoreLayer } from '../src/storeLayer';
import { readFromStore } from '../src/readFromStore';
import {
  type GcBufferSize,
  createQueryRetention,
  garbageCollect,
  retainQuery,
  type RetainedQuery,
  unretainQuery,
} from '../src/garbageCollect';
import {
  createIsographStore,
  type DataId,
  getOrInsertRecord,
  type LinkedParentRecordKey,
  type StoreLink,
  type TypeName,
} from '../src/recordStore';
import type { ListDepth, StoreSelections } from '../src/storeSelection';
import type { StoreSubscriptionState } from '../src/storeSubscriptions';

function link(type: TypeName, id: DataId): StoreLink {
  return { __typename: type, __link: id };
}

test('the default buffer keeps ten released queries and evicts the first on the eleventh release', () => {
  const retention = createQueryRetention();
  const queries = Array.from({ length: 10 }, (_, index) => ({
    root: link('Page' as TypeName, String(index) as DataId),
    selections: [],
  }));
  for (const query of queries) {
    retainQuery(retention, query);
    expect(unretainQuery(retention, query)).toBe(false);
  }
  expect(retention.gcBuffer).toEqual(queries);
  const eleventh = {
    root: link('Page' as TypeName, '10' as DataId),
    selections: [],
  };
  retainQuery(retention, eleventh);
  expect(unretainQuery(retention, eleventh)).toBe(true);
  expect(retention.gcBuffer).toEqual([...queries.slice(1), eleventh]);
});

test.each(['left' as LinkedParentRecordKey, 'right' as LinkedParentRecordKey])(
  'releasing the %s selection first preserves the other selection on the same root',
  (releasedKey) => {
    const data = createIsographStore();
    const layer = createBaseStoreLayer(data);
    const root = link('Folder' as TypeName, 'root' as DataId);
    const folder = getOrInsertRecord(data, root);
    const retention = createQueryRetention(0 as GcBufferSize);
    function retainChild(field: LinkedParentRecordKey, id: DataId) {
      const child = link('File' as TypeName, id);
      folder[field] = child;
      getOrInsertRecord(data, child);
      const selections: StoreSelections = [
        {
          kind: 'StoreSelection.Linked',
          key: field,
          listDepth: 0 as ListDepth,
          selections: [],
        },
      ];
      const query = {
        root,
        selections,
      };
      retainQuery(retention, query);
      return { child, query };
    }
    const left = retainChild('left' as LinkedParentRecordKey, 'left' as DataId);
    const right = retainChild(
      'right' as LinkedParentRecordKey,
      'right' as DataId,
    );
    const released = releasedKey === 'left' ? left : right;
    const remaining = releasedKey === 'left' ? right : left;
    unretainQuery(retention, released.query);
    garbageCollect(retention, layer);
    expect(data[root.__typename]?.[root.__link]).toBe(folder);
    expect(data[remaining.child.__typename]).toEqual({
      [remaining.child.__link]: {},
    });
    unretainQuery(retention, remaining.query);
    garbageCollect(retention, layer);
    expect(data).toEqual({});
  },
);

test('a second release cannot evict another buffered query', () => {
  const retention = createQueryRetention(1 as GcBufferSize);
  const first = {
    root: link('Pet' as TypeName, '1' as DataId),
    selections: [],
  };
  const second = {
    root: link('Pet' as TypeName, '2' as DataId),
    selections: [],
  };
  retainQuery(retention, first);
  retainQuery(retention, second);
  unretainQuery(retention, first);
  unretainQuery(retention, second);
  expect(unretainQuery(retention, first)).toBe(false);
  expect(retention.gcBuffer).toEqual([second]);
});

test('release evicts the oldest buffered query even when it has been retained again', () => {
  const retention = createQueryRetention(1 as GcBufferSize);
  const first: RetainedQuery = {
    root: link('Pet' as TypeName, '1' as DataId),
    selections: [],
  };
  const second = { ...first };
  retainQuery(retention, first);
  retainQuery(retention, second);
  expect(unretainQuery(retention, first)).toBe(false);
  retainQuery(retention, first);
  expect(unretainQuery(retention, second)).toBe(true);
  expect([...retention.retainedQueries]).toHaveLength(1);
  expect(retention.retainedQueries.has(first)).toBe(true);
  expect(retention.gcBuffer).toHaveLength(1);
  expect(retention.gcBuffer[0]).toBe(second);
});

test('collection follows each selected branch of a shared record', () => {
  const data = createIsographStore();
  const root = link('Root' as TypeName, 'root' as DataId);
  const pet = link('Pet' as TypeName, 'constructor' as DataId);
  const first = link('Person' as TypeName, '1' as DataId);
  const second = link('Person' as TypeName, '2' as DataId);
  const third = link('Person' as TypeName, '3' as DataId);
  const pet1 = 'pet(id:1)' as LinkedParentRecordKey;
  const pet2 = 'favoritePet' as LinkedParentRecordKey;
  const owner = 'owner' as LinkedParentRecordKey;
  const friends = 'friends' as LinkedParentRecordKey;
  const ignored = 'ignored' as LinkedParentRecordKey;
  const page = getOrInsertRecord(data, root);
  page[pet1] = pet;
  page[pet2] = pet;
  const record = getOrInsertRecord(data, pet);
  record[owner] = first;
  record[friends] = [[second, null, second], null, []];
  record[ignored] = third;
  for (const person of [first, second, third]) getOrInsertRecord(data, person);
  const retention = createQueryRetention();
  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: pet1,
      listDepth: 0 as ListDepth,
      selections: [
        {
          kind: 'StoreSelection.Linked',
          key: owner,
          listDepth: 0 as ListDepth,
          selections: [],
        },
      ],
    },
    {
      kind: 'StoreSelection.Linked',
      key: pet2,
      listDepth: 0 as ListDepth,
      selections: [
        {
          kind: 'StoreSelection.InlineFragment',
          type: pet.__typename,
          selections: [
            {
              kind: 'StoreSelection.Linked',
              key: friends,
              listDepth: 2 as ListDepth,
              selections: [],
            },
          ],
        },
        {
          kind: 'StoreSelection.InlineFragment',
          type: first.__typename,
          selections: [
            {
              kind: 'StoreSelection.Linked',
              key: ignored,
              listDepth: 0 as ListDepth,
              selections: [],
            },
          ],
        },
      ],
    },
  ];
  retainQuery(retention, {
    root,
    selections,
  });
  garbageCollect(retention, createBaseStoreLayer(data));
  expect(data[root.__typename]?.[root.__link]).toBe(page);
  expect(data[pet.__typename]?.[pet.__link]).toBe(record);
  expect(Object.keys(data[first.__typename] ?? {})).toEqual(['1', '2']);
});

test('replacing a link collects the cycle it disconnected', () => {
  const data = createIsographStore();
  const layer = createBaseStoreLayer(data);
  const root = link('Page' as TypeName, 'root' as DataId);
  const first = link('Node' as TypeName, 'first' as DataId);
  const second = link('Node' as TypeName, 'second' as DataId);
  const replacement = link('Node' as TypeName, 'replacement' as DataId);
  const next = 'next' as LinkedParentRecordKey;
  const rootRecord = getOrInsertRecord(data, root);
  rootRecord[next] = first;
  getOrInsertRecord(data, first)[next] = second;
  getOrInsertRecord(data, second)[next] = first;
  function selectNext(selections: StoreSelections): StoreSelections {
    return [
      {
        kind: 'StoreSelection.Linked',
        key: next,
        listDepth: 0 as ListDepth,
        selections,
      },
    ];
  }
  const selections = selectNext(selectNext(selectNext([])));
  const retention = createQueryRetention();
  retainQuery(retention, {
    root,
    selections,
  });
  garbageCollect(retention, layer);
  expect(data[first.__typename]).toEqual({
    [first.__link]: { [next]: second },
    [second.__link]: { [next]: first },
  });
  rootRecord[next] = replacement;
  getOrInsertRecord(data, replacement);
  garbageCollect(retention, layer);
  expect(data[first.__typename]).toEqual({ [replacement.__link]: {} });
});

test('collection removes a formerly reachable tombstone once its link is cleared', () => {
  const data = createIsographStore();
  const layer = createBaseStoreLayer(data);
  const root = link('Page' as TypeName, 'root' as DataId);
  const child = link('Node' as TypeName, 'child' as DataId);
  const next = 'next' as LinkedParentRecordKey;
  const record = getOrInsertRecord(data, root);
  record[next] = child;
  data[child.__typename] = { [child.__link]: null };
  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: next,
      listDepth: 0 as ListDepth,
      selections: [],
    },
  ];
  const retention = createQueryRetention();
  retainQuery(retention, {
    root,
    selections,
  });
  garbageCollect(retention, layer);
  expect(data[child.__typename]?.[child.__link]).toBeNull();
  record[next] = null;
  garbageCollect(retention, layer);
  expect(data[child.__typename]).toBeUndefined();
});

test.each(['retained', 'buffered'])(
  'collection re-reads selections from a %s query on the next sweep',
  (state) => {
    const data = createIsographStore();
    const root = link('Pet' as TypeName, '1' as DataId);
    const other = link('Shop' as TypeName, '1' as DataId);
    getOrInsertRecord(data, root);
    getOrInsertRecord(data, other);
    const layer = createBaseStoreLayer(data);
    const retention = createQueryRetention();
    const query: {
      readonly root: StoreLink;
      selections: StoreSelections | null;
    } = {
      root,
      selections: null,
    };
    retainQuery(retention, query);
    if (state === 'buffered') unretainQuery(retention, query);
    garbageCollect(retention, layer);
    expect(data[other.__typename]).toBeDefined();
    query.selections = [];
    garbageCollect(retention, layer);
    expect(data[other.__typename]).toBeUndefined();
    expect(data[root.__typename]?.[root.__link]).toBeDefined();
  },
);

test('collection skips a linked field inherited by a plain record', () => {
  const root = link('Pet' as TypeName, '1' as DataId);
  const data = { [root.__typename]: { [root.__link]: {} } };
  const retention = createQueryRetention();
  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: 'constructor' as LinkedParentRecordKey,
      listDepth: 1 as ListDepth,
      selections: [],
    },
  ];
  retainQuery(retention, {
    root,
    selections,
  });
  garbageCollect(retention, createBaseStoreLayer(data));
  expect(data[root.__typename]?.[root.__link]).toBeDefined();
});

test('collection preserves a selected link to an explicitly null record', () => {
  const root = link('Pet' as TypeName, '1' as DataId);
  const child = link('Person' as TypeName, '2' as DataId);
  const key = 'owner' as LinkedParentRecordKey;
  const data = createIsographStore();
  getOrInsertRecord(data, root)[key] = child;
  data[child.__typename] = { [child.__link]: null };
  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key,
      listDepth: 0 as ListDepth,
      selections: [],
    },
  ];
  const layer = createBaseStoreLayer(data);
  const before = readFromStore(layer, root, selections).item;
  expect(before).toEqual({
    kind: 'StoreReadResult.Success',
    data: { owner: null },
  });
  const retention = createQueryRetention();
  retainQuery(retention, {
    root,
    selections,
  });
  garbageCollect(retention, layer);
  expect(readFromStore(layer, root, selections).item).toEqual(before);
});

test('unavailable retained selections defer collection until the query is released and evicted', () => {
  const data = createIsographStore();
  const root = link('Pet' as TypeName, '1' as DataId);
  getOrInsertRecord(data, root);
  const layer = createBaseStoreLayer(data);
  const retention = createQueryRetention(0 as GcBufferSize);
  const query = {
    root,
    selections: null,
  };
  retainQuery(retention, query);
  garbageCollect(retention, layer);
  expect(data[root.__typename]).toBeDefined();
  expect(unretainQuery(retention, query)).toBe(true);
  garbageCollect(retention, layer);
  expect(data[root.__typename]).toBeUndefined();
});

test('collection leaves both layers intact while an overlay is active', () => {
  const base = createBaseStoreLayer();
  const overlay = addOptimisticNetworkResponseStoreLayer(base);
  const state: StoreSubscriptionState = {
    store: overlay,
    subscriptions: new Set(),
  };
  const pet = link('Pet' as TypeName, '1' as DataId);
  const original = getOrInsertRecord(base.data, pet);
  const optimistic = getOrInsertRecord(overlay.data, pet);
  const retention = createQueryRetention();
  garbageCollect(retention, state.store);
  expect(base.data[pet.__typename]?.[pet.__link]).toBe(original);
  expect(overlay.data[pet.__typename]?.[pet.__link]).toBe(optimistic);
  revertOptimisticStoreLayerAndMaybeReplace(state, overlay, null);
  garbageCollect(retention, state.store);
  expect(base.data[pet.__typename]).toBeUndefined();
});
