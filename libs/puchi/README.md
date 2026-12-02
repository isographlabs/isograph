---
slug: /puchi
---

# `@isograph/puchi`

Puchi wraps `@isograph/pico-js` with callable sources and derived values. A derived computation records the sources and derived values it reads. The caller never passes a node to a read.

Isograph publishes main builds under the `main` npm tag. A release tag publishes the stable version.

```sh
npm install @isograph/puchi@main
```

```ts
const price = source(10);
const quantity = source(2);
const total = derived(() => price() * quantity());

const totals: number[] = [];
const stop = subscribe(total, (value) => totals.push(value));
total(); // 20

batch(() => {
  price.set(12);
  quantity.set(3);
});
total(); // 36
totals; // [36]
stop();
```

A subscription can observe a source or a derived value. Subscribing to a derived value keeps it cached. Its listener runs when the value changes. Subscribing does not call the listener with the initial value. Calling the returned function releases the subscription, and calling it again has no effect.

`batch(fn)` returns the result of `fn`. Inside the body, you can write sources and stop subscriptions. Reading a signal, subscribing, or opening another batch throws. Puchi commits the writes and calls subscribers before returning. If the body throws, Puchi commits the preceding writes and rethrows. Keep the body synchronous. With an async function, the batch closes when the function first returns its promise. Writes after an `await` are separate updates. A computation or subscriber can read other nodes but cannot write, change subscriptions, or start a batch.

## Equality

Sources and derived values compare successive values with `===` by default. A source can take an equality function as its second argument. Each `set` compares its argument with the last value the source accepted, including earlier writes in the same batch. When the comparison returns true, the source keeps that value and skips the write. A derived value can take an equality function in the same position. An equal result keeps its previous identity and skips notifications to dependents. These comparisons assume that code leaves previously stored objects unchanged.

```ts
const point = source({ x: 1, y: 2 }, (a, b) => a.x === b.x && a.y === b.y);
const x = derived(
  () => ({ value: point().x }),
  (a, b) => a.value === b.value,
);
```

A computation can receive its previous successful result, as in `derived<number>((previous) => Math.max(previous ?? 0, price()))`, while Pico still has that result cached. It receives `undefined` on its first run, after a failed run, and after Pico disposes its cached value. Computations and equality functions run synchronously. Reads before a throw remain dependencies, so changing one of those inputs can make a failed computation succeed on its next run.

## Errors

`derived(fn)` catches an exception inside Pico. Reading the derived value rethrows the original exception to the reader. If a second Puchi computation reads that value, the second computation can catch the exception itself or use one of these constructors.

- `derivedOrNull(fn)` returns `T | null` and returns `null` when `fn` throws.
- `derivedOrError(fn)` returns `T | Err`. An `Err` is an `Error` whose `cause` holds the original thrown value.
- `derivedResult(fn)` returns `{ ok: true, value: T }` or `{ ok: false, error: unknown }`. The tag distinguishes a failure even when a successful computation can return `null`, an error or a symbol.
- `derivedOrSymbol(fn)` returns `T | typeof FAILED`. The exported symbol `FAILED` identifies a failure.

```ts
const text = source('broken');
const count = derivedResult(() => {
  const n = Number(text());
  if (!Number.isFinite(n)) throw new RangeError('Expected a number');
  return n;
});

const first = count();
if (!first.ok) console.error(first.error);
text.set('3');
const next = count();
if (next.ok) console.log(next.value); // 3
```

`subscribe(node, listener, onError)` calls `onError` in a microtask if the listener throws or returns a rejected promise. Subscribing to a throwing `derived` sends a new computation failure to the same handler. Other subscribers continue to run. The default handler logs the error with `console.error`. If a custom error handler throws or rejects, Puchi logs that error too.
