import { expect, it } from 'vitest';
import { readFromStore } from '../src/readFromStore';
import {
  type DataId,
  type LinkedParentRecordKey,
  type ScalarParentRecordKey,
  type StoreLink,
  type TypeName,
} from '../src/recordStore';
import {
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
} from '../src/storeLayer';
import type { ListDepth, StoreSelections } from '../src/storeSelection';

const person = 'User' as TypeName;
const name = 'name' as ScalarParentRecordKey;
const year = 'year' as ScalarParentRecordKey;
const people = 'people' as LinkedParentRecordKey;
const manager = 'manager' as LinkedParentRecordKey;
const names: StoreSelections = [
  { kind: 'StoreSelection.Scalar', key: name, listDepth: 0 as ListDepth },
];
const root: StoreLink = { __typename: person, __link: 'root' as DataId };
const first: StoreLink = { __typename: person, __link: '1' as DataId };
const second: StoreLink = { __typename: person, __link: '2' as DataId };

type People = ReadonlyArray<{ readonly name: string } | null>;

it('shares equal scalar lists through their declared depth and keeps scalar leaves opaque', () => {
  const layer = createBaseStoreLayer();
  const key = 'values' as ScalarParentRecordKey;
  const selections: StoreSelections = [
    { kind: 'StoreSelection.Scalar', key, listDepth: 2 as ListDepth },
  ];
  const record = getMutableStoreRecordProxy(layer, root);
  const scalar: ReadonlyArray<number> = [1];
  type ScalarRows = ReadonlyArray<ReadonlyArray<typeof scalar | null> | null>;
  record[key] = [[scalar, null], null, []];
  const initial = readFromStore(layer, root, selections);
  record[key] = [[scalar, null], null, []];
  const equal = readFromStore(layer, root, selections, initial);
  expect(equal.item).toBe(initial.item);
  const replacement = [1];
  record[key] = [[replacement, null], null, []];
  const changed = readFromStore(layer, root, selections, equal);
  if (
    equal.item.kind !== 'StoreReadResult.Success' ||
    changed.item.kind !== 'StoreReadResult.Success'
  )
    throw new Error('The field exists');
  const before = equal.item.data?.[key] as ScalarRows;
  const after = changed.item.data?.[key] as ScalarRows;
  expect(after).not.toBe(before);
  expect(after[0]?.[0]).toBe(replacement);
  expect(after[2]).toBe(before[2]);
});

it('keeps unchanged siblings within nested lists when one selected value changes', () => {
  const layer = createBaseStoreLayer();
  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: people,
      listDepth: 2 as ListDepth,
      selections: names,
    },
  ];
  getMutableStoreRecordProxy(layer, root)[people] = [
    [first],
    null,
    [second, null],
  ];
  getMutableStoreRecordProxy(layer, first)[name] = 'Miyu';
  const changed = getMutableStoreRecordProxy(layer, second);
  changed[name] = 'Mo';
  const before = readFromStore(layer, root, selections);
  changed[name] = 'Morgan';
  const after = readFromStore(layer, root, selections, before);
  if (
    before.item.kind !== 'StoreReadResult.Success' ||
    after.item.kind !== 'StoreReadResult.Success'
  )
    throw new Error('Both users exist');
  const previous = before.item.data?.[people] as ReadonlyArray<People | null>;
  const next = after.item.data?.[people] as ReadonlyArray<People | null>;
  expect(next).toEqual([[{ name: 'Miyu' }], null, [{ name: 'Morgan' }, null]]);
  expect(next[0]).toBe(previous[0]);
  expect(next[2]).not.toBe(previous[2]);
});

it('returns fresh child records when a linked list changes length', () => {
  const layer = createBaseStoreLayer();
  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: people,
      listDepth: 1 as ListDepth,
      selections: names,
    },
  ];
  const record = getMutableStoreRecordProxy(layer, root);
  getMutableStoreRecordProxy(layer, first)[name] = 'Jess';
  record[people] = [first];
  const before = readFromStore(layer, root, selections);
  record[people] = [first, null];
  const after = readFromStore(layer, root, selections, before);
  if (
    before.item.kind !== 'StoreReadResult.Success' ||
    after.item.kind !== 'StoreReadResult.Success'
  )
    throw new Error('The user exists');
  const previous = before.item.data?.[people] as People;
  const next = after.item.data?.[people] as People;
  expect(next).toEqual([{ name: 'Jess' }, null]);
  expect(next[0]).not.toBe(previous[0]);
});

it('reads distinct selections of the same record through two links', () => {
  const layer = createBaseStoreLayer();
  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: people,
      listDepth: 1 as ListDepth,
      selections: names,
    },
    {
      kind: 'StoreSelection.Linked',
      key: manager,
      listDepth: 0 as ListDepth,
      selections: [
        { kind: 'StoreSelection.Scalar', key: year, listDepth: 0 as ListDepth },
      ],
    },
  ];
  const record = getMutableStoreRecordProxy(layer, root);
  record[people] = [first];
  record[manager] = first;
  const child = getMutableStoreRecordProxy(layer, first);
  child[name] = 'Jess';
  child[year] = 2020;
  const result = readFromStore(layer, root, selections);
  expect(result.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { people: [{ name: 'Jess' }], manager: { year: 2020 } },
  });
  expect(result.encounteredRecords.get(person)).toEqual(
    new Set([root.__link, first.__link]),
  );
});

it('a redirect from a record with a length field to an empty list reads the list', () => {
  const layer = createBaseStoreLayer();
  const team = { ...first, __typename: 'Team' as TypeName };
  const length = 'length' as ScalarParentRecordKey;
  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: manager,
      listDepth: 0 as ListDepth,
      selections: [
        {
          kind: 'StoreSelection.InlineFragment',
          type: person,
          selections: [
            {
              kind: 'StoreSelection.Linked',
              key: people,
              listDepth: 0 as ListDepth,
              selections: [
                {
                  kind: 'StoreSelection.Scalar',
                  key: length,
                  listDepth: 0 as ListDepth,
                },
              ],
            },
          ],
        },
        {
          kind: 'StoreSelection.InlineFragment',
          type: team.__typename,
          selections: [
            {
              kind: 'StoreSelection.Linked',
              key: people,
              listDepth: 1 as ListDepth,
              selections: [],
            },
          ],
        },
      ],
    },
  ];
  const parent = getMutableStoreRecordProxy(layer, root);
  parent[manager] = first;
  getMutableStoreRecordProxy(layer, first)[people] = second;
  getMutableStoreRecordProxy(layer, second)[length] = 0;
  const previous = readFromStore(layer, root, selections);
  expect(previous.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { manager: { people: { length: 0 } } },
  });
  getMutableStoreRecordProxy(layer, team)[people] = [];
  parent[manager] = team;
  expect(readFromStore(layer, root, selections, previous).item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { manager: { people: [] } },
  });
});

it('removes nested fields selected only for the previous link type', () => {
  const layer = createBaseStoreLayer();
  const staff = 'Staff' as TypeName;
  const member: StoreLink = { ...first, __typename: staff };
  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: manager,
      listDepth: 0 as ListDepth,
      selections: [
        {
          kind: 'StoreSelection.Linked',
          key: manager,
          listDepth: 0 as ListDepth,
          selections: names,
        },
        {
          kind: 'StoreSelection.InlineFragment',
          type: staff,
          selections: [
            {
              kind: 'StoreSelection.Linked',
              key: manager,
              listDepth: 0 as ListDepth,
              selections: [
                {
                  kind: 'StoreSelection.Scalar',
                  key: year,
                  listDepth: 0 as ListDepth,
                },
              ],
            },
          ],
        },
      ],
    },
  ];
  const record = getMutableStoreRecordProxy(layer, root);
  record[manager] = member;
  getMutableStoreRecordProxy(layer, member)[manager] = second;
  const boss = getMutableStoreRecordProxy(layer, second);
  boss[name] = 'Alex';
  boss[year] = 2021;
  const before = readFromStore(layer, root, selections);
  expect(before.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { manager: { manager: { name: 'Alex', year: 2021 } } },
  });
  getMutableStoreRecordProxy(layer, first)[manager] = second;
  record[manager] = first;
  expect(readFromStore(layer, root, selections, before).item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { manager: { manager: { name: 'Alex' } } },
  });
});

it('a redirect from a scalar to a record leaves the old scalar opaque', () => {
  const layer = createBaseStoreLayer();
  const team = { ...first, __typename: 'Team' as TypeName };
  const key = 'contact';
  const scalarKey = key as ScalarParentRecordKey;
  const linkKey = key as LinkedParentRecordKey;
  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: manager,
      listDepth: 0 as ListDepth,
      selections: [
        {
          kind: 'StoreSelection.InlineFragment',
          type: person,
          selections: [
            {
              kind: 'StoreSelection.Scalar',
              key: scalarKey,
              listDepth: 0 as ListDepth,
            },
          ],
        },
        {
          kind: 'StoreSelection.InlineFragment',
          type: team.__typename,
          selections: [
            {
              kind: 'StoreSelection.Linked',
              key: linkKey,
              listDepth: 0 as ListDepth,
              selections: names,
            },
          ],
        },
      ],
    },
  ];
  const parent = getMutableStoreRecordProxy(layer, root);
  parent[manager] = first;
  getMutableStoreRecordProxy(layer, first)[scalarKey] = {
    get name() {
      throw new Error('The reader inspected a scalar');
    },
  };
  const previous = readFromStore(layer, root, selections);
  parent[manager] = team;
  getMutableStoreRecordProxy(layer, team)[linkKey] = second;
  getMutableStoreRecordProxy(layer, second)[name] = 'Jess';
  expect(readFromStore(layer, root, selections, previous).item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { manager: { contact: { name: 'Jess' } } },
  });
});

it('keeps a record from another read opaque when a scalar contains it', () => {
  const layer = createBaseStoreLayer();
  getMutableStoreRecordProxy(layer, first)[name] = 'Jess';
  const opaque = readFromStore(layer, first, names).item;
  if (opaque.kind !== 'StoreReadResult.Success')
    throw new Error('The record exists');
  const record = getMutableStoreRecordProxy(layer, root);
  const scalarKey = 'manager' as ScalarParentRecordKey;
  record[scalarKey] = opaque.data;
  const before = readFromStore(layer, root, [
    {
      kind: 'StoreSelection.Scalar',
      key: scalarKey,
      listDepth: 0 as ListDepth,
    },
  ]);
  record[manager] = first;
  const after = readFromStore(
    layer,
    root,
    [
      {
        kind: 'StoreSelection.Linked',
        key: manager,
        listDepth: 0 as ListDepth,
        selections: names,
      },
    ],
    before,
  );
  if (after.item.kind !== 'StoreReadResult.Success')
    throw new Error('The record exists');
  expect(after.item.data?.[manager]).toEqual({ name: 'Jess' });
  expect(after.item.data?.[manager]).not.toBe(opaque.data);
});
