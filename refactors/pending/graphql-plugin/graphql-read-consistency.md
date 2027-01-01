# GraphQL queries that share a store

Two pages can read the same [store cell](../../../crates/graphql_plugin/src/store.ts#L66-L76) through different queries. The cell key contains the type, object ID, field and arguments. The [Pets fixture](../../../crates/isograph_cli/tests/fixtures/compile/graphql-several-pages/src/page.ts) has two pages that share `Query.pets`. `HomePage` requests each pet’s name and `AgePage` requests its age.

The [initial store](../graphql-plugin-plan.md#shared-store) applies ordinary responses in arrival order, as upstream does. The changes below are proposals for later. [Mutation planning](./graphql-mutation-planning.md) covers queries that overlap a server write.

## Which successful response supplies a field?

In the [two calls of HomePage](../../../demos/pets/test/graphqlPages.test.ts#L454-L463), the second call returns Mimi first. When the first call returns Makayla, both pages switch to Makayla. [Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/makeNetworkRequest.ts#L179-L278) also writes ordinary query responses in arrival order. The request ID is for logging.

The choice is arrival order, start order or a revision supplied by the server. Only the last establishes which data is newer, and the [fixture schema](../../../crates/isograph_cli/tests/fixtures/compile/graphql-several-pages/schema.graphql) supplies no revision.

I propose that the store number queries when they start. Each cell remembers the highest number that successfully wrote it, even if the value was equal and nobody was notified. A lower number cannot replace that value. A newer call that fails or is cleaned up leaves an older success usable. This costs one number per written cell and can discard a later server change if the server processes calls out of order.

Both pages would keep Mimi. In the [case where AgePage responds first](../../../demos/pets/test/graphqlPages.test.ts#L428-L441), both responses contain Makayla. The earlier query still supplies Makayla’s name even though the store skips its write to `Query.pets`. [Different arguments](../../../demos/pets/test/graphqlPages.test.ts#L443-L452) remain independent.

## When does a missing value become an error?

[Today](../../../demos/pets/test/graphqlPages.test.ts#L503-L522), one failed query gives both pages `Result.Err` while the other query is running. Conversely, starting a retry clears the error and disposing the retry leaves the first page pending indefinitely. [Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/read.ts#L91-L122) can consult the request of each fragment. In i2 both readers receive one cell.

Should an error belong to each call or to the shared field? I propose keeping the shared cell and the [whole-query failure rule](../../../crates/isograph_cli/tests/fixtures/compile/graphql-error-of-one-field/run.expected). Each cell without a value remembers whether a request failed and which running requests could still supply the value. The plugin follows the [generated selections](../../../crates/graphql_plugin/src/fetch.ts#L99-L125) from each request’s root through current links, updating membership when a link changes. A cell counts the same request once even if two paths reach it.

- A failure records the error. The cell stays `Async.Pending` while any covering request remains. The last failure or cleanup reveals the recorded error. Cleanup alone creates no error.
- A success clears the error. [Cached values survive failures](../../../demos/pets/test/graphqlPages.test.ts#L347-L367), so a failed refresh remains invisible to readers with data.
- Each request leaves the set once on completion or cleanup. [Late successes and failures](../../../demos/pets/test/graphqlPages.test.ts#L406-L426) have no effect. The same checks apply to a nested `fn` fetching through `node(id)`.

## Who supplies a field after a link changes?

When [AgePage adds Henry](../../../demos/pets/test/graphqlPages.test.ts#L204-L220), `HomePage` starts reading Henry’s name. Its request has finished. The test opens `HomePage` again to get the name. [Upstream waits for a store change](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/read.ts#L91-L122), which can also require another query.

The plugin could report the missing value immediately, merge the selections of mounted pages into outgoing queries, or repeat an affected query. Merging changes the generated operation and cannot cover a page opened after dispatch. I propose keeping each mounted request’s generated selections, variables and root until cleanup. After a response, if a changed link exposes a missing field and no running request covers it, the plugin repeats one covering query with its original arguments. This also works for a single link and for schemas without `node`. The cost is another round trip and another copy of the other fields in that query.

One response adding several pets should cause one repeat of `HomePage`. No repeat is needed if the store already has every name or the page has closed. If a query for the names is running, the plugin waits and checks again after success or cleanup. A failure follows the error rule above.

Two queries that alternately change a list can keep triggering each other. I propose that each mounted query run at most once more across all repeats caused by the original response. Any field still missing from that link without a covering request gets `Result.Err`. A later explicit call can retry.
