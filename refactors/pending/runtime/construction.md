# Construction

Status: sketch of the user's model, December 7. No code changed.

## Model

- An entrypoint is a client field on `Root`. Mounting the entrypoint mounts the app. `__Root` links to the `Query`, `Mutation` and `Subscription` records.
- Construction is the only operation. `construct(entrypoint, { variables, policy })` returns a query ref. Reading the query ref suspends until its data exists, then renders.
- The model has no network requests. Fetching, reading local storage and opening a subscription are opaque constructors. How a field or type declares its constructors is punted.
- Construction traverses the entrypoint's selections and does the right thing at each position: it calls the constructor at that position, traverses what the constructor returns, and calls the nested constructors.
- Composition stays iso-style. Each client field compiles to one generated function that its parents call, so no logic is copied between entrypoints.

## Generated code

The library keeps only these types:

```ts
/** Starts work for `params`, calls `emit` with each value, and returns its cleanup. */
export type Constructor<TParams, TValue> = (params: TParams, emit: (value: TValue) => void) => () => void;

/** Returns the value, or throws a promise while a constructor above it has not emitted. */
export type Read<T> = () => T;

export type QueryRef<T> = { readonly read: Read<T>; readonly dispose: () => void };

/** Owns every constructor started below one position, and disposes them together. */
export type Ctx = {
  run<TParams, TValue, T>(constructor: Constructor<TParams, TValue>, params: TParams, build: (ctx: Ctx, value: TValue) => Read<T>): Read<T>;
};

export type FetchPolicy = { kind: 'Always' } | { kind: 'ReuseRetained' };

export function construct<TVariables, T>(entrypoint: (ctx: Ctx, variables: TVariables) => Read<T>, params: { variables: TVariables; policy: FetchPolicy }): QueryRef<T>;
```

`Root.PetDetailRoute`, the source `field Root.PetDetailRoute($id: ID!) { query { pet(id: $id) { id fullName PetStatsCard PetCheckinsCard(limit: 5) PetBestFriendCard bestFriend { fullName } owner { OwnerBadge } } } }`:

```ts
// Root/PetDetailRoute/construct.ts (generated)
import { graphql } from '../../project-config'; // the constructor at Root.query
import queryText from './query_text';
import type { PetDetailRouteResponse } from './response_type';
import { resolver } from '../../../PetDetailRoute';
import { construct as fullName } from '../../Pet/fullName/construct';
import { construct as PetStatsCard } from '../../Pet/PetStatsCard/construct';
import { construct as PetCheckinsCard } from '../../Pet/PetCheckinsCard/construct';
import { construct as PetBestFriendCard } from '../../Pet/PetBestFriendCard/construct';
import { construct as OwnerBadge } from '../../Owner/OwnerBadge/construct';

export function construct(ctx: Ctx, variables: { id: string }): Read<string> {
  const query = ctx.run(graphql, { text: queryText, variables }, (ctx, response: PetDetailRouteResponse) => {
    const pet = response.pet;
    if (pet === null) {
      return () => ({ pet: null });
    }
    const petFullName = fullName(ctx, pet);
    const stats = PetStatsCard(ctx, pet);
    const checkins = PetCheckinsCard(ctx, pet, { limit: 5 });
    const bestFriendCard = PetBestFriendCard(ctx, pet);
    const bestFriendFullName = pet.bestFriend === null ? null : fullName(ctx, pet.bestFriend);
    const ownerBadge = OwnerBadge(ctx, pet.owner);
    return () => ({
      pet: {
        id: pet.id,
        fullName: petFullName(),
        PetStatsCard: stats(),
        PetCheckinsCard: checkins(),
        PetBestFriendCard: bestFriendCard(),
        bestFriend: bestFriendFullName === null ? null : { fullName: bestFriendFullName() },
        owner: { OwnerBadge: ownerBadge() },
      },
    });
  });
  return () => resolver({ data: query() });
}
```

`Pet.PetBestFriendCard` is a shared function. Every parent that selects it calls it with the response object at its position:

```ts
// Pet/PetBestFriendCard/construct.ts (generated)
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

`PetBestFriendCardInput` is the response shape that this field and the fields it selects need. A parent's response type is assignable to it, so the compiler checks composition. No AST exists: each traversal step is a line of generated code.

## Registration

Construction registers two kinds of constructors.

1. A constructor triggered by returned data. Example: `PetCheckinsCard` opens a subscription for `pet.id`. Generated code calls `ctx.run(petCheckinsSubscription, { id: pet.id }, build)` during traversal. The subscription's emits rebuild the subtree under that position.
2. A per-type constructor. Example: every `Pet` gets `isFavorite` initialized. The compiler knows every position whose type is `Pet`, so generated code calls `ctx.run(onPet, { id: pet.id }, build)` at each of them. The ctx runs one instance per (constructor, params) pair.

By default the entrypoint owns both kinds. Every `ctx.run` belongs to the query ref's ctx tree, and `dispose` cleans everything up. When a constructor emits again, the subtree below it rebuilds, and a child whose (constructor, params) pair is unchanged keeps running instead of restarting.

If per-type constructors are owned by the store instead, they fire on every write of a `Pet`, including writes from other entrypoints and from mutations, and they live as long as the record. That needs an identity map keyed by (type, id), which is a normalized store.

## Open question: a normalized store

This sketch has no store. Each query ref holds its own constructed values. It saves normalize, check, garbage collection and the identity table. It gives up consistency between screens: after `SetTagline`, a mounted `HomeRoute` keeps showing the old tagline until its own constructor emits again. It also gives up cache hits across entrypoints, so `bestFriend { fullName }` data in one response does not satisfy another entrypoint.

## Open decisions

- Normalized store or not. No held option. It depends on whether the target apps need consistency between screens.
- Owner of per-type constructors. Held: the entrypoint, because its lifetime is the query ref's and needs no registry. This holds only while no data reaches the app outside an entrypoint.
- When a constructor re-runs. Held: only when the constructor above it emits again and its params changed, so an unrelated update does not restart a subscription.
- Fetch policy without a store. Held: a cache of retained query refs keyed by (entrypoint, variables), so `ReuseRetained` returns a retained ref and `Always` constructs a new one.
- Positions whose params come from render, such as loadable fields with a `limit` chosen by a hook. Held: construction stores a deferred constructor at that position, and reading calls it. Construction then has two entry points.
- How fields and types declare constructors. Punted by the user.
