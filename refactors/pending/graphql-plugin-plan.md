# GraphQL plugin implementation plan

The next three GraphQL plugin PRs can land independently.

- [The request generator emits `listDepth` for each object link](./graphql-plugin/pr-graphql-list-depth.md). [The response writer](../../crates/graphql_plugin/src/fetch.ts) uses the schema’s count of list levels to normalize objects and follow cached links on failure and retry. In [the objects fixture](../../crates/isograph_cli/tests/fixtures/compile/graphql-objects/schema.graphql), `pet` gets depth 0 and `pets` gets depth 1.
- [The request omits absent arguments](./graphql-plugin/pr-graphql-argument-omission.md) so server defaults apply. In [Pets](../../demos/pets/schema.graphql), `checkIns(Option.None, 0)` sends `skip: 0` without a limit. The server returns all six of Makayla’s check-ins. Inside a list, `Option.None` sends `null` at the same index.
- [Combined requests](./graphql-plugin/pr-graphql-combined-requests.md) put root fields and `node(id)` in one query when the call already has the ID. In [the two-pet fixture](../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-with-two-requests/src/page.ts), the page and two calls for `age` and `count` go from five requests to three. The page fetches the IDs once, then each call fetches both fields.

The [list work in progress](./async-enum/pr-graphql-list-fields-declare-their-list.md) supplies selections and unwraps on list items and the declaration of `[T!]!`.

## Types and fields

- [Nullable and nested object lists](./graphql-plugin/pr-graphql-object-lists.md) need `listDepth` and the list work above. The plugin generates an `Array` for each list and an `Option` at each nullable position. For `[[Pet]]`, the store preserves `[null, [], [null, 'pet-1']]`.
- [Objects without IDs](./graphql-plugin/pr-graphql-object-identity.md) need `listDepth`. The plugin exposes their fields and derives a key from the parent, field, arguments and every list index. Makayla’s `stats { cuteness }` returns 50 without requesting `stats.id`. Open questions concern the value of `self`, identity for nested query objects, collisions with the built-in `Root` and whether an `id` with optional arguments supplies identity.
- [Enums](./graphql-plugin/pr-graphql-enums.md) need converters in both directions. `Species.DOG` sends `"DOG"` and Makayla’s card reads `Species.DOG`. The owner decides how to handle values such as `created_asc` and whether an unknown value fails the request. The proposed check uses `listDepth` to validate selected values before any store write. Whichever PR adds enums or unions first supplies that traversal.
- [Custom scalars](./graphql-plugin/pr-graphql-scalars.md) can proceed independently once the owner decides which scalars require declarations and whether structs qualify. Arguments and results use the app’s type. `CheckIn.time` returns the timestamp as `DateTime`.
- [Input objects](./graphql-plugin/pr-graphql-input-objects.md) build on omission and enums. The plugin generates an iso struct and a recursive converter that omits absent members. Store keys use declared members in name order so equivalent `PetFilter` arguments share a cell. Custom scalar members also need the scalar mapping.

## Filtered pages in Pets

The first PR that supports both input objects and objects without IDs can show the filtered `totalCount`. Once the incoming list work also covers `PetConnection.edges: [PetEdge!]!`, [HomePage](../../demos/pets/src/HomePage.tsx) replaces six `pet(id)` selections with `pets(filter, orderBy, first, after)`. The page reads `edges { node { id PetCard } }`, `pageInfo { endCursor hasNextPage }` and `totalCount`. Filtering for dogs aged eight or older returns Makayla and Rezor.

A nested `fn` requests the next page with the same filter and order and the previous `endCursor`. With one pet per page in name order, a failed second request leaves Makayla visible. Switching filters keeps their rows separate.

## Unions and interfaces

- [Unions](./graphql-plugin/pr-graphql-unions.md) use object identity and list conversion. The plugin generates a variant per member. The writer follows the fragment for `__typename` and stores the type with the object key. One search for `"a"` displays Makayla’s name and the clinic’s city, Testville.
- [Interfaces](./graphql-plugin/pr-graphql-interfaces.md) add shared fields to those fragments. Interface and concrete readers share a cell even when the concrete field narrows the result type. The owner decides whether to store the type on every link and how to handle undeclared ancestor interfaces. With `DateTime`, Pets shows `Activity.time` beside each check-in location or visit reason.

## Where queries start

- [The plugin starts a lookup on a concrete record](./graphql-plugin/pr-graphql-linked-requests.md) returned by a linked client field or reached through variants by a nested `fn`. Opening `favoritePet { PetCard }` fetches Tiberius once through `node(id)`. When no lookup exists, the owner decides whether compilation fails or the reader waits for another query.
- [Lookups on unions and interfaces](./graphql-plugin/pr-graphql-abstract-requests.md) reuse the corresponding fragments and the concrete lookup. A nested `fn` on `SearchResult` that needs only a pet’s age sends nothing for a clinic. If unreachable fields become compile errors, the owner decides which possible types must be fetchable.

## Shared store

The [proposed read policies](./graphql-plugin/graphql-read-consistency.md) need owner approval. The first two PRs are independent.

- Each cell keeps the value from the last request started among those that succeeded. A late first response can supply a missing name without replacing the second call’s list.
- The store tracks which requests can fill each missing cell. A failure leaves the cell pending while another request can succeed. Disposing the last retry restores the error.
- With both rules, the plugin repeats an affected query when a changed link exposes missing fields. When another page adds Henry, the home page gets his name without reopening. The design must bound repeats and prevent a replacement at the same position from inheriting the previous object’s fields.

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
