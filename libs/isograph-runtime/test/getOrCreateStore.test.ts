import type { ItemCleanupPair } from '@isograph/disposable-types';
import { expect, test, vi } from 'vitest';
import type { ExecutionPlan } from '../src/executionPlan';
import {
  applyDirectly,
  createGetOrCreateStore,
  type NestedPlan,
  readFields,
  returnData,
  type SelectionName,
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
  args,
  data: null,
});

const variable = { kind: 'Variable', index: 0 } as const;

type Loaded = ItemCleanupPair<() => ItemCleanupPair<unknown>>;

const capturedPlan: NestedPlan = { steps: [], selectionSets: [] };

/** The step of a `fn` that selects only the value at `valueIndex`. */
const capturing = (valueIndex: number): ExecutionPlan[number] => ({
  kind: 'Loadable',
  plan: () => capturedPlan,
  parameterCount: 0,
  capturedVariables: [],
  capturedValues: [valueIndex],
});

const select = (alias: string, valueIndex: number) => ({
  alias: alias as SelectionName,
  valueIndex,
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

test('a nested selection depends on variables that its field does not receive', () => {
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
      args: [],
      data: null,
      nested: () => nested,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      name: null,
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

test('two selection sets on one record have their own objects', () => {
  const { execute } = createGetOrCreateStore();
  const planOf = (alias: string): ExecutionPlan => [
    opaque(() => 1),
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      name: null,
      args: [],
      data: [select(alias, 0)],
    },
  ];
  expect(execute(planOf('a'), [], null)[0]).toEqual({ a: 1 });
  expect(execute(planOf('b'), [], null)[0]).toEqual({ b: 1 });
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
        parameterCount: 1,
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

test('a `fn` of another page returns the first result with the values that the first page captured', () => {
  const { execute } = createGetOrCreateStore();
  const term: ExecutionPlan[number] = {
    kind: 'ConstructField',
    field: () => applyDirectly('Taft'),
    name: 'Root.term',
    args: [],
    data: null,
    nested: () => ({ steps: [], selectionSets: [readFields([])] }),
  };
  const load = capturing(0);
  const [first] = execute([term, load], [], null) as Loaded;
  const [second] = execute([term, load], [], null) as Loaded;
  expect(second).not.toBe(first);
  expect(second()[0]).toBe(first()[0]);
});

test('a `fn` can be called after the cleanup of its page', () => {
  const { execute } = createGetOrCreateStore();
  const name = opaque(() => 'Taft');
  const [load, dispose] = execute([name, capturing(0)], [], null) as Loaded;
  dispose();
  expect(load()[0]).toBe('Taft');
});
