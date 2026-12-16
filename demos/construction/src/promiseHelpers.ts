// The PromiseWrapper helpers the fields use, the `mergedSelectionSet` and
// `readerSelectionSet` functions of the value types the fields lead to their
// records through, and a fake fetch. They depend on PromiseWrapper, not on
// executeEntrypoint: the runtime knows nothing about time.
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  type PromiseWrapper,
  transpose,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { log } from './log';

/**
 * A wrapper that settles as `wrapper` does, with `f` of its value. Pure: it
 * starts nothing and owns nothing, so it has no cleanup. A wrapper that already
 * resolved maps to a resolved wrapper, so reading it does not suspend.
 */
export function mapPromiseWrapper<T, U>(
  wrapper: PromiseWrapper<T>,
  f: (value: T) => U,
): PromiseWrapper<U> {
  const result = wrapper.result;
  if (result != null && result.kind === 'Ok') {
    return wrapResolvedValue<U>(f(result.value));
  }
  const mapped = wrapPromise<U>(wrapper.promise.then((value) => f(value)));
  if (result != null) {
    mapped.result = { kind: 'Err', error: result.error };
  }
  return mapped;
}

const noop = (): void => {};

/**
 * The `mergedSelectionSet` function of a field that leads to one record through
 * a wrapper, where the record can be null. The fields on the record are
 * constructed when the wrapper resolves. The cleanup disposes them, and
 * disposes them on arrival when the record arrives after the cleanup ran.
 */
export const mergedSelectionSetOfNullablePromiseWrapper =
  <R>(wrapper: PromiseWrapper<R | null>) =>
  <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<PromiseWrapper<C | null>> =>
    transpose(
      mapPromiseWrapper(
        wrapper,
        (record): ItemCleanupPair<C | null> =>
          record == null ? [null, noop] : constructRecord(record),
      ),
    );

/**
 * The `readerSelectionSet` function of such a field. A reader gets a wrapper of
 * its object, or of null when the record is null.
 */
export const readerSelectionSetOfNullablePromiseWrapper = <C, T extends object>(
  constructed: PromiseWrapper<C | null>,
  read: (constructedRecord: C) => T,
): PromiseWrapper<T | null> =>
  mapPromiseWrapper(constructed, (constructedRecord) =>
    constructedRecord == null ? null : read(constructedRecord),
  );

/**
 * The `mergedSelectionSet` function of a field that leads to a list of records,
 * each through a wrapper of its own, where a record can be null.
 */
export const mergedSelectionSetOfListOfNullablePromiseWrappers =
  <R>(list: ReadonlyArray<PromiseWrapper<R | null>>) =>
  <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<ReadonlyArray<PromiseWrapper<C | null>>> =>
    joinCleanups(
      ...list.map((wrapper) =>
        mergedSelectionSetOfNullablePromiseWrapper(wrapper)(constructRecord),
      ),
    );

/**
 * The `readerSelectionSet` function of such a field. A reader gets a list with
 * one wrapper per record, of its object or of null.
 */
export const readerSelectionSetOfListOfNullablePromiseWrappers = <
  C,
  T extends object,
>(
  constructed: ReadonlyArray<PromiseWrapper<C | null>>,
  read: (constructedRecord: C) => T,
): ReadonlyArray<PromiseWrapper<T | null>> =>
  constructed.map((wrapper) =>
    readerSelectionSetOfNullablePromiseWrapper(wrapper, read),
  );

// Each request takes 500 to 2000 ms.
const randomDelayMs = (): number => 500 + Math.random() * 1500;

type FakePresident = {
  readonly number: number;
  readonly name: string;
  readonly yearsInOffice: string;
  readonly othersOnMountRushmore: ReadonlyArray<number>;
};

/** The number of Thomas Jefferson, whom `/featured-president` returns. */
const featuredPresidentNumber = 3;

/**
 * The presidents that the tabs request, not every president. Mount Rushmore
 * shows Washington, Jefferson, Lincoln and Theodore Roosevelt. No president has
 * the number 0, which is the number that `predecessor` requests on George
 * Washington's record, so `/presidents/0` answers null.
 */
const presidents: ReadonlyArray<FakePresident> = [
  {
    number: 1,
    name: 'George Washington',
    yearsInOffice: '1789-1797',
    othersOnMountRushmore: [3, 16, 26],
  },
  {
    number: 2,
    name: 'John Adams',
    yearsInOffice: '1797-1801',
    othersOnMountRushmore: [],
  },
  {
    number: 3,
    name: 'Thomas Jefferson',
    yearsInOffice: '1801-1809',
    othersOnMountRushmore: [1, 16, 26],
  },
  {
    number: 15,
    name: 'James Buchanan',
    yearsInOffice: '1857-1861',
    othersOnMountRushmore: [],
  },
  {
    number: 16,
    name: 'Abraham Lincoln',
    yearsInOffice: '1861-1865',
    othersOnMountRushmore: [1, 3, 26],
  },
  {
    number: 25,
    name: 'William McKinley',
    yearsInOffice: '1897-1901',
    othersOnMountRushmore: [],
  },
  {
    number: 26,
    name: 'Theodore Roosevelt',
    yearsInOffice: '1901-1909',
    othersOnMountRushmore: [1, 3, 16],
  },
];

const presidentWithNumber = (number: number): FakePresident | null =>
  presidents.find((president) => president.number === number) ?? null;

/** `/presidents/:number` answers null when the table has no such president. */
function respond(url: string): FakePresident | null {
  if (url === '/featured-president') {
    return presidentWithNumber(featuredPresidentNumber);
  }
  if (url.startsWith('/presidents/')) {
    return presidentWithNumber(Number(url.slice('/presidents/'.length)));
  }
  throw new Error(`fetchDisposable: no fake response for ${url}`);
}

/**
 * Starts a fake request named `name` now. The wrapper resolves with `answer()`
 * after a random delay, or rejects with what `answer` throws. The log shows
 * when each request starts and ends, so the request waterfall shows up in it.
 * The cleanup cancels the request if it has not ended; the wrapper of a
 * cancelled request never settles.
 */
function fakeRequest<T>(
  name: string,
  answer: () => T,
): ItemCleanupPair<PromiseWrapper<T>> {
  log('request-start', name);
  let ended = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const promise = new Promise<T>((resolve, reject) => {
    timer = setTimeout(() => {
      ended = true;
      try {
        const body = answer() as T;
        log('request-end', name);
        resolve(body);
      } catch (error) {
        log('request-failed', name);
        reject(error);
      }
    }, randomDelayMs());
  });
  return [
    wrapPromise<T>(promise),
    function cancel() {
      clearTimeout(timer);
      if (!ended) {
        ended = true;
        log('request-cancelled', name);
      }
    },
  ];
}

/**
 * A fake fetch. It starts the request now and answers from an in-memory table
 * after a random delay. The cleanup cancels the request if it has not ended;
 * the wrapper of a cancelled request never settles.
 */
export function fetchDisposable<T>(
  url: string,
): ItemCleanupPair<PromiseWrapper<T>> {
  // As with a real fetch's JSON, the caller states the body's type T.
  return fakeRequest<T>(url, function answer() {
    return respond(url) as T;
  });
}
