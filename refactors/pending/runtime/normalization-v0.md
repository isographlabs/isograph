# Normalization v0: target shape

Status: draft for agreement. Nothing here is implemented beyond `RuntimeConfig`, `createIsographRuntime`, and the generated `project-config.ts` and `iso.ts` exports. Reading (the reader AST, `read`, subscriptions' re-reads) is out of scope.

## Open decisions

Each line: options, then the held position.

1. Root object identity: a runtime constant `{ entityName: '__Root', id: '__ROOT' }`, or a value in `project-config.ts`. Held: runtime constant; GraphQL reserves `__` names, so no schema type collides.
2. Store key of the root's link to each root operation record: the operation type (`query`, `mutation`, `subscription`) or the root type's name (`Query`). Held: operation type.
3. Root operation records (`Query`, `Mutation`): keep a fixed id (`__ROOT`) so nested `query: Query` fields land on the record `root.query` links to, or resolve nested root-type fields through the root's link at runtime. Held: fixed id.
4. Where the root operation types are listed: `project-config.ts` (`rootOperations: { query: 'Query', mutation: 'Mutation' }`) or each normalization AST. Held: `project-config.ts`; the AST names only its operation type.
5. Record identity: per selection in the AST (today), or a per-entity table in `project-config.ts` listing only exceptions (entities without `id: ID!`), with `id` as the default. Held: exceptions-only table. It is keyed by concrete entity, so the normalizer reads the discriminator first and then looks up identity, which removes the conditional-identity scan in `recordId.ts`.
6. Discriminator: one value in `project-config.ts`, or one per abstract entity in the table. Held: one value for v0 (`__typename`); per-entity only when a protocol needs it.
7. `NormalizationEntity` (`Known` / `Discriminator`): keep, or always read the discriminator (the query selects `__typename` under every composite selection already). Held: delete; always read it.
8. `NormalizationCompositeTarget`: keep, or collapse into `Selection.selections: NormalizationSelectionSet | null`. Held: collapse.
9. `Condition` (`{ kind: 'SelectionEquals', entityName }`): keep the union, or `Conditional { entityName, selections }`. Held: `entityName` directly; no other condition kind exists.
10. Tagged strings mechanism: `string & { readonly [brand]: true }` with `declare const brand: unique symbol`. Held.
11. Tagged strings in generated literals: `'Pet' as EntityName` casts in each artifact, or plain strings branded at the runtime boundary. Held: casts; erased at build time.
12. `responseKey`: always emitted, or `null` meaning "same as `selectableName`". Held: always emitted, so `ResponseKey` and `SelectableName` never convert into each other.
13. Tags: `EntityName`, `SelectableName`, `ResponseKey`, `VariableName`, `ArgumentName`, `RecordId`, `StoreKey`, `OperationType`. Held: these eight.
14. Store fixture `query_text.*` files: flip to the collapsed format (the compiler default) or keep expanded via config. Open: user.
15. Narrowing `EntityName` to the project's entity names in generated types. Held: later; nice-to-have.

## Target generated files (pet demo, held positions)

### `src/__isograph/project-config.ts`

```ts
import type {
  EntityName,
  OperationType,
  ResponseKey,
  RuntimeConfig,
} from '@isograph/runtime';

const projectConfig: RuntimeConfig = {
  discriminatorResponseKey: '__typename' as ResponseKey,
  identityResponseKey: 'id' as ResponseKey,
  rootOperations: {
    ['query' as OperationType]: 'Query' as EntityName,
    ['mutation' as OperationType]: 'Mutation' as EntityName,
  },
  entitiesWithoutIdentity: [
    'BestFriendRelationship' as EntityName,
    'PetStats' as EntityName,
    'SetBestFriendResponse' as EntityName,
    'SetPetTaglineResponse' as EntityName,
  ],
};
export default projectConfig;
```

A record of an entity in `entitiesWithoutIdentity` gets its id from the parent record and the path, as upstream. A record of a root operation entity is at `__ROOT`. Every other record is keyed by its value under `identityResponseKey`.

### `src/__isograph/iso.ts` (runtime part; the `iso` overloads are unchanged)

```ts
import { createIsographRuntime } from '@isograph/runtime';
import projectConfig from './project-config';

export * from '@isograph/runtime';
export const { normalize, fetchEntrypoint, getOrCreateCacheForArtifact } =
  createIsographRuntime(projectConfig);
```

### `src/__isograph/Query/HomeRoute/normalization_ast.ts`

```ts
import type {
  NormalizationAst,
  OperationType,
  ResponseKey,
  SelectableName,
} from '@isograph/runtime';

const normalizationAst: NormalizationAst = {
  operation: 'query' as OperationType,
  selections: [
    {
      kind: 'Selection',
      responseKey: 'pets' as ResponseKey,
      selectableName: 'pets' as SelectableName,
      arguments: null,
      selections: [
        { kind: 'Selection', responseKey: 'id' as ResponseKey, selectableName: 'id' as SelectableName, arguments: null, selections: null },
        { kind: 'Selection', responseKey: 'age' as ResponseKey, selectableName: 'age' as SelectableName, arguments: null, selections: null },
        // firstName, lastName, nickname, picture, species, tagline: same shape
      ],
    },
  ],
};
export default normalizationAst;
```

Normalizing writes `root.query` as a link to `Query:__ROOT`, then the selections onto `Query:__ROOT`. Each `pets` item's entity comes from `__typename`, and its id from `id`.

### `src/__isograph/Mutation/SetTagline/normalization_ast.ts`

```ts
import type {
  ArgumentName,
  NormalizationAst,
  OperationType,
  ResponseKey,
  SelectableName,
  VariableName,
} from '@isograph/runtime';

const normalizationAst: NormalizationAst = {
  operation: 'mutation' as OperationType,
  selections: [
    {
      kind: 'Selection',
      responseKey: 'set_pet_tagline____input___o_id__v_id_tagline__v_tagline_c' as ResponseKey,
      selectableName: 'set_pet_tagline' as SelectableName,
      arguments: [
        [
          'input' as ArgumentName,
          {
            kind: 'Object',
            value: [
              ['id' as ArgumentName, { kind: 'Variable', name: 'id' as VariableName }],
              ['tagline' as ArgumentName, { kind: 'Variable', name: 'tagline' as VariableName }],
            ],
          },
        ],
      ],
      selections: [
        {
          kind: 'Selection',
          responseKey: 'pet' as ResponseKey,
          selectableName: 'pet' as SelectableName,
          arguments: null,
          selections: [
            { kind: 'Selection', responseKey: 'id' as ResponseKey, selectableName: 'id' as SelectableName, arguments: null, selections: null },
            { kind: 'Selection', responseKey: 'tagline' as ResponseKey, selectableName: 'tagline' as SelectableName, arguments: null, selections: null },
          ],
        },
      ],
    },
  ],
};
export default normalizationAst;
```

`SetPetTaglineResponse` is in `entitiesWithoutIdentity`, so its record id is derived from `Mutation:__ROOT` and the field's store key. `pet` is keyed by `id`.

A refinement would be `{ kind: 'Conditional', entityName: 'Pet' as EntityName, selections: [..] }`, written onto the parent's record when the record's entity is `Pet`.

## Runtime API

What `iso.ts` exports, each closed over `projectConfig`:

```ts
normalize(store: Store, ast: NormalizationAst, response: JsonObject, variables: Variables): void;
fetchEntrypoint(environment, entrypoint, variables, fetchOptions): ItemCleanupPair<PromiseWrapper<void, unknown>>;
getOrCreateCacheForArtifact(environment, entrypoint, variables, fetchOptions): ParentCache<PromiseWrapper<void, unknown>>;
```

Plus everything else `@isograph/runtime` exports, unchanged. `check` and `garbageCollect` join the closures once they read the config (identity and the root link need it).

The library's inner functions take the config first:

```ts
createIsographRuntime(config: RuntimeConfig): { normalize; fetchEntrypoint; getOrCreateCacheForArtifact };
normalize(config: RuntimeConfig, store: Store, ast: NormalizationAst, response: JsonObject, variables: Variables): void;
fetchEntrypoint(config: RuntimeConfig, environment, entrypoint, variables, fetchOptions);
getOrCreateCacheForArtifact(config: RuntimeConfig, environment, entrypoint, variables, fetchOptions);
check(config: RuntimeConfig, store: Store, ast: NormalizationAst, variables: Variables): CheckResult;
garbageCollect(config: RuntimeConfig, store: Store, retained: Iterable<RetainedQuery>): void;
```

## Out of scope

Reading: the reader AST, `read`, `readButDoNotEvaluate`, subscriptions' re-reads, and the reader artifacts. Entrypoint reads keep starting at the root operation record (`Query:__ROOT`), which they find through the root's link.

## Implementation order (after agreement)

1. Single root object (decisions 1 to 4).
2. Identity table and discriminator-first normalization (5, 6); delete `NormalizationIdentity`.
3. Delete `NormalizationEntity` and `NormalizationCompositeTarget`; collapse `Condition` (7 to 9).
4. Tagged strings (10 to 13).

Each step is one commit, pushed to origin/i2, with the artifacts regenerated.
