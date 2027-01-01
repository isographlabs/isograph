# GraphQL queries that share a store

Two pages can read the same [store cell](../../../crates/graphql_plugin/src/store.ts#L66-L76) through different queries. The cell key contains the type, object ID, field and arguments. The [Pets fixture](../../../crates/isograph_cli/tests/fixtures/compile/graphql-several-pages/src/page.ts) has two pages that share `Query.pets`. `HomePage` requests each pet’s name and `AgePage` requests its age.

The [initial store](../graphql-plugin-plan.md#shared-store) applies ordinary responses in arrival order, as upstream does. Response ordering and fetching missing fields after a link changes are proposals for later. [Mutation planning](./graphql-mutation-planning.md) covers queries that overlap a server write.

## Which successful response supplies a field?

In the [two calls of HomePage](../../../demos/pets/test/graphqlPages.test.ts#L454-L463), the second call returns Mimi first. When the first call returns Makayla, both pages switch to Makayla. [Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/makeNetworkRequest.ts#L179-L278) also writes ordinary query responses in arrival order. The request ID is for logging.

The choice is arrival order, start order or a revision supplied by the server. Only the last establishes which data is newer, and the [fixture schema](../../../crates/isograph_cli/tests/fixtures/compile/graphql-several-pages/schema.graphql) supplies no revision.

I propose that the store number queries when they start. Each cell remembers the highest number that successfully wrote it, even if the value was equal and nobody was notified. A lower number cannot replace that value. A newer call that fails or is cleaned up leaves an older success usable. This costs one number per written cell and can discard a later server change if the server processes calls out of order.

Both pages would keep Mimi. In the [case where AgePage responds first](../../../demos/pets/test/graphqlPages.test.ts#L428-L441), both responses contain Makayla. The earlier query still supplies Makayla’s name even though the store skips its write to `Query.pets`. [Different arguments](../../../demos/pets/test/graphqlPages.test.ts#L443-L452) remain independent.

## How does a failed request affect readers?

Each call has its own [request record](../graphql-plugin-plan.md#requests-in-the-store). If two pages request the same missing field and the first call fails, only the first request records a failure. Both pages read `Async.Pending` until a response writes the field. If the second call writes a nullable null, both pages read that value. A retry has its own request record.

## Who supplies a field after a link changes?

When [AgePage adds Henry](../../../demos/pets/test/graphqlPages.test.ts#L204-L220), `HomePage` starts reading Henry’s name. Its request has finished. The test opens `HomePage` again to get the name. [Upstream waits for a store change](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/read.ts#L91-L122), which can also require another query.

The plugin could leave the field pending, merge the selections of mounted pages into outgoing queries, or repeat an affected query. Merging changes the generated operation and cannot cover a page opened after dispatch. I propose keeping each mounted request’s generated selections, variables and root until cleanup. After a response, if a changed link exposes a missing field and no running request covers it, the plugin repeats one covering query with its original arguments. This also works for a single link and for schemas without `node`. The cost is another round trip and another copy of the other fields in that query.

One response adding several pets should cause one repeat of `HomePage`. No repeat is needed if the store already has every name or the page has closed. If a query for the names is running, the plugin waits and checks again after success or cleanup. A repeated request that fails records its own failure.

Two queries that alternately change a list can keep triggering each other. I propose that each mounted query run at most once more across all repeats caused by the original response. A field that is still missing stays `Async.Pending`. A later write can supply the value.
