# Refetching

To request the data of a field again, let the field return a function that sends the request again. The field keeps the latest request in a cell, so every component that reads the cell shows the new value.

```ts title="src/data/weight.ts"
import { iso } from '../__isograph/iso';
import { createCell } from './createCell';
import { request } from './request';

export const weight = iso(`
  field Pet.weight @disposable
`)(({ self }) => {
  const send = () => request<number>(`/api/pets/${self}/weight`);
  let [wrapper, cancel] = send();
  const latest = createCell(wrapper);
  const refetch = () => {
    cancel();
    [wrapper, cancel] = send();
    latest.set(wrapper);
  };
  return [{ latest, refetch }, () => cancel()];
});
```

The value of the field is an object with the cell `latest` and the function `refetch`. The cleanup cancels the latest request. [Fetching data](./external-data-sources.md) contains `request`, and [Local updates](./local-updates.md) contains `createCell`.

```tsx title="src/pets/WeightRow.tsx"
import { useCell } from '@isograph/react';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';
import { ErrorBoundary } from '../ErrorBoundary';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const WeightRow = iso(`
  field Pet.WeightRow => {
    weight
  }
`)(({ data }) => {
  return function WeightRowComponent() {
    const { weight } = useCell(data);
    const wrapper = useCell(weight.latest);
    return (
      <ErrorBoundary
        fallback={(reset) => (
          <button
            type="button"
            onClick={() => {
              weight.refetch();
              reset();
            }}
          >
            The weight did not load. Try again.
          </button>
        )}
      >
        <Suspense fallback="Loading…">
          <ReadPromiseWrapper wrapper={wrapper}>
            {(kilograms) => <p>{kilograms} kg</p>}
          </ReadPromiseWrapper>
        </Suspense>
        <button type="button" onClick={weight.refetch}>
          Weigh again
        </button>
      </ErrorBoundary>
    );
  };
});
```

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

During a refetch, the component above shows the fallback of its `Suspense` boundary. To keep the old value on the screen until the new one has arrived, read the wrapper with [`useDeferredValue`](https://react.dev/reference/react/useDeferredValue) in a component inside the boundary:

```tsx title="src/pets/Kilograms.tsx"
import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import { useDeferredValue } from 'react';

export function Kilograms({
  wrapper,
}: {
  readonly wrapper: PromiseWrapper<number>;
}) {
  return <p>{readPromise(useDeferredValue(wrapper))} kg</p>;
}
```

`<Kilograms wrapper={wrapper} />` then replaces the `ReadPromiseWrapper` in `WeightRow`. `startTransition` does not have this effect here, because React does not defer the change of a cell.

## Which components show the new value

All components on this pet that select `weight` receive the same object, so all of them show the new value. [Local updates](./local-updates.md#which-components-share-a-cell) lists the cases in which a component receives another one.

## Refetching with `fn`

A function that a component gets from [`fn`](./loadable-fields.md) sends a new request with each call, if the page does not also select the field without `fn`. In the [example with the medical history](./loadable-fields.md#a-field-that-loads-after-a-click), another `setState(loadHistory())` replaces the old history with a new one. Only the component that keeps the value in its state shows it.

If the page also selects the field without `fn`, a call [returns the value that the page already has](./loadable-fields.md#fields-that-the-page-already-has).

There is no function that requests everything again that a page selected on a record. To do that, call the function of the page's `fn` literal again and clean up the earlier page.
