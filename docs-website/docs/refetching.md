# Refetching

To request the data of a field again, select the field twice. The first selection gives the value that the page starts with. The second has `fn` in front, so it gives a function that constructs the field again.

```ts title="src/data/weight.ts"
import { iso } from '../__isograph/iso';
import { request } from './request';

export const weight = iso(`
  field Pet.weight @disposable
`)(({ self }) => request<number>(`/api/pets/${self.id}/weight`));
```

```tsx title="src/pets/WeightRow.tsx"
import { useCell } from '@isograph/react';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableState,
} from '@isograph/react-disposable-state';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';
import { ErrorBoundary } from '../ErrorBoundary';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const WeightRow = iso(`
  field Pet.WeightRow {
    weight
    loadWeight: fn() => weight
  }
`)(({ data }) => {
  return function WeightRowComponent() {
    const { weight, loadWeight } = useCell(data);
    const { state, setState } = useUpdatableDisposableState<typeof weight>();
    const refetch = () => setState(loadWeight());
    return (
      <ErrorBoundary
        fallback={(reset) => (
          <button
            type="button"
            onClick={() => {
              refetch();
              reset();
            }}
          >
            The weight did not load. Try again.
          </button>
        )}
      >
        <Suspense fallback="Loading…">
          <ReadPromiseWrapper
            wrapper={state === UNASSIGNED_STATE ? weight : state}
          >
            {(kilograms) => <p>{kilograms} kg</p>}
          </ReadPromiseWrapper>
        </Suspense>
        <button type="button" onClick={refetch}>
          Weigh again
        </button>
      </ErrorBoundary>
    );
  };
});
```

Before the first refetch, `state` is `UNASSIGNED_STATE` and the component shows `weight`. Afterwards it shows the value of the latest call. The hook cleans up the value of the call before it.

`ErrorBoundary` is a React [error boundary](https://react.dev/reference/react/Component#catching-rendering-errors-with-an-error-boundary) with a function that renders the children again:

```tsx title="src/ErrorBoundary.tsx"
import { Component, type ReactNode } from 'react';

type Props = {
  /** `reset` renders the children again. */
  readonly fallback: (reset: () => void) => ReactNode;
  readonly children: ReactNode;
};

export class ErrorBoundary extends Component<
  Props,
  { readonly hasFailed: boolean }
> {
  override state = { hasFailed: false };

  static getDerivedStateFromError() {
    return { hasFailed: true };
  }

  readonly #reset = () => this.setState({ hasFailed: false });

  override render() {
    return this.state.hasFailed
      ? this.props.fallback(this.#reset)
      : this.props.children;
  }
}
```

## Keeping the old value on the screen

During a refetch, the component above shows the fallback of its `Suspense` boundary. If you start the refetch in a [transition](https://react.dev/reference/react/startTransition), React keeps the old value on the screen until the new one has arrived:

```ts
const refetch = () => startTransition(() => setState(loadWeight()));
```

`startTransition` is an export of `react`.

## What a refetch changes

A refetch gives a new value only to the component that keeps it in its state. Another component that selected `weight` keeps the value that it received when the page was constructed. If several components have to show the new value, refetch in a component above them and pass the value down as a prop, or put the value into a cell, as in [Local updates](./local-updates.md).

There is no function that requests everything again that a page selected on a record. To do that, call the function of the page's `fn` literal again and clean up the earlier page.
