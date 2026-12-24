import { joinCleanups, type ItemCleanupPair } from '@isograph/disposable-types';
import { beforeEach, describe, expect, test } from 'vitest';
import {
  applyDirectly,
  createGetOrCreateStore,
  createStore,
  readFields,
  transpose,
  wrapPromise,
  type ConstructionKey,
  type ExecutionPlan,
  type NestedPlan,
  type PromiseWrapper,
  type SelectionName,
  type Store,
} from '../src/index';

let log: Array<string> = [];
beforeEach(() => {
  log = [];
});

type Input = {
  readonly data: { readonly [alias: string]: unknown } | null;
  readonly parameters: ReadonlyArray<unknown>;
  readonly self: unknown;
};

type President = { readonly number: number };

type Load = (...parameters: ReadonlyArray<unknown>) => ItemCleanupPair<unknown>;

const select = (alias: string, valueIndex: number) => ({
  alias: alias as SelectionName,
  valueIndex,
});

/** `field President.Card`, which returns a new function for each call. */
const card = ({ self }: Input) => {
  const { number } = self as President;
  log.push(`construct Card ${number}`);
  return () => number;
};

const presidentPlan: NestedPlan = {
  steps: [
    {
      kind: 'ConstructOpaqueField',
      name: 'President.Card',
      field: card,
      args: [],
      data: null,
    },
  ],
  selectionSets: [readFields([select('Card', 0)])],
};
const nestedPresident = () => presidentPlan;

/** `field Root.president(number) to President @disposable` */
const president = ({ parameters }: Input) => {
  const [number] = parameters as [number];
  log.push(`request ${number}`);
  const record = Promise.resolve({ number });
  return [
    {
      mergedSelectionSet: <C>(
        constructRecord: (record: President) => ItemCleanupPair<C>,
      ) => transpose(wrapPromise(record.then(constructRecord))),
      readerSelectionSet: <C, T>(
        constructed: PromiseWrapper<C>,
        read: (constructedRecord: C) => T,
      ) => wrapPromise(constructed.promise.then(read)),
    },
    () => log.push(`cancel ${number}`),
  ] as const;
};

/** `fn(number) => { president(number) { Card } }` */
const page: ExecutionPlan = [
  {
    kind: 'ConstructDisposableField',
    name: 'Root.president',
    field: president,
    args: [{ kind: 'Variable', index: 0 }],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: nestedPresident,
  },
  { kind: 'SelectionSet', data: [select('president', 0)] },
];

async function open(store: Store, number: number) {
  const [value, cleanup] = store.execute(page, [number], null);
  const { president } = value as {
    readonly president: PromiseWrapper<{ readonly Card: () => number }>;
  };
  return { president, cleanup };
}

describe('createGetOrCreateStore', () => {
  test('going back constructs nothing and sends no request', async () => {
    const store = createGetOrCreateStore();
    const first = await open(store, 26);
    const { Card } = await first.president.promise;
    first.cleanup();
    const second = await open(store, 27);
    await second.president.promise;
    second.cleanup();
    expect(log).toEqual([
      'request 26',
      'construct Card 26',
      'request 27',
      'construct Card 27',
    ]);

    const back = await open(store, 26);
    expect((await back.president.promise).Card).toBe(Card);
    expect(log).toHaveLength(4);
  });

  test('leaving before the response arrives keeps the construction', async () => {
    const store = createGetOrCreateStore();
    const left = await open(store, 26);
    left.cleanup();
    const back = await open(store, 26);
    expect((await back.president.promise).Card()).toBe(26);
    expect(log).toEqual(['request 26', 'construct Card 26']);
  });

  /** A field that returns a new object for each call. */
  const object = (): object => ({});
  const objectPlan: ExecutionPlan = [
    {
      kind: 'ConstructOpaqueField',
      name: 'Root.object',
      field: object,
      args: [{ kind: 'Variable', index: 0 }],
      data: null,
    },
  ];
  const date = new Date(0);

  test.each([
    { name: 'numbers', first: 1, second: 1 },
    { name: 'null', first: null, second: null },
    { name: 'arrays', first: [1, [2]], second: [1, [2]] },
    { name: 'empty arrays', first: [], second: [] },
    { name: 'objects', first: { a: 1, b: [] }, second: { b: [], a: 1 } },
    { name: 'one date', first: date, second: date },
  ])('a call with an equal argument: $name', ({ first, second }) => {
    const store = createGetOrCreateStore();
    const [value] = store.execute(objectPlan, [first], null);
    expect(store.execute(objectPlan, [second], null)[0]).toBe(value);
  });

  test.each([
    { name: 'a number and its text', first: 1, second: '1' },
    { name: 'null and undefined', first: null, second: undefined },
    { name: 'a prefix', first: [1], second: [1, 2] },
    { name: 'other nesting', first: [[1], 2], second: [[1, 2]] },
    { name: 'empty array and object', first: [], second: {} },
    { name: 'other member', first: { a: 1 }, second: { b: 1 } },
    { name: 'two dates', first: date, second: new Date(0) },
  ])('a call with another argument: $name', ({ first, second }) => {
    const store = createGetOrCreateStore();
    const [value] = store.execute(objectPlan, [first], null);
    expect(store.execute(objectPlan, [second], null)[0]).not.toBe(value);
  });

  test('a second call of a fn in a field returns the first result', () => {
    const plan: ExecutionPlan = [
      {
        kind: 'Loadable',
        plan: () => ({ steps: objectPlan, selectionSets: [] }),
        captured: [],
      },
    ];
    const [value] = createGetOrCreateStore().execute(plan, [], null);
    const load = value as Load;
    const [first, cleanup] = load(1);
    cleanup();
    expect(load(1)[0]).toBe(first);
    expect(load(2)[0]).not.toBe(first);
  });

  test('two literals with a selection set on Root do not collide', () => {
    const literal = (alias: string): ExecutionPlan => [
      {
        kind: 'ConstructOpaqueField',
        name: 'Root.object',
        field: object,
        args: [],
        data: null,
      },
      { kind: 'SelectionSet', data: [select(alias, 0)] },
    ];
    const store = createGetOrCreateStore();
    const [first] = store.execute(literal('a'), [], null);
    const [second] = store.execute(literal('b'), [], null);
    expect(first).toStrictEqual({ a: {} });
    expect(second).toStrictEqual({ b: {} });
  });

  test('two fields that share one function do not collide', () => {
    const readData = ({ data }: Input) => data;
    const plan = (name: string, alias: string): ExecutionPlan => [
      {
        kind: 'ConstructOpaqueField',
        name,
        field: readData,
        args: [],
        data: [select(alias, 0)],
      },
    ];
    const store = createGetOrCreateStore();
    store.execute(plan('Root.A', 'x'), [], null);
    const [second] = store.execute(plan('Root.B', 'y'), [], null);
    expect(second).toStrictEqual({ y: undefined });
  });

  test('a field that is selected with and without a selection set', () => {
    const record: President = { number: 26 };
    const field = () => applyDirectly(record);
    const plan = (selectedWithoutSelectionSet: boolean): ExecutionPlan => [
      {
        kind: 'ConstructField',
        name: 'Root.field',
        field,
        args: [],
        data: null,
        selectedWithoutSelectionSet,
        nested: nestedPresident,
      },
      {
        kind: 'SelectionSet',
        data: selectedWithoutSelectionSet
          ? [select('record', 0), select('fields', 1)]
          : [select('fields', 0)],
      },
    ];
    const store = createGetOrCreateStore();
    const [first] = store.execute(plan(false), [], null);
    const [second] = store.execute(plan(true), [], null);
    expect(second).toStrictEqual({ record, ...(first as object) });
    expect(log).toEqual(['construct Card 26']);
  });

  test('the fields on two records and on two payloads are kept apart', () => {
    const value = ({ self }: Input) => self;
    const payloadPlan: NestedPlan = {
      steps: [
        {
          kind: 'ConstructOpaqueField',
          name: 'T0.value',
          field: value,
          args: [],
          data: null,
        },
      ],
      selectionSets: [readFields([select('value', 0)])],
    };
    const optionPlan: NestedPlan = {
      steps: [
        {
          kind: 'SelectVariant',
          variant: 'Option.Some',
          nested: () => payloadPlan,
        },
        {
          kind: 'ConstructOpaqueField',
          name: 'T0.value',
          field: value,
          args: [],
          data: null,
        },
      ],
      selectionSets: [readFields([select('Some', 0), select('option', 1)])],
    };
    const options = [
      { kind: 'Option.Some', value: 1 },
      { kind: 'Option.None', value: null },
      { kind: 'Option.Some', value: 2 },
    ];
    const plan: ExecutionPlan = [
      {
        kind: 'ConstructField',
        name: 'Root.field',
        field: () => ({
          mergedSelectionSet: <C>(
            constructRecord: (record: unknown) => ItemCleanupPair<C>,
          ) => joinCleanups(...options.map(constructRecord)),
          readerSelectionSet: <C, T>(
            constructed: ReadonlyArray<C>,
            read: (constructedRecord: C) => T,
          ) => constructed.map(read),
        }),
        args: [],
        data: null,
        selectedWithoutSelectionSet: false,
        nested: () => optionPlan,
      },
    ];
    const [read] = createGetOrCreateStore().execute(plan, [], null);
    expect(read).toStrictEqual([
      { Some: { value: 1 }, option: options[0] },
      { Some: null, option: options[1] },
      { Some: { value: 2 }, option: options[2] },
    ]);
  });
});

describe('createStore', () => {
  test('a store of the author receives the keys', async () => {
    const keys: Array<ConstructionKey> = [];
    const store = createStore((key, construct) => {
      keys.push(key);
      return construct();
    });
    await (
      await open(store, 26)
    ).president.promise;
    const field = {
      kind: 'Field',
      record: { kind: 'Root' },
      name: 'Root.president',
      field: president,
      parameters: [26],
    };
    expect(keys).toEqual([
      field,
      { kind: 'Selected', field, plan: nestedPresident, variables: [26] },
      {
        kind: 'Field',
        record: { kind: 'FromField', field, record: { number: 26 } },
        name: 'President.Card',
        field: card,
        parameters: [],
      },
    ]);
  });

  test('a store that always constructs runs each cleanup once, in reverse', () => {
    const store = createStore((_key, construct) => construct());
    const disposable = (name: string) => () =>
      [name, () => log.push(`dispose ${name}`)] as const;
    const disposableStep = (name: string) =>
      ({
        kind: 'ConstructDisposableOpaqueField',
        name: `Root.${name}`,
        field: disposable(name),
        args: [],
        data: null,
      }) as const;
    const plan: ExecutionPlan = [
      disposableStep('first'),
      {
        kind: 'ConstructDisposableField',
        name: 'Root.field',
        field: () => [applyDirectly(null), () => log.push('dispose field')],
        args: [],
        data: null,
        selectedWithoutSelectionSet: false,
        nested: () => ({
          steps: [disposableStep('nested')],
          selectionSets: [readFields([])],
        }),
      },
      disposableStep('last'),
    ];
    const [value, cleanup] = store.execute(plan, [], null);
    expect(value).toBe('last');
    cleanup();
    expect(log).toEqual([
      'dispose last',
      'dispose nested',
      'dispose field',
      'dispose first',
    ]);
  });
});
