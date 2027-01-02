# What the GraphQL plugin builds for Pets

The GraphQL plugin generates queries and mutations from app selections. In Pets, a user can browse a filtered list, open a pet’s profile and edit its tagline.

## Saving a tagline

Submitting the form sends one [`setTagline` mutation](./graphql-plugin/graphql-mutation-planning.md). Makayla’s card and detail page immediately show the optimistic tagline. Each submission has its own outcome.

- Confirmation replaces the optimistic text with the server’s text. An older query cannot undo the save.
- A proven rejection rolls back only that submission.
- A lost reply leaves the save unconfirmed. The app checks the server before resubmitting.

An [input object](../past/graphql-plugin/pr-graphql-input-objects.md) is an iso struct when the plugin supports every member, including those inside lists and nested inputs. `SetTaglineInput` needs only `ID!` and `String!`. The [payload has no ID](../past/graphql-plugin/pr-graphql-object-identity.md), but the returned pet has one, so both views update from the same record.

## Browsing pets

[HomePage](../../demos/pets/src/HomePage.tsx) selects the [cards](../past/async-enum/pr-graphql-list-fields-declare-their-list.md) of the first six pets from `pets(filter, orderBy, first, after)`. The plugin supports all four arguments: `filter` is the [input object](../past/graphql-plugin/pr-graphql-input-objects.md) `PetFilter`, and `orderBy` is the [enum](../past/graphql-plugin/pr-graphql-enum-arguments.md) `PetOrder`. The filter, the total count and the next page are still missing on the page.

Filtering for dogs aged eight or older gives two results. With one pet per page in name order, the first page shows Makayla. The next request keeps the filter and order and passes the previous `endCursor` as `after`. Success adds Rezor. Failure leaves Makayla visible.

Opening [details](../../demos/pets/src/PetDetails.tsx) sends [one generated query](./graphql-plugin/pr-graphql-combined-requests.md) for `viewer` at the query root and `owners` under `node(id)`. The page compares their IDs to show whether the viewer owns the pet.

## Shared store

The [store](../../libs/isograph-store/src/index.ts) works across data sources. It identifies records by type and ID and notifies subscribers after each complete update. Retained selections keep reachable records alive. Collection removes unreachable records.

### GraphQL adapter

The adapter uses the same converted arguments for request variables and [field keys](../../crates/graphql_plugin/src/graphQLFieldKey.ts). [`Option.None`](../past/graphql-plugin/pr-graphql-argument-omission.md) omits an argument or input member. In a list it sends null at that position. A field cell returns `Option.None` for a stored null and `Async.Pending` for a missing field.

### Requests in the store

Each request records its own success or failure. A null at a non-null position fails the request before any write. A failed request leaves stored fields unchanged. Cleanup prevents late writes.

The [entrypoint retention proposal](./graphql-plugin/pr-graphql-entrypoint-retention.md) groups all nested `fn` calls under the entrypoint. Only the entrypoint enters the GC release buffer.

## Other schema features

- A [field whose type is an enum](./graphql-plugin/pr-graphql-enums.md), such as `Pet.species`, gives the card a typed variant.
- [Nested and nullable lists](../past/graphql-plugin/pr-graphql-object-lists.md) preserve positions. A missing pet in `petsById` leaves a null at that ID’s index.
- The [search union](./graphql-plugin/pr-graphql-unions.md) distinguishes pets from clinics. The [`Activity` interface](./graphql-plugin/pr-graphql-interfaces.md) exposes `time` as the [custom scalar `DateTime`](./graphql-plugin/pr-graphql-scalars.md). Each activity shows the check-in location or visit reason.
- A [linked client field](./graphql-plugin/pr-graphql-linked-requests.md) or [nested `fn` on a search result](./graphql-plugin/pr-graphql-abstract-requests.md) can fetch more fields by ID.
- [Schema diagnostics and editor support](./graphql-plugin/graphql-schema-and-editor.md) report errors at the offending declaration and update hover from unsaved schema edits.

The [read-only GitHub browser](./github-demo.md) uses queries and the shared store. Pets exercises mutations.
