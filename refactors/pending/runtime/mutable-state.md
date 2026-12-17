# Mutable state

Status: agreed with the owner. The presidents demo's `President.isFavorite` is the first use.

A value that changes after construction is a cell that a field returns. The runtime and the compiler do not know about cells. A component that reads a cell re-renders when the cell is written, and no other component re-renders.

Upstream paths are under `../isograph/libs/isograph-react/src`.

## Decisions

1. What a mutable value is. Upstream: a field selected with `@updatable` on a record of the runtime-owned store, written through the proxy setter of `startUpdate` (`core/startUpdate.ts:57-98`, setter `:209-219`). Held: a cell that a field returns. The runtime appends the value of every field to the plan's values without inspecting it (`libs/isograph-runtime/src/executionPlan.ts:225-283`), so a cell needs no runtime support. This deviates from upstream because the i2 runtime has no store, and the framework knows nothing about the values that fields return (mental-model.md, "Where entities and selectables come from").
2. How a component reads a cell. Upstream: `useReadAndSubscribe` keeps the read data in `useState` and `useRerenderOnChange` subscribes in an effect (`react/useReadAndSubscribe.ts:25-42`, `react/useRerenderOnChange.ts:10-38`); `callSubscriptions` re-reads every subscribed fragment that overlaps the written records (`core/subscribe.ts:63`). Held: `useCell(cell)`, a `useSyncExternalStore` over one cell. Only a component that calls `useCell` on the written cell re-renders. React requires a hook's name to start with `use`.
3. How a cell is written. Held: `writeCell(cell, value)`, which sets the value and calls the cell's listeners synchronously. A field that wants to constrain writes returns a function that writes the cell, next to the cell or instead of it.
4. The cell implementation. Upstream: isograph-react has no cells. Options: Puchi (`libs/puchi`); a cell in the app. Held: a cell in the app, `src/cell.ts`. The demo needs one value, one writer and React readers; it needs no derived values, batching or glitch-free propagation, which are what Puchi adds. A cell whose value is derived from other cells uses Puchi.
5. Where a cell lives. Held: the field that creates it decides, and the framework does not know which choice the field made.
   - Per execution. The field creates the cell when it is constructed. The cell lives as long as the entrypoint's execution: navigating destroys the execution and the cell with it, and the next execution constructs a new cell with the default value. Two readers of one record in one execution share the cell, because a nested plan constructs each field once per record and every selection set under it indexes that one value (`President/record_plans/b208e66aff3fa33c.ts`: `isFavorite` is step 0, `FavoriteCheckbox` reads value 0). The demo uses this.
   - In a store keyed by id. The field looks up the cell by the record's id, creates it on first use, and returns a cleanup that releases it. The cell outlives one execution while another execution holds it, and for a delay after the last release.
   - In `self`. The entity's backing type carries the cell, so whatever creates the record creates the cell, and the cell lives as long as the record. An entity that requires the cell makes it a required property of the backing type.

## The cell

```tsx
// from demos/presidents/src/cell.ts
import { useCallback, useSyncExternalStore } from 'react';

/** A value that changes, and the listeners to call when it changes. */
class Cell<T> {
  #value: T;
  readonly #listeners = new Set<() => void>();

  constructor(initial: T) {
    this.#value = initial;
  }

  static read<T>(cell: Cell<T>): T {
    return cell.#value;
  }

  static write<T>(cell: Cell<T>, value: T): void {
    cell.#value = value;
    cell.#listeners.forEach((listener) => listener());
  }

  static subscribe<T>(cell: Cell<T>, listener: () => void): () => void {
    cell.#listeners.add(listener);
    return () => {
      cell.#listeners.delete(listener);
    };
  }
}

export type { Cell };

export const createCell = <T>(initial: T): Cell<T> => new Cell(initial);

export const writeCell = Cell.write;

/**
 * Reads `cell` during render. The component re-renders when the cell is
 * written.
 */
export function useCell<T>(cell: Cell<T>): T {
  const subscribe = useCallback(
    (onChange: () => void) => Cell.subscribe(cell, onChange),
    [cell],
  );
  return useSyncExternalStore(subscribe, () => Cell.read(cell));
}
```

`Cell` is not exported as a value, so `createCell`, `writeCell` and `useCell` are the only operations.

## The demo: a Favorite checkbox

The Gallery's nameplate ends with a checkbox labelled "Favorite". Checking it re-renders the checkbox and constructs nothing. Stepping to another president, or going back, shows the box unchecked, because each navigation constructs a new execution.

```ts
// from demos/presidents/src/data-layer/fields.ts
export const isFavorite = iso(`
  field President.isFavorite
`)(() => {
  log('constructing', 'President.isFavorite');
  return createCell(false);
});
```

```tsx
// from demos/presidents/src/application/components/FavoriteCheckbox.tsx
export const FavoriteCheckbox = iso(`
  field President.FavoriteCheckbox {
    isFavorite
  }
`)(({ data }) => {
  log('constructing', 'President.FavoriteCheckbox');
  return function FavoriteCheckboxComponent() {
    const isFavorite = useCell(data.isFavorite);
    return (
      <label className="favorite">
        <input
          type="checkbox"
          checked={isFavorite}
          onChange={(event) =>
            writeCell(data.isFavorite, event.currentTarget.checked)
          }
        />
        Favorite
      </label>
    );
  };
});
```

```tsx
// from demos/presidents/src/application/components/Nameplate.tsx
// The selection set gains FavoriteCheckbox, and the figcaption renders it last.
    portraitCredit
    FavoriteCheckbox
  }
// ...
        <span className="nameplate-credit">{data.portraitCredit}.</span>
        <data.FavoriteCheckbox />
      </figcaption>
```

`.nameplate`'s `min-height` grows by the checkbox's row, so `BlankNameplate` keeps the height of a loaded nameplate and the page does not shift when the president arrives.

## Refetch and pagination

Both use the same cells and need no runtime change. A field declared with `to` holds the `constructRecord` that `mergedSelectionSet` receives, which constructs the record's whole merged record plan (mental-model.md, "Subscriptions and refetching").

- Refetch. `mergedSelectionSet` returns a cell of the constructed fields instead of the constructed fields. The field puts a `refetch: () => void` on the record it passes to `constructRecord`, because `self` is arbitrary. `refetch` fetches the record again, calls `constructRecord` on the response, writes the new constructed fields into the cell, and runs the cleanup of the previous ones. `readerSelectionSet` gives each reader the cell mapped through `read`, and a component reads it with `useCell`. A field on the record that reads `self.refetch` gives any component on that record a refetch function.
- Pagination. The field's value holds a cell of the constructed records and a `loadMore: () => void`. `loadMore` fetches the next page, calls `constructRecord` on each new record, and appends the results to the cell. The field's cleanup runs the cleanup of every constructed record.

Upstream's `__refetch` refetches every field selected on its record (`../isograph/docs-website/docs/refetching.md:9-11`), and so does this pattern, because `constructRecord` constructs the merged record plan.

## What does not change

- `libs/isograph-runtime`. A cell is a value like any other.
- The compiler and the shape of what it generates. `isFavorite` is a field declared without `to`, and its step is a `ConstructOpaqueField`.

## Rejected

- A framework `update` or a `@mutable` directive that reconstructs the readers of a changed value. A reconstructed component field is a new component value. Its parent holds the old one in `data`, so the parent must be reconstructed too, and so on up to the entrypoint. React then sees a new component type at every level and remounts the page, which drops all component state. A cell keeps every component value's identity and re-renders only the components that read it.
- From the previous version of this doc: the record table of live records keyed by id, reconciling a list's item plans by key, and retargeting a link whose target changes. They are out of scope until a demo needs them.
- Refetching and pagination in the framework. Both are userland patterns on the same cells, below.

## Open

- The store keyed by id. `ParentCache` and `CacheItem` (`libs/isograph-disposable-types`) do not give the lifetime in decision 5 as written: a `CacheItem` leaves its `ParentCache` when its temporary retain count reaches 0, whatever its permanent retain count (`CacheItem.ts:330-348`), and every temporary retain ends after `temporaryRetainTime`, 5000 ms by default (`CacheItem.ts:3`, `:245-248`). A field that permanently retains the item therefore keeps the cell alive but not findable, and an execution constructed more than 5 s after the last lookup creates a new cell. The options are a map of ids to a cell, a holder count and a removal timer in the app, or a change to `ParentCache`. This is decided when a demo needs state that survives navigation.
