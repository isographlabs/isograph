import type { ItemCleanupPair } from '@isograph/disposable-types';
import { beforeEach, expect, test } from 'vitest';
import {
  applyDirectly,
  createNoopStore,
  execute,
  readFields,
  selectMember,
  wholeRecord,
  type ReadonlyCell,
  type SelectionName,
  type Store,
  type ValueIndex,
} from '../src/index';
import type { ExecutionPlan } from '../src/executionPlan';

let log: Array<string> = [];
beforeEach(() => {
  log = [];
});

/**
 * Returns a store that shares a value while something uses it. When the last
 * use has ended, `onUnused` receives the function that cleans up the value.
 */
function createSharingStore(
  onUnused: (cleanUp: () => void) => void = (cleanUp) => cleanUp(),
): Store {
  type Entry = {
    readonly value: unknown;
    readonly cleanup: () => void;
    uses: number;
  };
  const entries = new Map<string, Entry>();
  return {
    findOrConstruct(self, name, _args, _equal, construct) {
      const key = `${name} ${String(self)}`;
      const create = (): Entry => {
        const [value, cleanup] = construct();
        return { value, cleanup, uses: 0 };
      };
      const entry = entries.get(key) ?? create();
      entries.set(key, entry);
      entry.uses++;
      return [
        entry.value,
        () => {
          entry.uses--;
          if (entry.uses === 0) {
            onUnused(() => {
              entries.delete(key);
              entry.cleanup();
            });
          }
        },
      ];
    },
  };
}

const select = (alias: string, valueIndex: number) => ({
  alias: alias as SelectionName,
  valueIndex: valueIndex as ValueIndex,
});

type Step = ExecutionPlan[number];
type Load = () => ItemCleanupPair<ReadonlyCell<unknown>>;
type Data = { readonly [alias: string]: unknown };

/** A field on a president. Its value is the data that it received. */
const onPresident = (
  name: string,
  data: ReadonlyArray<ReturnType<typeof select>> | null = null,
): Step => ({
  kind: 'ConstructDisposableOpaqueField',
  field: (input: { readonly data: ReadonlyCell<Data> | null }) => {
    log.push(`construct ${name}`);
    return [
      input.data?.getUnsafe() ?? name,
      () => log.push(`clean up ${name}`),
    ];
  },
  identity: { name: `President.${name}`, equal: [] },
  selfKey: 'id',
  args: [],
  data,
});

const loadable = (
  steps: ExecutionPlan,
  capturedValues: ReadonlyArray<number>,
): Step => ({
  kind: 'Loadable',
  plan: () => ({ steps, selectionSets: [] }),
  capturedVariables: [],
  capturedValues: capturedValues.map((index) => index as ValueIndex),
});

const nameMember: Step = {
  kind: 'ConstructField',
  field: selectMember('name'),
  identity: null,
  selfKey: null,
  args: [],
  data: null,
  nested: wholeRecord,
};

const taft = { id: 27, name: 'Taft' };

test('a field that is kept uses what it selected', () => {
  const unused: Array<() => void> = [];
  const store = createSharingStore((cleanUp) => unused.push(cleanUp));
  const plan = [
    onPresident('funFact'),
    onPresident('Card', [select('funFact', 0)]),
  ];
  const [galleryCard, closeGallery] = execute(store, plan, [], taft);
  const [lineageCard, closeLineage] = execute(store, plan, [], taft);
  expect(lineageCard.getUnsafe()).toBe(galleryCard.getUnsafe());
  closeGallery();
  closeLineage();

  expect(unused).toHaveLength(1);
  unused.pop()!();
  expect(log.slice(2)).toEqual(['clean up Card']);
  expect(unused).toHaveLength(1);
  unused.pop()!();
  expect(log.slice(3)).toEqual(['clean up funFact']);
});

test('a shared field that read a member keeps the field that gave the record', () => {
  const store = createSharingStore();
  const page = (request: string): ExecutionPlan => [
    {
      kind: 'ConstructDisposableField',
      field: () => [applyDirectly(taft), () => log.push(`clean up ${request}`)],
      identity: { name: request, equal: [] },
      selfKey: null,
      args: [],
      data: null,
      nested: () => ({
        steps: [nameMember, onPresident('tabTitle', [select('name', 0)])],
        selectionSets: [readFields([select('tabTitle', 1)])],
      }),
    },
  ];
  const [, closeFirst] = execute(store, page('request 1'), [], null);
  const [, closeSecond] = execute(store, page('request 2'), [], null);

  closeFirst();
  expect(log).toEqual(['construct tabTitle']);
  closeSecond();
  expect(log.slice(1)).toEqual([
    'clean up tabTitle',
    'clean up request 1',
    'clean up request 2',
  ]);
});

test('a `fn` can be called until the last field that selected it is cleaned up', () => {
  const store = createSharingStore();
  const plan = [
    loadable([onPresident('funFact')], []),
    onPresident('RevealFunFact', [select('load', 0)]),
  ];
  const [reveal, closeGallery] = execute(store, plan, [], taft);
  const [, closeLineage] = execute(store, plan, [], taft);
  const { load } = reveal.getUnsafe() as { readonly load: Load };

  closeGallery();
  expect(load()[0].getUnsafe()).toBe('funFact');
  closeLineage();
  expect(log).toEqual([
    'construct RevealFunFact',
    'construct funFact',
    'clean up RevealFunFact',
    'clean up funFact',
  ]);
  expect(load).toThrow(
    'A `fn` in a selection set was called after everything that used it was cleaned up.',
  );
});

test('a field that is kept after a call uses what the `fn` captured', () => {
  const unused: Array<() => void> = [];
  const store = createSharingStore((cleanUp) => unused.push(cleanUp));
  const plan = [
    onPresident('name'),
    loadable([onPresident('Portrait', [select('name', 0)])], [0]),
  ];
  const [load, close] = execute(store, plan, [], taft);
  (load.getUnsafe() as Load)();
  close();

  expect(unused).toHaveLength(1);
  unused.pop()!();
  unused.pop()!();
  expect(log.slice(2)).toEqual(['clean up Portrait', 'clean up name']);
});

/** A field that closes the page while its record is constructed. */
const closing = (close: () => void): Step => ({
  kind: 'ConstructDisposableOpaqueField',
  field: () => {
    close();
    return [null, () => log.push('clean up closing')];
  },
  identity: null,
  selfKey: null,
  args: [],
  data: null,
});

test('a page that closes while a response is constructed cleans up everything', () => {
  let respond: () => void = () => {};
  const [, close] = execute(
    createNoopStore(),
    [
      {
        kind: 'ConstructDisposableField',
        field: () => [
          {
            mergedSelectionSet: <C>(
              constructRecord: (record: typeof taft) => ItemCleanupPair<C>,
            ): ItemCleanupPair<null> => {
              respond = () => constructRecord(taft)[1]();
              return [null, () => {}];
            },
            readerSelectionSet: () => null,
          },
          () => log.push('clean up request'),
        ],
        identity: { name: 'Root.request', equal: [] },
        selfKey: null,
        args: [],
        data: null,
        nested: () => ({
          steps: [
            closing(() => close()),
            nameMember,
            onPresident('tabTitle', [select('name', 1)]),
          ],
          selectionSets: [readFields([])],
        }),
      },
    ],
    [],
    null,
  );

  respond();
  expect(log).toEqual([
    'construct tabTitle',
    'clean up tabTitle',
    'clean up closing',
    'clean up request',
  ]);
});

test('a page that closes during a call of a `fn` cleans up everything', () => {
  const [load, close] = execute(
    createNoopStore(),
    [
      onPresident('name'),
      loadable(
        [closing(() => close()), onPresident('Portrait', [select('name', 0)])],
        [0],
      ),
    ],
    [],
    taft,
  );

  (load.getUnsafe() as Load)();
  expect(log).toEqual([
    'construct name',
    'construct Portrait',
    'clean up Portrait',
    'clean up closing',
    'clean up name',
  ]);
});
