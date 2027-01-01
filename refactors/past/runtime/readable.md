# The `readable` keyword

A selection does two things. It loads a field, and then it reads the value. Two keywords each leave one of them out:

- `foo` loads and reads. The reader gets the value.
- `loadable foo` leaves out the load. The reader gets a function, and calls it to load.
- `readable foo` leaves out the read. The reader gets the [cell](../../pending/runtime/runtime-stores.md) that holds the value, and reads it with `useCell`.

A cell holds a value that can change, such as whether a president is a favorite. `readable` also works in front of a set: `readable { name isFavorite }` gives one cell that holds the whole object.

This doc is a design. Nothing in it is implemented.

## An example

In the presidents demo, a portrait shows a medal if the president is a favorite. A button under it adds and removes the medal.

The field that owns the value says that its value is in a cell, with `@cell`:

```ts
// from demos/presidents/src/data-layer/fields.ts
export const isFavorite = iso(`
  field President.isFavorite @cell
`)(({ self }) => favorite(self.id));
```

The portrait selects it inside a `readable` set:

```tsx
// from demos/presidents/src/application/components/Portrait.tsx, shortened
export const Portrait = iso(`
  field President.Portrait readable {
    name
    isFavorite
  }
`)(({ data }) => {
  return function PortraitComponent() {
    const { name, isFavorite } = useCell(data);
    return (
      <figure>
        {name}
        {isFavorite === 'true' && <span className="favorite-medal" />}
      </figure>
    );
  };
});
```

`data` is a cell of `{ name, isFavorite }`. In the object, `isFavorite` is a string. It has been read already.

The button needs the cell itself, because it writes to it:

```tsx
// from demos/presidents/src/application/components/NameplateControls.tsx, shortened
export const NameplateControls = iso(`
  field President.NameplateControls {
    readable isFavorite
  }
`)(({ data }) => {
  return function NameplateControlsComponent() {
    const isFavorite = useCell(data.isFavorite) === 'true';
    return (
      <button onClick={() => data.isFavorite.set(isFavorite ? 'false' : 'true')}>
        Favorite
      </button>
    );
  };
});
```

On a click:

1. The button sets the cell to `'true'`.
2. The runtime puts a new object, `{ name, isFavorite: 'true' }`, into the cell of the portrait.
3. The portrait and the button render again. Nothing else on the page does.

## The rule

A field with `@cell` is selected with `readable` directly before it, or inside a `readable { ... }` in the same literal. Anything else is an error.

Without the error, this would compile:

```ts
export const Portrait = iso(`
  field President.Portrait {
    name
    isFavorite
  }
`)(({ data }) => …);
```

The function of a field runs once for each president. It would get `isFavorite: 'false'` once. After a click it would still have `'false'`, and the medal would never appear. The message says what to do: "The value of `President.isFavorite` can change. Write `readable isFavorite`, or write `readable` in front of the set around it."

## What it costs

A component keeps its state when a value changes. It loses its state when a whole record is replaced.

```text
// from src/Page.tsx, a file of an application
field Root.Page readable {
  term {
    ZoomablePortrait
  }
}
```

Suppose that `term` is in a cell, the user zooms in, and the term is fetched again. The runtime gets a new term and does not know that it is the same one. It constructs `ZoomablePortrait` again, React mounts a new component, and the zoom is back at 1. `readable` neither causes this nor fixes it. [mutations-without-store.md](../../pending/runtime/mutations-without-store.md) discusses what a fix needs.

The demo itself gains little, because its cells hold single values. The gain comes with refetching. The field that fetches gets `@cell`, the page that selects it gets one `readable` and one `useCell`, and every field below stays as it is. An application that never refetches writes neither word.

## Decisions

- Every literal that selects a changing value writes `readable`. In the alternative, a change runs the functions of all fields above it again, up to the page. A component's function would then return a new component, and it would lose its state on every click.
- The declaration says `@cell`. The compiler has to know which fields change, and it cannot see the types that TypeScript infers. The directive is not called `@readable`, because it says what the function returns, as `@disposable` does, and the function returns a cell.
- A rule in `AGENTS.md` changes. It says that the runtime passes the value of a field through unchanged, also if it is a cell. It gets one more sentence: "A declaration can say that its function returns the value inside something that the runtime takes apart: a pair for `@disposable`, and a cell for `@cell`." A field without `@cell` can still return a cell, and the reader gets that cell.

## How it works

### The grammar and the values

`readable` stands in front of a selection, and the result is a selection. It also stands in front of the set of a field. When `readable` is the keyword and when it is the name of a field follows the rule for `loadable` in [loadable-positions.md](../../pending/language/loadable-positions.md#fields-with-the-name-of-a-keyword): it is the keyword directly before a name and before a set, and `readable(id)`, `readable<T>` and `readable` alone are fields. A field `readable` without arguments and type arguments cannot be selected with a set.

- The value of `readable S` is a `ReadonlyCell` of the value of `S`, for every selection `S`.
- If `S` is a field with `@cell` and without `to`, the value is the same cell that the function returned. It has `set` if the author returned a `Cell`. An author who does not want readers to write returns a `ReadonlyCell`.
- The name is the name of `S`. A set has none and needs an alias, as in `heading: readable { name isFavorite }`.
- If nothing in `S` can change, the cell never changes.

There are no rules for combinations. `loadable(id: FooId) readable foo(id)` gives a function that returns a cell and a cleanup. `match readable foo { ... }` gets the general error that the selection is not an enum.

A `loadable` starts its own selection, so the word must stand inside it: `readable { loadable foo }` is an error if `foo` has `@cell`, and `loadable readable foo` is correct.

Unlike `loadable`, `readable` does not construct anything separately. `readable zoom` in two components gives both the same cell. Otherwise the zoom buttons would not zoom the portrait.

### Fields with `to`

A field with `to` and `@cell` returns a cell of its `ConstructedField`:

```ts
// from src/fields.ts, a file of an application
export const term = iso(`
  field Root.term(termNumber: TermNumber) to Term @disposable @cell
`)(({ parameters: { termNumber } }) => {
  const [response, release] = termRequests.retain(termNumber);
  return [mapCell(response, promisedRecord), release];
});
```

`termRequests` is the map of mutations-without-store.md. When the cell changes, the runtime constructs the fields under `term` on the new record, delivers the change, and then cleans up the old fields. This replaces `constructAgain`, `refetchedRecord` and `refetchedRecords` of that doc.

### Promises

The runtime does not read promises for the reader. A cell always has a value, and a pending promise has none. If `get()` threw the promise, one pending request would suspend the whole component, and the gallery page has three requests with three fallbacks in one component. So `readable { term { ... } }` holds the promise wrapper, and the component calls `readPromise(useCell(data).term)`.

Pagination does not depend on this doc. If the pages can change, the selection is `loadable(after: Option<Cursor>) readable termsAfter(after, pageSize) { ... }`, and `createRequests` must accept a cell of a promise wrapper.

### Types

```ts
// from libs/isograph-runtime/src/cell.ts, after
export type ReadonlyCell<T> = {
  readonly get: () => T;
  readonly subscribe: (notify: () => void) => () => void;
};

export type Cell<T> = ReadonlyCell<T> & {
  readonly set: (next: T) => void;
};

export type CellValue<TCell extends ReadonlyCell<unknown>> = ReturnType<
  TCell['get']
>;

/** `get` returns the same object until the value of `source` changes. */
export function mapCell<T, U>(
  source: ReadonlyCell<T>,
  f: (value: T) => U,
): ReadonlyCell<U> {
  let from = source.get();
  let mapped = f(from);
  return {
    get() {
      const next = source.get();
      if (!Object.is(from, next)) {
        mapped = f(next);
        from = next;
      }
      return mapped;
    },
    subscribe: source.subscribe,
  };
}
```

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after
/** The type of `iso` for a field declared without `to` and with `@cell`. */
export type CellIdentityWithInput<TInput> = <
  TCell extends ReadonlyCell<unknown>,
>(
  field: (input: TInput) => TCell,
) => (input: TInput) => TCell;
```

```ts
// generated by crates/typescript_artifacts/src/param_type.rs
// President/fields/Portrait/param_type.ts
export type President__Portrait__param = {
  readonly data: ReadonlyCell<{
    readonly isFavorite: CellValue<President__isFavorite__output_type>;
    readonly name: ReturnType<typeof President__name__no_selection_set>;
  }>;
  readonly parameters: readonly [];
  readonly self: President;
};
```

`output_type.ts` of a field without `to` does not change, and `readable isFavorite` has the type `President__isFavorite__output_type`. For a field with `to` and `@cell`, the functions in `output_type.ts` take `CellValue<ReturnType<typeof resolver>>`.

### Runtime steps

Today one step calls the function of a field and also selects on what it returned ([executionPlan.ts:9-13](../../../libs/isograph-runtime/src/executionPlan.ts#L9-L13)). Reading a cell happens between the two, so they become separate steps:

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
type ExecutionPlanStep =
  /** Appends what the function of a field returns. */
  | {
      readonly kind: 'Construct';
      readonly field: OpaqueFieldFn<never>;
      readonly args: Args;
      readonly data: SelectionSet | number | null;
    }
  /** The same for a function that returns a pair with a cleanup. */
  | {
      readonly kind: 'ConstructDisposable';
      readonly field: DisposableOpaqueFieldFn<never>;
      readonly args: Args;
      readonly data: SelectionSet | number | null;
    }
  /** Appends the current value of the cell at `cellIndex`. */
  | { readonly kind: 'ReadCell'; readonly cellIndex: number }
  /**
   * Appends the results of the `ConstructedField` at `fieldIndex`: the one
   * without a selection set, and one for each selection of `nested`.
   */
  | {
      readonly kind: 'Select';
      readonly fieldIndex: number;
      readonly selectedWithoutSelectionSet: boolean;
      readonly nested: (() => NestedPlan) | null;
    }
  /** Appends a cell that holds the value at `valueIndex`. */
  | { readonly kind: 'MakeCell'; readonly valueIndex: number };
```

The plan of a president with the portrait and the button has these values:

- 0: the cell that the function of `isFavorite` returned
- 1: its value, from `ReadCell`
- 2 and 3: the result of the function of `name`, and the name
- 4: the object `{ isFavorite, name }`, from the values 1 and 3
- 5: the cell of that object, from `MakeCell`
- 6: the component of `Portrait`, whose `data` is the value 5
- 7: the component of `NameplateControls`, whose `data.isFavorite` is the value 0

`data` is a number when it is the position of one value. After change 2 of loadable-positions.md every set is a step, so every field function gets a number or null. Only `returnData` and `matchedArm` get a list of positions.

`ReadCell` subscribes to its cell until the cleanup. On a change, `runPlan` runs the steps again that depend on the changed value:

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after, inside runPlan
  function update(changed: Set<number>): void {
    const replaced: Array<CleanupFn> = [];
    const writes: Array<() => void> = [];
    plan.forEach((step, stepIndex) => {
      if (!reads(step, changed)) return;
      const first = firstIndexes[stepIndex]!;
      if (step.kind === 'MakeCell') {
        const cell = values[first] as Cell<unknown>;
        writes.push(() => cell.set(values[step.valueIndex]));
        return;
      }
      const [results, cleanup] = run(step, first);
      replaced.push(cleanups[stepIndex]!);
      cleanups[stepIndex] = cleanup;
      results.forEach((result, index) => {
        if (Object.is(values[first + index], result)) return;
        values[first + index] = result;
        changed.add(first + index);
      });
    });
    writes.forEach((write) => write());
    onChange(changed);
    replaced.reverse().forEach((cleanup) => cleanup());
  }
```

- `reads` says whether a step uses one of the changed positions. `run` runs one step and returns its values and its cleanup. `firstIndexes` and `cleanups` have one entry for each step.
- A `MakeCell` keeps its cell and sets it, so its position never counts as changed. Because of the rule above, the function of a declared field never depends on a changed position and never runs again on the same record.
- `onChange` is a new parameter of `runPlan`. A nested plan calls it, and the `Select` step above it calls `readerSelectionSet` again for the changed selections. That function may therefore run more than once and must have no effects. In a list, the rows that did not change keep their objects.
- For a loadable, `onChange` does nothing, because every change has reached a `MakeCell` before.

A prototype of these steps ran on Node 24.12 with the `PromiseWrapper.ts` of i2. It covered the click, a replaced record, a changed row in a list, a change while a promise is pending, and the cleanup. The types were checked with TypeScript 5.6.3. It did not cover React or performance.

### Upstream

A component of upstream reads its set from the store, subscribes, and gets plain values on each render ([useReadAndSubscribe.ts:25-43](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/react/useReadAndSubscribe.ts#L25-L43)). `readable { ... }` with `useCell(data)` does the same. The parent gets the component and not its data, so a change does not reach the parent ([read.ts:602-611](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/read.ts#L602-L611)). Upstream keeps the state of a component when its record is loaded again, because it caches the component under the id of the record ([componentCache.ts:7-27](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/componentCache.ts#L7-L27)). `readable isFavorite` with `set` corresponds to `@updatable` with `startUpdate` for one field ([startUpdate.ts:209-219](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/startUpdate.ts#L209-L219)).

### What still has to be designed

- What happens when a function throws while a new record is constructed. In the prototype the error leaves through the `set` that caused it, and some values are already replaced. This is settled before step 9.
- What happens when a function calls `set` while a change is being delivered. This is settled before step 9.
- The Rust types. They follow the ones that loadable.md writes for `loadable`. The directives of a declaration become a struct with one optional entry for each directive.

## Steps

Each step is one small PR. No step depends on [implicit-root.md](../language/implicit-root.md). Steps 5 and later are worth building with the first refetch, because `useCell(data.zoom)` works today.

1. `ReadonlyCell` exists, and `useCell` accepts one. Behavior-preserving addition.
2. The runtime runs the steps `Construct`, `ConstructDisposable` and `Select`, next to the old ones. Unused addition with tests. It depends on nothing.
3. The generated plans use these steps, and the four old kinds are deleted. Behavior-preserving. It depends on step 2.
4. The directives of a declaration are a struct. Behavior-preserving refactor.
5. A declaration accepts `@cell`, and `iso` has the type for it. Selecting such a field reports that this is not supported yet. It depends on steps 1 and 4.
6. The parser, the formatter and the editor accept `readable` in front of a selection, and the compiler reports that it is not supported yet. It depends on change 3 of loadable-positions.md.
7. `readable zoom` works for a field with `@cell` and without `to`. The demo's `ZoomablePortrait`, `ZoomControls`, `NameplateControls` and `Portrait` use it. It depends on steps 3, 5 and 6.
8. A field function gets `data` from one position. Generated plans change, and nothing that a user sees. It depends on step 3 and on change 2 of loadable-positions.md.
9. The runtime runs `ReadCell` and `MakeCell` and updates the plan of one record. Unused addition with tests. It depends on step 2.
10. A change in a nested plan reaches the plan above it. Unused addition with tests. It depends on step 9.
11. `readable` works in front of every selection, and a missing `readable` is an error. It depends on steps 7, 8 and 10.
12. `readable` stands in front of the set of a field, and the demo's `Portrait` uses it. It depends on step 11.
13. A field with `to` can have `@cell`, and the runtime exports `mapCell`. The demo gets a term that is fetched again. It depends on step 11.
14. `readable` works inside `loadable`. It depends on step 11 and on step 5 of [loadable.md](../language/loadable.md).
