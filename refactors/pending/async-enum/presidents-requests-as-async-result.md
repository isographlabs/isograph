# The facts of a president are `Async<Result<…>>`

This PR gives `President.funFact`, `President.birthplace` and `President.facts` of the presidents demo a type with `Async<Result<…>>`. Today each of them has no `to` and returns a `Request`, which is a cell of a `PromiseWrapper` with a function `retry` ([request.ts](../../../demos/presidents/src/data-layer/request.ts#L6-L9)).

## The fields

```iso
struct Facts {
  birthplace: String
  funFact: String
}
```

```ts
export const funFact = iso(`
  field President.funFact(
    cache: ResponseCache @global
  ) to Async<Result<String>> @disposable @description(
    "Each construction sends its own request, unless the fetch cache is on."
  )
`)(({ parameters: { cache }, self }) =>
  logLifetime(`President(${self}).funFact`, () => {
    const [wrapper, cancel] = cache.fetch<string>(`/fun-fact?id=${self}`);
    return [latestRecord(loaded(wrapper)), cancel];
  }),
);
```

`birthplace` has the same type, and `facts` has `to Async<Result<Facts>>`. `latestRecord` and `loaded` are the functions of [presidents-fields-as-async-result.md](../../past/async-enum/presidents-fields-as-async-result.md).

## The example

```tsx
export const RevealFunFact = iso(`
  field President.RevealFunFact => {
    loadFacts: fn() => {
      name
      funFact
      birthplace
    }
  }
`)(({ data }) => {
  return function RevealFunFactComponent() {
    const { loadFacts } = useCell(data);
    …
    <FunFact funFact={state.funFact} />
    …
  };
});

function FunFact({
  funFact,
}: {
  readonly funFact: ReadonlyCell<Async<Result<string>>>;
}) {
  const value = useCell(funFact);
  if (value.kind === 'Async.Pending') {
    return <p className="fun-fact-pending">Loading…</p>;
  }
  if (value.value.kind === 'Result.Err') {
    return <p>The fun fact did not load.</p>;
  }
  return <p>{value.value.value}</p>;
}
```

`funFact` has no object, so it is selected without a selection set, and its cell holds the record.

## What follows

- `TimelineRow.tsx` selects `facts { birthplace, funFact }` through a `match`, because `Facts` is a struct now.
- `request.ts`, `ReadRequest.tsx` and the `Suspense` elements and error boundaries around these reads go away.
- The field has no `retry`, and the section below has the options.

## Not decided

- "Try again" calls `retry` of the `Request` today ([RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx#L49), [TimelineRow.tsx](../../../demos/presidents/src/application/components/TimelineRow.tsx#L41)). A record of the type `Async<Result<String>>` has no such function. There are two options.
  - The button of `RevealFunFact` clears its state and calls `loadFacts` again, which constructs the fields again and sends new requests. `TimelineRow` selects `facts` directly and has no `fn` to call again, so its button goes away or the row gets a nested `fn`.
  - The three fields keep no `to` and return `{ latest: ReadonlyCell<Async<Result<T>>>, retry }`. Their type then declares no `Async`.
