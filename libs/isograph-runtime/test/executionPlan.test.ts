import { joinCleanups, type ItemCleanupPair } from '@isograph/disposable-types';
import { beforeEach, describe, expect, expectTypeOf, test } from 'vitest';
import {
  applyDirectly,
  constructOnCellValue,
  constructOnValue,
  constructOnValueDisposable,
  constructOnItems,
  createCell,
  execute as executeWithGlobals,
  getPromiseState,
  readFields,
  readMatch,
  readRecord,
  readValue,
  returnData,
  selectMember,
  selectVariant,
  transpose,
  wholeRecord,
  wrapPromise,
  type ArgumentName,
  type NestedPlan,
  type PromiseWrapper,
  type ReadonlyCell,
  type SelectionName,
  type ValueIndex,
  type VariableIndex,
} from '../src/index';
import type { ExecutionPlan } from '../src/executionPlan';

/** The value of the `fn` is the last value of `steps`. */
const planOfFn = (steps: ExecutionPlan): NestedPlan => ({
  steps,
  selectionSets: [
    ({ values }) => ({ value: (values as ReadonlyArray<unknown>).at(-1) }),
  ],
});

const execute = (
  steps: ExecutionPlan,
  variables: ReadonlyArray<unknown>,
  record: unknown,
) => executeWithGlobals(planOfFn(steps), variables, {}, record, []);

let log: Array<string> = [];
beforeEach(() => {
  log = [];
});

type Input = {
  readonly data: { readonly [alias: string]: unknown } | null;
  readonly parameters: { readonly [name: string]: unknown };
  readonly self: unknown;
};

const select = (alias: string, valueIndex: number) => ({
  alias: alias as SelectionName,
  valueIndex: valueIndex as ValueIndex,
});

const variable = (index: number) => ({
  kind: 'Variable' as const,
  index: index as VariableIndex,
});

type Argument = Extract<
  ExecutionPlan[number],
  { readonly args: unknown }
>['args'][number];

const argument = (name: string, value: Argument['value']): Argument => ({
  name: name as ArgumentName,
  value,
});

const selected = ({ data }: Input) => data!;

function deferred<T>(): {
  readonly promise: Promise<T>;
  readonly resolve: (value: T) => void;
  readonly reject: (error: unknown) => void;
} {
  let resolve: (value: T) => void = () => {};
  let reject: (error: unknown) => void = () => {};
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

const opaque =
  (name: string, value: (input: Input) => unknown) => (input: Input) => {
    log.push(`construct ${name}`);
    return value(input);
  };

type Named = { readonly name: string };

const opaqueOn =
  (name: string, value: (input: Input) => unknown) => (input: Input) => {
    log.push(`construct ${name} on ${(input.self as Named).name}`);
    return value(input);
  };

const disposableOpaque =
  (name: string, value: (input: Input) => unknown) =>
  (input: Input): ItemCleanupPair<unknown> => {
    log.push(`construct ${name}`);
    return [value(input), () => log.push(`dispose ${name}`)];
  };

const direct =
  (name: string, record: (input: Input) => unknown) => (input: Input) => {
    log.push(`construct ${name}`);
    return applyDirectly(record(input));
  };

const directOrNull =
  <R>(name: string, record: (input: Input) => R | null) =>
  (input: Input) => {
    log.push(`construct ${name}`);
    const present = record(input);
    return {
      mergedSelectionSet: <C>(
        constructRecord: (record: R) => ItemCleanupPair<C>,
      ): ItemCleanupPair<C | null> =>
        present == null ? [null, () => {}] : constructRecord(present),
      readerSelectionSet: <C, T>(
        constructed: C | null,
        read: (constructedRecord: C) => T,
      ): T | null => (constructed == null ? null : read(constructed)),
    };
  };

const promised =
  <R>(name: string, record: Promise<R>) =>
  () => {
    log.push(`construct ${name}`);
    return {
      mergedSelectionSet: <C>(
        constructRecord: (record: R) => ItemCleanupPair<C>,
      ): ItemCleanupPair<PromiseWrapper<C>> =>
        transpose(wrapPromise(record.then(constructRecord))),
      readerSelectionSet: <C, T>(
        constructed: PromiseWrapper<C>,
        read: (constructedRecord: C) => T,
      ): PromiseWrapper<T> => wrapPromise(constructed.promise.then(read)),
    };
  };

const nullable =
  <R>(name: string, record: Promise<R | null>) =>
  () => {
    log.push(`construct ${name}`);
    return {
      mergedSelectionSet: <C>(
        constructRecord: (record: R) => ItemCleanupPair<C>,
      ): ItemCleanupPair<PromiseWrapper<C | null>> =>
        transpose(
          wrapPromise(
            record.then(
              (present): ItemCleanupPair<C | null> =>
                present == null ? [null, () => {}] : constructRecord(present),
            ),
          ),
        ),
      readerSelectionSet: <C, T>(
        constructed: PromiseWrapper<C | null>,
        read: (constructedRecord: C) => T,
      ): PromiseWrapper<T | null> =>
        wrapPromise(
          constructed.promise.then((constructedRecord) =>
            constructedRecord == null ? null : read(constructedRecord),
          ),
        ),
    };
  };

const list =
  <R>(name: string, records: ReadonlyArray<R>) =>
  () => {
    log.push(`construct ${name}`);
    return {
      mergedSelectionSet: <C>(
        constructRecord: (record: R) => ItemCleanupPair<C>,
      ): ItemCleanupPair<ReadonlyArray<C>> =>
        joinCleanups(...records.map(constructRecord)),
      readerSelectionSet: <C, T>(
        constructed: ReadonlyArray<C>,
        read: (constructedRecord: C) => T,
      ): ReadonlyArray<T> => constructed.map(read),
    };
  };

const listOfPromised =
  <R>(name: string, records: ReadonlyArray<Promise<R>>) =>
  () => {
    log.push(`construct ${name}`);
    return {
      mergedSelectionSet: <C>(
        constructRecord: (record: R) => ItemCleanupPair<C>,
      ): ItemCleanupPair<ReadonlyArray<PromiseWrapper<C>>> =>
        joinCleanups(
          ...records.map((record) =>
            transpose(wrapPromise(record.then(constructRecord))),
          ),
        ),
      readerSelectionSet: <C, T>(
        constructed: ReadonlyArray<PromiseWrapper<C>>,
        read: (constructedRecord: C) => T,
      ): ReadonlyArray<PromiseWrapper<T>> =>
        constructed.map((wrapper) => wrapPromise(wrapper.promise.then(read))),
    };
  };

const disposable =
  <TInput, TField>(name: string, field: (input: TInput) => TField) =>
  (input: TInput): ItemCleanupPair<TField> => [
    field(input),
    () => log.push(`dispose ${name}`),
  ];

const count = (line: string): number =>
  log.filter((entry) => entry === line).length;

const constructionsOf = (name: string): ReadonlyArray<string> =>
  log.filter((entry) => entry.startsWith(`construct ${name} on `));

test('the values and the variables of a plan reject the index of the other', () => {
  type Values = Parameters<ReturnType<typeof readFields>>[0]['values'];
  type Variables = Parameters<typeof executeWithGlobals>[1];
  expectTypeOf<Values[ValueIndex]>().toBeUnknown();
  expectTypeOf<Variables[VariableIndex]>().toBeUnknown();
  // @ts-expect-error
  type WrongValue = Values[VariableIndex];
  // @ts-expect-error
  type WrongVariable = Variables[ValueIndex];
});

test('a `fn` whose plan has no value throws', () => {
  expect(() =>
    executeWithGlobals({ steps: [], selectionSets: [] }, [], {}, null),
  ).toThrow('The plan of a `fn` has no value to return.');
});

describe('execute', () => {
  describe('one record', () => {
    const threeSteps = (): ExecutionPlan => [
      {
        kind: 'ConstructOpaqueField',
        field: opaque('a', () => 'a'),
        selfKey: null,
        args: [],
        data: null,
      },
      {
        kind: 'ConstructOpaqueField',
        field: opaque('b', () => 'b'),
        selfKey: null,
        args: [],
        data: null,
      },
      {
        kind: 'ConstructOpaqueField',
        field: opaque('c', () => 'c'),
        selfKey: null,
        args: [],
        data: null,
      },
    ];

    test('steps run in plan order', () => {
      execute(threeSteps(), [], null);
      expect(log).toEqual(['construct a', 'construct b', 'construct c']);
    });

    test('the value of a `fn` is the one that the reader of its plan reads', () => {
      const [value] = executeWithGlobals(
        {
          steps: threeSteps(),
          selectionSets: [readFields([select('value', 1)])],
        },
        [],
        {},
        null,
      );
      expect(value).toBe('b');
    });

    test('a field receives the object built from its braces', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructOpaqueField',
          field: opaque('a', () => 1),
          selfKey: null,
          args: [],
          data: null,
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('b', () => 2),
          selfKey: null,
          args: [],
          data: null,
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('c', selected),
          selfKey: null,
          args: [],
          data: [select('first', 0), select('second', 1)],
        },
      ];
      const [value] = execute(plan, [], null);
      expect(value).toEqual({ first: 1, second: 2 });
    });

    test('the step of a selection set returns an object of earlier values', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructOpaqueField',
          field: opaque('name', () => 'Grace'),
          selfKey: null,
          args: [],
          data: null,
        },
        {
          kind: 'ConstructOpaqueField',
          field: returnData,
          selfKey: null,
          args: [],
          data: [select('fullName', 0)],
        },
        {
          kind: 'ConstructOpaqueField',
          field: returnData,
          selfKey: null,
          args: [],
          data: [],
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('Page', selected),
          selfKey: null,
          args: [],
          data: [select('details', 1), select('empty', 2)],
        },
      ];
      expect(execute(plan, [], null)[0]).toStrictEqual({
        details: { fullName: 'Grace' },
        empty: {},
      });
      expect(log).toEqual(['construct name', 'construct Page']);
    });

    test('a field without braces receives null as data', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructOpaqueField',
          field: opaque('a', ({ data }) => data),
          selfKey: null,
          args: [],
          data: null,
        },
      ];
      const [value] = execute(plan, [], null);
      expect(value).toBeNull();
    });

    test('a field receives the record as self', () => {
      const record = { id: 'record' };
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructOpaqueField',
          field: opaque('a', ({ self }) => self),
          selfKey: null,
          args: [],
          data: null,
        },
      ];
      const [value] = execute(plan, [], record);
      expect(value).toBe(record);
    });

    test('a field whose step has a `selfKey` receives the value of that key as self', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructOpaqueField',
          field: ({ self }: Input) => self,
          selfKey: 'id',
          args: [],
          data: null,
        },
      ];
      const [value] = execute(plan, [], { id: 'washington', name: 'George' });
      expect(value).toBe('washington');
    });

    test('a field receives each argument under the name of its parameter', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructOpaqueField',
          field: opaque('a', ({ parameters }) => parameters),
          selfKey: null,
          args: [
            argument('first', variable(1)),
            argument('second', variable(0)),
            argument('number', { kind: 'Literal', value: 3 }),
            argument('string', { kind: 'Literal', value: 'text' }),
            argument('object', {
              kind: 'Object',
              value: [argument('key', variable(0))],
            }),
            argument('list', { kind: 'List', value: [variable(1)] }),
          ],
          data: null,
        },
      ];
      const [value] = execute(plan, ['a', 'b'], null);
      expect(value).toEqual({
        first: 'b',
        second: 'a',
        number: 3,
        string: 'text',
        object: { key: 'a' },
        list: ['b'],
      });
    });

    test('a field receives a global, also inside a list, on a nested record and in a `fn` in a selection set', () => {
      const cache = {};
      const global = { kind: 'Global' as const, name: 'cache' };
      const step: ExecutionPlan[number] = {
        kind: 'ConstructOpaqueField',
        field: ({ parameters }: Input) => parameters,
        selfKey: null,
        args: [
          argument('cache', global),
          argument('list', { kind: 'List', value: [global] }),
        ],
        data: null,
      };
      const plan: ExecutionPlan = [
        step,
        {
          kind: 'ConstructField',
          field: () => applyDirectly(null),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [step],
            selectionSets: [readFields([select('received', 0)])],
          }),
        },
        {
          kind: 'Loadable',
          plan: () => planOfFn([step]),
          capturedVariables: [],
          capturedValues: [],
        },
        {
          kind: 'ConstructOpaqueField',
          field: selected,
          selfKey: null,
          args: [],
          data: [select('own', 0), select('nested', 1), select('later', 2)],
        },
      ];
      type Received = {
        readonly cache: unknown;
        readonly list: ReadonlyArray<unknown>;
      };
      const [value] = executeWithGlobals(planOfFn(plan), [], { cache }, null);
      const { own, nested, later } = value as {
        readonly own: Received;
        readonly nested: { readonly received: Received };
        readonly later: () => ItemCleanupPair<Received>;
      };
      for (const received of [own, nested.received, later()[0]]) {
        expect(received.cache).toBe(cache);
        expect(received.list[0]).toBe(cache);
      }
    });

    test('a field of a step without arguments receives empty parameters', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructOpaqueField',
          field: opaque('a', ({ parameters }) => parameters),
          selfKey: null,
          args: [],
          data: null,
        },
      ];
      const [value] = execute(plan, [], null);
      expect(value).toEqual({});
    });

    test('the same plan runs twice independently', () => {
      const plan = threeSteps();
      const [, firstCleanup] = execute(plan, [], null);
      const [, secondCleanup] = execute(plan, [], null);
      expect(log).toEqual([
        'construct a',
        'construct b',
        'construct c',
        'construct a',
        'construct b',
        'construct c',
      ]);
      expect(() => firstCleanup()).not.toThrow();
      expect(() => secondCleanup()).not.toThrow();
    });
  });

  describe('members of a struct', () => {
    test('the value of a member is the record of its step', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: selectMember('president'),
          selfKey: null,
          args: [],
          data: null,
          nested: wholeRecord,
        },
      ];
      const president = { name: 'Grace' };
      expect(execute(plan, [], { president })[0]).toBe(president);
    });

    test('each item of a list is a record of the plan of its step', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: constructOnItems,
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructDisposableOpaqueField',
                field: disposableOpaque('Card', ({ self }) => self),
                selfKey: null,
                args: [],
                data: null,
              },
            ],
            selectionSets: [readFields([select('card', 0)])],
          }),
        },
      ];
      const [value, dispose] = execute(plan, [], [22, 24]);
      expect(value).toEqual([{ card: 22 }, { card: 24 }]);
      dispose();
      expect(count('dispose Card')).toBe(2);
    });

    test('a reader of a list member without a selection set receives the list itself', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: selectMember('terms'),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructField',
                field: constructOnItems,
                selfKey: null,
                args: [],
                data: null,
                nested: () => ({
                  steps: [
                    {
                      kind: 'ConstructOpaqueField',
                      field: opaque('Card', ({ self }) => self),
                      selfKey: null,
                      args: [],
                      data: null,
                    },
                  ],
                  selectionSets: [readFields([select('card', 0)])],
                }),
              },
            ],
            selectionSets: [readRecord, readValue(0 as ValueIndex)],
          }),
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('reader', selected),
          selfKey: null,
          args: [],
          data: [select('terms', 0), select('cards', 1)],
        },
      ];
      const terms = [22, 24];
      const data = execute(plan, [], { terms })[0] as {
        readonly terms: unknown;
        readonly cards: unknown;
      };
      expect(data.terms).toBe(terms);
      expect(data.cards).toEqual([{ card: 22 }, { card: 24 }]);
    });

    test('a list can have more items than a call can have arguments', () => {
      const terms = Array.from({ length: 200_000 }, (_, index) => index);
      const { mergedSelectionSet } = constructOnItems({ self: terms });
      let disposed = 0;
      const [items, dispose] = mergedSelectionSet((term) => [
        term,
        () => {
          disposed += 1;
        },
      ]);
      dispose();
      expect(items).toEqual(terms);
      expect(disposed).toBe(200_000);
    });
  });

  describe('variant selections', () => {
    test('a field in an active variant with a null payload receives null as self', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: selectVariant('Option.None'),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructOpaqueField',
                field: opaque('child', ({ self }) => ({ self })),
                selfKey: null,
                args: [],
                data: null,
              },
            ],
            selectionSets: [readFields([select('child', 0)])],
          }),
        },
      ];
      const [value] = execute(plan, [], {
        kind: 'Option.None',
        value: null,
      });
      expect(value).toStrictEqual({ child: { self: null } });
    });

    const some: ExecutionPlan = [
      {
        kind: 'ConstructField',
        field: selectVariant('Option.Some'),
        selfKey: null,
        args: [],
        data: null,
        nested: () => ({
          steps: [
            {
              kind: 'ConstructDisposableOpaqueField',
              field: disposableOpaque('child', ({ self }) => self),
              selfKey: null,
              args: [],
              data: null,
            },
          ],
          selectionSets: [
            readFields([select('a', 0)]),
            readFields([select('b', 0)]),
          ],
        }),
      },
      {
        kind: 'ConstructOpaqueField',
        field: selected,
        selfKey: null,
        args: [],
        data: [select('first', 0), select('second', 1)],
      },
    ];

    test('the same tag on another enum leaves both readers null and skips the child', () => {
      const [value, dispose] = execute(some, [], {
        kind: 'Other.Some',
        value: 1,
      });
      expect(value).toEqual({ first: null, second: null });
      dispose();
      expect(log).toEqual([]);
    });

    test('both readers share one child constructed on the payload and disposed once', () => {
      const [value, dispose] = execute(some, [], {
        kind: 'Option.Some',
        value: 0,
      });
      expect(value).toEqual({ first: { a: 0 }, second: { b: 0 } });
      expect(log).toEqual(['construct child']);
      dispose();
      expect(log).toEqual(['construct child', 'dispose child']);
    });
  });

  describe('the value of a cell', () => {
    const planOfCard = (): NestedPlan => ({
      steps: [
        {
          kind: 'ConstructDisposableOpaqueField',
          field: (input: Input) =>
            disposableOpaque(
              `card of ${String(input.self)}`,
              ({ self }) => self,
            )(input),
          selfKey: null,
          args: [],
          data: null,
        },
      ],
      selectionSets: [readFields([select('card', 0)])],
    });

    const planOfCell = (): NestedPlan => ({
      steps: [
        {
          kind: 'ConstructField',
          field: constructOnCellValue,
          selfKey: null,
          args: [],
          data: null,
          nested: planOfCard,
        },
      ],
      selectionSets: [readValue(0 as ValueIndex)],
    });

    const onValueOf = (cell: ReadonlyCell<unknown>): ExecutionPlan => [
      {
        kind: 'ConstructField',
        field: constructOnValue(() => cell),
        selfKey: null,
        args: [],
        data: null,
        nested: planOfCell,
      },
    ];

    test('a set of the cell constructs the fields on the new value and then disposes the ones on the previous value', () => {
      const name = createCell('Makayla');
      const value = execute(
        onValueOf(name),
        [],
        null,
      )[0] as ReadonlyCell<unknown>;
      expect(value.getUnsafe()).toEqual({ card: 'Makayla' });
      name.set('Mimi');
      expect(value.getUnsafe()).toEqual({ card: 'Mimi' });
      expect(log).toEqual([
        'construct card of Makayla',
        'construct card of Mimi',
        'dispose card of Makayla',
      ]);
    });

    test('a set of the cell with the identical object constructs nothing, and one with a new object around the same record constructs again', () => {
      const record = { name: 'Makayla' };
      const ready = { kind: 'Async.Ready', value: record };
      const pet = createCell(ready);
      execute(onValueOf(pet), [], null);
      pet.set(ready);
      expect(log).toHaveLength(1);
      pet.set({ kind: 'Async.Ready', value: record });
      expect(log).toHaveLength(3);
    });

    test('the cleanup of a disposable field whose value is a cell runs after the one of the fields on its value', () => {
      const name = createCell('Makayla');
      const [, dispose] = execute(
        [
          {
            kind: 'ConstructDisposableField',
            field: constructOnValueDisposable(() => [
              name,
              () => log.push('dispose the field'),
            ]),
            selfKey: null,
            args: [],
            data: null,
            nested: planOfCell,
          },
        ],
        [],
        null,
      );
      name.set('Mimi');
      dispose();
      expect(log).toEqual([
        'construct card of Makayla',
        'construct card of Mimi',
        'dispose card of Makayla',
        'dispose card of Mimi',
        'dispose the field',
      ]);
    });
  });

  describe('match readers', () => {
    const readOption = readMatch([
      { kind: 'Option.None', valueIndex: 0 as ValueIndex },
      { kind: 'Option.Some', valueIndex: 1 as ValueIndex },
    ]);

    const empty = (): NestedPlan => ({
      steps: [],
      selectionSets: [readFields([])],
    });
    const optionSteps = (some: () => NestedPlan): ExecutionPlan => [
      {
        kind: 'ConstructField',
        field: selectVariant('Option.None'),
        selfKey: null,
        args: [],
        data: null,
        nested: empty,
      },
      {
        kind: 'ConstructField',
        field: selectVariant('Option.Some'),
        selfKey: null,
        args: [],
        data: null,
        nested: some,
      },
    ];

    test('match and when Some share one child for each active record', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: list('options', [
            { kind: 'Option.Some', value: 0 },
            { kind: 'Option.None', value: null },
          ]),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: optionSteps(() => ({
              steps: [
                {
                  kind: 'ConstructDisposableOpaqueField',
                  field: disposableOpaque('child', ({ self }) => self),
                  selfKey: null,
                  args: [],
                  data: null,
                },
              ],
              selectionSets: [readFields([select('child', 0)])],
            })),
            selectionSets: [readOption, readFields([select('Some', 1)])],
          }),
        },
        {
          kind: 'ConstructOpaqueField',
          field: selected,
          selfKey: null,
          args: [],
          data: [select('matched', 0), select('optional', 1)],
        },
      ];
      const [value, dispose] = execute(plan, [], null);
      expect(value).toStrictEqual({
        matched: [
          { kind: 'Option.Some', value: { child: 0 } },
          { kind: 'Option.None', value: {} },
        ],
        optional: [{ Some: { child: 0 } }, { Some: null }],
      });
      dispose();
      expect(log).toEqual([
        'construct options',
        'construct child',
        'dispose child',
      ]);
    });

    test('a nested match preserves an empty selection on a payload', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: ({ self }: Input) => applyDirectly(self),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: optionSteps(() => ({
              steps: optionSteps(empty),
              selectionSets: [readOption],
            })),
            selectionSets: [readOption],
          }),
        },
      ];
      const [value] = execute(plan, [], {
        kind: 'Option.Some',
        value: { kind: 'Option.Some', value: 42 },
      });
      expect(value).toStrictEqual({
        kind: 'Option.Some',
        value: { kind: 'Option.Some', value: {} },
      });
    });

    test('the arm of the variant of the record can have the value null', () => {
      expect(
        readOption({
          values: [null, null],
          record: { kind: 'Option.None', value: null },
        }),
      ).toEqual({ kind: 'Option.None', value: null });
    });

    test('a record without an active arm violates the closed enum contract', () => {
      expect(() =>
        readOption({
          values: [null, null],
          record: { kind: 'Option.Other', value: null },
        }),
      ).toThrow('The record did not match any declared variant.');
      expect(() =>
        readMatch([])({
          values: [],
          record: { kind: 'Option.None', value: null },
        }),
      ).toThrow('The record did not match any declared variant.');
    });
  });

  describe('a field with `to`', () => {
    const userRecord = { id: 'user' };
    let nameSelf: unknown = null;
    const userWithName = (): ExecutionPlan => [
      {
        kind: 'ConstructField',
        field: direct('user', () => userRecord),
        selfKey: null,
        args: [],
        data: null,
        nested: () => ({
          steps: [
            {
              kind: 'ConstructOpaqueField',
              field: opaque('name', ({ self }) => {
                nameSelf = self;
                return self;
              }),
              selfKey: null,
              args: [],
              data: null,
            },
          ],
          selectionSets: [readFields([select('name', 0)])],
        }),
      },
    ];

    test('the steps under a field run on the record it leads to', () => {
      const plan: ExecutionPlan = [
        ...userWithName(),
        {
          kind: 'ConstructOpaqueField',
          field: opaque('reader', selected),
          selfKey: null,
          args: [],
          data: [select('user', 0)],
        },
      ];
      const [value] = execute(plan, [], null);
      expect(value).toEqual({ user: { name: userRecord } });
      expect(nameSelf).toBe(userRecord);
    });

    test("the steps under a field run inside the field's step", () => {
      const plan: ExecutionPlan = [
        ...userWithName(),
        {
          kind: 'ConstructOpaqueField',
          field: opaque('after', () => 'after'),
          selfKey: null,
          args: [],
          data: null,
        },
      ];
      execute(plan, [], null);
      expect(log).toEqual([
        'construct user',
        'construct name',
        'construct after',
      ]);
    });

    const record = { id: 'record' };
    const twoSelectionSets = (): ExecutionPlan => [
      {
        kind: 'ConstructField',
        field: direct('user', () => record),
        selfKey: null,
        args: [],
        data: null,
        nested: () => ({
          steps: [
            {
              kind: 'ConstructOpaqueField',
              field: opaque('a', () => 'a'),
              selfKey: null,
              args: [],
              data: null,
            },
            {
              kind: 'ConstructOpaqueField',
              field: opaque('b', () => 'b'),
              selfKey: null,
              args: [],
              data: null,
            },
          ],
          selectionSets: [
            readRecord,
            readFields([select('a', 0)]),
            readFields([select('b', 1)]),
          ],
        }),
      },
      {
        kind: 'ConstructOpaqueField',
        field: opaque('reader', selected),
        selfKey: null,
        args: [],
        data: [select('bare', 0), select('first', 1), select('second', 2)],
      },
    ];

    test('positions: without braces first, then one per selection set', () => {
      const [value] = execute(twoSelectionSets(), [], null);
      expect(value).toEqual({
        bare: record,
        first: { a: 'a' },
        second: { b: 'b' },
      });
    });

    test('two readers of one field share one construction', () => {
      execute(twoSelectionSets(), [], null);
      expect(count('construct user')).toBe(1);
      expect(count('construct a')).toBe(1);
      expect(count('construct b')).toBe(1);
    });

    test('a field under a field', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: direct('user', () => 'user record'),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructField',
                field: direct('name', () => 'name record'),
                selfKey: null,
                args: [],
                data: null,
                nested: () => ({
                  steps: [
                    {
                      kind: 'ConstructOpaqueField',
                      field: opaque('upper', ({ self }) =>
                        (self as string).toUpperCase(),
                      ),
                      selfKey: null,
                      args: [],
                      data: null,
                    },
                  ],
                  selectionSets: [readFields([select('upper', 0)])],
                }),
              },
            ],
            selectionSets: [readFields([select('name', 0)])],
          }),
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('reader', selected),
          selfKey: null,
          args: [],
          data: [select('user', 0)],
        },
      ];
      const [value] = execute(plan, [], null);
      expect(value).toEqual({ user: { name: { upper: 'NAME RECORD' } } });
      expect(log).toEqual([
        'construct user',
        'construct name',
        'construct upper',
        'construct reader',
      ]);
    });

    test('a nested field receives a loadable variable its parent does not use', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: () => applyDirectly('user'),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructOpaqueField',
                field: ({ parameters }: Input) => parameters['language'],
                selfKey: null,
                args: [argument('language', variable(0))],
                data: null,
              },
            ],
            selectionSets: [readFields([select('language', 0)])],
          }),
        },
      ];
      const [value] = execute(plan, ['en'], null);
      expect(value).toEqual({ language: 'en' });
    });

    test("a nested field reads its own braces from its own record's values", () => {
      let friendData: unknown = null;
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructOpaqueField',
          field: opaque('outer', () => 'outer value'),
          selfKey: null,
          args: [],
          data: null,
        },
        {
          kind: 'ConstructField',
          field: direct('user', () => 'user record'),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructOpaqueField',
                field: opaque('id', () => 'inner id'),
                selfKey: null,
                args: [],
                data: null,
              },
              {
                kind: 'ConstructOpaqueField',
                field: opaque('friend', (input) => {
                  friendData = selected(input);
                  return friendData;
                }),
                selfKey: null,
                args: [],
                data: [select('id', 0)],
              },
            ],
            selectionSets: [readFields([select('friend', 1)])],
          }),
        },
      ];
      execute(plan, [], null);
      expect(friendData).toEqual({ id: 'inner id' });
    });

    test('two steps that hold one record plan each run it on their own record', () => {
      const first = { id: 'first' };
      const second = { id: 'second' };
      const recordWithName = (): NestedPlan => ({
        steps: [
          {
            kind: 'ConstructOpaqueField',
            field: opaque('name', ({ self }) => self),
            selfKey: null,
            args: [],
            data: null,
          },
        ],
        selectionSets: [readFields([select('name', 0)])],
      });
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: direct('first', () => first),
          selfKey: null,
          args: [],
          data: null,
          nested: recordWithName,
        },
        {
          kind: 'ConstructField',
          field: direct('second', () => second),
          selfKey: null,
          args: [],
          data: null,
          nested: recordWithName,
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('reader', selected),
          selfKey: null,
          args: [],
          data: [select('first', 0), select('second', 1)],
        },
      ];
      const [value] = execute(plan, [], null);
      const reader = value as {
        readonly first: { readonly name: unknown };
        readonly second: { readonly name: unknown };
      };
      expect(reader.first.name).toBe(first);
      expect(reader.second.name).toBe(second);
      expect(count('construct name')).toBe(2);
    });

    test("for `user { foo bestFriend { Card foo } }` where `Card` selects `foo`, `foo` is constructed once on the user's record and once on the best friend's record", () => {
      const sam: Named = { name: 'Sam' };
      const mia: Named = { name: 'Mia' };
      const foo = opaqueOn(
        'foo',
        ({ self }) => `foo of ${(self as Named).name}`,
      );
      const bestFriendWithCardAndFoo = (): NestedPlan => ({
        steps: [
          {
            kind: 'ConstructOpaqueField',
            field: foo,
            selfKey: null,
            args: [],
            data: null,
          },
          {
            kind: 'ConstructOpaqueField',
            field: opaque('Card', selected),
            selfKey: null,
            args: [],
            data: [select('foo', 0)],
          },
        ],
        selectionSets: [readFields([select('Card', 1), select('foo', 0)])],
      });
      const userWithFooAndBestFriend = (): NestedPlan => ({
        steps: [
          {
            kind: 'ConstructOpaqueField',
            field: foo,
            selfKey: null,
            args: [],
            data: null,
          },
          {
            kind: 'ConstructField',
            field: direct('bestFriend', () => mia),
            selfKey: null,
            args: [],
            data: null,
            nested: bestFriendWithCardAndFoo,
          },
        ],
        selectionSets: [
          readFields([select('foo', 0), select('bestFriend', 1)]),
        ],
      });
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: direct('user', () => sam),
          selfKey: null,
          args: [],
          data: null,
          nested: userWithFooAndBestFriend,
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('Page', selected),
          selfKey: null,
          args: [],
          data: [select('user', 0)],
        },
      ];
      const [value] = execute(plan, [], null);
      expect(count('construct foo on Sam')).toBe(1);
      expect(count('construct foo on Mia')).toBe(1);
      expect(value).toEqual({
        user: {
          foo: 'foo of Sam',
          bestFriend: { Card: { foo: 'foo of Mia' }, foo: 'foo of Mia' },
        },
      });
    });

    test('a record plan with no steps and one empty selection set gives the reader an empty object', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: direct('user', () => 'user record'),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({ steps: [], selectionSets: [readFields([])] }),
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('reader', selected),
          selfKey: null,
          args: [],
          data: [select('user', 0)],
        },
      ];
      const [value] = execute(plan, [], null);
      expect(value).toEqual({ user: {} });
      expect(log).toEqual(['construct user', 'construct reader']);
    });
  });

  describe('a record that arrives later', () => {
    test('a reader without braces gets a promise of the record itself', async () => {
      const record = { id: 'user' };
      const user = deferred<typeof record>();
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: promised('user', user.promise),
          selfKey: null,
          args: [],
          data: null,
          nested: wholeRecord,
        },
      ];
      const [value] = execute(plan, [], null);
      user.resolve(record);
      expect(await (value as PromiseWrapper<unknown>).promise).toBe(record);
    });

    test('the steps under a field run when its record arrives, and its siblings do not wait', async () => {
      const user = deferred<{ readonly name: string }>();
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: promised('user', user.promise),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructOpaqueField',
                field: opaque(
                  'name',
                  ({ self }) => (self as { name: string }).name,
                ),
                selfKey: null,
                args: [],
                data: null,
              },
            ],
            selectionSets: [readFields([select('name', 0)])],
          }),
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('Page', selected),
          selfKey: null,
          args: [],
          data: [select('user', 0)],
        },
      ];

      const [value] = execute(plan, [], null);
      const page = value as {
        readonly user: PromiseWrapper<{ readonly name: string }>;
      };
      expect(log).toEqual(['construct user', 'construct Page']);
      expect(getPromiseState(page.user).kind).toBe('Pending');

      user.resolve({ name: 'Sam' });
      await expect(page.user.promise).resolves.toEqual({ name: 'Sam' });
      expect(log).toEqual([
        'construct user',
        'construct Page',
        'construct name',
      ]);
    });

    test("each reader's wrapper resolves to that reader's object", async () => {
      const user = deferred<string>();
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: promised('user', user.promise),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructOpaqueField',
                field: opaque('a', ({ self }) => `a of ${String(self)}`),
                selfKey: null,
                args: [],
                data: null,
              },
              {
                kind: 'ConstructOpaqueField',
                field: opaque('b', ({ self }) => `b of ${String(self)}`),
                selfKey: null,
                args: [],
                data: null,
              },
            ],
            selectionSets: [
              readFields([select('a', 0)]),
              readFields([select('b', 1)]),
            ],
          }),
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('first', selected),
          selfKey: null,
          args: [],
          data: [select('user', 0)],
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('second', selected),
          selfKey: null,
          args: [],
          data: [select('user', 1), select('first', 2)],
        },
      ];
      const [value] = execute(plan, [], null);
      const second = value as {
        readonly user: PromiseWrapper<unknown>;
        readonly first: { readonly user: PromiseWrapper<unknown> };
      };
      expect(getPromiseState(second.first.user).kind).toBe('Pending');
      expect(getPromiseState(second.user).kind).toBe('Pending');

      user.resolve('Sam');
      await expect(second.first.user.promise).resolves.toEqual({
        a: 'a of Sam',
      });
      await expect(second.user.promise).resolves.toEqual({ b: 'b of Sam' });
      expect(count('construct a')).toBe(1);
      expect(count('construct b')).toBe(1);
    });

    test('a record that arrives under a record that arrives', async () => {
      const user = deferred<string>();
      const bestFriend = deferred<string>();
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: promised('user', user.promise),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructField',
                field: promised('bestFriend', bestFriend.promise),
                selfKey: null,
                args: [],
                data: null,
                nested: () => ({
                  steps: [
                    {
                      kind: 'ConstructOpaqueField',
                      field: opaque('name', ({ self }) => self),
                      selfKey: null,
                      args: [],
                      data: null,
                    },
                  ],
                  selectionSets: [readFields([select('name', 0)])],
                }),
              },
            ],
            selectionSets: [readFields([select('bestFriend', 0)])],
          }),
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('reader', selected),
          selfKey: null,
          args: [],
          data: [select('user', 0)],
        },
      ];
      const [value] = execute(plan, [], null);
      const reader = value as {
        readonly user: PromiseWrapper<{
          readonly bestFriend: PromiseWrapper<unknown>;
        }>;
      };
      expect(log).toEqual(['construct user', 'construct reader']);

      user.resolve('Sam');
      const { bestFriend: bestFriendWrapper } = await reader.user.promise;
      expect(log).toEqual([
        'construct user',
        'construct reader',
        'construct bestFriend',
      ]);
      expect(getPromiseState(bestFriendWrapper).kind).toBe('Pending');

      bestFriend.resolve('Mia');
      await expect(bestFriendWrapper.promise).resolves.toEqual({ name: 'Mia' });
      expect(log).toEqual([
        'construct user',
        'construct reader',
        'construct bestFriend',
        'construct name',
      ]);
    });

    test('two fields wait independently', async () => {
      const first = deferred<string>();
      const second = deferred<string>();
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: promised('first', first.promise),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructOpaqueField',
                field: opaque('under first', ({ self }) => self),
                selfKey: null,
                args: [],
                data: null,
              },
            ],
            selectionSets: [readFields([select('value', 0)])],
          }),
        },
        {
          kind: 'ConstructField',
          field: promised('second', second.promise),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructOpaqueField',
                field: opaque('under second', ({ self }) => self),
                selfKey: null,
                args: [],
                data: null,
              },
            ],
            selectionSets: [readFields([select('value', 0)])],
          }),
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('reader', selected),
          selfKey: null,
          args: [],
          data: [select('first', 0), select('second', 1)],
        },
      ];
      const [value] = execute(plan, [], null);
      const reader = value as {
        readonly first: PromiseWrapper<unknown>;
        readonly second: PromiseWrapper<unknown>;
      };

      second.resolve('2');
      await expect(reader.second.promise).resolves.toEqual({ value: '2' });
      expect(getPromiseState(reader.first).kind).toBe('Pending');
      first.resolve('1');
      await expect(reader.first.promise).resolves.toEqual({ value: '1' });
      expect(log).toEqual([
        'construct first',
        'construct second',
        'construct reader',
        'construct under second',
        'construct under first',
      ]);
    });

    test('a null record constructs nothing', async () => {
      const user = deferred<string | null>();
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: nullable('user', user.promise),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructOpaqueField',
                field: opaque('name', ({ self }) => self),
                selfKey: null,
                args: [],
                data: null,
              },
            ],
            selectionSets: [readFields([select('name', 0)])],
          }),
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('reader', selected),
          selfKey: null,
          args: [],
          data: [select('user', 0)],
        },
      ];
      const [value] = execute(plan, [], null);
      const reader = value as { readonly user: PromiseWrapper<unknown> };

      user.resolve(null);
      await expect(reader.user.promise).resolves.toBeNull();
      expect(log).toEqual(['construct user', 'construct reader']);
    });
  });

  describe('a list of records', () => {
    const friendsPlan = <R>(
      records: ReadonlyArray<R>,
      name: (input: Input) => unknown,
    ): ExecutionPlan => [
      {
        kind: 'ConstructField',
        field: list('friends', records),
        selfKey: null,
        args: [],
        data: null,
        nested: () => ({
          steps: [
            {
              kind: 'ConstructOpaqueField',
              field: opaque('name', name),
              selfKey: null,
              args: [],
              data: null,
            },
          ],
          selectionSets: [readFields([select('name', 0)])],
        }),
      },
    ];

    const r1 = { id: '1' };
    const r2 = { id: '2' };
    const r3 = { id: '3' };

    test('a reader without braces gets a list of the records themselves', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: list('friends', [r1, r2]),
          selfKey: null,
          args: [],
          data: null,
          nested: wholeRecord,
        },
      ];
      const [value] = execute(plan, [], null);
      const friends = value as ReadonlyArray<unknown>;
      expect(friends).toHaveLength(2);
      expect(friends[0]).toBe(r1);
      expect(friends[1]).toBe(r2);
    });

    test('the steps under a list run once per record, in list order', () => {
      const [value] = execute(
        friendsPlan([r1, r2, r3], ({ self }) => self),
        [],
        null,
      );
      expect(log).toEqual([
        'construct friends',
        'construct name',
        'construct name',
        'construct name',
      ]);
      expect(value).toEqual([{ name: r1 }, { name: r2 }, { name: r3 }]);
      const [first, second, third] = value as ReadonlyArray<{
        readonly name: unknown;
      }>;
      expect(first?.name).toBe(r1);
      expect(second?.name).toBe(r2);
      expect(third?.name).toBe(r3);
    });

    test('equal records are constructed separately', () => {
      const [value] = execute(
        friendsPlan([r1, r1], ({ self }) => self),
        [],
        null,
      );
      expect(count('construct name')).toBe(2);
      const [first, second] = value as ReadonlyArray<unknown>;
      expect(first).toEqual({ name: r1 });
      expect(second).toEqual({ name: r1 });
      expect(first).not.toBe(second);
    });

    test('an empty list constructs nothing', () => {
      const [value] = execute(
        friendsPlan([], ({ self }) => self),
        [],
        null,
      );
      expect(value).toEqual([]);
      expect(log).toEqual(['construct friends']);
    });

    test('a list of records that arrive later', async () => {
      const first = deferred<string>();
      const second = deferred<string>();
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: listOfPromised('friends', [first.promise, second.promise]),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructOpaqueField',
                field: opaque('name', ({ self }) => self),
                selfKey: null,
                args: [],
                data: null,
              },
            ],
            selectionSets: [readFields([select('name', 0)])],
          }),
        },
      ];
      const [value] = execute(plan, [], null);
      const [firstWrapper, secondWrapper] = value as ReadonlyArray<
        PromiseWrapper<unknown>
      >;
      expect(log).toEqual(['construct friends']);

      second.resolve('Leo');
      await expect(secondWrapper!.promise).resolves.toEqual({ name: 'Leo' });
      expect(log).toEqual(['construct friends', 'construct name']);
      expect(getPromiseState(firstWrapper!).kind).toBe('Pending');

      first.resolve('Mia');
      await expect(firstWrapper!.promise).resolves.toEqual({ name: 'Mia' });
      expect(log).toEqual([
        'construct friends',
        'construct name',
        'construct name',
      ]);
    });
  });

  describe('a record plan that refers to itself', () => {
    type Person = { readonly name: string; readonly friend: Person | null };
    const carol: Person = { name: 'Carol', friend: null };
    const bob: Person = { name: 'Bob', friend: carol };
    const alice: Person = { name: 'Alice', friend: bob };

    /**
     * The plan of `Page { me { Card } }` with `Card { name friend { Card } }`.
     * The braces under `me` and the braces under `friend` are one record plan,
     * so the step of `friend` holds the record plan that it is in.
     */
    const cardPlan = <R extends Named>(
      me: R,
      friend: (record: R) => R | null,
    ): ExecutionPlan => {
      const recordWithCard = (): NestedPlan => ({
        steps: [
          {
            kind: 'ConstructOpaqueField',
            field: opaque('name', ({ self }) => (self as R).name),
            selfKey: null,
            args: [],
            data: null,
          },
          {
            kind: 'ConstructField',
            field: directOrNull('friend', ({ self }) => friend(self as R)),
            selfKey: null,
            args: [],
            data: null,
            nested: recordWithCard,
          },
          {
            kind: 'ConstructOpaqueField',
            field: opaqueOn('Card', selected),
            selfKey: null,
            args: [],
            data: [select('name', 0), select('friend', 1)],
          },
        ],
        selectionSets: [readFields([select('Card', 2)])],
      });
      return [
        {
          kind: 'ConstructField',
          field: direct('me', () => me),
          selfKey: null,
          args: [],
          data: null,
          nested: recordWithCard,
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('Page', selected),
          selfKey: null,
          args: [],
          data: [select('me', 0)],
        },
      ];
    };

    test('a field that selects itself under a field with `to` is constructed once on each record of a chain, deepest first', () => {
      const [value] = execute(
        cardPlan(alice, ({ friend }) => friend),
        [],
        null,
      );
      expect(constructionsOf('Card')).toEqual([
        'construct Card on Carol',
        'construct Card on Bob',
        'construct Card on Alice',
      ]);
      expect(value).toEqual({
        me: {
          Card: {
            name: 'Alice',
            friend: {
              Card: {
                name: 'Bob',
                friend: { Card: { name: 'Carol', friend: null } },
              },
            },
          },
        },
      });
    });

    test('a field that selects itself under a list is constructed on every record of a tree, and the recursion ends at an empty list', () => {
      type Folder = {
        readonly name: string;
        readonly children: ReadonlyArray<Folder>;
      };
      const notes: Folder = { name: 'notes', children: [] };
      const photos: Folder = { name: 'photos', children: [] };
      const documents: Folder = {
        name: 'documents',
        children: [notes, photos],
      };
      const empty: Folder = { name: 'empty', children: [] };
      const root: Folder = { name: 'root', children: [documents, empty] };
      // `Page { root { Tree } }` with `Tree { name children { Tree } }`
      const folderWithTree = (): NestedPlan => ({
        steps: [
          {
            kind: 'ConstructOpaqueField',
            field: opaque('name', ({ self }) => (self as Folder).name),
            selfKey: null,
            args: [],
            data: null,
          },
          {
            kind: 'ConstructField',
            field: ({ self }: Input) =>
              list('children', (self as Folder).children)(),
            selfKey: null,
            args: [],
            data: null,
            nested: folderWithTree,
          },
          {
            kind: 'ConstructOpaqueField',
            field: opaqueOn('Tree', selected),
            selfKey: null,
            args: [],
            data: [select('name', 0), select('children', 1)],
          },
        ],
        selectionSets: [readFields([select('Tree', 2)])],
      });
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: direct('root', () => root),
          selfKey: null,
          args: [],
          data: null,
          nested: folderWithTree,
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('Page', selected),
          selfKey: null,
          args: [],
          data: [select('root', 0)],
        },
      ];
      const [value] = execute(plan, [], null);
      expect(constructionsOf('Tree')).toEqual([
        'construct Tree on notes',
        'construct Tree on photos',
        'construct Tree on documents',
        'construct Tree on empty',
        'construct Tree on root',
      ]);
      expect(value).toEqual({
        root: {
          Tree: {
            name: 'root',
            children: [
              {
                Tree: {
                  name: 'documents',
                  children: [
                    { Tree: { name: 'notes', children: [] } },
                    { Tree: { name: 'photos', children: [] } },
                  ],
                },
              },
              { Tree: { name: 'empty', children: [] } },
            ],
          },
        },
      });
    });

    test("a field that selects itself under a record that arrives later is constructed on the next record when that record's promise resolves, and the recursion ends at null", async () => {
      type Later = {
        readonly name: string;
        readonly friend: Promise<Later | null>;
      };
      const friendOfAlice = deferred<Later | null>();
      const friendOfBob = deferred<Later | null>();
      const laterAlice: Later = {
        name: 'Alice',
        friend: friendOfAlice.promise,
      };
      const laterBob: Later = { name: 'Bob', friend: friendOfBob.promise };
      const recordWithCard = (): NestedPlan => ({
        steps: [
          {
            kind: 'ConstructOpaqueField',
            field: opaque('name', ({ self }) => (self as Later).name),
            selfKey: null,
            args: [],
            data: null,
          },
          {
            kind: 'ConstructField',
            field: ({ self }: Input) =>
              nullable('friend', (self as Later).friend)(),
            selfKey: null,
            args: [],
            data: null,
            nested: recordWithCard,
          },
          {
            kind: 'ConstructOpaqueField',
            field: opaqueOn('Card', selected),
            selfKey: null,
            args: [],
            data: [select('name', 0), select('friend', 1)],
          },
        ],
        selectionSets: [readFields([select('Card', 2)])],
      });
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: direct('me', () => laterAlice),
          selfKey: null,
          args: [],
          data: null,
          nested: recordWithCard,
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('Page', selected),
          selfKey: null,
          args: [],
          data: [select('me', 0)],
        },
      ];

      type CardValue = {
        readonly name: string;
        readonly friend: PromiseWrapper<{ readonly Card: CardValue } | null>;
      };
      const [value] = execute(plan, [], null);
      const cardOfAlice = (
        value as { readonly me: { readonly Card: CardValue } }
      ).me.Card;
      expect(cardOfAlice.name).toBe('Alice');
      expect(getPromiseState(cardOfAlice.friend).kind).toBe('Pending');
      expect(log).toEqual([
        'construct me',
        'construct name',
        'construct friend',
        'construct Card on Alice',
        'construct Page',
      ]);

      friendOfAlice.resolve(laterBob);
      const underAlice = await cardOfAlice.friend.promise;
      const cardOfBob = underAlice!.Card;
      expect(cardOfBob.name).toBe('Bob');
      expect(getPromiseState(cardOfBob.friend).kind).toBe('Pending');
      expect(log.slice(5)).toEqual([
        'construct name',
        'construct friend',
        'construct Card on Bob',
      ]);

      friendOfBob.resolve(null);
      await expect(cardOfBob.friend.promise).resolves.toBeNull();
      expect(log.slice(8)).toEqual([]);
    });

    test('two record plans that refer to each other alternate along a chain', () => {
      // `Page { me { A } }` with `A { name friend { B } }` and
      // `B { name friend { A } }`
      const recordWithA = (): NestedPlan => ({
        steps: [
          {
            kind: 'ConstructOpaqueField',
            field: opaque('name', ({ self }) => (self as Person).name),
            selfKey: null,
            args: [],
            data: null,
          },
          {
            kind: 'ConstructField',
            field: directOrNull(
              'friend',
              ({ self }) => (self as Person).friend,
            ),
            selfKey: null,
            args: [],
            data: null,
            nested: recordWithB,
          },
          {
            kind: 'ConstructOpaqueField',
            field: opaqueOn('A', selected),
            selfKey: null,
            args: [],
            data: [select('name', 0), select('friend', 1)],
          },
        ],
        selectionSets: [readFields([select('A', 2)])],
      });
      const recordWithB = (): NestedPlan => ({
        steps: [
          {
            kind: 'ConstructOpaqueField',
            field: opaque('name', ({ self }) => (self as Person).name),
            selfKey: null,
            args: [],
            data: null,
          },
          {
            kind: 'ConstructField',
            field: directOrNull(
              'friend',
              ({ self }) => (self as Person).friend,
            ),
            selfKey: null,
            args: [],
            data: null,
            nested: recordWithA,
          },
          {
            kind: 'ConstructOpaqueField',
            field: opaqueOn('B', selected),
            selfKey: null,
            args: [],
            data: [select('name', 0), select('friend', 1)],
          },
        ],
        selectionSets: [readFields([select('B', 2)])],
      });
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: direct('me', () => alice),
          selfKey: null,
          args: [],
          data: null,
          nested: recordWithA,
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('Page', selected),
          selfKey: null,
          args: [],
          data: [select('me', 0)],
        },
      ];
      const [value] = execute(plan, [], null);
      expect(constructionsOf('A')).toEqual([
        'construct A on Carol',
        'construct A on Alice',
      ]);
      expect(constructionsOf('B')).toEqual(['construct B on Bob']);
      expect(value).toEqual({
        me: {
          A: {
            name: 'Alice',
            friend: {
              B: {
                name: 'Bob',
                friend: { A: { name: 'Carol', friend: null } },
              },
            },
          },
        },
      });
    });

    test('the cleanup disposes what was constructed on every record of a chain, in reverse order', () => {
      const disposableOn =
        <TField>(name: string, field: (input: Input) => TField) =>
        (input: Input): ItemCleanupPair<TField> => [
          field(input),
          () => log.push(`dispose ${name} on ${(input.self as Named).name}`),
        ];
      // `Page { me { Card } }` with `Card { friend { Card } }`, where
      // `friend` and `Card` are declared `@disposable`
      const recordWithCard = (): NestedPlan => ({
        steps: [
          {
            kind: 'ConstructDisposableField',
            field: disposableOn(
              'friend',
              directOrNull('friend', ({ self }) => (self as Person).friend),
            ),
            selfKey: null,
            args: [],
            data: null,
            nested: recordWithCard,
          },
          {
            kind: 'ConstructDisposableOpaqueField',
            field: disposableOn('Card', opaqueOn('Card', selected)),
            selfKey: null,
            args: [],
            data: [select('friend', 0)],
          },
        ],
        selectionSets: [readFields([select('Card', 1)])],
      });
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: direct('me', () => alice),
          selfKey: null,
          args: [],
          data: null,
          nested: recordWithCard,
        },
      ];
      const [, cleanup] = execute(plan, [], null);
      expect(constructionsOf('Card')).toEqual([
        'construct Card on Carol',
        'construct Card on Bob',
        'construct Card on Alice',
      ]);
      cleanup();
      expect(log.slice(-6)).toEqual([
        'dispose Card on Alice',
        'dispose Card on Bob',
        'dispose Card on Carol',
        'dispose friend on Carol',
        'dispose friend on Bob',
        'dispose friend on Alice',
      ]);
    });

    test('for data with a cycle, a field that passes no record that it has passed before ends the recursion, and each record is constructed once', () => {
      type Visit = {
        readonly name: string;
        readonly passed: ReadonlySet<string>;
      };
      const friendOf = new Map([
        ['Alice', 'Bob'],
        ['Bob', 'Alice'],
      ]);
      const plan = cardPlan<Visit>(
        { name: 'Alice', passed: new Set(['Alice']) },
        ({ name, passed }) => {
          const friend = friendOf.get(name);
          return friend == null || passed.has(friend)
            ? null
            : { name: friend, passed: new Set([...passed, friend]) };
        },
      );
      const [value] = execute(plan, [], null);
      expect(constructionsOf('Card')).toEqual([
        'construct Card on Bob',
        'construct Card on Alice',
      ]);
      expect(value).toEqual({
        me: {
          Card: {
            name: 'Alice',
            friend: { Card: { name: 'Bob', friend: null } },
          },
        },
      });
    });
  });

  describe('a loadable in a field', () => {
    type Later = (
      ...parameters: ReadonlyArray<unknown>
    ) => ItemCleanupPair<unknown>;

    const planOf = (
      field: (input: Input) => ItemCleanupPair<unknown>,
      args: ReadonlyArray<Argument>,
    ): (() => NestedPlan) => {
      const plan: NestedPlan = {
        steps: [
          {
            kind: 'ConstructDisposableOpaqueField',
            field,
            selfKey: null,
            args,
            data: null,
          },
        ],
        selectionSets: [readFields([select('value', 0)])],
      };
      return () => plan;
    };

    const constant = (name: string): ExecutionPlan[number] => ({
      kind: 'ConstructOpaqueField',
      field: opaque(name, () => name),
      selfKey: null,
      args: [],
      data: null,
    });

    const object = (
      aliases: Record<string, number>,
    ): ExecutionPlan[number] => ({
      kind: 'ConstructOpaqueField',
      field: returnData,
      selfKey: null,
      args: [],
      data: Object.entries(aliases).map(([alias, index]) =>
        select(alias, index),
      ),
    });

    const capturing = (
      steps: ExecutionPlan,
      capturedValues: ReadonlyArray<number>,
    ): ExecutionPlan[number] => ({
      kind: 'Loadable',
      plan: () => planOfFn(steps),
      capturedVariables: [],
      capturedValues: capturedValues.map((index) => index as ValueIndex),
    });

    test('each call constructs the field on the record that the function was read from, and the cleanup of the page disposes the calls before the record', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructDisposableField',
          field: () => [
            applyDirectly('user record'),
            () => log.push('dispose user'),
          ],
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'Loadable',
                plan: planOf(
                  disposableOpaque('foo', ({ self }) => ({ self })),
                  [],
                ),
                capturedVariables: [],
                capturedValues: [],
              },
            ],
            selectionSets: [
              readFields([select('foo', 0)]),
              readFields([select('later', 0)]),
            ],
          }),
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('Page', selected),
          selfKey: null,
          args: [],
          data: [select('one', 0), select('two', 1)],
        },
      ];
      const [value, disposePage] = execute(plan, [], null);
      const { one, two } = value as {
        readonly one: { readonly foo: Later };
        readonly two: { readonly later: Later };
      };
      expect(log).toEqual(['construct Page']);
      const [first, disposeFirst] = one.foo();
      const [second, disposeSecond] = two.later();
      expect(first).toEqual({ self: 'user record' });
      expect(second).toEqual({ self: 'user record' });
      expect(second).not.toBe(first);
      disposePage();
      disposeFirst();
      disposeSecond();
      expect(log).toEqual([
        'construct Page',
        'construct foo',
        'construct foo',
        'dispose foo',
        'dispose foo',
        'dispose user',
      ]);
    });

    test('the cleanup of a plan disposes its steps and the calls of its functions in reverse order of construction', () => {
      const call = (name: string): ExecutionPlan[number] => ({
        kind: 'Loadable',
        plan: planOf(
          disposableOpaque(name, () => name),
          [],
        ),
        capturedVariables: [],
        capturedValues: [],
      });
      const [value, dispose] = execute(
        [
          call('b'),
          call('c'),
          {
            kind: 'ConstructDisposableOpaqueField',
            field: disposableOpaque('Page', selected),
            selfKey: null,
            args: [],
            data: [select('b', 0), select('c', 1)],
          },
        ],
        [],
        null,
      );
      const { b, c } = value as { readonly b: Later; readonly c: Later };
      c();
      b();
      c();
      log.length = 0;
      dispose();
      expect(log).toEqual([
        'dispose c',
        'dispose b',
        'dispose c',
        'dispose Page',
      ]);
    });

    test('a call from a cleanup of the plan that constructed the function throws', () => {
      const [later, dispose] = execute(
        [
          capturing([constant('name')], []),
          {
            kind: 'ConstructDisposableOpaqueField',
            field: (input: Input) => {
              const later = selected(input)['later'] as Later;
              return [later, () => later()];
            },
            selfKey: null,
            args: [],
            data: [select('later', 0)],
          },
        ],
        [],
        null,
      );
      expect((later as Later)()[0]).toBe('name');
      expect(dispose).toThrow('A `fn` in a selection set was called after');
    });

    test('a `selfKey` in the plan of the function names a key of the record that the function was read from', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'Loadable',
          plan: () =>
            planOfFn([
              {
                kind: 'ConstructOpaqueField',
                field: ({ self }: Input) => self,
                selfKey: 'id',
                args: [],
                data: null,
              },
            ]),
          capturedVariables: [],
          capturedValues: [],
        },
      ];
      const [later] = execute(plan, [], { id: 'washington', name: 'George' });
      expect((later as Later)()[0]).toBe('washington');
    });

    test('a call after the cleanup of the plan that constructed the function throws', () => {
      const [later, dispose] = execute(
        [
          {
            kind: 'Loadable',
            plan: () => ({ steps: [], selectionSets: [] }),
            capturedVariables: [],
            capturedValues: [],
          },
        ],
        [],
        null,
      );
      dispose();
      expect(() => (later as Later)()).toThrow(
        'A `fn` in a selection set was called after the values of that selection set were cleaned up.',
      );
    });

    test('the variables of the plan are the captured ones and then the arguments of the call, and the field does not receive an extra argument', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'Loadable',
          plan: planOf(
            disposableOpaque('termsAfter', ({ parameters }) => parameters),
            [argument('after', variable(1)), argument('first', variable(0))],
          ),
          capturedVariables: [1 as VariableIndex],
          capturedValues: [],
        },
      ];
      const [firstPage] = execute(plan, ['other', 20], null);
      expect((firstPage as Later)('cursor', 'event')[0]).toEqual({
        after: 'cursor',
        first: 20,
      });
    });

    test('the first values of the plan are the captured ones, in the order of the step', () => {
      const [later] = execute(
        [
          constant('name'),
          constant('number'),
          constant('party'),
          capturing(
            [constant('funFact'), object({ funFact: 2, name: 1, party: 0 })],
            [2, 0],
          ),
        ],
        [],
        null,
      );
      expect((later as Later)()[0]).toEqual({
        funFact: 'funFact',
        name: 'name',
        party: 'party',
      });
    });

    test('a step of a field that no selection reads does not change the value of a function', () => {
      const [later] = execute(
        [
          constant('name'),
          capturing(
            [
              {
                kind: 'ConstructDisposableField',
                field: disposable(
                  'unread',
                  direct('unread', () => null),
                ),
                selfKey: null,
                args: [],
                data: null,
                nested: () => ({ steps: [], selectionSets: [] }),
              },
            ],
            [0],
          ),
        ],
        [],
        null,
      );
      expect((later as Later)()[0]).toBe('name');
    });

    test('a function in a function captures a value that the outer one captured', () => {
      const [outer] = execute(
        [constant('name'), capturing([capturing([], [0])], [0])],
        [],
        null,
      );
      const [inner] = (outer as Later)();
      expect((inner as Later)()[0]).toBe('name');
    });

    test('a field that receives the function can call it while the plan still runs', () => {
      const [value] = execute(
        [
          constant('name'),
          capturing([], [0]),
          {
            kind: 'ConstructOpaqueField',
            field: (input: Input) => (selected(input)['later'] as Later)()[0],
            selfKey: null,
            args: [],
            data: [select('later', 1)],
          },
        ],
        [],
        null,
      );
      expect(value).toBe('name');
    });

    test('the cleanup of a call does not dispose a captured value', () => {
      const [later, dispose] = execute(
        [
          {
            kind: 'ConstructDisposableOpaqueField',
            field: disposableOpaque('name', () => 'name'),
            selfKey: null,
            args: [],
            data: null,
          },
          capturing([], [0]),
        ],
        [],
        null,
      );
      const [value, disposeCall] = (later as Later)();
      expect(value).toBe('name');
      disposeCall();
      expect(log).toEqual(['construct name']);
      dispose();
      expect(log).toEqual(['construct name', 'dispose name']);
    });

    test('with a selection set, each call constructs its own record, and its cleanup disposes the fields and then the request', async () => {
      let requests = 0;
      const user: NestedPlan = {
        steps: [
          {
            kind: 'ConstructDisposableField',
            field: disposable('user', () => {
              requests++;
              return promised('user', Promise.resolve(`record ${requests}`))();
            }),
            selfKey: null,
            args: [],
            data: null,
            nested: () => ({
              steps: [
                {
                  kind: 'ConstructDisposableOpaqueField',
                  field: disposableOpaque('name', ({ self }) => self),
                  selfKey: null,
                  args: [],
                  data: null,
                },
              ],
              selectionSets: [readFields([select('name', 0)])],
            }),
          },
        ],
        selectionSets: [readFields([select('value', 0)])],
      };
      const [later] = execute(
        [
          {
            kind: 'Loadable',
            plan: () => user,
            capturedVariables: [],
            capturedValues: [],
          },
        ],
        [],
        null,
      );
      const [first, disposeFirst] = (later as Later)();
      const [second] = (later as Later)();
      expect(await (first as PromiseWrapper<unknown>).promise).toEqual({
        name: 'record 1',
      });
      expect(await (second as PromiseWrapper<unknown>).promise).toEqual({
        name: 'record 2',
      });
      disposeFirst();
      expect(log.filter((line) => line.startsWith('dispose'))).toEqual([
        'dispose name',
        'dispose user',
      ]);
    });

    test('a field that loads itself runs its plan again for each call', () => {
      const results: NestedPlan = {
        steps: [
          {
            kind: 'Loadable',
            plan: () => results,
            capturedVariables: [],
            capturedValues: [],
          },
          {
            kind: 'ConstructOpaqueField',
            field: (input: Input) => ({
              page: input.parameters['page'],
              nextPage: selected(input)['nextPage'],
            }),
            selfKey: null,
            args: [argument('page', variable(0))],
            data: [select('nextPage', 0)],
          },
        ],
        selectionSets: [readFields([select('value', 1)])],
      };
      type Results = {
        readonly page: number;
        readonly nextPage: (next: number) => ItemCleanupPair<Results>;
      };
      const [value] = execute(results.steps, [1], null);
      const [second] = (value as Results).nextPage(2);
      const [third] = second.nextPage(3);
      const [fourth] = third.nextPage(4);
      expect([second.page, third.page, fourth.page]).toEqual([2, 3, 4]);
    });
  });

  describe('disposal', () => {
    test('cleanups run in reverse order of construction', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructDisposableOpaqueField',
          field: disposableOpaque('a', () => 'a'),
          selfKey: null,
          args: [],
          data: null,
        },
        {
          kind: 'ConstructDisposableOpaqueField',
          field: disposableOpaque('b', () => 'b'),
          selfKey: null,
          args: [],
          data: null,
        },
        {
          kind: 'ConstructDisposableOpaqueField',
          field: disposableOpaque('c', () => 'c'),
          selfKey: null,
          args: [],
          data: null,
        },
      ];
      const [, cleanup] = execute(plan, [], null);
      cleanup();
      expect(log.slice(-3)).toEqual(['dispose c', 'dispose b', 'dispose a']);
    });

    test('a cleanup that two steps return runs twice', () => {
      const release = () => log.push('release');
      const step: ExecutionPlan[number] = {
        kind: 'ConstructDisposableOpaqueField',
        field: () => ['value', release],
        selfKey: null,
        args: [],
        data: null,
      };
      const [, dispose] = execute([step, step], [], null);
      dispose();
      expect(log).toEqual(['release', 'release']);
    });

    test('a plan without a disposable field has a cleanup that does nothing', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructOpaqueField',
          field: opaque('a', () => 'a'),
          selfKey: null,
          args: [],
          data: null,
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('b', () => 'b'),
          selfKey: null,
          args: [],
          data: null,
        },
        {
          kind: 'ConstructOpaqueField',
          field: opaque('c', () => 'c'),
          selfKey: null,
          args: [],
          data: null,
        },
      ];
      const [, cleanup] = execute(plan, [], null);
      const before = [...log];
      expect(() => cleanup()).not.toThrow();
      expect(log).toEqual(before);
    });

    test('what is constructed under a field is disposed before the field', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructDisposableField',
          field: disposable(
            'user',
            direct('user', () => 'user record'),
          ),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructDisposableOpaqueField',
                field: disposableOpaque('name', ({ self }) => self),
                selfKey: null,
                args: [],
                data: null,
              },
            ],
            selectionSets: [readFields([select('name', 0)])],
          }),
        },
        {
          kind: 'ConstructDisposableOpaqueField',
          field: disposableOpaque('after', () => 'after'),
          selfKey: null,
          args: [],
          data: null,
        },
      ];
      const [, cleanup] = execute(plan, [], null);
      cleanup();
      expect(log.slice(-3)).toEqual([
        'dispose after',
        'dispose name',
        'dispose user',
      ]);
    });

    test.each([
      { braces: 'without braces', nested: wholeRecord },
      {
        braces: 'with and without braces',
        nested: () => ({
          steps: [],
          selectionSets: [readRecord, readFields([])],
        }),
      },
    ])(
      'a field selected $braces calls mergedSelectionSet once, and its cleanup runs once',
      ({ nested }) => {
        const plan: ExecutionPlan = [
          {
            kind: 'ConstructField',
            field: () => ({
              ...applyDirectly('user record'),
              mergedSelectionSet: <C>(
                constructRecord: (record: string) => ItemCleanupPair<C>,
              ): ItemCleanupPair<C> => {
                log.push('merge');
                const [constructed] = constructRecord('user record');
                return [constructed, () => log.push('dispose')];
              },
            }),
            selfKey: null,
            args: [],
            data: null,
            nested,
          },
        ];
        const [, cleanup] = execute(plan, [], null);
        expect(log).toEqual(['merge']);
        cleanup();
        expect(log).toEqual(['merge', 'dispose']);
      },
    );

    test('every record of a list is disposed', () => {
      const plan: ExecutionPlan = [
        {
          kind: 'ConstructField',
          field: list('friends', [{ id: '1' }, { id: '2' }]),
          selfKey: null,
          args: [],
          data: null,
          nested: () => ({
            steps: [
              {
                kind: 'ConstructDisposableOpaqueField',
                field: disposableOpaque('name', ({ self }) => self),
                selfKey: null,
                args: [],
                data: null,
              },
            ],
            selectionSets: [readFields([select('name', 0)])],
          }),
        },
      ];
      const [, cleanup] = execute(plan, [], null);
      cleanup();
      expect(count('dispose name')).toBe(2);
    });

    const userWithDisposableName = (user: Promise<string>): ExecutionPlan => [
      {
        kind: 'ConstructField',
        field: promised('user', user),
        selfKey: null,
        args: [],
        data: null,
        nested: () => ({
          steps: [
            {
              kind: 'ConstructDisposableOpaqueField',
              field: disposableOpaque('name', ({ self }) => self),
              selfKey: null,
              args: [],
              data: null,
            },
          ],
          selectionSets: [readFields([select('name', 0)])],
        }),
      },
    ];

    test('disposal after the record arrived disposes what was constructed on it', async () => {
      const user = deferred<string>();
      const [value, cleanup] = execute(
        userWithDisposableName(user.promise),
        [],
        null,
      );
      user.resolve('Sam');
      await (value as PromiseWrapper<unknown>).promise;
      cleanup();
      expect(log.slice(-2)).toEqual(['construct name', 'dispose name']);
    });

    test('disposal before the record arrives disposes its fields when it arrives', async () => {
      const user = deferred<string>();
      const [value, cleanup] = execute(
        userWithDisposableName(user.promise),
        [],
        null,
      );
      cleanup();
      expect(log.some((line) => line.endsWith(' name'))).toBe(false);

      user.resolve('Sam');
      await (value as PromiseWrapper<unknown>).promise;
      expect(log.slice(-2)).toEqual(['construct name', 'dispose name']);
    });
  });

  test('the plan of a page and a header that select one president', async () => {
    type PresidentRecord = {
      readonly name: string;
      readonly yearsInOffice: string;
      readonly number: number;
    };
    const featuredPresident = deferred<PresidentRecord>();
    const predecessor = deferred<PresidentRecord>();
    const firstOther = deferred<PresidentRecord>();
    const secondOther = deferred<PresidentRecord>();
    const jefferson: PresidentRecord = {
      name: 'Thomas Jefferson',
      yearsInOffice: '1801-1809',
      number: 3,
    };
    const adams: PresidentRecord = {
      name: 'John Adams',
      yearsInOffice: '1797-1801',
      number: 2,
    };
    const washington: PresidentRecord = {
      name: 'George Washington',
      yearsInOffice: '1789-1797',
      number: 1,
    };
    const lincoln: PresidentRecord = {
      name: 'Abraham Lincoln',
      yearsInOffice: '1861-1865',
      number: 16,
    };

    const nameField = direct(
      'name',
      ({ self }) => (self as PresidentRecord).name,
    );
    const stringWithUppercase = (): NestedPlan => ({
      steps: [
        {
          kind: 'ConstructField',
          field: direct('uppercase', ({ self }) =>
            (self as string).toUpperCase(),
          ),
          selfKey: null,
          args: [],
          data: null,
          nested: wholeRecord,
        },
      ],
      selectionSets: [readFields([select('uppercase', 0)])],
    });
    const nameWithAsString = (): NestedPlan => ({
      steps: [
        {
          kind: 'ConstructField',
          field: direct('asString', ({ self }) => self),
          selfKey: null,
          args: [],
          data: null,
          nested: stringWithUppercase,
        },
      ],
      selectionSets: [readRecord, readFields([select('asString', 0)])],
    });
    const presidentWithName = (): NestedPlan => ({
      steps: [
        {
          kind: 'ConstructField',
          field: nameField,
          selfKey: null,
          args: [],
          data: null,
          nested: wholeRecord,
        },
      ],
      selectionSets: [readFields([select('name', 0)])],
    });
    const presidentOfHeaderAndHomePage = (): NestedPlan => ({
      steps: [
        {
          kind: 'ConstructField',
          field: direct(
            'yearsInOffice',
            ({ self }) => (self as PresidentRecord).yearsInOffice,
          ),
          selfKey: null,
          args: [],
          data: null,
          nested: wholeRecord,
        },
        {
          kind: 'ConstructField',
          field: nameField,
          selfKey: null,
          args: [],
          data: null,
          nested: nameWithAsString,
        },
        {
          kind: 'ConstructField',
          field: direct(
            'number',
            ({ self }) => (self as PresidentRecord).number,
          ),
          selfKey: null,
          args: [],
          data: null,
          nested: wholeRecord,
        },
        {
          kind: 'ConstructDisposableField',
          field: disposable(
            'predecessor',
            promised('predecessor', predecessor.promise),
          ),
          selfKey: null,
          args: [],
          data: [select('number', 3)],
          nested: presidentWithName,
        },
        {
          kind: 'ConstructDisposableField',
          field: disposable(
            'othersOnMountRushmore',
            listOfPromised('othersOnMountRushmore', [
              firstOther.promise,
              secondOther.promise,
            ]),
          ),
          selfKey: null,
          args: [],
          data: null,
          nested: presidentWithName,
        },
      ],
      selectionSets: [
        readFields([select('yearsInOffice', 0), select('name', 2)]),
        readFields([
          select('name', 1),
          select('predecessor', 4),
          select('othersOnMountRushmore', 5),
        ]),
      ],
    });
    const plan: ExecutionPlan = [
      {
        kind: 'ConstructDisposableField',
        field: disposable(
          'featuredPresident',
          promised('featuredPresident', featuredPresident.promise),
        ),
        selfKey: null,
        args: [],
        data: null,
        nested: presidentOfHeaderAndHomePage,
      },
      {
        kind: 'ConstructDisposableOpaqueField',
        field: disposableOpaque('Header', selected),
        selfKey: null,
        args: [],
        data: [select('featuredPresident', 0)],
      },
      {
        kind: 'ConstructOpaqueField',
        field: opaque('HomePage', selected),
        selfKey: null,
        args: [],
        data: [select('Header', 2), select('featuredPresident', 1)],
      },
    ];

    type HomePagePresident = {
      readonly name: string;
      readonly predecessor: PromiseWrapper<unknown>;
      readonly othersOnMountRushmore: ReadonlyArray<PromiseWrapper<unknown>>;
    };
    const [value, cleanup] = execute(plan, [], null);
    const homePage = value as {
      readonly Header: {
        readonly featuredPresident: PromiseWrapper<object>;
      };
      readonly featuredPresident: PromiseWrapper<HomePagePresident>;
    };

    expect(log).toEqual([
      'construct featuredPresident',
      'construct Header',
      'construct HomePage',
    ]);
    expect(getPromiseState(homePage.Header.featuredPresident).kind).toBe(
      'Pending',
    );
    expect(getPromiseState(homePage.featuredPresident).kind).toBe('Pending');

    featuredPresident.resolve(jefferson);
    const headerPresident = await homePage.Header.featuredPresident.promise;
    const homePagePresident = await homePage.featuredPresident.promise;
    expect(log.slice(3)).toEqual([
      'construct yearsInOffice',
      'construct name',
      'construct asString',
      'construct uppercase',
      'construct number',
      'construct predecessor',
      'construct othersOnMountRushmore',
    ]);
    expect(Object.keys(headerPresident).sort()).toEqual([
      'name',
      'yearsInOffice',
    ]);
    expect(Object.keys(homePagePresident).sort()).toEqual([
      'name',
      'othersOnMountRushmore',
      'predecessor',
    ]);

    const beforePredecessor = log.length;
    predecessor.resolve(adams);
    await expect(homePagePresident.predecessor.promise).resolves.toEqual({
      name: 'John Adams',
    });
    expect(log.slice(beforePredecessor)).toEqual(['construct name']);

    const [firstWrapper, secondWrapper] =
      homePagePresident.othersOnMountRushmore;
    const beforeFirstOther = log.length;
    firstOther.resolve(washington);
    await expect(firstWrapper!.promise).resolves.toEqual({
      name: 'George Washington',
    });
    expect(log.slice(beforeFirstOther)).toEqual(['construct name']);
    const beforeSecondOther = log.length;
    secondOther.resolve(lincoln);
    await expect(secondWrapper!.promise).resolves.toEqual({
      name: 'Abraham Lincoln',
    });
    expect(log.slice(beforeSecondOther)).toEqual(['construct name']);

    cleanup();
    expect(log.slice(-4)).toEqual([
      'dispose Header',
      'dispose othersOnMountRushmore',
      'dispose predecessor',
      'dispose featuredPresident',
    ]);
  });
});
