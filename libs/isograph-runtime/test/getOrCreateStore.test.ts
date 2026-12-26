import type { ItemCleanupPair } from '@isograph/disposable-types';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { createGetOrCreateStore, equalArray, type Store } from '../src/index';

let log: Array<string> = [];
beforeEach(() => {
  log = [];
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'performance'] });
});
afterEach(() => {
  vi.useRealTimers();
});

/** Starts a use of a new object, or of the one that `store` has. */
const open = (
  store: Store,
  {
    self = 'Taft',
    name = 'President.Card',
    args = [],
    construct = () => [{}, () => log.push(`clean up ${name}`)],
  }: {
    readonly self?: unknown;
    readonly name?: string;
    readonly args?: ReadonlyArray<unknown>;
    readonly construct?: () => ItemCleanupPair<unknown>;
  } = {},
) =>
  store.findOrConstruct(
    self,
    name,
    args,
    args.map(() => Object.is),
    construct,
  );

test('the last of several pages that share a value cleans it up', () => {
  const store = createGetOrCreateStore();
  const [first, closeFirst] = open(store);
  const [second, closeSecond] = open(store);
  expect(second).toBe(first);

  closeFirst();
  const [third, closeThird] = open(store);
  expect(third).toBe(first);
  closeSecond();
  expect(log).toEqual([]);

  closeThird();
  expect(log).toEqual(['clean up President.Card']);
  expect(open(store)[0]).not.toBe(first);
});

test.each([
  { different: 'record', other: { self: 'Wilson' } },
  { different: 'field', other: { name: 'President.Portrait' } },
  { different: 'argument', other: { args: ['large'] } },
])('a page with another $different gets a value of its own', ({ other }) => {
  const store = createGetOrCreateStore();
  const [value] = open(store, { args: ['small'] });
  expect(open(store, { args: ['small'], ...other })[0]).not.toBe(value);
});

test('the records 0 and -0 have values of their own', () => {
  const store = createGetOrCreateStore();
  expect(open(store, { self: 0 })[0]).not.toBe(open(store, { self: -0 })[0]);
});

test('the arguments are compared by the functions of their parameters', () => {
  const store = createGetOrCreateStore();
  const load = (ids: ReadonlyArray<number>) =>
    store.findOrConstruct(
      null,
      'Root.terms',
      [ids],
      [equalArray(Object.is) as (a: unknown, b: unknown) => boolean],
      () => [{}, () => {}],
    )[0];
  const terms = load([26, 27]);
  expect(load([26, 27])).toBe(terms);
  expect(load([27, 26])).not.toBe(terms);
});

test('an unused value is kept for the given time after its last use', () => {
  const store = createGetOrCreateStore({ keepUnusedForMs: 30_000 });
  const [value, close] = open(store);
  close();
  vi.advanceTimersByTime(29_999);
  const [again, closeAgain] = open(store);
  expect(again).toBe(value);

  vi.advanceTimersByTime(30_000);
  closeAgain();
  vi.advanceTimersByTime(29_999);
  expect(log).toEqual([]);
  vi.advanceTimersByTime(1);
  expect(log).toEqual(['clean up President.Card']);
  expect(open(store)[0]).not.toBe(value);
});

test('what only a kept value used is cleaned up together with it', () => {
  const store = createGetOrCreateStore({ keepUnusedForMs: 30_000 });
  const [, endFunFact] = open(store, { name: 'President.funFact' });
  const cleanUpCard = () => {
    log.push('clean up President.Card');
    endFunFact();
  };
  open(store, { construct: () => [{}, cleanUpCard] })[1]();
  vi.advanceTimersByTime(30_000);
  expect(log).toEqual([
    'clean up President.Card',
    'clean up President.funFact',
  ]);
});

test('a value stays for the given time after a page used it, also if a kept value ends its last use', () => {
  const store = createGetOrCreateStore({ keepUnusedForMs: 30_000 });
  const [, endCard] = open(store);
  const gallery = { name: 'Root.GalleryPage' };
  open(store, { ...gallery, construct: () => [{}, endCard] })[1]();
  vi.advanceTimersByTime(29_900);
  open(store)[1]();

  vi.advanceTimersByTime(29_999);
  expect(log).toEqual([]);
  vi.advanceTimersByTime(1);
  expect(log).toEqual(['clean up President.Card']);
});

test('a store that keeps unused values forever starts no timer', () => {
  const store = createGetOrCreateStore({ keepUnusedForMs: Infinity });
  const [value, close] = open(store);
  close();
  expect(vi.getTimerCount()).toBe(0);
  expect(open(store)[0]).toBe(value);
});

test('a time that is too long for a timer does not end at once', () => {
  const store = createGetOrCreateStore({ keepUnusedForMs: 2 ** 31 });
  open(store)[1]();
  vi.advanceTimersByTime(1000);
  expect(log).toEqual([]);
});

test('a value whose construction throws is constructed again', () => {
  const store = createGetOrCreateStore();
  const construct = () => {
    throw new Error('no portrait');
  };
  expect(() => open(store, { construct })).toThrow('no portrait');

  const [, close] = open(store);
  close();
  expect(log).toEqual(['clean up President.Card']);
});

test('a cleanup that throws does not change how long other values are kept', () => {
  const store = createGetOrCreateStore({ keepUnusedForMs: 30_000 });
  const cleanup = () => {
    throw new Error('no cleanup');
  };
  open(store, { construct: () => [null, cleanup] })[1]();
  expect(() => vi.advanceTimersByTime(30_000)).toThrow('no cleanup');

  open(store)[1]();
  expect(log).toEqual([]);
});

test('a page keeps the values of its store after the app replaced the store', () => {
  const [value, close] = open(createGetOrCreateStore());
  const [other, closeOther] = open(createGetOrCreateStore());
  expect(other).not.toBe(value);
  close();
  expect(log).toHaveLength(1);
  closeOther();
  expect(log).toHaveLength(2);
});

// The fields of a president. Each uses the fields in its list.
const fields = {
  funFact: [],
  portrait: [],
  Card: ['funFact', 'portrait'],
  Gallery: ['Card', 'funFact'],
} as const;
type Name = keyof typeof fields;
const names = Object.keys(fields) as ReadonlyArray<Name>;

/** Returns `name` and all that it uses, directly or through another field. */
const withUsed = (name: Name): ReadonlyArray<Name> => [
  name,
  ...fields[name].flatMap(withUsed),
];

/** Returns the same numbers from 0 to `limit - 1` for the same `seed`. */
function createRandom(seed: number): (limit: number) => number {
  let state = seed;
  return (limit) => {
    state = (state * 48_271) % 2_147_483_647;
    return state % limit;
  };
}

type Page = {
  readonly self: string;
  readonly name: Name;
  readonly close: () => void;
  closedAt: number | null;
};

// The model has no counts and no timers. A value exists if a page that is open,
// or that closed a short time ago, uses it directly or through another value.
test.each([0, 3])(
  'random pages with values that are kept for %i ms agree with a model',
  (keepUnusedForMs) => {
    for (let seed = 1; seed <= 20; seed++) {
      const random = createRandom(seed);
      const store = createGetOrCreateStore({ keepUnusedForMs });
      const existing = new Set<string>();
      const use = (self: string, name: Name): (() => void) =>
        open(store, {
          self,
          name,
          construct: () => {
            const ends = fields[name].map((used) => use(self, used));
            const key = `${self} ${name}`;
            expect(existing.has(key)).toBe(false);
            existing.add(key);
            return [
              null,
              () => {
                expect(existing.delete(key)).toBe(true);
                ends.forEach((end) => end());
              },
            ];
          },
        })[1];

      const pages: Array<Page> = [];
      let now = 0;
      for (let step = 0; step < 200; step++) {
        const action = random(3);
        const openPages = pages.filter(({ closedAt }) => closedAt == null);
        if (action === 0) {
          const self = `president ${random(2)}`;
          const name = names[random(names.length)]!;
          pages.push({ self, name, close: use(self, name), closedAt: null });
        } else if (action === 1 && openPages.length > 0) {
          const page = openPages[random(openPages.length)]!;
          page.close();
          page.closedAt = now;
        } else {
          now++;
          vi.advanceTimersByTime(1);
        }
        const expected = pages
          .filter(
            ({ closedAt }) =>
              closedAt == null || now < closedAt + keepUnusedForMs,
          )
          .flatMap(({ self, name }) =>
            withUsed(name).map((used) => `${self} ${used}`),
          );
        expect(existing).toEqual(new Set(expected));
      }
    }
  },
);
