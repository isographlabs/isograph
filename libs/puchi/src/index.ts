import {
  createDerivedNode,
  createSourceNode,
  endWriteBatch,
  readDerived,
  readDerivedOutsideComputation,
  readSource,
  releaseRetain,
  retainDerivedNode,
  startWriteBatch,
  writeSource,
  type CallingNode,
  type DerivedNode,
  type Retain,
} from '@isograph/pico-js';

export type Equal<T> = (previous: T, next: T) => boolean;
type Compute<T> = (previous: T | undefined) => T;
type Listener<T> = (value: T) => unknown;
type ErrorHandler = (error: unknown) => unknown;

export interface Source<T> {
  (): T;
  readonly set: (value: T) => void;
}

const observe = Symbol('puchi.subscribe');
export interface Derived<T> {
  (): T;
  readonly [observe]: (
    listener: Listener<T>,
    onError: ErrorHandler,
  ) => () => void;
}

export type Result<T> =
  | { readonly ok: true; readonly value: T }
  | { readonly ok: false; readonly error: unknown };

export class Err extends Error {
  constructor(cause: unknown) {
    super('Puchi computation failed', { cause });
  }
}

export const FAILED: unique symbol = Symbol('puchi.failed');

let current: CallingNode | 'subscriber' | undefined;
let batchDepth = 0;

function strictEqual<T>(previous: T, next: T): boolean {
  return previous === next;
}

function requireOutsideCallback(): void {
  if (current !== undefined) {
    throw new Error(
      'This operation cannot run inside a computation or subscriber.',
    );
  }
}

export function source<T>(
  initial: T,
  equal: Equal<T> = strictEqual,
): Source<T> {
  const handle = createSourceNode(initial);
  return Object.assign(
    () =>
      current === undefined || current === 'subscriber'
        ? handle.value
        : readSource(current, handle),
    {
      set(value: T) {
        requireOutsideCallback();
        if (!equal(handle.value, value)) writeSource(handle, value);
      },
    },
  );
}

export function batch<T>(fn: () => T): T {
  requireOutsideCallback();
  startWriteBatch();
  batchDepth++;
  try {
    return fn();
  } finally {
    batchDepth--;
    endWriteBatch();
  }
}

function computeResult<T>(
  compute: Compute<T>,
  equal: Equal<T>,
): DerivedNode<Result<T>> {
  return createDerivedNode<Result<T>>((caller, previous) => {
    const saved = current;
    current = caller;
    try {
      const value = compute(previous?.ok ? previous.value : undefined);
      return previous?.ok && equal(previous.value, value)
        ? previous
        : { ok: true, value };
    } catch (error) {
      return previous?.ok === false && previous.error === error
        ? previous
        : { ok: false, error };
    } finally {
      current = saved;
    }
  });
}

function unwrap<T>(result: Result<T>): T {
  if (!result.ok) throw result.error;
  return result.value;
}

function callHandler(
  handler: () => unknown,
  onError: (error: unknown) => void,
): void {
  try {
    const result = handler();
    if (
      ((typeof result === 'object' && result !== null) ||
        typeof result === 'function') &&
      'then' in result
    ) {
      void Promise.resolve(result).catch(onError);
    }
  } catch (error) {
    onError(error);
  }
}

function logError(error: unknown): void {
  console.error(error);
}

function readable<Stored, T>(
  handle: DerivedNode<Stored>,
  valueOf: (stored: Stored) => T,
): Derived<T> {
  function read(): T {
    if (batchDepth !== 0)
      throw new Error('A derived value cannot be read inside a write batch.');
    const value =
      current === undefined || current === 'subscriber'
        ? readDerivedOutsideComputation(handle)
        : readDerived(current, handle);
    return valueOf(value);
  }

  function listen(listener: Listener<T>, onError: ErrorHandler): () => void {
    requireOutsideCallback();
    if (batchDepth !== 0)
      throw new Error('A subscription cannot start inside a write batch.');
    const report = (error: unknown) => {
      queueMicrotask(() => callHandler(() => onError(error), logError));
    };
    let retain: Retain<Stored> | undefined = retainDerivedNode(
      handle,
      (stored) => {
        const saved = current;
        current = 'subscriber';
        try {
          callHandler(() => listener(valueOf(stored)), report);
        } finally {
          current = saved;
        }
      },
    );
    return () => {
      if (retain !== undefined) {
        requireOutsideCallback();
        releaseRetain(retain);
        retain = undefined;
      }
    };
  }
  return Object.assign(read, { [observe]: listen });
}

function identity<T>(value: T): T {
  return value;
}

export function derived<T>(
  compute: Compute<T>,
  equal: Equal<T> = strictEqual,
): Derived<T> {
  return readable(computeResult(compute, equal), unwrap);
}

export function derivedResult<T>(
  compute: Compute<T>,
  equal: Equal<T> = strictEqual,
): Derived<Result<T>> {
  return readable(computeResult(compute, equal), identity);
}

function withFallback<T, F>(
  compute: Compute<T>,
  equal: Equal<T>,
  fallback: (cause: unknown) => F,
): Derived<T | F> {
  const result = computeResult(compute, equal);
  const handle = createDerivedNode((caller) => {
    const state = readDerived(caller, result);
    return state.ok ? state.value : fallback(state.error);
  });
  return readable(handle, identity);
}

export function derivedOrNull<T>(
  compute: Compute<T>,
  equal: Equal<T> = strictEqual,
): Derived<T | null> {
  return withFallback(compute, equal, () => null);
}

export function derivedOrError<T>(
  compute: Compute<T>,
  equal: Equal<T> = strictEqual,
): Derived<T | Err> {
  return withFallback(compute, equal, (error) => new Err(error));
}

export function derivedOrSymbol<T>(
  compute: Compute<T>,
  equal: Equal<T> = strictEqual,
): Derived<T | typeof FAILED> {
  return withFallback<T, typeof FAILED>(compute, equal, () => FAILED);
}

export function subscribe<T>(
  node: Source<T> | Derived<T>,
  listener: Listener<T>,
  onError: ErrorHandler = logError,
): () => void {
  const observed = observe in node ? node : derived(node);
  return observed[observe](listener, onError);
}
