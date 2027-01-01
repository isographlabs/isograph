# Loading on demand

Isograph constructs a selected field together with the page. If the function of the field sends a request, the request starts at that moment. To construct a field later, for example after a click, put `fn` in front of the selection. The component then receives a function, and a call of that function constructs the field.

## A field that loads after a click

This field requests the medical history of a pet:

```ts title="src/data/history.ts"
import { iso } from '../__isograph/iso';
import { request } from './request';

export const history = iso(`
  field Pet.history @disposable
`)(({ self }) => request<ReadonlyArray<string>>(`/api/pets/${self}/history`));

export const visits = iso(`
  field Pet.visits(year: Number) @disposable
`)(({ self, parameters: { year } }) =>
  request<ReadonlyArray<string>>(`/api/pets/${self}/visits?year=${year}`),
);
```

`self` is the ID of the pet. [Fetching data](./external-data-sources.md) contains `request`. It returns a pair of a `PromiseWrapper` and a function that cancels the request, which is what the function of a `@disposable` field has to return.

This component sends the request when the user clicks:

```tsx title="src/pets/HistoryPanel.tsx"
import { useCell } from '@isograph/react';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableClearableState,
} from '@isograph/react-disposable-state';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const HistoryPanel = iso(`
  field Pet.HistoryPanel => {
    loadHistory: fn() => history
  }
`)(({ data }) => {
  return function HistoryPanelComponent() {
    const { loadHistory } = useCell(data);
    const { state, setState, clearState } =
      useUpdatableDisposableClearableState<ReturnType<typeof loadHistory>[0]>();
    if (state === UNASSIGNED_STATE) {
      return (
        <button type="button" onClick={() => setState(loadHistory())}>
          Show history
        </button>
      );
    }
    return (
      <>
        <Suspense fallback="Loading…">
          <ReadPromiseWrapper wrapper={state}>
            {(entries) => entries.map((entry) => <p key={entry}>{entry}</p>)}
          </ReadPromiseWrapper>
        </Suspense>
        <button type="button" onClick={clearState}>
          Hide history
        </button>
      </>
    );
  };
});
```

`loadHistory: fn() => history` has an alias, because the value is a function and not the history itself.

## What a call returns

Each call constructs the selection and returns a pair of its value and a cleanup function. Call the cleanup once, when the component no longer needs the value. Here it cancels the request.

The hooks of `@isograph/react-disposable-state` do that for you. `setState` takes the pair and keeps the value in the state of the component. The hook runs the cleanup after another value has replaced the first one, after `clearState`, and when React removes the component.

- `useUpdatableDisposableState` returns `state` and `setState`.
- `useUpdatableDisposableClearableState` also returns `clearState`.

Before the first `setState` and after `clearState`, `state` is `UNASSIGNED_STATE`.

When the page is cleaned up, Isograph also cleans up what the calls of its functions constructed. A cleanup that a call returned does nothing after that. A new call throws an error.

## Fields that the page already has

If a component selects a field both with and without `fn`, a call does not construct it again. It returns the value that the page already has:

```ts
export const HistoryPanel = iso(`
  field Pet.HistoryPanel => {
    history
    loadHistory: fn() => history
  }
`)(({ data }) => …);
```

Here the request starts with the page, and `loadHistory()` does not send a second one. The same holds if another component of the page selects `history` on this pet. To send a request again, see [Refetching](./refetching.md).

This applies to a field that the `fn` itself selects, with the same arguments and the same braces. A call always constructs a field whose arguments contain a parameter of the `fn`, and a field that only another field in the `fn` selects.

## Several fields

Braces after `=>` select several fields. One call constructs all of them, and one cleanup cleans them up:

```tsx title="src/pets/Checkup.tsx"
import { useCell } from '@isograph/react';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableState,
} from '@isograph/react-disposable-state';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const Checkup = iso(`
  field Pet.Checkup => {
    loadCheckup: fn(year: Number) => {
      name
      history
      visits(year)
    }
  }
`)(({ data }) => {
  return function CheckupComponent() {
    const { loadCheckup } = useCell(data);
    const { state, setState } =
      useUpdatableDisposableState<ReturnType<typeof loadCheckup>[0]>();
    return (
      <>
        <button type="button" onClick={() => setState(loadCheckup(2026))}>
          2026
        </button>
        <button type="button" onClick={() => setState(loadCheckup(2025))}>
          2025
        </button>
        {state !== UNASSIGNED_STATE && (
          <Suspense fallback={`Loading ${state.name}…`}>
            <ReadPromiseWrapper wrapper={state.history}>
              {(history) => <p>{history.length} entries</p>}
            </ReadPromiseWrapper>
            <ReadPromiseWrapper wrapper={state.visits}>
              {(visits) => <p>{visits.length} visits</p>}
            </ReadPromiseWrapper>
          </Suspense>
        )}
      </>
    );
  };
});
```

`loadCheckup(2026)` sends two requests at the same time. A click on the other button sends two new ones and cancels the old ones if they are still running.

## Parameters

A `fn` can declare parameters, such as `year` above. The component passes the arguments with each call.

The selection of a `fn` can also use the parameters of the field that it is in. The component does not pass those.

## The two places for `fn`

- A literal that starts with `fn` selects fields of `Root`. Your app calls its function to construct a page, as in [Starting the app](./index.md#starting-the-app). The first argument of the function is the object of [globals](./parameters.md#globals), which is `{}` for a page without a global.
- A `fn` in a selection set selects fields of the record that the selection set is on. A component calls its function, which takes only the arguments of the `fn`. The fields that it constructs use the globals of the page.

Both return a pair of a value and a cleanup.

## Related pages

- [Refetching](./refetching.md) requests the data of a field again.
- [Mutations](./mutations.md) sends a change to a server.
- [Pagination](./pagination.md) loads the next page of a list.
