// A copy of demos/construction/src/promiseHelpers.ts, so this demo imports nothing from that one.
// The PromiseWrapper helpers the construction sketch assumes, and a fake fetch. They depend on PromiseWrapper, not on
// loadEntrypoint: the runtime knows nothing about time.
import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import {
  NOT_SET,
  type NotSet,
  type PromiseWrapper,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { log } from './log';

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

/** Where a `chainDisposable` cleanup stands. */
type ChainStatus =
  /** `first` has not resolved, and the cleanup has not run. */
  | { readonly kind: 'Waiting' }
  /** `next` ran, and the cleanup has not run. */
  | { readonly kind: 'Started'; readonly cleanup: CleanupFn }
  /** The cleanup ran. */
  | { readonly kind: 'Disposed' };

/**
 * Starts `next` with `first`'s value once `first` resolves, and never after the returned cleanup ran. The returned
 * wrapper settles as the wrapper `next` returns does, or with `first`'s error. The returned cleanup disposes what `next`
 * made. A second call throws: it means two owners dispose the same item, which is a bug in the caller.
 */
export function chainDisposable<T, U>(
  first: PromiseWrapper<T>,
  next: (value: T) => ItemCleanupPair<PromiseWrapper<U>>,
): ItemCleanupPair<PromiseWrapper<U>> {
  let status: ChainStatus = { kind: 'Waiting' };
  const start = (value: T): PromiseWrapper<U> => {
    const [inner, cleanup] = next(value);
    status = { kind: 'Started', cleanup };
    return inner;
  };
  const dispose = (): void => {
    switch (status.kind) {
      case 'Waiting':
        status = { kind: 'Disposed' };
        return;
      case 'Started': {
        const cleanup = status.cleanup;
        status = { kind: 'Disposed' };
        cleanup();
        return;
      }
      case 'Disposed':
        throw new Error(
          'A chainDisposable cleanup should only be called once.',
        );
    }
  };

  const firstResult = first.result;
  if (firstResult !== NOT_SET && firstResult.kind === 'Ok') {
    // `first` already resolved: `next` starts now, so the chained wrapper is the one `next` returns.
    return [start(firstResult.value), dispose];
  }
  const chained = wrapPromise<U>(
    first.promise.then((value) => {
      if (status.kind === 'Disposed') {
        // The cleanup ran before `first` resolved. `next` never starts, and the owner no longer reads this wrapper,
        // so it never settles.
        return new Promise<Exclude<U, NotSet>>(() => {});
      }
      return start(value).promise;
    }),
  );
  if (firstResult !== NOT_SET) {
    chained.result = { kind: 'Err', error: firstResult.error };
  }
  return [chained, dispose];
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
    () => {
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
  return fakeRequest<T>(url, () => respond(url) as T);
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
  return fakeRequest<string>(`image of ${userId ?? 'an unknown user'}`, () => {
    if (userId == null) {
      throw new Error('fetchImageDisposable: no fake image at that URL');
    }
    return url;
  });
}
