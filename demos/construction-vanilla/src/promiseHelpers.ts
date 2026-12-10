// A copy of demos/construction/src/promiseHelpers.ts, so this demo imports nothing from that one, with
// `mergedSelectionSetOfNullablePromiseWrapper` and `readerSelectionSetOfNullablePromiseWrapper` copied from
// demos/construction/src/HomePage.tsx. The `mergedSelectionSet` and `readerSelectionSet` functions of the `to User`
// fields, the PromiseWrapper helpers the construction sketch assumes, and a fake fetch. They depend on PromiseWrapper,
// not on executeEntrypoint: the runtime knows nothing about time. A `mergedSelectionSet` function and a
// `readerSelectionSet` function belong to the type of a value, not to a field.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  NOT_SET,
  type NotSet,
  type PromiseWrapper,
  transpose,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { log } from './log';

const noop = (): void => {};

/**
 * The `mergedSelectionSet` function of a field that leads to one record through a wrapper, where the record can be
 * null. The fields on the record are constructed when the wrapper resolves. The cleanup disposes them, and disposes
 * them on arrival when the record arrives after the cleanup ran.
 */
export const mergedSelectionSetOfNullablePromiseWrapper =
  <R>(wrapper: PromiseWrapper<R | null>) =>
  <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<PromiseWrapper<C | null>> =>
    // `as`: NOT_SET is private to the runtime, so `constructRecord` cannot return it.
    transpose<C | null>(
      mapPromiseWrapper(
        wrapper,
        (record): ItemCleanupPair<Exclude<C, NotSet> | null> =>
          record == null
            ? [null, noop]
            : (constructRecord(record) as ItemCleanupPair<Exclude<C, NotSet>>),
      ),
    );

/**
 * The `readerSelectionSet` function of such a field. A reader gets a wrapper of its object, or of null when the record
 * is null.
 */
export const readerSelectionSetOfNullablePromiseWrapper = <C, T extends object>(
  constructed: PromiseWrapper<C | null>,
  read: (constructedRecord: C) => T,
): PromiseWrapper<T | null> =>
  mapPromiseWrapper(constructed, (constructedRecord) =>
    constructedRecord == null ? null : read(constructedRecord),
  );

/**
 * A wrapper that settles as `wrapper` does, with `f` of its value. Pure: it starts nothing and owns nothing, so it has
 * no cleanup. A wrapper that already resolved maps to a resolved wrapper, so reading it does not suspend.
 */
export function mapPromiseWrapper<T, U>(
  wrapper: PromiseWrapper<T>,
  f: (value: T) => U,
): PromiseWrapper<U> {
  const result = wrapper.result;
  // `as Exclude<U, NotSet>`: NOT_SET is private to the runtime, so `f` cannot return it.
  if (result !== NOT_SET && result.kind === 'Ok') {
    return wrapResolvedValue<U>(f(result.value) as Exclude<U, NotSet>);
  }
  const mapped = wrapPromise<U>(
    wrapper.promise.then((value) => f(value) as Exclude<U, NotSet>),
  );
  if (result !== NOT_SET) {
    mapped.result = { kind: 'Err', error: result.error };
  }
  return mapped;
}

// Each request takes 500 to 2000 ms, so parallel requests finish at visibly different times.
const randomDelayMs = (): number => 500 + Math.random() * 1500;

type FakeUser = {
  readonly name: string;
  readonly avatarUrl: string;
  readonly bestFriendId: string | null;
  readonly friendIds: ReadonlyArray<string>;
};

function avatarDataUri(color: string, label: string): string {
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64">` +
    `<circle cx="32" cy="32" r="32" fill="${color}"/>` +
    `<text x="32" y="41" font-family="sans-serif" font-size="24" text-anchor="middle" fill="white">${label}</text>` +
    `</svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

const users: { readonly [id: string]: FakeUser } = {
  u1: {
    name: 'Sam',
    avatarUrl: avatarDataUri('#777777', 'u1'),
    bestFriendId: 'u2',
    friendIds: ['u3', 'u4', 'u5'],
  },
  u2: {
    name: 'Mia',
    avatarUrl: avatarDataUri('#2a7a4b', 'u2'),
    bestFriendId: null,
    friendIds: [],
  },
  u3: {
    name: 'Leo',
    avatarUrl: avatarDataUri('#2b5fa8', 'u3'),
    bestFriendId: null,
    friendIds: [],
  },
  u4: {
    name: 'Zoe',
    avatarUrl: avatarDataUri('#a8432b', 'u4'),
    bestFriendId: null,
    friendIds: [],
  },
  u5: {
    name: 'Ivy',
    avatarUrl: avatarDataUri('#7a2ba8', 'u5'),
    bestFriendId: null,
    friendIds: [],
  },
};

/** The signed-in user, whom `/user` returns. */
const CURRENT_USER_ID = 'u1';

function respond(url: string): FakeUser | null {
  if (url === '/user') {
    return users[CURRENT_USER_ID] ?? null;
  }
  const id = /^\/users\/([^/]+)$/.exec(url)?.[1];
  if (id !== undefined) {
    return users[id] ?? null;
  }
  throw new Error(`fetchDisposable: no fake response for ${url}`);
}

/**
 * Starts a fake request named `name` now. The wrapper resolves with `answer()` after a random delay, or rejects with what
 * `answer` throws. The log shows when each request starts and ends, so the request waterfall shows up in it. The
 * cleanup cancels the request if it has not ended; the wrapper of a cancelled request never settles.
 */
function fakeRequest<T>(
  name: string,
  answer: () => T,
): ItemCleanupPair<PromiseWrapper<T>> {
  log(`request ${name} start`);
  let ended = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const promise = new Promise<Exclude<T, NotSet>>((resolve, reject) => {
    timer = setTimeout(() => {
      ended = true;
      try {
        const body = answer() as Exclude<T, NotSet>;
        log(`request ${name} end`);
        resolve(body);
      } catch (error) {
        log(`request ${name} failed`);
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
        log(`request ${name} cancelled`);
      }
    },
  ];
}

/**
 * A fake fetch. It starts the request now and answers from an in-memory table after a random delay. The cleanup cancels the
 * request if it has not ended; the wrapper of a cancelled request never settles.
 */
export function fetchDisposable<T>(
  url: string,
): ItemCleanupPair<PromiseWrapper<T>> {
  // As with a real fetch's JSON, the caller states the body's type T.
  return fakeRequest<T>(url, function answer() {
    return respond(url) as T;
  });
}

/**
 * A fake image load. It starts loading the image at `url` now, and the wrapper resolves with `url` after a random delay,
 * once the image is loaded. The fake image server serves only the users' avatars; the log names an image by the user
 * whose avatar it is, since the data URI itself is too long to read.
 */
export function fetchImageDisposable(
  url: string,
): ItemCleanupPair<PromiseWrapper<string>> {
  const userId = Object.entries(users).find(
    ([, fakeUser]) => fakeUser.avatarUrl === url,
  )?.[0];
  return fakeRequest<string>(
    `image of ${userId ?? 'an unknown user'}`,
    function answer() {
      if (userId == null) {
        throw new Error('fetchImageDisposable: no fake image at that URL');
      }
      return url;
    },
  );
}
