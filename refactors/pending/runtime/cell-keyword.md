# The `cell` keyword

Upstream loads a selection, reads it from the store and gives the reader plain values. This doc asks what i2 needs in order to do the same for a field whose value is in a [cell](cells.md), and whether that implies a keyword that gives the reader the cell.

It does, and the keyword is `cell`. A plain value of something that can change is only correct if some code runs again after a change. In upstream that code is the component or the hook that subscribes. In i2 a field's function runs once per record, so the literal has to say where the plain values are collected and who receives the changes. `cell S` says both. Its value is a cell that holds the plain value of `S`, and every cell inside `S` is read for the reader.

```text
// from demos/presidents/src/application/components/Portrait.tsx
field President.Portrait cell {
  name
  isFavorite
}
```

```tsx
// from demos/presidents/src/application/components/Portrait.tsx
const { name, isFavorite } = useCell(data);
```

`isFavorite` is a string here, not a cell. `Portrait` subscribes once, to `data`, whatever number of cells is inside.

This is a design spike. The runtime below ran in a scratch prototype on Node 24.12, together with `PromiseWrapper.ts` of i2, and the types were checked with TypeScript 5.6.3. The parser and compiler types are not written out.

## Where does upstream run code again?

- A component field reads its selection set and subscribes to the records it read ([useReadAndSubscribe.ts:25-43](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/react/useReadAndSubscribe.ts#L25-L43)). Its literal's function is the render function, so it runs on each render with new `data` ([useReadAndSubscribe.ts:94-126](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/react/useReadAndSubscribe.ts#L94-L126)).
- A parent receives the component, not its data ([read.ts:602-611](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/read.ts#L602-L611)). A change below a component field therefore does not reach the parent.
- A field that is not a component runs again whenever its parent is read ([read.ts:567-600](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/read.ts#L567-L600)).
- The component keeps its state, because it is cached under the id of the record, the field and the variables ([componentCache.ts:7-27](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/componentCache.ts#L7-L27)).

In i2 the function of a field receives `data` once and returns a value that closes over it. Running it again returns a new component function, and React then unmounts the old component and mounts the new one. i2 also has no ids for records.

## What the user writes

Two things are new. The field that owns the changing value says so, and the reader says where its plain values are collected.

### The field

```ts
// from demos/presidents/src/data-layer/fields.ts, after
export const isFavorite = iso(`
  field President.isFavorite @cell
  "Both terms of the same president share one favorite."
`)(({ self }) => favorite(self.id));
```

`@cell` says that the function returns a cell of the field's value, as `@disposable` says that the function returns a pair of the value and a cleanup. TypeScript checks it. A field can have both, and its function then returns `[cell, cleanup]`.

A field declared with `to` returns a cell of its `ConstructedField`:

```ts
// from src/fields.ts, a file of an application
export const term = iso(`
  field Root.term(termNumber: TermNumber) to Term @disposable @cell
`)(({ parameters: [termNumber] }) => {
  const [response, release] = termRequests.retain(termNumber);
  return [mapCell(response, promisedRecord), release];
});
```

A field without `@cell` that returns a cell works as today. Its value is the cell, and nothing reads it for the reader.

### The reader

`cell` stands in front of any selection, and the result is a selection. It also stands in front of the selection set of a field.

- `field President.Portrait cell { name isFavorite }`: `data` is a `ReadonlyCell<{ name, isFavorite }>`.
- `cell isFavorite`: the value is the cell that the function returned, with its own type. If the function returned a `Cell`, the reader can call `set`.
- `cell president { name }`: a `ReadonlyCell` of what `president { name }` gives. Its name is `president`.
- `heading: cell { name isFavorite }`: a `ReadonlyCell` of the object. A set has no name of its own, so it needs an alias.

### The rule

A selection of a field with `@cell` stands inside a `cell` of the same literal, or directly after one. If a `loadable` stands between the two, the selection needs a `cell` inside that `loadable`. This is an error at `isFavorite`:

```text
// from src/President.tsx, a file of an application
field President.Card {
  name
  isFavorite
}
```

"The value of `President.isFavorite` can change. Write `cell isFavorite`, or write `cell` in front of a selection set around it."

The check needs only the literal and the directives of the fields that it selects. It does not look into other field declarations, and an edit elsewhere cannot create the error, except adding `@cell` to a selected field.

## Is this the counterpart of `loadable`?

Mostly. An ordinary selection constructs and reads. `loadable` leaves out both and gives a function. `cell` leaves out only the last read and gives a cell.

- Both are a prefix of a selection, both compose, and both have the same type rule: the value of `loadable(p) S` is `(p) => ItemCleanupPair<the value of S>`, and the value of `cell S` is `ReadonlyCell<the value of S>`.
- `loadable` cuts its selection out of the plan. Each call constructs everything again. `cell` cuts nothing. `cell zoom` in `ZoomControls` and in `ZoomablePortrait` must be the same cell, or the buttons would not zoom the portrait. So the fields under `cell` are constructed once, together with the ones that other readers select.
- `cell` therefore needs no parameters, no cleanup for the reader and no plan file of its own.

The combinations follow from the two type rules:

- `loadable(id: FooId) cell foo(id)` gives a function that returns a pair of a cell and a cleanup. This is the form for loading something that keeps changing.
- `cell loadable foo` gives a cell of a function. The function never changes, because it holds only the record and the captured variables. It is useless and needs no rule against it.
- `foo { cell name }` gives a plain object with a cell in it. `cell foo { name }` gives a cell of a plain object.
- `cell match termEnd { ... }` gives a cell of the tagged union. `Resigned => cell { letterUrl }` gives one arm a cell. `match cell termEnd { ... }` is an error like the one for `match loadable`, because a cell has no variants.
- `cell as Some { name }` gives a `ReadonlyCell<{ name } | null>`, named `Some`.
- `Portrait` selected by another field is a component. `Portrait` reads its own cells behind its own `cell`, so its value never changes and the parent needs no `cell`.
- `cell name`, where `name` has no `@cell`, gives a cell that never changes. It is allowed, for the same reason that `loadable name` is.

## What happens when a cell changes?

### A value changes

The gallery page merges these selections on one president:

```text
// from demos/presidents/src/application/components
field President.Portrait cell { name isFavorite }
field President.NameplateControls { cell isFavorite }
```

The user clicks Favorite. `data.isFavorite.set('true')` in `NameplateControls` calls the listeners of the stored cell.

1. The plan of this president subscribed to the cell when it constructed the record. It reads the cell once and puts `'true'` at the position of the value.
2. It builds the object of `Portrait`'s set again and puts it into the cell of that set.
3. `PortraitComponent` renders again, through `useCell(data)`. `NameplateControlsComponent` renders again, because it subscribed to the stored cell itself.

No field function runs. The components keep their state. The page, the nameplate and the card do not render again.

So the subscriber is the execution of the plan, once for each cell field on each record, from construction to cleanup. A change is delivered to the nearest `cell` around the read, and never crosses it. If the read is on a nested record, the structure that the outer field gave is built again: `readerSelectionSet` is called again with the same `constructed`. In a list, the array is new and the objects of the other rows are the same.

### A record changes

`Root.term` above gets a refetched response. The page has `cell { term(26) { president { name ZoomablePortrait } } }`.

1. The cell of `term` holds a new `ConstructedField`.
2. The plan calls its `mergedSelectionSet`, which constructs every field under `term` on the new record.
3. The cell of the page gets a new object, and the page renders.
4. The old fields are cleaned up.

The order is the one that [mutations.md](mutations.md) uses: construct first, clean up last, so that a request that both use is not canceled in between. No field under a changing record needs code for this, and neither do `match` and `as`.

This is where the design costs the most. The smallest case:

```text
// from src/Page.tsx, a file of an application
field Root.Page cell {
  term {
    ZoomablePortrait
  }
}
```

The user zooms to 2. A refetch then returns the same term with a corrected spelling. `ZoomablePortrait` is constructed again, so React mounts a new component, and the zoom is 1. In upstream the component survives, because the store knows that it is the same record. `cell` does not fix that. It is question 1 of [mutations.md](mutations.md#questions-for-the-owner), and an answer to it needs a way to tell that two records are the same, for example a key that the field gives. Such a key could be added to `@cell` fields later without changing what a reader writes.

### Why a change does not run field functions again

The alternative is upstream's rule for fields that are not components: when a value in `data` changes, the function of the field runs again, and the change moves on to the fields that select it. A reader would then never write `cell` unless it wants to stop a change. `field President.initials { name }` would just work.

The smallest case that breaks it is a component without `cell`, under a page with one:

```text
// from src/Page.tsx, a file of an application
field President.Portrait { isFavorite }
field Root.Page cell { president { Portrait } }
```

Each click on Favorite would run the function of `Portrait` again and mount a new component. The page works, but it loses state and creates the image element again, and nothing reports a mistake. Most fields of an application are components, so the default would be wrong for most of them. It would also give up the property that a function runs once per record, which every field with an effect or a request relies on.

The price of the rule in this doc is one word in each literal that selects a field with `@cell`. A field that computes something from one writes the computation as a cell:

```ts
// from src/President.ts, a file of an application
export const initials = iso(`
  field President.initials @cell {
    cell name
  }
`)(({ data }) => mapCell(data.name, initialsOf));
```

## How does the compiler know that a value is in a cell?

- The declaration says it. This doc uses `@cell`. The compiler can check each selection and write the right steps, and a TypeScript type checks the function.
- The host language reports it. The value of a field without `to` has only the type that TypeScript infers. The compiler reads the file with SWC, which parses and does not infer types ([Cargo.toml:16-20](../../../crates/isograph_extract_typescript/Cargo.toml#L16-L20)), so it cannot know.
- Every field is treated alike, and the runtime looks at each value to see whether it is a cell. The compiler could then not report a selection without `cell`, every generated type would need a conditional type, and a field could no longer give its reader a cell as a plain value.

A plugin that provides the fields of a store declares each of them with `@cell`. Its readers then get upstream's behavior with `cell` in place of `@component`. This is also how later payloads of a [subscription](../../../docs-website/docs/design-docs/mental-model.md#subscriptions-and-refetching) reach readers.

## Does the runtime still pass user values through unchanged?

`AGENTS.md` says: "The runtime and generated code pass user values through unchanged, including promise wrappers, cells and plain data." Reading a cell for the reader breaks that sentence. The pair of a `@disposable` field already does the same thing: the runtime takes it apart, because the declaration says that the pair is there for the runtime.

The sentence becomes: "The runtime and generated code pass the value of a field through unchanged, including promise wrappers, cells and plain data. A declaration can say that its function returns the value inside something the runtime takes apart: a pair with a cleanup for `@disposable`, and a cell for `@cell`." The runtime still never inspects a value to find out what it is.

## Is reading a promise the same operation?

No, and one rule does not cover both. A cell has a value at every moment, so the plan can read it while it constructs. A pending promise has none. To read it for the reader, either construction waits, and [the runtime never waits](../../../docs-website/docs/design-docs/mental-model.md#the-default-a-field-fetches-for-itself), or `get()` of the surrounding cell throws the promise, as `readPromise` does. Then one pending field suspends the whole component. The gallery page has three requests in three `Suspense` boundaries in one component, and that would become impossible without splitting the component.

So a promise wrapper stays a value that the reader gets and reads with `readPromise`. The two compose: `term` above is a cell that holds a promise wrapper, and the reader inside `cell { ... }` gets the wrapper.

```tsx
// from src/SearchPage.tsx, a file of an application
const { term } = useCell(data);
return <h1>{readPromise(term).president.name}</h1>;
```

## Can the reader write?

`cell S` is a `ReadonlyCell`, which has no `set`. `cell isFavorite` is the exception that follows from the rule for user values: the reader gets the object that the function returned, and it has `set` if the author of the field returned a `Cell`. An author who does not want that returns a `ReadonlyCell`.

`cell name` with `set` is what upstream's `@updatable` with `startUpdate` is for one field. There a reader marks the selection and assigns to a proxy, and the assignment writes to the store ([startUpdate.ts:209-219](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/startUpdate.ts#L209-L219)). There is no counterpart for changing several fields in one step. Two calls of `set` are two changes, and a listener that runs between them reads the first without the second. React renders after both when an event handler makes them.

`set` changes a value in the client. Sending a `POST` and refetching is the subject of mutations.md and does not change.

## What does this mean for an application with a REST API?

An application that only fetches writes no `@cell` and no `cell`, and calls no `useCell`.

When it starts to refetch, the field that fetches gets `@cell`, and the page that selects it gets one `cell` and one `useCell(data)`. `President.name`, `Card`, `Portrait` and every other field under it stay as they are. Without this design the same is possible, but the application or a library writes the part that constructs again: `constructAgain`, `refetchedRecord` and `refetchedRecords` in mutations.md. With it, the plan does that, and the list and the single record both work with the `promisedRecord` and `promisedRecords` that the demo has. `createRequestCache` stays outside the core.

The remounts after a refetch stay. Someone who needs them gone has the choice that mutations.md describes in option 6.

Pagination does not depend on this. If `termsAfter` has no `@cell`, `loadable(after: Option<Cursor>) termsAfter(after, pageSize) { ... }` gives pages as planned. If it has one, the selection is `loadable(after: Option<Cursor>) cell termsAfter(after, pageSize) { ... }`, and `createRequests` must accept a page that is a cell of a promise wrapper. mutations.md already names that requirement.

## `cell` or `readable`?

`cell`. The value is a `Cell`, the hook is `useCell`, the function is `createCell`, and the directive is `@cell`. `readable` would fit `loadable` better as a word, but it would be a second name for one thing. A keyword is needed in any case, because without one a reader can neither write to the zoom nor say where changes stop.

## The presidents demo

`isFavorite` and `zoom` get `@cell`. The functions do not change.

```tsx
// from demos/presidents/src/application/components/Portrait.tsx, before
    isFavorite
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).Portrait`);
  return function PortraitComponent({ width }: { readonly width: number }) {
    const favorite = useCell(data.isFavorite) === 'true';
```

```tsx
// from demos/presidents/src/application/components/Portrait.tsx, after
export const Portrait = iso(`
  field President.Portrait
  "The image stays hidden until it has finished loading."
  cell {
    name
    portrait: {
      url: portraitUrl
      credit: portraitCredit
    }
    isFavorite
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).Portrait`);
  return function PortraitComponent({ width }: { readonly width: number }) {
    const { name, portrait, isFavorite } = useCell(data);
    const favorite = isFavorite === 'true';
```

`NameplateControls`, `ZoomablePortrait` and `ZoomControls` each write to a cell or select a single one. Their literals change from `isFavorite` to `cell isFavorite` and from `zoom` to `cell zoom`, and their TypeScript stays the same.

This demo gains almost nothing. Its cells are single values at the end of a selection, where `useCell(data.zoom)` is as short. The design is worth its cost when the changing thing is a record with fields under it, which is what a refetch produces.

## The generated types

```ts
// generated by crates/typescript_artifacts/src/output_type.rs
// President/fields/isFavorite/output_type.ts, unchanged
export type President__isFavorite__output_type = ReturnType<typeof resolver>;
```

```ts
// generated by crates/typescript_artifacts/src/param_type.rs
// President/fields/Portrait/param_type.ts
export type President__Portrait__param = {
  readonly data: ReadonlyCell<{
    readonly isFavorite: CellValue<President__isFavorite__output_type>;
    readonly name: ReturnType<typeof President__name__no_selection_set>;
    readonly portrait: {
      readonly credit: ReturnType<
        typeof President__portraitCredit__no_selection_set
      >;
      readonly url: ReturnType<typeof President__portraitUrl__no_selection_set>;
    };
  }>;
  readonly parameters: readonly [];
  readonly self: President;
};
```

```ts
// generated by crates/typescript_artifacts/src/param_type.rs
// the data of President/fields/NameplateControls/param_type.ts
  readonly data: {
    readonly isFavorite: President__isFavorite__output_type;
  };
```

For a field declared with `to` and `@cell`, the declared functions in `output_type.ts` take `CellValue<ReturnType<typeof resolver>>`, so readers use them as today.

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

`useCell` takes a `ReadonlyCell<T>`. Nothing else changes in `@isograph/react`.

## The runtime

Today one step calls the function of a field and also selects on what it returned, and there are four kinds of step for the two independent choices, `to` and `@disposable` ([executionPlan.ts:9-13](../../../libs/isograph-runtime/src/executionPlan.ts#L9-L13)). A third choice would make eight. The two jobs become separate steps, and reading a cell is a step between them.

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

The record plan of the president in the example, with the selections of `Portrait` and `NameplateControls` and without `portrait`:

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    // 0: the cell
    {
      kind: 'Construct',
      field: President__isFavorite__resolver,
      args: [],
      data: null,
    },
    // 1: its value
    { kind: 'ReadCell', cellIndex: 0 },
    // 2: what the function of `name` returned
    {
      kind: 'Construct',
      field: President__name__resolver,
      args: [],
      data: null,
    },
    // 3: the name
    {
      kind: 'Select',
      fieldIndex: 2,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
    // 4: the object of the set of `Portrait`
    {
      kind: 'Construct',
      field: returnData,
      args: [],
      data: [
        { alias: 'isFavorite' as SelectionName, valueIndex: 1 },
        { alias: 'name' as SelectionName, valueIndex: 3 },
      ],
    },
    // 5: the cell of that object
    { kind: 'MakeCell', valueIndex: 4 },
    // 6: the component. `data` is the value at 5
    {
      kind: 'Construct',
      field: President__Portrait__resolver,
      args: [],
      data: 5,
    },
    // 7: `cell isFavorite` is the value at 0
    {
      kind: 'Construct',
      field: President__NameplateControls__resolver,
      args: [],
      data: [{ alias: 'isFavorite' as SelectionName, valueIndex: 0 }],
    },
    ...
```

Step 6 shows one more change: `data` can be the position of one value. After change 1 of [loadable.md](../language/loadable.md) every set is a step already, so every field function gets a position or null. Only `returnData` and `matchedArm` get a list of positions, from which the runtime builds an object. The prototype passed the cell in an object with one property instead.

When the cell at 0 changes, the plan runs again only the steps that depend on it. The core of that, from the prototype:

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

- The position of a `MakeCell` never enters `changed`, because the cell stays the same object. That is what stops a change. With the rule for readers, the function of a field declared in a literal never depends on a changed position, so no such function runs again. `returnData` and `matchedArm` do.
- `onChange` is a new parameter of `runPlan`. A nested plan calls it with its changed positions, and the `Select` step above it calls `readerSelectionSet` again for the selections at those positions. For a loadable it does nothing, because every change has stopped before.
- The doc comment of `ConstructedField` says that `readerSelectionSet` is called once for each reader. It becomes "again after a change", so the function must not have effects. The ones in i2 and in the demo have none.
- A plan without `ReadCell` never calls `update`. Its extra cost is one number and one cleanup slot per step. I did not measure it.

The prototype showed: the click on Favorite runs no field function and notifies `Portrait` once; a replaced record constructs its fields before the old ones are cleaned up; a changed row leaves the objects of the other rows as they were; a change under a promise that is still pending is in the value when the promise resolves; and after the cleanup no change is delivered.

## What is not decided

- An exception. If a field function throws while a new record is constructed, the exception leaves through the `set` that caused it, the other listeners of that cell are not called, and the positions before the failed step already hold new values. The design must say where the error goes and restore the old values.
- A function that calls `set` while a change is being delivered.
- The Rust types of the parser, the checks and the planner. They follow the ones that loadable.md writes for `loadable`, as a second prefix. `SelectableDeclarationDirectiveSet` has one variant for each valid combination today and becomes a struct with one optional entry per directive.

## Questions for the owner

1. Does the invariant in `AGENTS.md` change as described? I recommend yes. The alternative is to keep explicit `useCell` everywhere, and to give applications `constructAgain` and `refetchedRecord` for refetching.
2. Must each literal that selects a changing value write `cell`? I recommend yes. The alternative runs field functions again, as upstream does for fields that are not components, and silently remounts a component whose author forgot `cell`.
3. Is `@cell` on the declaration acceptable? I recommend yes, because it says the same kind of thing as `@disposable` in the same place. The alternative is a keyword in the declaration, and `@disposable` should then become one too.

## Steps

Each step is one PR. Steps 1 to 3 do not depend on the loadable docs. No step depends on [implicit-root.md](../language/implicit-root.md), except that its order with step 5 decides whether the literals there still pass a record.

1. `ReadonlyCell`, `mapCell`, and `useCell` on a `ReadonlyCell`. It adds behavior. mutations.md needs these too.
2. The step that calls a function and the step that selects on its result are separate. It preserves behavior and changes generated plans.
3. The directives of a declaration are a struct. It preserves behavior.
4. A set and a `match` are steps, and `data` is one position. The first half is change 1 of loadable.md, which depends on steps 4 and 11 of [anonymous-fields.md](../language/anonymous-fields.md).
5. `@cell` parses, `iso` has its type, and the parser, the formatter and the semantic tokens accept `cell` in front of a selection and of the set of a field. Selecting a field with `@cell` reports that it is not supported yet. It depends on change 2 of loadable.md, which allows any selection in every position.
6. `cell` directly in front of a field declared with `@cell` and without `to`, as in `cell zoom`. It needs no new runtime step. The demo's four components use it.
7. The runtime steps `ReadCell` and `MakeCell` with `update`, tested on plans written by hand.
8. `cell` in front of any selection, with the error for a missing `cell`. The demo's `Portrait` uses it.
9. `@cell` on a field declared with `to`. A rename in the demo, or another refetch, shows it.
10. `cell` inside `loadable`. It depends on change 3 of loadable.md.

Steps 5 to 10 are worth building when a field with records under it has to change, which is the first refetch. For single values, today's `useCell(data.zoom)` is enough.
