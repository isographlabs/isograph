# The facts of a president are `Async<Result<…>>`

This PR gives `President.funFact`, `President.birthplace` and `President.facts` of the presidents demo a type with `Async<Result<…>>`.

## The fields

```iso
struct Facts @description("One response has both facts about a president.") {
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

`birthplace` has the same type, and `facts` has `to Async<Result<Facts>>`. `latestRecord` and `loaded` are the functions of [presidents-fields-as-async-result.md](./presidents-fields-as-async-result.md).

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
    const load = () => setState(loadFacts());
    …
    <FunFact funFact={state.funFact} onTryAgain={load} />
    …
  };
});

function FunFact({
  funFact,
  onTryAgain,
}: {
  readonly funFact: ReadonlyCell<Async<Result<string>>>;
  readonly onTryAgain: () => void;
}) {
  const value = useCell(funFact);
  if (value.kind === 'Async.Pending') {
    return <p className="fun-fact-pending">Loading…</p>;
  }
  if (value.value.kind === 'Result.Err') {
    return (
      <>
        <p>The fun fact did not load.</p>
        <button type="button" className="step" onClick={onTryAgain}>
          Try again
        </button>
      </>
    );
  }
  return <p>{value.value.value}</p>;
}
```

`funFact` has no object, so it is selected without a selection set, and its cell holds the record.

## What follows

- `TimelineRow.tsx` selects `facts { birthplace, funFact }` through a `match`, because `Facts` is a struct now.
- `request.ts`, `ReadRequest.tsx` and the `Suspense` elements and error boundaries around these reads go away.
- The fields have no `retry`. "Try again" in `RevealFunFact` calls `loadFacts` again, which constructs both fields again and sends new requests. The new state replaces the previous one, whose cleanup runs.
- `TimelineRow` selects `facts` directly and has no `fn` to call again, so it has no "Try again".
