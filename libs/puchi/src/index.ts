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

declare const sourceBrand: unique symbol;
export interface Source<T> {
  readonly [sourceBrand]: T;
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

declare const resultBrand: unique symbol;
export type Result<T> = { readonly [resultBrand]: true } & (
  | { readonly ok: true; readonly value: T }
  | { readonly ok: false; readonly error: unknown }
);

declare const errBrand: unique symbol;
export class Err extends Error {
  declare readonly [errBrand]: true;

  constructor(cause: unknown) {
    super('Puchi computation failed', { cause });
  }
}

export const FAILED: unique symbol = Symbol('puchi.failed');

// A computation records reads on its CallingNode. Subscribers can read final
// values without recording dependencies, and may write only after they return.
let executionContext: CallingNode | 'subscriber' | undefined;
let isWriteBatchOpen = false;

function strictEqual<T>(previous: T, next: T): boolean {
  return previous === next;
}

function requireOutsideComputationOrSubscriber(): void {
  if (executionContext !== undefined) {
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
  // During a batch, handle.value still holds the committed value. Compare
  // each set with the last accepted write, including pending writes.
  let lastAcceptedValue = initial;
  return Object.assign(
    () => {
      if (isWriteBatchOpen)
        throw new Error('A source cannot be read inside a write batch.');
      return executionContext === undefined || executionContext === 'subscriber'
        ? handle.value
        : readSource(executionContext, handle);
    },
    {
      set(value: T) {
        requireOutsideComputationOrSubscriber();
        if (!equal(lastAcceptedValue, value)) {
          lastAcceptedValue = value;
          writeSource(handle, value);
        }
      },
    },
  ) as Source<T>;
}

export function batch<T>(fn: () => T): T {
  requireOutsideComputationOrSubscriber();
  startWriteBatch();
  isWriteBatchOpen = true;
  try {
    return fn();
  } finally {
    // endWriteBatch calls subscribers, which can read the committed values.
    isWriteBatchOpen = false;
    endWriteBatch();
  }
}

function createResultNode<T>(
  compute: Compute<T>,
  equal: Equal<T>,
): DerivedNode<Result<T>> {
  return createDerivedNode<Result<T>>((caller, previous) => {
    // A nested derived read can enter another computation. Restore its caller
    // in finally so subsequent reads still belong to the outer computation.
    const previousContext = executionContext;
    executionContext = caller;
    try {
      const value = compute(previous?.ok === true ? previous.value : undefined);
      return previous?.ok === true && equal(previous.value, value)
        ? previous
        : ({ ok: true, value } as Result<T>);
    } catch (error) {
      return previous?.ok === false && previous.error === error
        ? previous
        : ({ ok: false, error } as Result<T>);
    } finally {
      executionContext = previousContext;
    }
  });
}

function valueOrThrow<T>(result: Result<T>): T {
  if (!result.ok) throw result.error;
  return result.value;
}

function callHandlerAndForwardErrors(
  handler: () => unknown,
  onError: (error: unknown) => void,
): void {
  try {
    const result = handler();
    if (
      ((typeof result === 'object' && result != null) ||
        typeof result === 'function') &&
      'then' in result
    ) {
      // Notification finishes synchronously. Forward a later rejection to
      // onError even though the caller doesn't await the handler's result.
      void Promise.resolve(result).catch(onError);
    }
  } catch (error) {
    onError(error);
  }
}

function logError(error: unknown): void {
  console.error(error);
}

function createDerivedReader<Stored, T>(
  handle: DerivedNode<Stored>,
  toPublicValue: (stored: Stored) => T,
): Derived<T> {
  function read(): T {
    if (isWriteBatchOpen)
      throw new Error('A derived value cannot be read inside a write batch.');
    const value =
      executionContext === undefined || executionContext === 'subscriber'
        ? readDerivedOutsideComputation(handle)
        : readDerived(executionContext, handle);
    return toPublicValue(value);
  }

  function listen(listener: Listener<T>, onError: ErrorHandler): () => void {
    requireOutsideComputationOrSubscriber();
    if (isWriteBatchOpen)
      throw new Error('A subscription cannot start inside a write batch.');
    // Deliver errors after Pico finishes the flush so one listener's error
    // handler runs independently of the remaining subscribers.
    const reportListenerError = (error: unknown) => {
      queueMicrotask(() =>
        callHandlerAndForwardErrors(() => onError(error), logError),
      );
    };
    let retain: Retain<Stored> | undefined = retainDerivedNode(
      handle,
      (stored) => {
        const previousContext = executionContext;
        executionContext = 'subscriber';
        try {
          callHandlerAndForwardErrors(
            () => listener(toPublicValue(stored)),
            reportListenerError,
          );
        } finally {
          executionContext = previousContext;
        }
      },
    );
    return () => {
      if (retain !== undefined) {
        requireOutsideComputationOrSubscriber();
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
  return createDerivedReader(createResultNode(compute, equal), valueOrThrow);
}

export function derivedResult<T>(
  compute: Compute<T>,
  equal: Equal<T> = strictEqual,
): Derived<Result<T>> {
  return createDerivedReader(createResultNode(compute, equal), identity);
}

function createDerivedWithFallback<T, F>(
  compute: Compute<T>,
  equal: Equal<T>,
  fallback: (cause: unknown) => F,
): Derived<T | F> {
  const result = createResultNode(compute, equal);
  const handle = createDerivedNode((caller) => {
    const state = readDerived(caller, result);
    return state.ok ? state.value : fallback(state.error);
  });
  return createDerivedReader(handle, identity);
}

export function derivedOrNull<T>(
  compute: Compute<T>,
  equal: Equal<T> = strictEqual,
): Derived<T | null> {
  return createDerivedWithFallback(compute, equal, () => null);
}

export function derivedOrError<T>(
  compute: Compute<T>,
  equal: Equal<T> = strictEqual,
): Derived<T | Err> {
  return createDerivedWithFallback(compute, equal, (error) => new Err(error));
}

export function derivedOrSymbol<T>(
  compute: Compute<T>,
  equal: Equal<T> = strictEqual,
): Derived<T | typeof FAILED> {
  return createDerivedWithFallback<T, typeof FAILED>(
    compute,
    equal,
    () => FAILED,
  );
}

export function subscribe<T>(
  node: Source<T> | Derived<T>,
  listener: Listener<T>,
  onError: ErrorHandler = logError,
): () => void {
  const observed = observe in node ? node : derived(node);
  return observed[observe](listener, onError);
}
