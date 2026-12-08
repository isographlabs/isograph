# Record carriers: what a linked selection's value is

Status: rejected: the framework knows nothing about carriers (user, 2026-12-08; see the AGENTS.md invariants). Follows `refactors/past/runtime/construction.md`, which is the agreed construction model as of December 8.

## The question

In the construction model a selection set is a field. A selection that sits on the root record is `identity`: its value is its data, available in the first tick. A linked selection such as `user { Avatar bestFriend { Avatar } }` sits on `user`'s record, whose backing data arrives later. Two readings are possible:

```tsx
// A: the selection set is always there; leaves suspend.
<data.user.Avatar size={48} />                       // Avatar suspends inside, until the URL exists

// B: reading the record suspends; existence is readable.
const user = readPromise(data.user);                 // suspends until /user arrives; null when there is no user
user === null ? 'No user' : <user.Avatar size={48} />
```

The user prefers B: it is the idiomatic reading, and it makes a missing record visible where it is read.

## What B implies

`data.user` is not an object with an `Avatar` field. It is a carrier of one: `F<{ Avatar; bestFriend: F<...> } | null>`, where `F` wraps the record's backing data. The selection-set field maps over it:

```ts
// generated for a selection set on a User record
({ data, self }) => [User.map(self, (u) => (u === null ? null : data)), () => {}]
```

- `F` is a functor: the compiler needs only its `map`. The generated `data` types are concrete per entity (`PromiseWrapper<{ ... } | null>` for the REST demo's User), so no higher-kinded type appears in user code.
- Readers use `F`'s read: `readPromise` when `F` is a `PromiseWrapper`.
- Constructors are unchanged: every node is still constructed in the first tick; only reading changes.

## Decided

- The framework never names `PromiseWrapper`. The carrier comes from the entity declaration (`User = { map }`); generated code calls that `map`. In the REST demo, `PromiseWrapper` appears only in User's declaration and in the fields that fetch.
- The carrier is declared per entity, and entities mix and match: one entity's records can be plain data, another's a `PromiseWrapper`, another's a cell from the store. There is no project-wide carrier.

## Open

1. Whether the read function is part of the carrier (`{ map, read }`) so that generated components and adapters can read without naming the carrier's library; with per-entity carriers, a reader otherwise has to know each entity's carrier.
2. How carriers compose: a `PromiseWrapper` of a cell (store-integration.md's `PromiseWrapper<Cell<T>>`), a list (`F<Array<G<...>>>`), a refinement field returning null.
3. What the root record's carrier is (today: plain data, `identity`).
4. Whether a selection set on a record whose data is already present (plain carrier) should still be wrapped, so every linked selection reads the same way.
5. Typing: how the compiler learns an entity's carrier type and `map` from its declaration (see `refactors/pending/language/iso-type-annotations.md`, entity declarations with a backing type).
