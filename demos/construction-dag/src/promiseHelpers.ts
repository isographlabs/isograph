// The maps the fields return, the PromiseWrapper helpers the fields use, and a fake fetch. They depend on PromiseWrapper,
// not on loadEntrypoint: the runtime knows nothing about time. Each map belongs to the type of a value, not to a field.
// `Mappable`, `applyDirectly`, mapPromiseWrapper and chainDisposable are copied from the construction demo.
// mapPromiseWrapper is also the map of a PromiseWrapper that is never null: `f` runs on the value once it resolves.
import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import {
  NOT_SET,
  type NotSet,
  type PromiseWrapper,
  type Result,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { log } from './log.ts';

/**
 * What a field constructs: its value, and how a function of a record applies to that value. `R` is the record type the
 * function runs on. The result of `map` depends on `T`, which TypeScript cannot name per `map`, so it is `unknown`;
 * each reader's `data` type states it. `map` also accepts its own result as `value`, with a function of what the
 * earlier function returned.
 */
export type Mappable<V, R> = {
  readonly value: V;
  readonly map: <T>(value: V, getSelectionSet: (record: R) => T) => unknown;
};

/** The map of a value that is itself the record: `name {}` gives `{}`, and `HomePage {}` gives `{}`. */
export const applyDirectly = <V, T>(
  value: V,
  getSelectionSet: (record: V) => T,
): T => getSelectionSet(value);

/**
 * A wrapper that settles as `wrapper` does, with `f` of its value. Pure: it starts nothing and owns nothing, so it has
 * no cleanup. A wrapper that already resolved maps to a resolved wrapper.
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

/**
 * A wrapper that resolves with the values of `wrappers`, in order, once every one of them resolves, or rejects as the
 * first of them to reject does. Pure: it starts nothing and owns nothing, so it has no cleanup. If every wrapper already
 * resolved, the returned wrapper is resolved.
 */
export function allPromiseWrappers<
  const T extends ReadonlyArray<unknown>,
>(wrappers: {
  readonly [K in keyof T]: PromiseWrapper<T[K]>;
}): PromiseWrapper<T> {
  // A mapped tuple type does not expose the array methods; each element is a PromiseWrapper of some element of T.
  const list = wrappers as ReadonlyArray<PromiseWrapper<unknown>>;
  const results = list.map((wrapper) => wrapper.result);
  if (
    results.every(
      (result): result is Result<unknown, unknown> & { kind: 'Ok' } =>
        result !== NOT_SET && result.kind === 'Ok',
    )
  ) {
    return wrapResolvedValue<T>(
      results.map((result) => result.value) as unknown as Exclude<T, NotSet>,
    );
  }
  const all = wrapPromise<T>(
    Promise.all(list.map((wrapper) => wrapper.promise)) as unknown as Promise<
      Exclude<T, NotSet>
    >,
  );
  const error = results.find(
    (result): result is Result<unknown, unknown> & { kind: 'Err' } =>
      result !== NOT_SET && result.kind === 'Err',
  );
  if (error !== undefined) {
    all.result = { kind: 'Err', error: error.error };
  }
  return all;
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

/** The fake server's data. Prices are in US cents. */
const orders: { readonly [id: string]: unknown } = {
  o1: {
    customer: 'Sam',
    lines: [
      { productId: 'p1', quantity: 2 },
      { productId: 'p2', quantity: 1 },
      { productId: 'p3', quantity: 3 },
    ],
  },
};
const products: { readonly [id: string]: unknown } = {
  p1: { name: 'Keyboard', unitPriceCents: 4500 },
  p2: { name: 'Monitor', unitPriceCents: 19900 },
  p3: { name: 'Cable', unitPriceCents: 899 },
};
/** The price of one US dollar in each currency. */
const usdExchangeRates: { readonly [currency: string]: unknown } = {
  EUR: 0.92,
  GBP: 0.79,
};

function respond(url: string): unknown {
  const [, collection, id] = /^\/([^/]+)\/([^/]+)$/.exec(url) ?? [];
  const table =
    collection === 'orders'
      ? orders
      : collection === 'products'
        ? products
        : collection === 'usd-rates'
          ? usdExchangeRates
          : undefined;
  const body = id === undefined ? undefined : table?.[id];
  if (body === undefined) {
    throw new Error(`fetchDisposable: no fake response for ${url}`);
  }
  return body;
}

/**
 * A fake fetch. It starts the request now, logs when it starts and ends, and resolves with the answer from an in-memory
 * table after a random delay, or rejects if the table has no answer. The cleanup cancels the request if it has not
 * ended; the wrapper of a cancelled request never settles.
 */
export function fetchDisposable<T>(
  url: string,
): ItemCleanupPair<PromiseWrapper<T>> {
  log(`fetch ${url} start`);
  let ended = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const promise = new Promise<Exclude<T, NotSet>>((resolve, reject) => {
    timer = setTimeout(() => {
      ended = true;
      try {
        // As with a real fetch's JSON, the caller states the body's type T.
        const body = respond(url) as Exclude<T, NotSet>;
        log(`fetch ${url} end`);
        resolve(body);
      } catch (error) {
        log(`fetch ${url} failed`);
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
        log(`fetch ${url} cancelled`);
      }
    },
  ];
}
