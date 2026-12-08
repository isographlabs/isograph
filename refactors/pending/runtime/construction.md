# Construction: the minimal model

Status: research, December 7. No code changed. This doc replaces the four drafts that were in `i2/construction/`.

## Model

- The app is one tree of selections that starts at the `__Root` record. An entrypoint is a client field on `Root`. Mounting the entrypoint mounts the app.
- `__Root` links to the `Query`, `Mutation` and `Subscription` records under `query`, `mutation` and `subscription`. Those records keep fixed ids. Root does not hold their fields directly.
- There are no network requests in the model. Fetching, reading local storage and opening a subscription are opaque constructors attached to positions in the tree. How a field or type declares its constructors is punted.
- `construct(entrypoint, { variables, policy })` is the one operation. It walks the tree, starts the constructors whose data is missing, and returns a query ref. Reading the query ref suspends until the data under the read position exists, then renders. Composition stays iso-style: a client field selects other client fields without knowing their selections.
- The store is normalized and backed by Pico. Identity lives in a per-entity table in `project-config.ts`, not in the tree.

## The IR: one node kind

```ts
/** Every position in every client field is a Selection. */
export type Selection = {
  /** The key of this selection's value in the parent's `data`. Defaults to `field`. */
  readonly alias?: string;
  /** The stored field the edge follows. Absent: the edge stays on the same record. */
  readonly field?: SelectableName;
  /** A server field's arguments, or a client field's variable bindings. */
  readonly args?: Arguments;
  /** The selection applies only when the record's entity is `guard`; otherwise its value is null. */
  readonly guard?: EntityName;
  /** Absent: a leaf. An array: the selections at each linked record. A function: the client
   * field read at the same record, whose resolver produces the value. */
  readonly select?: ReadonlyArray<Selection> | (() => ClientField);
  /** A constructor fills the subtree under this position. */
  readonly ctor?: { readonly name: string; readonly payload: unknown; readonly lazy?: true };
};

/** The default export of a client field's artifact. An entrypoint is a ClientField on Root. */
export type ClientField = {
  readonly name: string;
  readonly select: ReadonlyArray<Selection>;
  readonly resolver: (param: ResolverParam) => unknown;
};
```

Each member exists because a pet demo case needs it. `alias` covers `friendName: firstName`. A missing `field` covers a client field reference, a refinement and `__self`. `guard` covers `asPet`, and the write walk needs it too because a non-`Pet` response object lacks the `Pet` keys. A function `select` is composition, and the thunk keeps each client field one module shared by every entrypoint. `ctor` covers `Root.query` and loadable fields (`lazy`).

The IR holds no identity (entity table), no target entity (the discriminator at write, `link.entityName` at read) and no response keys (recomputed from the field name and arguments with an encoding the compiler and the constructor share). The normalization AST disappears: the write walk reaches every server field through the client fields' `select` thunks. The four reader node kinds and the two normalization node kinds become `Selection`.

## Worked example

```ts
// Root/PetDetailRoute/client_field.ts
export default (): ClientField => ({
  name: 'Root.PetDetailRoute',
  resolver,
  select: [
    { field: 'query', ctor: { name: 'graphql', payload: { text: queryText } }, select: [
      { field: 'pet', args: [['id', { kind: 'Variable', name: 'id' }]], select: [
        { field: 'id' },
        { alias: 'fullName', select: fullName },
        { alias: 'PetStatsCard', select: PetStatsCard },
        { alias: 'PetCheckinsCard', args: [['limit', { kind: 'Literal', value: 5 }]], select: PetCheckinsCard },
        { alias: 'PetBestFriendCard', select: PetBestFriendCard },
      ] },
    ] },
  ],
});
```

```ts
// Pet/PetBestFriendCard/client_field.ts
export default (): ClientField => ({
  name: 'Pet.PetBestFriendCard',
  resolver,
  select: [
    { field: 'id' },
    { field: 'best_friend_relationship', select: [
      { field: 'picture_together' },
      { field: 'best_friend', select: [
        { field: 'id' },
        { alias: 'friendName', field: 'firstName' },
        { alias: 'fullName', select: fullName },
      ] },
    ] },
  ],
});
```

These two files, plus the client fields they import, replace today's `entrypoint.ts`, `normalization_ast.ts` and `resolver_reader.ts`. The 241-line normalization AST of `PetDetailRoute` has no counterpart.

## The interpreter

```ts
export function construct(env: Env, root: () => ClientField, p: { variables: Variables; policy: FetchPolicy }): QueryRef;
export function read(env: Env, ref: QueryRef): unknown; // throws a promise to suspend
// Internal walks over the same tree: visit (start constructors, record retention), write
// (a constructor's response into the store), check, read.
```

All walks share one switch: guard, constructor, client field, same record, edge. They differ only in the action at an edge. `construct` visits from `__Root`. At a position with a `ctor`, it checks the subtree under the policy. When data is missing, it calls the constructor from `env.constructors`, which writes its result through `write` starting at that position. When the constructor resolves, the visit resumes below the position. Mount is `construct`, then `read`. The `graphql` constructor and its response-key encoding are the only network code.

## Constructors and registrations

- Field constructors sit at `Selection.ctor`. The payload (for GraphQL, the query text of the subtree) depends on the subtree only, so a constructor inside a shared client field carries one payload for every entrypoint. Variable values arrive in the walk's scope.
- A constructor that starts because data made its position reachable (a subscription for each reachable pet) needs no extra structure. The resumed visit reaches the position, and the query ref owns the run. Runs are deduplicated across query refs by constructor, record and params. A run starts or stops only when the set of records at its position changes, never when data under them changes.
- A per-type constructor ("every `Pet` written gets `isFavorite`") is keyed by entity, so it sits in the entity table. The store owns it, because a `Pet` written only by a mutation response has no entrypoint. It runs inside the write batch when a record goes from absent to present, so no reader sees the record without it. Garbage collection disposes it with the record.
- A loadable field is a `lazy` constructor. Its arguments come from a hook at render time and its loads come from user events, so construction skips the position and reading it yields a function that constructs it. That function is the second way to start construction.

## Why the store stays normalized

`SetTagline` while `HomeRoute` and `PetDetailRoute` are mounted shows the cost of dropping it. Normalized, the mutation writes `Pet:0.tagline` once, and Pico reruns `PetSummaryCard` on `Pet:0` on every screen. Per-entrypoint caches leave `HomeRoute` showing the old tagline, and nothing reports it. Every fix that stays inside the model (refetch every ref that holds a `Pet`, or an index from `(typename, id)` to positions) rebuilds identity, which is the normalized store. Per-type constructors need that identity anyway. The same identity also gives cache hits across entrypoints for `IfNecessary`, one subscription for a pet that two screens reach, and agreement when two responses disagree.

The costs are memory per stored value (a Pico source node per field, unmeasured), a map lookup per field on write and read, reachability garbage collection, and records merged by a wrong identity entry.

## IR or generated code

Generated code can call one shared generated function per client field, so it duplicates nothing across entrypoints. The comparison comes down to three things.

- Size. For `Pet.PetBestFriendCard`, measured with esbuild minify and gzip -9, the IR is 226 B gzip. Generated code covering read, write and retention is at least 479 B gzip, and that lower bound omits guards, suspension, check and response keys. Generated code emits one function per walk per client field; the IR adds each walk to the runtime once.
- Cost of a new walk. Prefetch on hover, devtools, persistence and garbage collection are a new runtime function over existing artifacts under the IR, and a compiler change plus regenerated artifacts in every app under codegen.
- Read speed. Generated code avoids the per-selection dispatch and stays monomorphic. Nobody has measured the gap. Reads run on mount and after a store change touches a read's records, and resolver results are cached.

Held: the IR is the source of truth. If profiling shows the read walk dominating, the compiler emits generated read functions from the IR for hot client fields only.

## Held position

One IR with one `Selection` kind, constructors at nodes and in the entity table, a small interpreter, a normalized Pico store, data-reachable constructors owned by the query ref, per-type constructors owned by the store. The next step is to measure read speed: the IR interpreter against generated readers on the pet demo.

## Open decisions (held option after the colon)

1. Response keys recomputed from an encoding shared by the compiler and the constructor, or a position-to-key table in the payload: shared encoding.
2. Per-type constructors declared statically in project config or added by construction: static, so the result does not depend on which entrypoint wrote the record first.
3. Per-type constructor fires on absent to present only, or on every write: absent to present; values derived from data are derived nodes.
4. A disposed query ref aborts an in-flight constructor or lets it write: lets it write.
5. A mutation is a construction (`Root.SetTagline` with policy `Always`) whose query ref reads the mutation output: yes.
6. `read` suspends on missing data only while a constructor that could write it is pending: yes; otherwise it throws.
7. `lazy` as an IR flag or a constructor property: IR flag, because the user writes it per selection.
8. Scalar records and client pointers: not in v0; each adds a branch to the switch, not a node kind.
