# Mutations without a store

This document was written before [runtime-stores.md](runtime-stores.md) was agreed. Nothing in it is approved, and it has to be written again after the stores. These parts are overtaken:

- i2 will have a normalized store, the Pico store. The recommendation to leave one to a GraphQL plugin, and the cost that option 5 states for an application, no longer hold.
- With the Pico store, a component receives new data without a remount, because `data` is a cell and the store replaces its object.
- `self` is the ID and holds no data. The fields that read `self.name` or put `refetch` on `self` do not work.
- The code uses `get`, `noSelectionSet` and `loadable`. `get` is now `getUnsafe`, `noSelectionSet` is gone, and `loadable` is `fn() =>`.

What stays open is how an application names the requests to repeat after a mutation, above all for lists.

An application talks to a REST server. A user changes something with a `POST`. How does every component that shows the changed data get the new data, when i2 has no store?

In short:

- TanStack Query keeps a map from a request to its latest response, shared by all components. A mutation posts and then refetches the requests it may have affected. i2 can do the same with a map from a request to a shared [`Cell`](runtime-stores.md). The compiler and the executor do not change.
- That map is only half of it. A field that receives a new response must also deliver it to the fields selected under it. It can construct them again, which is simple and remounts their components. Or it can keep them and pass the new record through a cell, which remounts nothing and makes readers call `useCell`.
- "A store or cells" is therefore two choices: what a shared entry is keyed by, a request or a record, and whether a new response constructs fields again or passes through a cell.

## The example

A page shows the 26th term and the terms of every president whose name contains "Roosevelt".

```ts
export const SearchPage = iso(`
  field Root.SearchPage(termNumber: TermNumber, text: String) => {
    term(termNumber) {
      number
      president { name, tabTitle, ZoomablePortrait, RenameForm }
    }
    termsNamed(text) { number, Card }
  }
`)(({ data }) => …);
```

```text
GET  /terms/26                  one term, with its president
GET  /terms?name=Roosevelt      a list of terms
POST /presidents/<id>/name      { "name": "Teddy" }
```

After the user renames Theodore Roosevelt to Teddy, the heading, the browser tab and the form must show the new name, and his row must leave the list. A rename in the other direction adds a row. The server decides which rows match.

## What TanStack Query does

- Each query has a key, such as `['terms', 26]`. Every component that uses the key [shares one cache entry](https://tanstack.com/query/latest/docs/framework/react/guides/caching), and all of them update when its data changes.
- `useMutation` runs the `POST` and tracks whether it is pending or failed. Its callbacks [update the cache](https://tanstack.com/query/latest/docs/framework/react/guides/invalidations-from-mutations).
- `invalidateQueries({ queryKey: ['terms'] })` marks every key with that prefix as stale and [refetches the ones that are being rendered](https://tanstack.com/query/latest/docs/framework/react/guides/query-invalidation). The old data stays visible until the new data arrives.
- `setQueryData` writes [the response of the mutation](https://tanstack.com/query/latest/docs/framework/react/guides/updates-from-mutation-responses) into an entry, which saves a request.
- An [optimistic update](https://tanstack.com/query/latest/docs/framework/react/guides/optimistic-updates) cancels the refetches in flight, saves the old data, writes the expected data, restores the old data if the `POST` fails, and refetches in either case. When only one place shows the change, the documentation recommends rendering the submitted values there and leaving the cache alone.
- An entry that no component uses is [deleted after five minutes](https://tanstack.com/query/latest/docs/framework/react/guides/important-defaults).
- When a refetch returns equal JSON, the entry [keeps the same object](https://tanstack.com/query/latest/docs/framework/react/guides/important-defaults), so nothing renders again.

All of these need the shared cache except running the `POST` and rendering the submitted values in one place.

The cache is not normalized. Theodore Roosevelt is stored once under `/terms/26` and again inside the list. The documentation [says so](https://tanstack.com/query/latest/docs/framework/react/guides/query-invalidation) and prescribes refetching instead. Its users accept that the author of a mutation names the affected queries by hand.

## What i2 gives today

A field's function runs once per record. Its component closes over `data` and never receives a new one. So what a component shows can change in two ways.

- A field returned a `Cell`, and the component reads it with `useCell`.
- The fields were constructed again on a new record. The field that leads to the record calls `constructRecord` again, as in the [refetching sketch](../../../docs-website/docs/design-docs/mental-model.md#subscriptions-and-refetching). The new `RenameForm` is a new function, so React unmounts the old component and mounts the new one.

The runtime executes the page's two requests separately, so `term` and `termsNamed` each hold their own copy of the president, and neither can reach the other's. The [favorite](../../past/runtime/mutable-state.md) solves this already. `createStoredCell(key, initial)` gives everyone with the same key the same value, because local storage and the map of listeners live outside every field.

Any solution for the example needs such a map outside the fields. The options differ in its key and in how a change reaches the components.

## The options

### 1. A cell for each value that changes

The data layer keeps one cell per president's name. Every response passes through it.

```ts
const names = new Map<PresidentId, Cell<Name>>();

function nameCell(id: PresidentId, fetched: Name): Cell<Name> {
  const existing = names.get(id);
  if (existing != null) {
    existing.set(fetched);
    return existing;
  }
  const created = createCell(fetched);
  names.set(id, created);
  return created;
}
```

`field President.name` returns the cell. The rename posts and calls `set` with the name that the server returned.

- Updates: each component that calls `useCell(data.name)` renders again. Nothing remounts, and `zoom` and typed text survive. An optimistic write is one more `set`, and undoing it is another.
- Cost to readers: every reader of `name` changes. `tabTitle` has no component, so it must subscribe. `name { asString { uppercase } }` needs a field that constructs `asString` again for each name.
- The list: the renamed row stays, because no cell knows which rows match. The list still has to be refetched.
- Cleanup: the map never shrinks. It needs a count of the fields that use each cell.
- Races: the last response to arrive wins, even if it was sent before the rename.

This fits a value that changes often and in isolation, such as a like count. It does not solve the example alone.

### 2. A map keyed by request, with refetch

This is the TanStack design. The application declares each request once.

```ts
export const termRequests = createRequestCache(
  (termNumber: TermNumber) => `/terms/${termNumber}`,
  (termNumber) => fetchJson<Term>(`/terms/${termNumber}`),
);

export async function renamePresident(id: PresidentId, name: Name) {
  const response = await fetch(`/presidents/${id}/name`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ name }),
  });
  if (!response.ok) {
    throw new Error(`${response.status}: the name was not saved.`);
  }
  await Promise.all([termRequests.refetch(), searchRequests.refetch()]);
}
```

`searchRequests` is declared the same way for `/terms?name=...`. A field uses the map instead of calling `fetch`.

```ts
export const term = iso(`
  field Root.term(termNumber: TermNumber) to Term @disposable
`)(({ parameters: { termNumber } }) => {
  const [response, release] = termRequests.retain(termNumber);
  return [refetchedRecord(response), release];
});
```

```tsx
type Status =
  | { readonly kind: 'Idle' }
  | { readonly kind: 'Pending' }
  | { readonly kind: 'Failed'; readonly error: unknown };

export const RenameForm = iso(`
  field President.RenameForm => {
    name
    rename
  }
`)(({ data }) => {
  return function RenameFormComponent() {
    const [status, setStatus] = useState<Status>({ kind: 'Idle' });
    const [name, setName] = useState<string>(data.name);
    return (
      <form
        onSubmit={(event) => {
          event.preventDefault();
          setStatus({ kind: 'Pending' });
          data.rename(brand<Name>(name)).then(
            () => setStatus({ kind: 'Idle' }),
            (error: unknown) => setStatus({ kind: 'Failed', error }),
          );
        }}
      >
        <input value={name} onChange={(e) => setName(e.target.value)} />
        <button disabled={status.kind === 'Pending'}>Rename</button>
        {status.kind === 'Failed' && <p>{String(status.error)}</p>}
      </form>
    );
  };
});
```

`data.term` changes from a promise wrapper to a cell that holds one, so the page reads `readPromise(useCell(data.term))`. Fields under `term` do not change at all.

- Updates: `/terms/26` and the search are refetched. The heading, the tab and the form show the new name, and the row leaves the list. The old data stays on screen meanwhile.
- Remounts: every component under a response that changed. `zoom` returns to 1, an image element is created again, and text typed into any form under `term` is lost. In the list, one changed row remounts all rows. A response that is equal to the previous one changes nothing.
- Cleanup: an entry is counted by the fields that use it and is deleted, with its request canceled, when the last one is disposed. The map holds only what the current page constructed, so `refetch()` fetches nothing else. TanStack keeps unused entries for five minutes. Without that, going back to a page loads it again, as today.
- Races: a response that is not from the latest refetch is ignored. If two renames overlap, the first refetch can show the state between them until the second one finishes.
- Errors: a failed `POST` rejects and the form shows it. A failed refetch keeps the old data. It must not be reported as a failed rename, so `refetch` never rejects and returns what happened to each request.

### 3. The same map, with writes

An entry can also be written, from the response of the `POST` or before it.

```ts
const renamed =
  (id: PresidentId, name: Name) =>
  (term: Term): Term =>
    term.president.id === id
      ? { ...term, president: { ...term.president, name } }
      : term;

termRequests.write(renamed(id, name));
searchRequests.write((terms) => terms.map(renamed(id, name)));
```

A write makes the map ignore a refetch that is already in flight, because that response may be older. A refetch afterwards confirms the write or undoes it. If that refetch fails too, the unconfirmed name stays, unless the author saved the old one.

- The author must know every shape that contains a president, and must guess whether the row still matches the search. Refetching needs neither.
- An optimistic write constructs the fields again at once. That unmounts the form that started the `POST`, so if the `POST` fails, the form that would show the error is gone. I reproduced this. Optimistic writes therefore need option 6 or a cell under them.

### 4. The parent field constructs its records again, with no map

`term` keeps `constructRecord` and puts a `refetch` function on the record. The form calls `self.refetch()`.

This updates everything under `term`. It cannot reach `termsNamed`, which is another field with its own request, so the list keeps the old row. It is enough when one field owns all the data that the mutation changes. Remounts, `zoom` and errors are as in option 2, which contains this option: `refetchedRecord` is the part that constructs again.

### 5. A normalized store as a library

The map is keyed by record. Each response is split into its records, a list holds ids, and every field reads its record from the store through a cell.

- Updates: the response of the `POST` is written once, and every place that shows the president updates, whatever request loaded him. For Cleveland, who has two terms, one write is enough. Nothing remounts.
- The list still needs a refetch, because a store cannot know which rows the server would match.
- Cost: the application describes how each endpoint's JSON splits into records, every field reads through a cell, and unused records have to be found and deleted. GraphQL makes the first part automatic, since the schema gives types and ids. For REST it is handwritten.

Nothing in i2 prevents an application or a GraphQL plugin from doing this. It is more than a REST user should need to start.

### 6. The map keyed by request, with each record in a cell

This changes how option 2 delivers a new response. The list field compares the ids of the new rows with the old ones. A surviving row keeps its constructed fields and gets the new record through a cell, a new row is constructed, and a missing row is disposed. `self` is then a `ReadonlyCell<President>`, and `mapCell` gives a cell that is computed from another.

```ts
export const name = iso(`
  field President.name
`)(({ self }) => mapCell(self, (president) => president.name));
```

- Updates: components that read a changed value render again. Nothing that survives remounts. In my test, text typed into a row survived a rename of that row. This is what a TanStack user gets.
- Cost: every field on that entity returns a cell, and every reader calls `useCell`. `match termEnd { ... }` and `name { ... }` need a field that constructs again when the value changes. `President` becomes an `entity`, because the values in a `struct` are not cells.

## The map

This is the whole of option 2 outside the application. The names are provisional. `ReadonlyCell` is a `Cell` without `set`, and `mapCell` returns the same object until its source changes. `ReadonlyCell` is in `@isograph/runtime`, and `mapCell` is not on i2 yet.

```ts
// a sketch, tested but not in the repository
export function createRequestCache<TArgs, T>(
  keyOf: (args: TArgs) => string,
  load: (args: TArgs) => ItemCleanupPair<PromiseWrapper<T>>,
) {
  const entries = new Map<string, ReturnType<typeof createEntry>>();

  function createEntry(args: TArgs) {
    let shown = load(args);
    let latest: typeof shown | null = shown;
    const owned = new Set([shown]);
    const response = createCell(shown[0]);

    function drop(request: ItemCleanupPair<PromiseWrapper<T>>) {
      if (owned.delete(request)) request[1]();
    }

    return {
      response,
      readers: 0,
      async refetch() {
        const request = load(args);
        owned.add(request);
        latest = request;
        try {
          await request[0].promise;
        } catch (error) {
          drop(request);
          if (latest === request) throw error;
          return;
        }
        if (latest !== request) return drop(request);
        const previous = shown;
        shown = request;
        if (!sameJson(response.get(), request[0])) response.set(request[0]);
        drop(previous);
      },
      write(change: (value: T) => T) {
        const { result } = response.get();
        if (result?.kind !== 'Ok') return;
        latest = shown;
        response.set(wrapResolvedValue(change(result.value)));
      },
      dispose() {
        latest = null;
        owned.forEach(drop);
      },
    };
  }

  return {
    retain(args: TArgs): ItemCleanupPair<ReadonlyCell<PromiseWrapper<T>>> {
      const key = keyOf(args);
      const entry = entries.get(key) ?? createEntry(args);
      entries.set(key, entry);
      entry.readers += 1;
      return [
        entry.response,
        () => {
          entry.readers -= 1;
          if (entry.readers > 0) return;
          entries.delete(key);
          entry.dispose();
        },
      ];
    },
    refetch: () =>
      Promise.allSettled([...entries.values()].map((entry) => entry.refetch())),
    write(change: (value: T) => T): void {
      entries.forEach((entry) => entry.write(change));
    },
  };
}

function sameJson(a: PromiseWrapper<unknown>, b: PromiseWrapper<unknown>) {
  return (
    a.result?.kind === 'Ok' &&
    b.result?.kind === 'Ok' &&
    JSON.stringify(a.result.value) === JSON.stringify(b.result.value)
  );
}
```

The cell receives a refetched wrapper only after it has resolved. If it received the pending one, every reader would suspend and the page would show its fallback. The comparison is correct only for JSON: two different `Map` objects would count as equal.

The field side constructs again.

```ts
// a sketch, tested but not in the repository
export function constructAgain<S, C>(
  source: ReadonlyCell<S>,
  construct: (value: S) => ItemCleanupPair<C>,
): ItemCleanupPair<ReadonlyCell<C>> {
  let [constructed, dispose] = construct(source.get());
  const cell = createCell(constructed);
  const unsubscribe = source.subscribe(() => {
    const disposePrevious = dispose;
    [constructed, dispose] = construct(source.get());
    cell.set(constructed);
    disposePrevious();
  });
  return [
    cell,
    () => {
      unsubscribe();
      dispose();
    },
  ];
}

export const refetchedRecord = <R>(
  response: ReadonlyCell<PromiseWrapper<R>>,
) => ({
  noSelectionSet: () => response,
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    constructAgain(response, (wrapper) =>
      transpose(mapPromiseWrapper(wrapper, construct)),
    ),
  readerSelectionSet: <C, T extends object>(
    constructed: ReadonlyCell<PromiseWrapper<C>>,
    read: (record: C) => T,
  ) => mapCell(constructed, (wrapper) => mapPromiseWrapper(wrapper, read)),
});
```

A list needs the same function over an array, as `promisedRecords` is to [`promisedRecord`](https://github.com/isographlabs/isograph/blob/55f1802affb2838b62e3a8e80dac2b8d0c41d5c7/demos/presidents/src/data-layer/promisedRecord.ts) in the demo.

The new fields are constructed before the old ones are disposed, so that a request that both use is not canceled in between. That order breaks [`tabTitle`](../../../demos/presidents/src/application/tabTitle.ts) today: the new one sets the title, and then the cleanup of the old one resets it. Its cleanup would have to reset the title only if the title is still its own.

### TanStack Query itself

A user who already has TanStack Query can skip the map. `@tanstack/query-core` does not depend on React, and this function gives a field the same cell that `retain` gives.

```ts
// a sketch, tested against @tanstack/query-core 5.108.9
export function query<T>(
  options: FetchQueryOptions<T>,
): ItemCleanupPair<ReadonlyCell<PromiseWrapper<T>>> {
  const response = createCell<PromiseWrapper<T>>(
    wrapPromise(queryClient.ensureQueryData(options)),
  );
  const unsubscribe = new QueryObserver<T>(queryClient, options).subscribe(
    ({ data }) => {
      const { result } = response.get();
      if (data === undefined || result == null) return;
      if (result.kind === 'Ok' && Object.is(result.value, data)) return;
      response.set(wrapResolvedValue(data));
    },
  );
  return [response, unsubscribe];
}
```

`invalidateQueries`, `setQueryData`, retries and the five minutes then work as documented, and `refetchedRecord` works unchanged. So the part that i2 has to provide is `constructAgain` and the two functions on top of it. The map is replaceable.

## Other parts of i2

Two fields that fetch the same record. `/terms/26` and `/terms/27/predecessor` return the same term under two keys. Both are refetched, each arrives on its own, and for a moment the page can show both names. Only a map keyed by record avoids that.

`loadable`. Each call of a loadable function constructs its field, which retains the entry, so two calls with equal arguments share one request. Its cleanup releases the entry. The value inside the pair is the cell, so what a call returned keeps updating.

Pagination. A field `termsAfter(after, first)` fetches one page, and a reader selects it as `loadable(after: Option<Cursor>) termsAfter(after, pageSize) { ... }`. The list calls the function once per page and keeps the results. Each page then retains its own entry, and a refetch updates every loaded page without the list taking part. Two things follow.

- The function that keeps one request in flight must accept a page whose value is a cell of a promise wrapper, not only a promise wrapper.
- Page boundaries move. Suppose the pages are rows 1 and 2, then rows 3 and 4 after the cursor at 2. If a mutation inserts row 0, the first page becomes 0 and 1, the second page still starts after 2, and row 2 disappears. A deletion shows a row twice. TanStack avoids this by [refetching the pages one after another](https://tanstack.com/query/latest/docs/framework/react/guides/infinite-queries), each from the new cursor. Here the list would have to notice that a page's end cursor changed, dispose the pages after it and load them again.

A mutation should not itself be a `loadable` selection of a field that posts. The cleanup of such a call would cancel the `POST` when the component unmounts.

## Where a mutation lives

`renamePresident` is a plain function in the data layer, next to the requests it affects. It imports them, which is how it finds them. The compiler cannot help, because it does not know what a request returns.

A component can import the function, or select it.

```ts
export const rename = iso(`
  field President.rename
`)(({ self }) => (name: Name) => renamePresident(self.id, name));
```

The field has the id already, so a component needs only `rename`. This works today with no change to iso. New syntax for mutations would have nothing to check or generate: GraphQL needs a selection set on a mutation to say what to write into the store, and here the refetch brings everything back.

React 19's `useActionState` can replace the `Status` in the form. The demo uses React 18, so it is written by hand. No hook is needed in `@isograph/react`.

## What belongs where

- `@isograph/runtime`: `ReadonlyCell`, `mapCell`, `constructAgain`, `refetchedRecord` and `refetchedRecords`. They know about cells, promise wrappers and constructed fields, and nothing about requests.
- `@isograph/react`: nothing new. `useCell` is enough.
- Outside the core: `createRequestCache`. The executor must not call it, and an application can replace it. It could be a separate package, or an export of `@isograph/runtime` next to `createLocalStorage`.
- The application: `fetchJson`, the keys, the mutations and which requests each one refetches.

A map at module scope is shared by all users of a server that renders pages. Server rendering would need one map per request.

## Recommendation, not accepted by the owner

I would hold option 2 first. It gives a REST user a correct page after any mutation, including lists, for one line per mutation, and fields under the refetched one do not change. The smallest step is `constructAgain` with `refetchedRecord` and `refetchedRecords`, then `createRequestCache` with only `retain` and `refetch`. The demo would get a rename that shows it.

The price is the remount. It is acceptable for a page that shows data, and wrong for a page where the user is typing or zooming while data is refetched. Option 6 is the second step, chosen per entity, and `write` for optimistic updates belongs with it. I would not refetch when the window regains focus, as TanStack does by default, before option 6 exists.

I would leave a normalized store to a GraphQL plugin.

## Questions for the owner

1. Is it acceptable that a refetch remounts the components under a changed record, with option 6 for entities where it is not?
2. Should i2 ship `createRequestCache`, or only the functions that construct again, and tell users to bring TanStack Query or a map of their own?
3. If i2 ships it, does it go in `@isograph/runtime` or in a separate package?
4. Should an unused entry be deleted at once, or kept for some time so that going back to a page is instant?
5. When a refetch fails and the old data stays, should readers be able to show that it is out of date?
