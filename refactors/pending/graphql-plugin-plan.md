# GraphQL plugin implementation plan

The GraphQL plugin uses a [shared record store](#shared-store) that other data sources can use without GraphQL. The [status assessment](./graphql-plugin-status.md) covers the earlier PRs and the parts we can reuse.

Argument omission can land independently. The compiler can generate list depth and plan combined queries while the store is being built. The response writer for combined queries needs the store.

- [The request generator emits `listDepth` for each object link](./graphql-plugin/pr-graphql-list-depth.md). [The response writer](../../crates/graphql_plugin/src/fetch.ts) uses the schema’s count of list levels to normalize objects in nested lists. In [the objects fixture](../../crates/isograph_cli/tests/fixtures/compile/graphql-objects/schema.graphql), `pet` gets depth 0 and `pets` gets depth 1.
- [The request omits absent arguments](./graphql-plugin/pr-graphql-argument-omission.md) so server defaults apply. In [Pets](../../demos/pets/schema.graphql), `checkIns(Option.None, 0)` sends `skip: 0` without a limit. The server returns all six of Makayla’s check-ins. Inside a list, `Option.None` sends `null` at the same index.
- [Combined requests](./graphql-plugin/pr-graphql-combined-requests.md) put root fields and `node(id)` in one query when the call already has the ID. In [the two-pet fixture](../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-with-two-requests/src/page.ts), the page and two calls for `age` and `count` go from five requests to three. The page fetches the IDs once, then each call fetches both fields.

The [list work in progress](./async-enum/pr-graphql-list-fields-declare-their-list.md) supplies selections and unwraps on list items and the declaration of `[T!]!`.

## Types and fields

- [Nullable and nested object lists](./graphql-plugin/pr-graphql-object-lists.md) need `listDepth` and the list work above. The plugin generates an `Array` for each list and an `Option` at each nullable position. For `[[Pet]]`, the store preserves `[null, [], [null, { __typename: 'Pet', __link: 'pet-1' }]]`.
- [Objects without IDs](./graphql-plugin/pr-graphql-object-identity.md) need `listDepth`. The plugin exposes their fields and derives a key from the parent, field, arguments and every list index. Makayla’s `stats { cuteness }` returns 50 without requesting `stats.id`. Open questions concern the value of `self`, identity for nested query objects, collisions with the built-in `Root` and whether an `id` with optional arguments supplies identity.
- [Enums](./graphql-plugin/pr-graphql-enums.md) need converters in both directions. `Species.DOG` sends `"DOG"` and Makayla’s card reads `Species.DOG`. The owner decides how to handle values such as `created_asc` and whether an unknown value fails the request. The proposed check uses `listDepth` to validate selected values before any store write. Whichever PR adds enums or unions first supplies that traversal.
- [Custom scalars](./graphql-plugin/pr-graphql-scalars.md) can proceed independently once the owner decides which scalars require declarations and whether structs qualify. Arguments and results use the app’s type. `CheckIn.time` returns the timestamp as `DateTime`.
- [Input objects](./graphql-plugin/pr-graphql-input-objects.md) build on omission and enums. The plugin generates an iso struct and a recursive converter that omits absent members. Store keys use declared members in name order so equivalent `PetFilter` arguments share a cell. Custom scalar members also need the scalar mapping.

## Filtered pages in Pets

The first PR that supports both input objects and objects without IDs can show the filtered `totalCount`. Once the incoming list work also covers `PetConnection.edges: [PetEdge!]!`, [HomePage](../../demos/pets/src/HomePage.tsx) replaces six `pet(id)` selections with `pets(filter, orderBy, first, after)`. The page reads `edges { node { id PetCard } }`, `pageInfo { endCursor hasNextPage }` and `totalCount`. Filtering for dogs aged eight or older returns Makayla and Rezor.

A nested `fn` requests the next page with the same filter and order and the previous `endCursor`. With one pet per page in name order, a failed second request leaves Makayla visible. Switching filters keeps their rows separate.

## Unions and interfaces

- [Unions](./graphql-plugin/pr-graphql-unions.md) use object identity and list conversion. The plugin generates a variant per member. The writer follows the fragment for `__typename` and stores the type with the object key. One search for `"a"` displays Makayla’s name and the clinic’s city, Testville.
- [Interfaces](./graphql-plugin/pr-graphql-interfaces.md) add shared fields to those fragments. Interface and concrete readers read the same record field even when the concrete field narrows the result type. The owner decides how to handle undeclared ancestor interfaces. With `DateTime`, Pets shows `Activity.time` beside each check-in location or visit reason.

## Where queries start

- [The plugin starts a lookup on a concrete record](./graphql-plugin/pr-graphql-linked-requests.md) returned by a linked client field or reached through variants by a nested `fn`. Opening `favoritePet { PetCard }` fetches Tiberius once through `node(id)`. When no lookup exists, the owner decides whether compilation fails or the reader waits for another query.
- [Lookups on unions and interfaces](./graphql-plugin/pr-graphql-abstract-requests.md) reuse the corresponding fragments and the concrete lookup. A nested `fn` on `SearchResult` that needs only a pet’s age sends nothing for a clinic. If unreachable fields become compile errors, the owner decides which possible types must be fetchable.

## Shared store

The first implementation follows [upstream’s record store](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/IsographEnvironment.ts#L118-L173). The store looks up a record by type, then ID. Each record holds plain values by field key. Links carry both the type and ID, including links in nested lists. A missing key means the value is unknown. A present null is data. The store has no schema or request failure policy.

```ts
type StoreLink = { readonly __typename: TypeName; readonly __link: DataId };
type StoreLayerData = {
  [type: TypeName]: { [id: DataId]: StoreRecord | null } | null;
};
```

The store starts empty. The adapter resolves the selections once. A scalar selection supplies its field key. A link supplies its key, `listDepth` and child selections. A type condition supplies its type and child selections. Reads, subscriptions and collection use the same selections.

It owns record updates, [subscriptions](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/subscribe.ts#L63-L112), [retention and garbage collection](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/garbageCollection.ts#L38-L117). A write finishes before subscribers run. Ordinary query responses apply in arrival order. The [alternative read policies](./graphql-plugin/graphql-read-consistency.md) are proposals for later.

Each retain protects the records reachable from one root through its selections. Upstream also protects the last ten released selections by default. When the buffer overflows, collection follows the current links from the active and buffered roots. It removes unreachable records and empty type buckets. An unresolved selection or a layer above the base defers collection.

### GraphQL adapter

The GraphQL plugin supplies the query root (`Query.__ROOT` for Pets), converts arguments, computes [field keys](../../crates/graphql_plugin/src/graphQLFieldKey.ts) and translates response fields into writes. It projects stored fields into the existing `Cell<Async<Result<T>>>` fields. Generated `listDepth` controls recursion through links.

A GraphQL field reader returns the stored value, including a stored null. An absent field always reads as `Async.Pending`, including after a request fails or a retry starts. The adapter checks explicit nulls against the declared type before writing any response data. A null at a nullable position is a value. A null at a non-null position fails the request. Only that request records the error. [Combined queries](./graphql-plugin/pr-graphql-combined-requests.md#one-operation-per-call) illustrate both cases. The compiler supplies one nullable flag for each list and its leaf, from the outside in. For `[Pet!]!` the flags are `[false, false]`. These flags belong to the adapter. Store traversal needs only `listDepth`.

For example, a response to `node(id: "pet-1") { ... on Pet { age } }` writes the following records. A subscriber reading the new link can read the age immediately.

```ts
const records = {
  Query: { __ROOT: { 'node:id="pet-1"': { __typename: 'Pet', __link: 'pet-1' } } },
  Pet: { 'pet-1': { age: 11 } },
};
```

### Requests in the store

The adapter keeps a private record for each request. The adapter chooses a record type outside the set of schema identifiers. Its fields hold the request state and a link to the root of the requested data. The adapter retains the request record with a selection that follows the link and the requested fields. This lets the same collector release the request and any data that no other retain reaches. The store needs no request type or special case in the collector.

[Two calls with the same arguments](../../demos/pets/test/graphqlPages.test.ts#L454-L463) can finish in either order. They need different request IDs and independent cleanup. Both links can point at the same root. The adapter keeps the running operation and its cleanup outside the plain record. Cleanup prevents late replies from writing even while the release buffer protects the record.

### Store tests

The tests supply records, links and selections directly. The GraphQL integration tests cover the translation separately.

- Record tests cover equal IDs across types, `constructor` as an ID, missing and null fields, repeated links, and nullable lists at multiple depths.
- Subscription tests check the values visible during notification, unchanged writes, overlapping selections, replacement of a link, cleanup and [two IDs of the same type](https://github.com/isographlabs/isograph/pull/965). Redirecting a link to a record with the same selected value must move the subscription. A later change on the new record reaches the reader.
- Retention tests cover two callers retaining the same data, release in both orders, release during notification, retaining again and eviction in release order at buffer sizes zero, one and ten.
- Collection tests check the surviving records after each release. Cases include shared children reached through different selections, replaced links, disconnected cycles, missing records, nulls, empty lists and nested lists. The tests cover both reasons to defer collection and the first collection after each clears.

## Mutations

The [mutation proposal](./graphql-plugin/graphql-mutation-planning.md) needs an owner decision on the author API, result delivery and who owns a running submission after navigation.

- With input objects and objects without IDs, the plugin resolves the mutation root and generates a typed `setTagline` operation. The form sends one request per submit and none on render. Each call distinguishes a returned payload, a proven rejection and an unconfirmed write after a lost reply.
- With read ordering, confirmed fields update the card and detail page. An older query cannot undo the save. A second save leaves the first call’s result intact.
- After confirmed writes, pagination and missing-field recovery, the plugin refreshes affected reads. `setBestFriend` moves Tiberius between the two `hasBestFriend` filters. The `checkIn` example also needs the `NewsfeedItem` union so Pets can show how a new check-in changes page boundaries. Retrying a failed refresh sends only the read.

## Schema and editors

These PRs can proceed independently of request generation.

- [Schema diagnostics](./graphql-plugin/graphql-schema-and-editor.md#schema-diagnostics) check the query root, undefined types, extension targets and duplicate declarations in separate PRs. The compiler reports `Pte` in `[Pte!]!` at that token. The owner decides whether extensions may replace fields.
- [Identifier conflicts](./graphql-plugin/graphql-schema-and-editor.md#conflicting-identifiers) need reproductions for `graphqlStore` as an argument, `GraphQLStore` or `GraphQLFetch` as a schema type and types differing only in case. The compiler reports duplicate types. The owner decides whether the plugin maps a conflicting argument to a distinct iso parameter.
- [VS Code and Zed](./graphql-plugin/graphql-schema-and-editor.md#unsaved-schema-text) each need a PR to synchronize open GraphQL files. An unsaved edit to the description of `Pet.name` changes hover in [PetCard](../../demos/pets/src/PetCard.tsx) only in the editing client. Discarding the edit restores the saved description.
