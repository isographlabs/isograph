# Construction: loaders, REST fetch, A constructs B

```ts
// Existing APIs, imported as they are
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { type PromiseWrapper, readPromise, wrapPromise, wrapResolvedValue } from '@isograph/runtime'; // libs/isograph-runtime/src/PromiseWrapper.ts
import { useLazyDisposableState } from '@isograph/react-disposable-state'; // upstream

// New: // Every client field has one (possibly a no-op). All work (fetching, subscribing, computing) happens here.
export type Loader<TParams, TValue> = (params: TParams) => ItemCleanupPair<PromiseWrapper<TValue>>;
```

```tsx
// src/A.tsx: written by the user. The entrypoint.
// The REST fetch for `Root.user` is declared somewhere (how is punted):
//   GET /users/:id -> { id, firstName, lastName }
export const A = iso(`
  field Root.A($id: ID!) @component {
    user(id: $id) {
      fullName
      B
    }
  }
`)(function A({ data }) {
  return (
    <div>
      <h1>{data.user.fullName}</h1>
      <data.user.B />
    </div>
  );
});
```

```tsx
// src/B.tsx: written by the user. A child client field on User.
export const B = iso(`
  field User.B @component {
    firstName
  }
`)(function B({ data }) {
  return <p>Hi {data.firstName}</p>;
});
```

```ts
// src/fullName.ts: written by the user. A plain client field on User.
export const fullName = iso(`
  field User.fullName {
    firstName
    lastName
  }
`)(({ data }) => `${data.firstName} ${data.lastName}`);
```

```tsx
// src/__isograph/Root/A/loader.tsx: generated. Knows only the loaders one level below.
import { loader as userLoader } from '../user/loader'; // the REST fetch, as a loader
import { loader as fullNameLoader } from '../../User/fullName/loader';
import { loader as BLoader, Component as BComponent } from '../../User/B/loader';
import { A } from '../../../A';

type AValue = { user: { fullName: PromiseWrapper<string>; B: PromiseWrapper<BValue> } };

export const loader: Loader<{ id: string }, AValue> = (params) => {
  // Starts immediately.
  const [user, releaseUser] = userLoader({ id: params.id });

  // Children start as soon as their inputs exist: here, when the user arrives.
  let releaseChildren = () => {};
  const value = wrapPromise(
    user.promise.then((userData) => {
      // Data threading: the compiler passes each child exactly the fields it selected.
      const [fullName, releaseFullName] = fullNameLoader({ firstName: userData.firstName, lastName: userData.lastName });
      const [b, releaseB] = BLoader({ firstName: userData.firstName });
      releaseChildren = () => {
        releaseFullName();
        releaseB();
      };
      return { user: { fullName, B: b } };
    }),
  );

  // Releasing A releases exactly its direct children.
  return [value, () => { releaseChildren(); releaseUser(); }];
};

// Render only reads.
export function Component({ value }: { value: PromiseWrapper<AValue> }) {
  const { user } = readPromise(value);
  return <A data={{ user: { fullName: readPromise(user.fullName), B: () => <BComponent value={user.B} /> } }} />;
}
```

```tsx
// src/__isograph/User/B/loader.tsx: generated. Nothing below B, so its loader only wraps its input.
import { B } from '../../../B';

type BValue = { firstName: string };

export const loader: Loader<{ firstName: string }, BValue> = (params) => [wrapResolvedValue(params), () => {}];

export function Component({ value }: { value: PromiseWrapper<BValue> }) {
  return <B data={readPromise(value)} />;
}
```

```ts
// src/__isograph/User/fullName/loader.ts: generated. A loader that stays subscribed to its inputs.
import { fullName } from '../../../fullName';

export const loader: Loader<{ firstName: string; lastName: string }, string> = (params) => {
  // Mechanism punted (e.g. a Pico derived node over the inputs, retained with an onChange):
  // a change to firstName recomputes fullName here, in the loader, never in render.
  const [inputs, releaseInputs] = subscribeToInputs(params); // ...
  return [wrapResolvedValue(fullName({ data: inputs.current })), releaseInputs];
};
```

```tsx
// app.tsx: the root loads, then reads. Nothing else.
import { loader as ALoader, Component as AComponent } from './__isograph/Root/A/loader';

const parentCache = new ParentCache(() => ALoader({ id: '1' }));

function App() {
  const { state } = useLazyDisposableState(parentCache);
  return (
    <Suspense fallback="Loading">
      <AComponent value={state} />
    </Suspense>
  );
}
```
