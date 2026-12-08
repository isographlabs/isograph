# Construction: pet demo sketch over Pico

```ts
// @isograph/runtime: the whole runtime; caching, invalidation and lifetime come from Pico
import { readDerivedOutsideComputation, releaseRetain, retainDerivedNode, type CallingNode, type DerivedNode } from '@isograph/pico-js';

/** What a data source writes into its source node: nothing yet, or a function that reads the data inside a computation. */
export type Loadable<T> = { kind: 'Pending'; promise: Promise<void> } | { kind: 'Ready'; data: (callingNode: CallingNode) => T };
export type Result<T> = { kind: 'Pending'; promise: Promise<void> } | { kind: 'Ready'; value: T };

export type Ref<T> = { readonly node: DerivedNode<Result<T>>; readonly read: () => T };

/** One entrypoint node per params, so calling the entrypoint twice with equal params reads the same node. */
export function memoByParams<P, T>(create: (params: P) => DerivedNode<Result<T>>): (params: P) => Ref<T> {
  const nodes = new Map<string, DerivedNode<Result<T>>>();
  return (params) => {
    const key = JSON.stringify(params);
    const node = nodes.get(key) ?? create(params);
    nodes.set(key, node);
    return {
      node,
      read: () => {
        const result = readDerivedOutsideComputation(node);
        if (result.kind === 'Pending') throw result.promise;
        return result.value;
      },
    };
  };
}

/** Suspends while the entrypoint is pending; retains its node while mounted and re-renders when its value changes. */
export function useRead<T>(ref: Ref<T>): T {
  const [, rerender] = useReducer((n: number) => n + 1, 0);
  useEffect(() => {
    const retain = retainDerivedNode(ref.node, rerender);
    return () => releaseRetain(retain);
  }, [ref]);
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
import { createDerivedNode, readSource } from '@isograph/pico-js';
import { memoByParams } from '@isograph/runtime';
import { graphql } from '../../project-config';
import queryText from './query_text';
import type { PetDetailRouteResponse } from './response_type';
import { resolver } from '../../../PetDetailRoute';
import { read as fullName } from '../../Pet/fullName/reader';
import { read as PetBestFriendCard } from '../../Pet/PetBestFriendCard/reader';

export default memoByParams((variables: { id: string }) => {
  const source = graphql<PetDetailRouteResponse>(queryText, variables); // a source node the fetch writes into
  return createDerivedNode((callingNode) => {
    const loadable = readSource(callingNode, source);
    if (loadable.kind === 'Pending') return loadable;
    const pet = loadable.data(callingNode).pet;
    return {
      kind: 'Ready',
      value: resolver({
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
    };
  });
});
```

```ts
// src/__isograph/Pet/PetBestFriendCard/reader.ts: generated; a pure function shared by every parent that selects it
// (a reader whose result should be cached on its own becomes a derived node read with readDerived)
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
// src/__isograph/Root/PetDetailRoute/response_type.ts: generated, the shape the query's data has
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
// src/__isograph/project-config.ts: generated, hard coded for now; the plain data source: fetch, then write the response
import { createSourceNode, writeSource, type SourceNode } from '@isograph/pico-js';
import type { Loadable } from '@isograph/runtime';

export function graphql<T>(text: string, variables: object): SourceNode<Loadable<T>> {
  let resolve = () => {};
  const source = createSourceNode<Loadable<T>>({ kind: 'Pending', promise: new Promise<void>((r) => { resolve = r; }) });
  fetch('/graphql', { method: 'POST', body: JSON.stringify({ query: text, variables }) })
    .then((response) => response.json())
    .then((body) => {
      writeSource(source, { kind: 'Ready', data: () => body.data });
      resolve();
    });
  return source;
}
```

```ts
// project-config.ts, alternative: a normalized store; the generated code above is unchanged
import { normalize, view, type Store } from '@isograph/normalized-store'; // optional package; its records are Pico source nodes

const store: Store = new Map();

export function graphql<T>(text: string, variables: object): SourceNode<Loadable<T>> {
  let resolve = () => {};
  const source = createSourceNode<Loadable<T>>({ kind: 'Pending', promise: new Promise<void>((r) => { resolve = r; }) });
  fetch('/graphql', { method: 'POST', body: JSON.stringify({ query: text, variables }) })
    .then((response) => response.json())
    .then((body) => {
      const root = normalize(store, body.data /* , ... */); // writeSource on each record field it changes
      // view: getters that readSource each field with callingNode, so a later write to any reached field recomputes the entrypoint
      writeSource(source, { kind: 'Ready', data: (callingNode) => view(callingNode, store, root) as T });
      resolve();
    });
  return source;
}
```
