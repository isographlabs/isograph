# Construction: pet demo sketch

```ts
// @isograph/runtime/construct.ts: every runtime function the generated code calls
import { useSyncExternalStore } from 'react';

export type Constructor<TParams, TValue> = (params: TParams, emit: (value: TValue) => void) => () => void;
export type Read<T> = () => T;
export type Ctx = {
  run<TParams, TValue, T>(constructor: Constructor<TParams, TValue>, params: TParams, build: (ctx: Ctx, value: TValue) => Read<T>): Read<T>;
};
export type FetchPolicy = { kind: 'Always' } | { kind: 'ReuseRetained' };
export type QueryRef<T> = {
  readonly read: Read<T>;
  readonly dispose: () => void;
  readonly subscribe: (listener: () => void) => () => void;
  readonly version: () => number;
};

type RunState<T> = { kind: 'Pending'; promise: Promise<void> } | { kind: 'Ready'; read: Read<T> };

function createCtx(notify: () => void): { ctx: Ctx; dispose: () => void } {
  const cleanups: Array<() => void> = [];
  const ctx: Ctx = {
    run(constructor, params, build) {
      let resolve: () => void = () => {};
      let state: RunState<ReturnType<typeof build> extends Read<infer T> ? T : never> = {
        kind: 'Pending',
        promise: new Promise<void>((r) => { resolve = r; }),
      };
      let child: { dispose: () => void } | null = null;
      const stop = constructor(params, (value) => {
        child?.dispose();
        const next = createCtx(notify);
        child = next;
        state = { kind: 'Ready', read: build(next.ctx, value) };
        resolve();
        notify();
      });
      cleanups.push(() => { child?.dispose(); stop(); });
      return () => {
        if (state.kind === 'Pending') {
          throw state.promise;
        }
        return state.read();
      };
    },
  };
  return { ctx, dispose: () => cleanups.splice(0).forEach((cleanup) => cleanup()) };
}

const retained = new Map<unknown, Map<string, QueryRef<unknown>>>();

export function construct<TVariables, T>(
  entrypoint: (ctx: Ctx, variables: TVariables) => Read<T>,
  params: { variables: TVariables; policy: FetchPolicy },
): QueryRef<T> {
  const key = JSON.stringify(params.variables);
  const byVariables = retained.get(entrypoint) ?? new Map<string, QueryRef<unknown>>();
  retained.set(entrypoint, byVariables);
  const existing = byVariables.get(key);
  if (params.policy.kind === 'ReuseRetained' && existing !== undefined) {
    return existing as QueryRef<T>;
  }
  const listeners = new Set<() => void>();
  let version = 0;
  const root = createCtx(() => { version += 1; listeners.forEach((listener) => listener()); });
  const ref: QueryRef<T> = {
    read: entrypoint(root.ctx, params.variables),
    dispose: () => { byVariables.delete(key); root.dispose(); },
    subscribe: (listener) => { listeners.add(listener); return () => { listeners.delete(listener); }; },
    version: () => version,
  };
  byVariables.set(key, ref);
  return ref;
}

/** Suspends while `ref.read` throws a promise, and re-renders when any constructor below it emits again. */
export function useRead<T>(ref: QueryRef<T>): T {
  useSyncExternalStore(ref.subscribe, ref.version);
  return ref.read();
}
```

```ts
// src/PetDetailRoute.ts: the entrypoint, written by the user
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
// src/PetBestFriendCard.ts: a reader, written by the user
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
// src/__isograph/Root/PetDetailRoute/construct.ts: generated
import { graphql } from '../../project-config';
import queryText from './query_text';
import type { PetDetailRouteResponse } from './response_type';
import { resolver } from '../../../PetDetailRoute';
import { construct as fullName } from '../../Pet/fullName/construct';
import { construct as PetBestFriendCard } from '../../Pet/PetBestFriendCard/construct';

export function construct(ctx: Ctx, variables: { id: string }): Read<string> {
  const query = ctx.run(graphql, { text: queryText, variables }, (ctx, response: PetDetailRouteResponse) => {
    const pet = response.pet;
    if (pet === null) {
      return () => ({ pet: null });
    }
    const petFullName = fullName(ctx, pet);
    const bestFriendCard = PetBestFriendCard(ctx, pet);
    const bestFriendFullName = pet.bestFriend === null ? null : fullName(ctx, pet.bestFriend);
    return () => ({
      pet: {
        id: pet.id,
        fullName: petFullName(),
        PetBestFriendCard: bestFriendCard(),
        bestFriend: bestFriendFullName === null ? null : { fullName: bestFriendFullName() },
      },
    });
  });
  return () => resolver({ data: { query: query() } });
}
```

```ts
// src/__isograph/Pet/PetBestFriendCard/construct.ts: generated, shared by every parent that selects it
import type { PetBestFriendCardInput } from './input_type';
import { resolver } from '../../../PetBestFriendCard';
import { construct as fullName } from '../fullName/construct';

export function construct(ctx: Ctx, pet: PetBestFriendCardInput): Read<string> {
  const relationship = pet.best_friend_relationship;
  const friendFullName = relationship === null ? null : fullName(ctx, relationship.best_friend);
  return () =>
    resolver({
      data: {
        id: pet.id,
        best_friend_relationship:
          relationship === null || friendFullName === null
            ? null
            : {
                picture_together: relationship.picture_together,
                best_friend: { id: relationship.best_friend.id, friendName: relationship.best_friend.firstName, fullName: friendFullName() },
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
// src/__isograph/project-config.ts: generated, hard coded for now
import type { Constructor } from '@isograph/runtime';
export const graphql: Constructor<{ text: string; variables: object }, unknown> = (params, emit) => {
  let live = true;
  fetch('/graphql', { method: 'POST', body: JSON.stringify({ query: params.text, variables: params.variables }) })
    .then((response) => response.json())
    .then((body) => { if (live) emit(body.data); });
  return () => { live = false; };
};
```

```ts
// project-config.ts, alternative: the same generated code over a normalized store; only the constructor changes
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
      unwatch = watch(store, root, () => emit(view(store, root))); // another write to a reached record re-emits
      emit(view(store, root)); // view: getters that read the record's fields; a link field's getter returns view(store, target)
    });
  return () => { live = false; unwatch(); };
};
```

```ts
// app.tsx: mounting the entrypoint mounts the app
const ref = construct(PetDetailRouteConstruct, { variables: { id: '0' }, policy: { kind: 'Always' } });
function App() {
  return useRead(ref); // suspends until `graphql` emits, then renders
}
```
