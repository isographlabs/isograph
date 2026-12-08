# Construction: pet demo sketch

```ts
// @isograph/runtime: the whole runtime
export type Constructor<P, T> = (params: P, emit: (value: T) => void) => () => void; // returns dispose

/** For each value `outer` emits, dispose the previous inner constructor, start `inner(value)`, and forward its values. */
export function switchMap<P, A, B>(outer: Constructor<P, A>, inner: (value: A) => Constructor<void, B>): Constructor<P, B> {
  return (params, emit) => {
    let disposeInner = () => {};
    const disposeOuter = outer(params, (value) => {
      disposeInner();
      disposeInner = inner(value)(undefined, emit);
    });
    return () => { disposeInner(); disposeOuter(); };
  };
}

/** Starts every constructor; emits the array of their latest values once each has emitted, and again on every later emit. */
export function all<T>(constructors: ReadonlyArray<Constructor<void, T>>): Constructor<void, ReadonlyArray<T>> {
  return (_, emit) => {
    // ...
    return () => { /* dispose each */ };
  };
}

/** A constructor that emits once and never needs disposing. */
export const just = <T>(value: T): Constructor<void, T> => (_, emit) => { emit(value); return () => {}; };

export type Ref<T> = { readonly read: () => T; readonly dispose: () => void; readonly subscribe: (listener: () => void) => () => void };

/** Starts `constructor`. `read` throws a promise until the first emit, then returns the latest value. */
export function mount<P, T>(constructor: Constructor<P, T>, params: P): Ref<T> {
  let state: { kind: 'Pending'; promise: Promise<void>; resolve: () => void } | { kind: 'Ready'; value: T };
  let resolve = () => {};
  state = { kind: 'Pending', promise: new Promise<void>((r) => { resolve = r; }), resolve };
  const listeners = new Set<() => void>();
  const dispose = constructor(params, (value) => {
    const pending = state.kind === 'Pending' ? state : null;
    state = { kind: 'Ready', value };
    pending?.resolve();
    listeners.forEach((listener) => listener());
  });
  return {
    read: () => { if (state.kind === 'Pending') throw state.promise; return state.value; },
    dispose,
    subscribe: (listener) => { listeners.add(listener); return () => { listeners.delete(listener); }; },
  };
}

/** Suspends until the first emit; re-renders on every later emit. */
export function useRead<T>(ref: Ref<T>): T {
  useSyncExternalStore(ref.subscribe, () => { try { return ref.read(); } catch { return undefined; } });
  return ref.read();
}
```

```ts
// src/app.tsx: written by the user; mounting the entrypoint mounts the app
const petDetail = iso(`entrypoint Root.PetDetailRoute`);
const ref = petDetail({ id: '0' });
function App() {
  return useRead(ref); // or ref.read() outside React
}
```

```ts
// src/PetDetailRoute.ts: written by the user
export const PetDetailRoute = iso(`
  field Root.PetDetailRoute($id: ID!) {
    query {
      pet(id: $id) {
        id
        fullName
        PetBestFriendCard
        bestFriend { fullName }
      }
    }
  }
`)(function PetDetailRoute({ data }) {
  return data.query.pet?.fullName ?? 'No pet with that id';
});
```

```ts
// src/PetBestFriendCard.ts: written by the user
export const PetBestFriendCard = iso(`
  field Pet.PetBestFriendCard {
    id
    best_friend_relationship {
      picture_together
      best_friend { id friendName: firstName fullName }
    }
  }
`)(function PetBestFriendCard({ data }) {
  return data.best_friend_relationship?.best_friend.friendName ?? 'Nobody';
});
```

```ts
// src/__isograph/Root/PetDetailRoute/entrypoint.ts: generated; Babel replaces iso(`entrypoint Root.PetDetailRoute`) with this
import { mount } from '@isograph/runtime';
import { PetDetailRouteConstructor } from './constructor';
export default (params: { id: string }) => mount(PetDetailRouteConstructor, params);
```

```ts
// src/__isograph/Root/PetDetailRoute/constructor.ts: generated
import { switchMap, just, type Constructor } from '@isograph/runtime';
import { graphql } from '../../project-config';
import queryText from './query_text';
import type { PetDetailRouteResponse } from './response_type';
import { resolver } from '../../../PetDetailRoute';
import { read as fullName } from '../../Pet/fullName/reader';
import { read as PetBestFriendCard } from '../../Pet/PetBestFriendCard/reader';

export const PetDetailRouteConstructor: Constructor<{ id: string }, string> = (variables, emit) =>
  switchMap(graphql, (response: PetDetailRouteResponse) => {
    const pet = response.pet;
    return just(
      resolver({
        data: {
          query: {
            pet: pet === null ? null : {
              id: pet.id,
              fullName: fullName(pet),
              PetBestFriendCard: PetBestFriendCard(pet),
              bestFriend: pet.bestFriend === null ? null : { fullName: fullName(pet.bestFriend) },
            },
          },
        },
      }),
    );
    // a reader with constructors inside (e.g. a subscription) would be a Constructor, combined here with `all`
  })({ text: queryText, variables }, emit);
```

```ts
// src/__isograph/Pet/PetBestFriendCard/reader.ts: generated; a pure function, shared by every parent that selects it
import type { PetBestFriendCardInput } from './input_type';
import { resolver } from '../../../PetBestFriendCard';
import { read as fullName } from '../fullName/reader';

export function read(pet: PetBestFriendCardInput): string {
  const relationship = pet.best_friend_relationship;
  return resolver({
    data: {
      id: pet.id,
      best_friend_relationship: relationship === null ? null : {
        picture_together: relationship.picture_together,
        best_friend: { id: relationship.best_friend.id, friendName: relationship.best_friend.firstName, fullName: fullName(relationship.best_friend) },
      },
    },
  });
}
```

```ts
// src/__isograph/Pet/PetBestFriendCard/input_type.ts: generated, the response shape this field and its selections need
export type PetBestFriendCardInput = {
  readonly id: string;
  readonly best_friend_relationship: {
    readonly picture_together: string | null;
    readonly best_friend: { readonly id: string; readonly firstName: string; readonly lastName: string };
  } | null;
};
```

```ts
// src/__isograph/Root/PetDetailRoute/response_type.ts: generated, the shape `graphql` emits for this query
import type { PetBestFriendCardInput } from '../../Pet/PetBestFriendCard/input_type';
export type PetDetailRouteResponse = {
  readonly pet: (PetBestFriendCardInput & {
    readonly firstName: string;
    readonly lastName: string;
    readonly bestFriend: { readonly firstName: string; readonly lastName: string } | null;
  }) | null;
};
```

```ts
// src/__isograph/project-config.ts: generated, hard coded for now; caching and fetch policy live inside the constructor
import type { Constructor } from '@isograph/runtime';
const cache = new Map<string, unknown>();
export const graphql: Constructor<{ text: string; variables: object }, unknown> = (params, emit) => {
  const key = params.text + JSON.stringify(params.variables);
  if (cache.has(key)) { emit(cache.get(key)); return () => {}; }
  let live = true;
  fetch('/graphql', { method: 'POST', body: JSON.stringify({ query: params.text, variables: params.variables }) })
    .then((response) => response.json())
    .then((body) => { cache.set(key, body.data); if (live) emit(body.data); });
  return () => { live = false; };
};
```

```ts
// project-config.ts, alternative: a normalized store; the generated code above is unchanged
import { normalize, view, watch, type Store } from '@isograph/normalized-store'; // optional package
const store: Store = new Map();
export const graphql: Constructor<{ text: string; variables: object }, unknown> = (params, emit) => {
  let live = true;
  let unwatch = () => {};
  fetch('/graphql', { method: 'POST', body: JSON.stringify({ query: params.text, variables: params.variables }) })
    .then((response) => response.json())
    .then((body) => {
      if (!live) return;
      const root = normalize(store, body.data /* , ... */); // writes records, returns the root link
      unwatch = watch(store, root, () => emit(view(store, root))); // a later write to a reached record re-emits
      emit(view(store, root)); // getters that read the record's fields; a link field's getter returns view(store, target)
    });
  return () => { live = false; unwatch(); };
};
```
