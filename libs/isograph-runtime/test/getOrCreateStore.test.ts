import type { ItemCleanupPair } from '@isograph/disposable-types';
import { expect, test, vi } from 'vitest';
import type { ExecutionPlan } from '../src/executionPlan';
import {
  applyDirectly,
  createGetOrCreateStore,
  type NestedPlan,
  type ReadonlyCell,
  readFields,
  returnData,
  type SelectionName,
  type ValueIndex,
  type VariableIndex,
} from '../src/index';

type OpaqueStep = Extract<
  ExecutionPlan[number],
  { readonly kind: 'ConstructOpaqueField' }
>;

const opaque = (
  field: (input: never) => unknown,
  args: OpaqueStep['args'] = [],
  name = 'Root.field',
): OpaqueStep => ({
  kind: 'ConstructOpaqueField',
  field,
  name,
  selfKey: null,
  args,
  data: null,
});

const variable = { kind: 'Variable', index: 0 as VariableIndex } as const;

type Loaded = ItemCleanupPair<() => ItemCleanupPair<unknown>>;

const capturedPlan: NestedPlan = { steps: [], selectionSets: [] };

/** The step of a `fn` that selects only the value at `valueIndex`. */
const capturing = (valueIndex: number): ExecutionPlan[number] => ({
  kind: 'Loadable',
  plan: () => capturedPlan,
  capturedVariables: [],
  capturedValues: [valueIndex as ValueIndex],
});

const select = (alias: string, valueIndex: number) => ({
  alias: alias as SelectionName,
  valueIndex: valueIndex as ValueIndex,
});

test('a second call with equal arguments returns the first result', () => {
  const { execute } = createGetOrCreateStore();
  const plan = [opaque(() => ({}), [variable])];
  const [first] = execute(plan, [26], null);
  expect(execute(plan, [27], null)[0]).not.toBe(first);
  expect(execute(plan, [26], null)[0]).toBe(first);
});

test('two plans that select one field with equal arguments share its value', () => {
  const { execute } = createGetOrCreateStore();
  const field = () => ({});
  const [first] = execute([opaque(field, [variable])], [26], null);
  const [second] = execute(
    [opaque(field, [{ kind: 'Literal', value: 26 }])],
    [],
    null,
  );
  expect(second).toBe(first);
});

test('two records with one ID share the value of a field that receives the ID', () => {
  const { execute } = createGetOrCreateStore();
  const plan = [{ ...opaque(() => ({})), selfKey: 'id' }];
  const [first] = execute(plan, [], { id: 'taft' });
  expect(execute(plan, [], { id: 'wilson' })[0]).not.toBe(first);
  expect(execute(plan, [], { id: 'taft' })[0]).toBe(first);
});

test('two fields that share one function have their own values', () => {
  const { execute } = createGetOrCreateStore();
  const createFlag = () => ({});
  const [isOpen] = execute([opaque(createFlag, [], 'Root.isOpen')], [], null);
  const [isPinned] = execute(
    [opaque(createFlag, [], 'Root.isPinned')],
    [],
    null,
  );
  expect(isOpen).not.toBe(isPinned);
});

test('the selection set of a kept field is constructed with the variables of each call', () => {
  const { execute } = createGetOrCreateStore();
  const term = vi.fn(() => applyDirectly('Taft'));
  const nested: NestedPlan = {
    steps: [
      opaque(
        ({ parameters: [n] }: { readonly parameters: readonly [number] }) => n,
        [variable],
        'Term.facts',
      ),
    ],
    selectionSets: [readFields([select('facts', 0)])],
  };
  const plan: ExecutionPlan = [
    {
      kind: 'ConstructField',
      field: term,
      name: 'Root.term',
      selfKey: null,
      args: [],
      data: null,
      nested: () => nested,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      name: null,
      selfKey: null,
      args: [],
      data: [select('term', 0)],
    },
  ];
  expect(execute(plan, [1], null)[0]).toEqual({ term: { facts: 1 } });
  expect(execute(plan, [2], null)[0]).toEqual({ term: { facts: 2 } });
  expect(term).toHaveBeenCalledOnce();
});

test.each([
  {
    name: 'lists',
    equal: [
      ['a', 'b'],
      ['a', 'b'],
    ],
    other: ['b', 'a'],
  },
  {
    name: 'enum values',
    equal: [
      { kind: 'Option.Some', value: 1 },
      { value: 1, kind: 'Option.Some' },
    ],
    other: { kind: 'Option.Some', value: 2 },
  },
])('$name are equal arguments when their contents are', ({ equal, other }) => {
  const { execute } = createGetOrCreateStore();
  const plan = [opaque(() => ({}), [variable])];
  const [first] = execute(plan, [equal[0]], null);
  expect(execute(plan, [equal[1]], null)[0]).toBe(first);
  expect(execute(plan, [other], null)[0]).not.toBe(first);
});

test('arrays with holes at other indexes are not equal', () => {
  const { execute } = createGetOrCreateStore();
  const plan = [opaque(() => ({}), [variable])];
  const holeFirst = new Array<number>(2);
  holeFirst[1] = 1;
  const holeLast = new Array<number>(2);
  holeLast[0] = 1;
  const [first] = execute(plan, [holeFirst], null);
  expect(execute(plan, [holeLast], null)[0]).not.toBe(first);
});

test('an argument that is an instance of a class is equal only to itself', () => {
  const { execute } = createGetOrCreateStore();
  const plan = [opaque(() => ({}), [variable])];
  const date = new Date(0);
  const [first] = execute(plan, [date], null);
  expect(execute(plan, [date], null)[0]).toBe(first);
  expect(execute(plan, [new Date(0)], null)[0]).not.toBe(first);
});

test('a field that constructs itself during its own construction throws', () => {
  const { execute } = createGetOrCreateStore();
  const field = (): unknown => execute([opaque(field)], [], null);
  expect(() => execute([opaque(field)], [], null)).toThrow('Root.field');
});

test('the cleanup of a call runs no cleanup of a field', () => {
  const { execute } = createGetOrCreateStore();
  const cleanup = vi.fn();
  const [, dispose] = execute(
    [
      {
        kind: 'ConstructDisposableOpaqueField',
        field: () => [null, cleanup],
        name: 'Root.field',
        selfKey: null,
        args: [],
        data: null,
      },
    ],
    [],
    null,
  );
  dispose();
  expect(cleanup).not.toHaveBeenCalled();
});

test('a `fn` inside a field uses the store of its page', () => {
  const { execute } = createGetOrCreateStore();
  const inner: NestedPlan = {
    steps: [opaque(() => ({}), [variable])],
    selectionSets: [],
  };
  const [load] = execute(
    [
      {
        kind: 'Loadable',
        plan: () => inner,
        capturedVariables: [],
        capturedValues: [],
      },
    ],
    [],
    null,
  ) as ItemCleanupPair<(argument: number) => ItemCleanupPair<unknown>>;
  expect(load(1)[0]).toBe(load(1)[0]);
  expect(load(1)[0]).not.toBe(load(2)[0]);
});

test('a `fn` captures the value that the store kept', () => {
  const { execute } = createGetOrCreateStore();
  const name = opaque(() => ({}), [], 'President.name');
  const [kept] = execute([name], [], 'Taft');
  const [load] = execute([name, capturing(0)], [], 'Taft') as Loaded;
  expect(load()[0]).toBe(kept);
});

test('each call of a `fn` with a selection set returns a new object with the kept values', () => {
  const { execute } = createGetOrCreateStore();
  const inner: NestedPlan = {
    steps: [
      opaque(() => ({})),
      {
        kind: 'ConstructOpaqueField',
        field: returnData,
        name: null,
        selfKey: null,
        args: [],
        data: [select('field', 0)],
      },
    ],
    selectionSets: [],
  };
  const [load] = execute(
    [
      {
        kind: 'Loadable',
        plan: () => inner,
        capturedVariables: [],
        capturedValues: [],
      },
    ],
    [],
    null,
  ) as ItemCleanupPair<() => ItemCleanupPair<{ readonly field: unknown }>>;
  const [first] = load();
  const [second] = load();
  expect(second).not.toBe(first);
  expect(second.field).toBe(first.field);
});

test('a kept component can call its `fn` after the cleanups of its call and of its page', () => {
  const { execute } = createGetOrCreateStore();
  const loadable = (steps: ExecutionPlan): ExecutionPlan[number] => ({
    kind: 'Loadable',
    plan: () => ({ steps, selectionSets: [] }),
    capturedVariables: [],
    capturedValues: [],
  });
  const card: OpaqueStep = {
    kind: 'ConstructOpaqueField',
    field: ({ data }: { readonly data: ReadonlyCell<unknown> }) =>
      data.getUnsafe(),
    name: 'President.Card',
    selfKey: null,
    args: [],
    data: [select('loadName', 0)],
  };
  type Card = { readonly loadName: () => ItemCleanupPair<string> };
  const [loadCard, disposePage] = execute(
    [loadable([loadable([opaque(() => 'Taft')]), card])],
    [],
    null,
  ) as ItemCleanupPair<() => ItemCleanupPair<Card>>;
  const [, disposeCall] = loadCard();
  disposeCall();
  disposePage();
  const [{ loadName }] = loadCard();
  expect(loadName()[0]).toBe('Taft');
});
