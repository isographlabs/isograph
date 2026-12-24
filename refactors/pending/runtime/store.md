# A store for the data that fields return

A page shows a president. The user has zoomed in on the portrait and typed half a name into a form. He is also a row in a list that came from another request. Then he is refetched or renamed.

- Today the page has to construct everything again. React mounts new components, and the zoom and the typed text are lost. The list keeps the old name.
- With the store, both places show the new name. No component mounts again, and the zoom and the text stay.

The store holds one entry for each record. A record is found by its type name and its ID, or by the path from the nearest record that has an ID. `Root` has an ID. The store does not know what a request is. It holds what the functions of fields return.

## The rules

1. `@id` marks the ID of a struct. Every field that leads to `Term` 26 leads to the same entry, whichever request returned it.
2. A field with `to` returns data. Without `@disposable`, it runs again when the data that it reads changes.
3. A field without `to` returns an object of its author, such as a component, a cell or an effect. It runs once for a record and is shared by everyone who reads it. It receives `data` as a cell, because the data can change after it ran.
4. A component calls `useCell(data)`. This is the only change in most components. The compiler does not know which fields are components.
5. A field with `to` and `@disposable` fetches. Its result stays in the store, so a page that opens later reads it and sends no request.
6. Each call of a `fn` runs the fetching field that the `fn` selects. So a refetch is a call of a `fn`, and so is a mutation. The old data stays visible until the response arrives.
7. When a page closes, its components, cells and effects are released at once. The data of the last 10 closed pages is kept.

## The new direction

The owner's rough outline of December 24 replaces rules 2 to 7 above. The rest of this doc is older and still describes those rules.

- Nothing runs again. The function of a field is called once for a record. What it returns closes over the ID of the record, which never changes.
- Everything else is read inside a subscription.
- A component is the root of a subscription. It reads the data when it renders, and it renders again when that data changes.
- The framework does not know what a request is. It has no rule about how long data can be reused.
- The first store is [get-or-create](get-or-create-store.md). It collects no garbage.

```ts
// a sketch, `useRead` and `read` are placeholders
export const Card = iso(`field President.Card { name }`)(({ data }) => {
  // called once for each president
  return function CardComponent() {
    const { name } = useRead(data); // the subscription
    return <h3>{name}</h3>;
  };
});
```

## Open questions

1. What does a field that returns a plain value return, such as `yearsInOffice`? A proposal: a function that computes the value from the data. It has no subscription. Whoever reads it, a component for example, subscribes to the data that it reads.
2. Does an entrypoint have to select something that is the root of a subscription? The alternative is that an entrypoint returns data that can only be read with `useRead`, or with a `subscribe` outside of React, so the caller becomes the root.
3. An effect such as `TabTitle` is not a component, but it has to follow the name. Is it a root too?
4. When a list gets a new item, or an `Option` changes from `None` to `Some`, the fields below it have to be constructed for the first time. Who does that, the read or the write?

## The direction

The owner's message:

```text
Obviously, Upstream has a pretty good model of what a store is supposed to look like. That's a good example.

In our case, I think we need to specify: the entity name plus the ID is how we're going to uniquely identify things. This is a relay thing, or the path from the nearest parent that has an ID, and of course root has an ID.

The end result of this will, of course, be that when we navigate back to something, we don't need to refetch it. Or, if we have successor and predecessor and those fetch a card which has already been constructed on the current president, since they have the same ID, if we split it into a network waterfall (which is to say, get the predecessor, and then get the card for that user), we're going to short circuit on getting the card.

I think the ideal way to structure this would be to get the successor and predecessor as part of the request for the president, right?

First thing is: how on entities.iso do we specify that a president's ID is the ID parameter? Can you, in chat, speculate here? Do we just want directives here? It sort of goes after the type, so keyword doesn't quite work. What do you think?
```

The last question is decided: the directive is `@id`, after the type of a member.

## The president, in full

### The entities

```iso
// from demos/presidents/src/data-layer/entities.iso, after
struct Term {
  number: TermNumber @id
  president: President
  start: Year
  end: Year
  termEnd: TermEnd
}

struct President {
  id: PresidentId @id
  name: Name
  portraitUrl: String
  portraitCredit: String
}
```

### The fields that fetch

`promisedRecord` states when the data arrives and for how long it can be reused. The function of `term` stays as it is, apart from the second argument.

```ts
// from demos/presidents/src/data-layer/promisedRecord.ts, before
export const promisedRecord = <R>(wrapper: PromiseWrapper<R>) => ({
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(mapPromiseWrapper(wrapper, construct)),
  readerSelectionSet: <C, T>(
    constructed: PromiseWrapper<C>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, read),
});
```

```ts
// from demos/presidents/src/data-layer/promisedRecord.ts, after
export const promisedRecord = <R>(
  wrapper: PromiseWrapper<R>,
  reusableFor: number,
) => ({
  arrival: { promise: wrapper.promise, reusableFor },
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(mapPromiseWrapper(wrapper, construct)),
  readerSelectionSet: <C, T>(
    constructed: PromiseWrapper<C>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, read),
});
```

```ts
// from demos/presidents/src/data-layer/fields.ts, after
const fiveMinutes = 5 * 60 * 1000;

export const term = iso(`
  field Root.term(termNumber: TermNumber) to Option<Term> @disposable
`)(({ parameters: [termNumber] }) => {
  const [wrapper, cancel] = fetchPresident(`/presidents/${termNumber}`);
  return [promisedRecord(wrapper, fiveMinutes), cancel];
});

export const renamed = iso(`
  field President.renamed(name: Name) to President @disposable
  "The endpoint returns the president with his new name."
`)(({ self, parameters: [name] }) => {
  const [wrapper, cancel] = postName(self.id, name);
  return [promisedRecord(wrapper, 0), cancel];
});
```

`renamed` is a mutation. Nothing marks it as one. It leads to a `President`, so its response goes to the entry of that president, and every place that shows him changes.

### The page

```tsx
// from demos/presidents/src/application/pages/GalleryPage.tsx, after (shortened to the current president)
export const GalleryPage = iso(`
  field Root.GalleryPage(termNumber: TermNumber) {
    term(termNumber) {
      as Some {
        president {
          TabTitle
          ZoomablePortrait
          RenameForm
        }
      }
    }
    refresh: fn() => term(termNumber) { as Some { number } }
  }
`)(({ data }) => {
  return function GalleryPageComponent() {
    const { term, refresh } = useCell(data);
    const { state, setState } =
      useUpdatableDisposableClearableState<ReturnType<typeof refresh>[0]>();
    return (
      <main>
        <button type="button" onClick={() => setState(refresh())}>
          Refresh
        </button>
        {state !== UNASSIGNED_STATE && <RequestStatus request={state} />}
        <Suspense fallback={<PendingFrame>Loading…</PendingFrame>}>
          <ReadPromiseWrapper wrapper={term}>
            {({ Some: term }) =>
              term == null ? (
                <EmptyFrame>No such president.</EmptyFrame>
              ) : (
                <>
                  <term.president.ZoomablePortrait />
                  <term.president.RenameForm />
                </>
              )
            }
          </ReadPromiseWrapper>
        </Suspense>
      </main>
    );
  };
});
```

```tsx
// from demos/presidents/src/application/components/RequestStatus.tsx, after
/** Shows that a request is running or that it failed. */
export function RequestStatus({
  request,
}: {
  readonly request: PromiseWrapper<unknown>;
}) {
  return (
    <ErrorBoundary fallback={() => <p>The request failed.</p>}>
      <Suspense fallback={<p>Loading…</p>}>
        <ReadPromiseWrapper wrapper={request}>{() => null}</ReadPromiseWrapper>
      </Suspense>
    </ErrorBoundary>
  );
}
```

### The components

A component reads the cell in its first line. The rest of its body stays.

```tsx
// from demos/presidents/src/application/components/Portrait.tsx, before
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).Portrait`);
  return function PortraitComponent({ width }: { readonly width: number }) {
    const favorite = useCell(data.isFavorite) === 'true';
    const [loaded, setLoaded] = useState(false);
```

```tsx
// from demos/presidents/src/application/components/Portrait.tsx, after
`)(({ data, self }) => {
  log('constructing', `President(${self.id}).Portrait`);
  return function PortraitComponent({ width }: { readonly width: number }) {
    const { name, portrait, isFavorite } = useCell(data);
    const favorite = useCell(isFavorite) === 'true';
    const [loaded, setLoaded] = useState(false);
```

`self.name` is a type error there now. The function runs once and the name can change, so `self` holds only the ID.

```tsx
// from demos/presidents/src/application/components/RenameForm.tsx, after
export const RenameForm = iso(`
  field President.RenameForm {
    name
    rename: fn(name: Name) => renamed(name)
  }
`)(({ data }) => {
  return function RenameFormComponent() {
    const { name, rename } = useCell(data);
    const [text, setText] = useState('');
    const { state, setState } =
      useUpdatableDisposableClearableState<ReturnType<typeof rename>[0]>();
    return (
      <form
        onSubmit={(event) => {
          event.preventDefault();
          setState(rename(brand<Name>(text)));
        }}
      >
        <label>
          New name for {name}
          <input value={text} onChange={(e) => setText(e.target.value)} />
        </label>
        <button type="submit">Rename</button>
        {state !== UNASSIGNED_STATE && <RequestStatus request={state} />}
      </form>
    );
  };
});
```

### What the user sees

- During a refresh or a rename, the page stays as it is. The button that sent the request shows "Loading…" next to itself.
- When the response arrives, the name changes in the portrait, the form, the browser tab and the list.
- When the request fails, the old data stays, and the button shows the failure.
- The zoom, the typed text and the scroll position stay in all three cases.

## Going back

`iso(...)` in `App.tsx` stays as it is. The call for `/gallery/26` constructs `GalleryPage`, which reads `Root.term(26)`. If the store has that result, the page shows the president in its first render and sends no request.

Data is too old when it arrived more than `reusableFor` milliseconds ago. The store checks this when a page or a `fn` starts to read the field. It then shows the old data, runs the field again, and changes the page when the response arrives. Several readers of the same old data cause one request. There is no timer. A page that should refresh while it is open calls its `refresh`, for example when the window gets the focus.

- `reusableFor: 0` always shows the old data first and always fetches. This is the default of TanStack Query.
- `reusableFor: Infinity` fetches only what is not in the store. This is what upstream does by [default](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/check.ts#L16).
- A field whose request failed is not reused. The next reader sends the request again.

## The predecessor and the successor

### Each record fetches its own details

In this form, a record of `Term` holds only its number, and three fields on it fetch.

```iso
struct Term { number: TermNumber @id }

field Root.term(termNumber: TermNumber) to Term
field Term.details to TermDetails @disposable { number }
field Term.predecessor to Option<Term> @disposable { number }
field Term.successor to Option<Term> @disposable { number }

field Term.Card { details { president { Portrait, name } } }
```

- Page 26 sends five requests. Three start together: the details of 26, its predecessor and its successor. The details of 25 and 27 start when the numbers 25 and 27 arrive.
- Page 25 after that shows its president in the first render, because `Term` 25 already has its `details`. It sends three requests: its predecessor, its successor and the details of 24.
- Page 26 again sends nothing.

`TermDetails` has no `@id`. Its address is the path `Term` 25, `details`. That is enough here, because every reader reaches it through the same `Term`.

### One response has all three

```iso
struct Neighborhood {
  term: Term
  predecessor: Option<Term>
  successor: Option<Term>
}

field Root.neighborhood(termNumber: TermNumber) to Option<Neighborhood> @disposable
```

- Page 26 sends one request. The store then has the terms 25, 26 and 27.
- Page 25 sends one request, because nobody has asked for the neighborhood of 25. While it runs, the page shows "Loading…", although `Term` 25 is in the store.
- Page 26 again sends nothing. If 25 was renamed in between, its card shows the new name.

This form is better for a first visit, because it has no waterfall. I recommend it for the demo. Upstream can bridge the wait on page 25 with a [function that names the record that a missing link leads to](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/read.ts#L779-L789). The same function can be added to a fetching field of i2 later. It is not part of these steps.

## Addresses

A record has one of three addresses:

- `Root`.
- The type and the ID, when its type is a struct with `@id`. The type includes its type arguments, so `Page<Term>` 1 and `Page<President>` 1 are two records.
- Otherwise, the path: the record that the field was read on, the name of the field, its arguments, and the position of the record in what the field returned. The path ends at the nearest record with an ID, because that record is found by its ID.

Arguments are compared by value, member by member. `Neighbor.Predecessor` is a new object on each call, and it is the same argument.

The ID of a struct with one `@id` member is the value of that member. The value is a string, a number or a boolean, so `1` and `"1"` differ. When several members have `@id`, the ID is the JSON text of the list of their values, in the order of their names. `("a", "bc")` gives `["a","bc"]` and `("ab", "c")` gives `["ab","c"]`. JSON escapes quotes and commas inside a value, so no two different lists give the same text. JSON prints `NaN` and the infinities as `null`, so a joint ID cannot tell those apart. A JSON response cannot contain them.

A record without an ID, such as `Death`, keeps its components when the `Term` above it is refetched, because its path stays the same. It has two limits:

- A row without an ID is found by its position. When a row is inserted before it, its components take over the state of the next row, as in React with the index as the `key`. A list whose order changes needs an ID on its rows.
- Two paths to the same `Death` are two records. Both change when their data comes from a record that they share, such as the `Term`.

An `entity` has no members, so the project cannot give it an ID. Its records are found by their path. An author who needs an ID wraps the entity in a struct: `struct Friendship { id: FriendId @id, friend: Friend }`. A plugin that provides an entity, such as a type of a GraphQL schema, will provide the function that reads its ID. The plan then needs a second kind of identity, and that belongs to the design of plugins.

## Which fields run again

- With `to`, without `@disposable`, such as `name`, `president` or `yearsInOffice`: the function receives the whole record as `self` and plain `data`. It runs again when the record or its `data` has changed.
- With `to` and `@disposable`, such as `term` or `renamed`: the function receives the ID members as `self` and plain `data`. It runs for the first reader, when the data is too old for a new reader, when its `data` has changed, and at each call of a `fn` that selects it. A run that a call started never runs again by itself, because its `data` can change through its own response. In the prototype, a rename that selected `name` was sent twice before this rule existed.
- Without `to`, such as `zoom`, `isFavorite`, `TabTitle`, `funFact` or a component: the function receives the ID members as `self` and `data` as a cell. It runs once for each record and list of arguments. It is released when nobody reads it. One case differs: a call of a `fn` that selects such a field with `@disposable`, for example `loadFacts: fn() => facts`, runs it again for the caller and for later readers. The readers that have the earlier value keep it.

`self` is `null` for a field without `to` or with `@disposable` when the record has no ID. The author selects what the function needs.

The author cannot forget the difference. `data.name` in a field without `to` is a type error, because `data` is a cell. A field that computes a plain value, such as `field User.initials { name }`, needs `to String` to stay current.

Alternatives that I rejected:

- The runtime could record which members a function reads, as signals do. Then `log(self.name)` inside `zoom` would reset the zoom at every rename.
- A directive on each field that keeps state would work. It is one more thing to forget, and a missing one loses the state of the user.

## How a component reads

`data` is a `ReadonlyCell`. The store replaces its value when one of the selected values changes, and `useCell` renders the component again. A component renders only when something that it selected has changed. A page that selects only components does not render when the name changes.

The alternatives:

- The function receives `data` on each render, as in [upstream](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/react/useReadAndSubscribe.ts#L88-L130). The author writes no hook. The runtime then has to know which fields are components, and upstream has the directive `@component` for that. The runtime would also depend on React.
- `data` stays a plain object whose members are looked up on each access. No code changes, but nothing renders the component again, and the mistake is silent.

A project that prefers the form of upstream can write a function that takes a render function and returns a field function, on top of `useCell`.

## Fields with effects

`TabTitle` runs once, so it subscribes to its data. Its cleanup runs when the last page that selects it closes.

```ts
// from demos/presidents/src/application/components/TabTitle.ts, before
`)(({ data, self }) => {
  const subject = `President(${self.name}).TabTitle`;
  log('constructing', subject);
  document.title = `${data.name} · ${almanackTitle}`;
  return [
    null,
    function cleanup() {
      log('destroying', subject);
      document.title = almanackTitle;
    },
  ];
});
```

```ts
// from demos/presidents/src/application/components/TabTitle.ts, after
`)(({ data, self }) => {
  const subject = `President(${self.id}).TabTitle`;
  log('constructing', subject);
  let title = '';
  const write = () => {
    title = `${data.get().name} · ${almanackTitle}`;
    document.title = title;
  };
  write();
  const unsubscribe = data.subscribe(write);
  return [
    null,
    function cleanup() {
      log('destroying', subject);
      unsubscribe();
      if (document.title === title) {
        document.title = almanackTitle;
      }
    },
  ];
});
```

The comparison in the cleanup is necessary. `App` constructs the next page before it cleans up the previous one. When the data of the next page is in the store, its `TabTitle` runs first, and the old cleanup would then erase the new title.

## Requests, late responses and partial responses

A refetch or a mutation is a call of a `fn`. The function returns a value and a cleanup, as today. The value is what the call read, and it does not change later. A component that shows changing data selects a component or reads its own `data`.

- Pending: the wrapper that the call returned is pending. Other places do not know that a request is running.
- Failed: that wrapper is rejected. The store does not change.
- Too old: nothing shows it. The new data replaces the old data when it arrives.

A record enters the store when a selection reaches it. `refresh: fn() => term(termNumber) { as Some { number } }` reaches the `Term`. A call without a selection set returns an `Option<Term>` and reaches no `Term`.

Each run of a fetching field has a number, which counts up. A record keeps the number of the run that wrote it, and a run with a smaller number does not change it. So a refetch that was sent before a rename and arrives after it does not bring the old name back. Upstream writes each response when it arrives, so the older refetch would win there. The number also protects against old copies. A `Term` holds a copy of its `President`. When a page is constructed from that `Term` after the rename, the copy is older than the entry and is ignored.

A field that receives several values from a server, such as a subscription, returns `arrival: null`. Each record that it passes to `constructRecord` then gets the next number at that moment.

A response replaces the whole value of a record. The store does not merge parts, because a struct has all of its members. This gives two rules for an API that returns less in one place than in another:

- A type holds what every response contains. The rest is behind a field that fetches, such as `President.facts`. If one response has both, its type is `struct PresidentPage { president: President, facts: Facts }`, and the president in it goes to his entry.
- If a mutation returns only the new name, the field selects the other members and returns `{ ...data, name }`. A change to another member that arrives while the request runs is then lost. An endpoint that returns the whole record avoids this.

One limit remains. A reader that takes a whole `Term` without a selection set receives the `Term` of its last response, with the copy of the president inside. A function that reads `self.president.name` has the same old copy. Both have to select `president { name }`.

Changes that show before the server has answered are not part of these steps. Upstream has [layers](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/optimisticProxy.ts#L100-L150) for them, which can be undone when the request fails. The number of a run gives the order in which such layers apply, so they can be added later.

## How long data stays

- A page is one call of a `fn`. Its cleanup releases every component, cell and effect that no other page reads, and their cleanups run at once.
- The data stays for the last 10 closed pages. When an eleventh page closes, the store walks from the open and kept pages to every record that they reach, and deletes the others. Upstream does the same with [10 queries](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/garbageCollection.ts#L36-L49).
- A request that a page reads is cancelled when the page closes before the response, unless another page reads it.
- A request that a call started is completed, also when the caller is gone. Its response can be the only one that has the new name.
- Counting references would not delete two records that lead to each other, such as a `Term` and its `President`. The walk does.
- The walk does not continue at `Root`, because `Root` leads to everything. Each page remembers which fetching fields it has read, and the walk starts at those.

## Differences from upstream

- Upstream describes each response with a [normalization AST](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/cache.ts#L155-L220) and writes every field of it. The core of i2 does not know responses, so a record is written when a field leads to it. The unit is the whole record, because a struct has all of its members.
- Upstream compares the whole selection with the store before it sends a request. In i2 each fetching field decides for itself, because each one sends its own request. Upstream has no age for data.
- Upstream writes responses in the order in which they arrive. i2 orders them by when they were sent, for the reason above.
- Upstream reads the selection again after each change and [merges it with the last one](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/subscribe.ts#L111-L162). i2 runs only the steps whose inputs changed, because the plan already lists the inputs of each step.
- Upstream creates a component [once for each record, field and arguments](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/componentCache.ts#L7-L27) and never releases it. i2 does this for every field without `to` and releases it with its last reader, because such a field can hold an effect.
- Upstream has a React environment that the application creates. In i2 the runtime creates the store, because a `fn` at the root is called outside React.

## What stays

- The syntax of fields, selections and `fn`, apart from `@id`.
- `mergedSelectionSet`, `readerSelectionSet` and `applyDirectly`, and the shape of everything that a field returns.
- Plans are flat and ordered, equal selections are merged at compile time, and equal record plans share a file.
- A field without `to` that has `@disposable` returns a pair, and its cleanup runs exactly once.
- The runtime does not look into promise wrappers and cells. It uses only `arrival.promise`.

## What changes

- `data` of a field without `to` is a cell. It was a plain object.
- `self` of a field without `to` or with `@disposable` holds only the ID members. It held the whole record.
- A field with `to` can run more than once for a record. It ran once.
- `mergedSelectionSet` is called once for each place that reads the field, and again when the field has a new result. It was called once. `readerSelectionSet` is called again when a selected value changes. A field that keeps state between these calls breaks. The fields of the demo do not.
- `constructRecord` for a record with an ID can construct on the current value of that record instead of the value that it received.
- Fields without `to` and fetching fields are shared by all places that reach the same record. Each place had its own. The zoom of one president is now the same in two places that are open at once. It still starts at 1 when he is opened again after every place was closed.
- The cleanup of a page no longer runs the cleanup of its fetching fields. The store runs it later. A request that a call started is not cancelled by the caller.
- A field with `to` and `@disposable` has to return `arrival`.
- A plan has the name of each field, the ID members, and the step `SelectionSet` in place of `returnData`.
- A page renders once more when one of its own requests is repeated, because it receives a new promise wrapper. Its components do not mount again.
- Construction takes longer. For 50 records with 30 fields each, constructed in two places, the prototype took 248 µs instead of 122 µs, and the release took 28 µs instead of 10 µs.

## The runtime

### The plan

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
type ExecutionPlanStep =
  | ConstructFieldStep
  | ConstructDisposableFieldStep
  | ConstructOpaqueFieldStep
  | ConstructDisposableOpaqueFieldStep
  | SelectionSetStep
  | LoadableStep;

/**
 * How the ID of a record is read. `members` is in the order of the names. It is
 * empty only for `Root`, which has one record.
 */
export type RecordIdentity = {
  readonly type: string;
  readonly members: ReadonlyArray<string>;
};

type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  /** Unique among the fields of one record. */
  readonly name: string;
  readonly field: FieldFn<never, never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  /** `null` when the records that the field leads to have no ID. */
  readonly identity: RecordIdentity | null;
  readonly nested: (() => NestedPlan) | null;
};

type ConstructDisposableFieldStep = {
  readonly kind: 'ConstructDisposableField';
  readonly name: string;
  readonly field: FetchingFieldFn<never, never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  /** The members of the record that the function receives as `self`. */
  readonly self: ReadonlyArray<string> | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly identity: RecordIdentity | null;
  readonly nested: (() => NestedPlan) | null;
};

type ConstructOpaqueFieldStep = {
  readonly kind: 'ConstructOpaqueField';
  readonly name: string;
  readonly field: OpaqueFieldFn<never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly self: ReadonlyArray<string> | null;
};

type ConstructDisposableOpaqueFieldStep = {
  readonly kind: 'ConstructDisposableOpaqueField';
  readonly name: string;
  readonly field: DisposableOpaqueFieldFn<never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly self: ReadonlyArray<string> | null;
};

/** Appends the object of a selection set. */
type SelectionSetStep = {
  readonly kind: 'SelectionSet';
  readonly data: SelectionSet;
};
```

`LoadableStep` and `NestedPlan` stay. `SelectionSetStep` replaces the function `returnData`, because the function of a field without `to` now receives a cell.

### What a fetching field returns

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/** When the data of a field arrives, and how long it can be reused. */
export type Arrival = {
  readonly promise: Promise<unknown>;
  /** In milliseconds, counted from the moment when `promise` is fulfilled. */
  readonly reusableFor: number;
};

/**
 * What the function of a field declared with `to` and `@disposable` returns, in
 * a pair with a cleanup. `arrival` is null when the field passes records to
 * `constructRecord` more than once or without a request.
 */
export type FetchedField<R, TConstructed = never> = ConstructedField<
  R,
  TConstructed
> & { readonly arrival: Arrival | null };

type FetchingFieldFn<TInput, TConstructed> = (
  input: TInput,
) => ItemCleanupPair<FetchedField<unknown, TConstructed>>;
```

### Cells

```ts
// from libs/isograph-runtime/src/cell.ts, after
export type ReadonlyCell<T> = Pick<Cell<T>, 'get' | 'subscribe'>;
```

```ts
// from libs/isograph-react/src/index.ts, after
export function useCell<T>(cell: ReadonlyCell<T>): T {
  return useSyncExternalStore(cell.subscribe, cell.get);
}
```

### The store

```ts
// from libs/isograph-runtime/src/store.ts
export class Store {
  readonly root: StoredRecord;
  /** By the type and then by the ID. */
  readonly #records: Map<string, Map<RecordId, StoredRecord>>;
  readonly #openPages: Set<Page>;
  /** The oldest first. It has at most 10. */
  readonly #closedPages: Array<Page>;
  #lastOrder: number;
  /** The writes in progress. Cells notify when the outermost one ends. */
  #writes: number;
  readonly #changedCells: Set<DataCell>;

  /** Runs `plan` on `record`. The cleanup closes the page. */
  execute(
    plan: ExecutionPlan,
    variables: Variables,
    record: StoredRecord,
  ): ItemCleanupPair<unknown>;

  /**
   * The record that `field` leads to at `position`. Creates it, or writes
   * `value` to it.
   */
  recordAt(
    identity: RecordIdentity | null,
    field: ComputedField | FetchingField,
    position: number,
    value: unknown,
    order: number,
  ): StoredRecord;

  /** Does nothing when `order` is smaller than that of the last write. */
  write(record: StoredRecord, value: unknown, order: number): void;

  nextOrder(): number;

  /** Deletes the records that no open or kept page reaches. */
  collect(): void;
}

type RecordId = string | number | boolean;

export type StoredRecord = {
  value: unknown;
  /** The number of the run that wrote `value`. */
  order: number;
  /** By name. The fields of one name differ in their arguments. */
  readonly fields: Map<string, Array<StoredField>>;
  readonly constructions: Set<Construction>;
};

type StoredField = ComputedField | FetchingField | OpaqueField;

/** A field with `to` and without `@disposable`. */
type ComputedField = {
  readonly kind: 'Computed';
  readonly args: ReadonlyArray<unknown>;
  /** The records without an ID, by position. */
  readonly records: Map<number, StoredRecord>;
  /** Every record that the field leads to for the current value. */
  reached: Set<StoredRecord>;
};

type FetchingField = {
  readonly kind: 'Fetching';
  readonly args: ReadonlyArray<unknown>;
  readonly records: Map<number, StoredRecord>;
  /** `null` before the first run, and after it was cancelled. */
  current: Run | null;
  /** The run that started last. It is `current` when no other one runs. */
  latest: Run | null;
  readonly readers: Set<ReadingStep>;
};

type OpaqueField = {
  readonly kind: 'Opaque';
  readonly args: ReadonlyArray<unknown>;
  readonly value: unknown;
  readonly cleanup: CleanupFn;
  /** `null` for a field without a selection set. */
  readonly data: DataCell | null;
  /** The first one supplies `data`. The last one to leave runs `cleanup`. */
  readonly readers: Array<ReadingStep>;
};

/** One call of the function of a fetching field. */
type Run = {
  readonly order: number;
  readonly field: FetchedField<unknown, unknown>;
  readonly cleanup: CleanupFn;
  state: RunState;
  /** `cleanup` runs when this reaches 0. */
  uses: number;
  readonly reached: Set<StoredRecord>;
};

type RunState =
  | { readonly kind: 'Pending' }
  | { readonly kind: 'Arrived'; readonly at: number }
  | { readonly kind: 'Failed' };

type Page = {
  readonly record: StoredRecord;
  /** The fetching fields that the page has read. */
  readonly fields: Set<FetchingField>;
};
```

The store is state that lives longer than one call. Two pages that were loaded by two calls have to share a president, so neither call can own it. The runtime creates one store when its module loads:

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
const pageStore = new Store();

export function executeLoadable(
  plan: ExecutionPlan,
  variables: Variables,
  store: Store = pageStore,
): ItemCleanupPair<unknown> {
  return store.execute(plan, variables, store.root);
}
```

The generated file `loadable.ts` calls `executeLoadable(executionPlan(), parameters)`, without the `null` that it passes today. Tests pass their own store.

### A construction

A `Construction` replaces the array of values that `runPlan` returns. It is one plan on one record in one place of the page.

```ts
// from libs/isograph-runtime/src/construction.ts
export type Construction = {
  readonly record: StoredRecord;
  readonly plan: NestedPlan;
  readonly variables: Variables;
  readonly page: Page;
  /** `null` for the plan of a page. */
  readonly parent: ParentStep | null;
  readonly values: Array<unknown>;
  readonly steps: ReadonlyArray<StepState>;
  /** The object of each selection set. It is replaced only when it changes. */
  readonly selected: Array<object>;
};

type ReadingStep = {
  readonly construction: Construction;
  readonly index: number;
};

/** `result` tells whether the parent still uses this construction. */
type ParentStep = ReadingStep & { readonly result: StepResult };

type StepState = {
  readonly firstValue: number;
  result: StepResult | null;
};

/** What `mergedSelectionSet` returned for one step. */
type StepResult = {
  readonly field: ConstructedField<unknown, unknown>;
  readonly constructed: unknown;
  readonly cleanup: CleanupFn;
  /** `null` for a field without `@disposable`. */
  readonly run: Run | null;
};

/** Runs the steps of `plan`. `called` holds the steps that a `fn` selects. */
export function construct(
  store: Store,
  record: StoredRecord,
  plan: NestedPlan,
  variables: Variables,
  parent: ParentStep | null,
  page: Page,
  called: ReadonlySet<number>,
): Construction;

/** Runs the steps whose inputs changed. */
export function update(
  store: Store,
  construction: Construction,
  change: Change,
): void;

type Change =
  | { readonly kind: 'Record' }
  | { readonly kind: 'Step'; readonly index: number };

export function release(store: Store, construction: Construction): void;
```

What happens when a record is written:

1. `write` compares the order, stores the value and calls `update` for each construction on the record.
2. `update` goes through the steps in order. It calls the function of a computed field when the record or its `data` changed, and calls `mergedSelectionSet` with the new result. It releases the old result after that, so components that are in both are not released.
3. `constructRecord` finds each record by its address and constructs on it. A field without `to` that exists there is reused, so its component is the same function as before.
4. When a selected value changed, the cell of each field that selected it gets a new object. Objects are compared member by member with `Object.is`.
5. When the object of a selection set changed, `update` calls `readerSelectionSet` for the step of the parent and continues there.
6. When the outermost write ends, the changed cells notify their subscribers.

What happens when a fetching field runs again: the store waits for `arrival.promise`. When it is fulfilled, every reader calls `mergedSelectionSet` on the new result, and the old run is cleaned up. When it is rejected, the readers keep the old run. When `arrival` is `null`, the readers change at once.

The steps that a `fn` selects are the last step of its plan, or the steps that the last step names when it is a `SelectionSet`.

When a function throws while it runs again, the error goes to the caller of `constructRecord`, as today. The record keeps its new value, and the constructions after the one that threw are not updated.

A computed field without a nested plan and without an identity, such as `name`, has no `StoredField`. This keeps the most frequent step cheap.

## The compiler

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
pub struct ToStep {
    pub selected_without_selection_set: bool,
    pub nested: Option<RecordPlanKey>,
    /// `None` when the target has no ID, or when merged readers have
    /// different targets.
    pub identity: Option<RecordIdentity>,
}

pub struct VariantStep {
    pub entity: EntityName,
    pub variant: VariantName,
    pub nested: RecordPlanKey,
    /// The identity of the payload.
    pub identity: Option<RecordIdentity>,
}

/// How the ID of a record of `type_` is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordIdentity {
    pub type_: IsoType,
    /// Empty only for `Root`, which has one record.
    pub members: BTreeSet<ValueKeyName>,
}

/// `None` when `type_` is neither `Root` nor a struct with `@id`.
pub fn record_identity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &IsoType,
) -> DiagnosticResult<Option<RecordIdentity>>
```

`record_identity` reads only the `@id` members of the declaration. `to_step` and the step of a variant call it, and so does the generator of `param_type.ts`. A change to another member of the struct does not change its result.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, one step
{
  kind: 'ConstructField',
  name: 'president',
  field: Term__president__resolver,
  args: [],
  data: null,
  selectedWithoutSelectionSet: false,
  identity: { type: 'President', members: ['id'] },
  nested: President__record_plan__c40952faabfab2f5,
},
```

```ts
// generated by crates/typescript_artifacts/src/param_type.rs, after (the types of the members stay)
export type President__Portrait__param = {
  readonly data: ReadonlyCell<{
    readonly isFavorite: President__isFavorite__output_type;
    readonly name: ReturnType<typeof President__name__read<Name>>;
    readonly portrait: {
      readonly credit: ReturnType<
        typeof President__portraitCredit__read<string>
      >;
      readonly url: ReturnType<typeof President__portraitUrl__read<string>>;
    };
  }>;
  readonly parameters: readonly [];
  readonly self: Pick<President, 'id'>;
};
```

`data` of a field without a selection set stays `null`. `self` is `null` when the record type has no ID or is a type parameter.

## Steps

Each step is one PR and passes its tests without the next one.

1. `@id` on the members of a struct. It is being built.
2. `ReadonlyCell`, and `useCell` accepts it. Behavior-preserving addition.
3. The step `SelectionSet` replaces `returnData`. Behavior-preserving refactor.
4. `self` of a field without `to` or with `@disposable` holds the ID members. The demo selects what it needs.
5. `data` of a field without `to` is a cell. It never changes yet. The components of the demo call `useCell(data)`, and `TabTitle` subscribes.
6. The plan has `name` and `identity`. Steps 8 and 9 read them. Behavior-preserving addition.
7. `runPlan` returns a `Construction`. Behavior-preserving refactor.
8. The store holds records by ID and by path. A write updates the constructions on the record. The entries of records live as long as something is constructed on them.
9. Fields without `to` are shared by record, name and arguments.
10. Fetching fields return `arrival`. They are shared, a call runs them again, and their readers change when the response arrives. The number of a run orders the writes.
11. Closed pages are kept, `collect` deletes the rest, and `reusableFor` is checked.
12. The demo gets "Refresh" and "Rename".
13. The demo loads the neighbors in one response.
14. The mental model describes the store. `mutations.md`, `readable.md`, `record-cache.md` and `canonical-fetch.md` move to `refactors/past` or lose the parts that this doc decides.

## What was tested

A prototype of the runtime, outside the repository, ran hand-written plans with React in strict mode. It showed:

- The president case in full: a refetch and a rename update both places and the title, no component mounts again, and the zoom and both texts stay. The row of another president does not render.
- An older refetch that arrives after a rename does not undo it, and a new page on an old response shows the new name. Both tests fail without the order of the writes.
- A failed refetch keeps the old data. A failed first request is sent again by the next reader.
- Going back sends no request. Data that is too old is shown and then replaced, and two readers cause one request.
- The numbers of requests in "The predecessor and the successor".
- A refetched list keeps the rows that remain, mounts the new one and unmounts the missing one. An empty list works.
- A component on a `Death` stays mounted when the `Term` is refetched.
- A rename arrives after its page was closed. A page that closes early cancels its request.
- Pages beyond the limit are deleted. The test used a limit of 2.
- The parts of a joint ID do not run together.
- The types of `Portrait` and `TabTitle` compile, and `self.name` and `data.name` are errors there.

These parts are not tested: generated plans, a subscription with `arrival: null`, records that lead to each other, a function that throws while it runs again, writes during a render, concurrent rendering, memory over a long session, and the demo itself.
