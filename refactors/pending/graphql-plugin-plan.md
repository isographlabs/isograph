# Remaining work on the GraphQL plugin

The GraphQL plugin needs to return the right value for lists, read the rest of the [Pets schema](../../demos/pets/schema.graphql) and let an app submit a change and see its result. The [async enum review](./async-enum/async-enum-review.md) identifies a regression in five fixtures. Repairing the lists comes first.

The [plugin overview](./graphql-plugin.md) describes how a selection becomes a request. The [audit of the open PRs](./graphql-plugin-status.md) explains why the old stack cannot serve as the implementation order. The proposed PRs below start from the store on `i2`. A field that can change keeps its Cell. A request can be pending or fail. Neither property depends on whether the value inside is a list.

## 1. Make lists of objects work again

The [objects fixture](../../crates/isograph_cli/tests/fixtures/compile/graphql-objects/run.expected#L32-L77) has the right IDs in the store. The page gets the same object with undefined fields for zero pets and two pets. Three existing PR designs address different parts of that failure, in order.

1. [Braces select fields on each item](./async-enum/pr-braces-are-on-each-item-of-a-list.md). This determines the receiver of `name`.
2. [Unwraps reach fields inside lists](./async-enum/pr-types-in-front-go-through-lists.md). The generated reader and its TypeScript type must agree on where the array remains.
3. [The GraphQL field declares its list](./async-enum/pr-graphql-list-fields-declare-their-list.md). The declaration for `[Pet!]!` becomes `Cell<Async<Result<Array<Pet>>>>`. The plan can now visit the items instead of reading `name` on the container.

All five [affected fixtures](./async-enum/async-enum-review.md#graphql-loses-both-empty-and-populated-lists) must preserve the selected data. In particular, the page must receive Henry followed by Makayla for `pets` and an empty array for `noPets`. The Pets detail page exercises the same path through `potentialBestFriends`.

## 2. Start the independent changes alongside the list repair

- [The compiler supplies the list depth of each link](./graphql-plugin/pr-graphql-list-depth.md). Both normalization and the traversal after a failed request need the same shape. This change can land with the current reader.
- [A missing optional argument stays out of the variables](./graphql-plugin/pr-graphql-argument-omission.md). A missing item in a list stays in its position. This leaves explicit null at an argument or object member as a separate question.
- [Enums](./graphql-plugin/pr-graphql-enums.md) and [custom scalars](./graphql-plugin/pr-graphql-scalars.md) can proceed independently once their respective author decisions are settled. Both apply to arguments and results. The proposed check for unknown values uses generated link depth. Whichever PR adds enums or unions first can supply the traversal that checks selected values before the first write to the store.
- [Overlapping reads and cleanup](./graphql-plugin/graphql-read-consistency.md) already affect two pages that request the same pet. They need a decision about which response can replace a cached value. A later mutation needs that answer too.
- [Schema diagnostics and editing](./graphql-plugin/graphql-schema-and-editor.md) can proceed separately from request execution. A schema definition and a selection in a dirty editor buffer must refer to the same version of that definition.

## 3. Read a filtered page in Pets

- [Objects without IDs](./graphql-plugin/pr-graphql-object-identity.md) need the path to the object, including the arguments and positions in lists. This uses generated list depth. A single `Pet.stats` is sufficient to exercise the change before lists work.
- [Nullable and nested object lists](./graphql-plugin/pr-graphql-object-lists.md) need the three list changes and generated depth. `petsById` must keep the positions of missing IDs. A nullable list, an empty list and a list containing a null item have distinct values.
- [Input objects](./graphql-plugin/pr-graphql-input-objects.md) combine the existing argument conversions. `PetFilter` needs enum values and omission. An input member of a custom scalar type also needs the scalar mapping.

The first PR that supplies the last missing dependency for [`Query.pets`](../../demos/pets/schema.graphql#L13-L20) can replace the six individual lookups on the [home page](../../demos/pets/src/HomePage.tsx). It needs the ordinary non-null object list, objects without IDs, input objects and enums. It need not wait for unions, interfaces or mutations.

The page selects `edges { node { id PetCard } }`, `pageInfo { endCursor hasNextPage }` and `totalCount`. A nested `fn` requests the next page with the same filter and order and the previous end cursor. With a page size of two, going back to the first filter must show only its own rows. A failed second request must leave the first page visible. This also checks that the store distinguishes arguments of two calls to the same field.

## 4. Cover every place a query can start

- [A linked client field can supply the object for a query](./graphql-plugin/pr-graphql-linked-requests.md). The same issue occurs under a selected enum variant. A nested `fn` on a concrete object needs a way to obtain the fields it selects. Q122 covers objects the server cannot look up.
- [A query can include both root fields and a node lookup](./graphql-plugin/pr-graphql-combined-requests.md). One invocation with both selections should issue one request when the ID is available at dispatch.
- [Unions](./graphql-plugin/pr-graphql-unions.md) use concrete object identity and selection by runtime type. Pets searches for both pets and clinics. [Interfaces](./graphql-plugin/pr-graphql-interfaces.md) add shared fields and inherited interfaces. Selecting `Activity.time` also needs the scalar mapping.
- [A request can start on an interface or a union](./graphql-plugin/pr-graphql-abstract-requests.md) once both the abstract value and the request root are available. Q123 concerns a type that cannot be looked up and may have no selected fields in that request.

## 5. Submit a change and reconcile the views

[The mutation plan](./graphql-plugin/graphql-mutation-planning.md) separates the operation the app invokes, the result of that invocation and the fields other readers observe. The author API and ownership of a running write need agreement before implementation.

1. A Pets form submits `setTagline` once on demand. This needs input objects and an ID-less payload. Rendering or remounting the form sends no mutation. The caller can distinguish a confirmed save, a rejection and a lost reply.
2. Both the detail page and an open card show the confirmed tagline. An older read cannot reverse it. The first save’s result stays available after a second save. This depends on [read ordering](./graphql-plugin/graphql-read-consistency.md).
3. Changing a best friend can remove a pet from a filtered list. A check-in can move the boundary between two pages. The app needs fresh membership and the fields of any new rows. A failed refresh after a confirmed write can retry the read without repeating the mutation.

The first write can be developed as soon as its dependencies and design are ready. The [GitHub readiness assessment](./github-demo-readiness.md) assumes all the plugin work above has landed. The GitHub client then has separate work on credentials, diffs and recovering the status of a submitted review.

## Decisions that affect the next PRs

The [open questions](./graphql-plugin-status.md#questions-for-the-owner) give the alternatives for the old stack. Each decision below affects only the work that uses it.

- Q124 affects the first enum whose wire value cannot serve as an iso variant. Q120 and Q121 affect which custom scalars the project declares and what those declarations can express.
- Objects without IDs need a representation for `self`. A schema can also call its query type `Root`, which is already the entrypoint type. The [identity proposal](./graphql-plugin/pr-graphql-object-identity.md) must preserve that query and distinguish an actual ID from a position within a response. Another decision is whether `id` with optional arguments can supply identity. An ID that requires arguments cannot be fetched as a bare `id`.
- A concrete field can narrow an interface field. The [interface proposal](./graphql-plugin/pr-graphql-interfaces.md) explains the cost of making the two readers share a stored link. It proposes storing the concrete type beside every object ID, even if the reader knows the type. That changes the representation and cost of existing links and needs agreement.
- Q122 affects a selection that no request can fill. Only a decision to report an error there requires Q123. A different failure occurs when another response adds a row without all the fields a mounted reader needs. The [consistency proposal](./graphql-plugin/graphql-read-consistency.md) treats that case separately. For objects identified by position, a field from the old occupant can look like a cached value for the new one. The consistency decision needs to cover replacement as well as insertion.
- Q119 concerns [#2474](https://github.com/isographlabs/isograph/pull/2474). None of the operations above needs a plugin to receive all entrypoints at once.

## Separate work

The [request examples](./graphql-plugin-status.md#requests-that-could-be-avoided) distinguish batching several IDs, avoiding a repeated root query across rows and reusing fields already loaded by an enclosing selection. Each can be verified by counting requests and checking their selections. A single request for root fields and one object does not solve batching across different invocations.

The plugin can support subscriptions, automatic eviction of unused data and optimistic writes independently of confirmed writes. The [audit](./graphql-plugin-status.md#what-else-is-missing) also lists operation naming, compact aliases, constant arguments, namespaces, unknown server types and a project-wide query file. None supplies the missing list traversal or a mutation result.
