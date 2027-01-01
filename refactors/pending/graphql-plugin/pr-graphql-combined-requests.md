# A nested `fn` requests its object and the query fields together

A call that selects fields on its own record and reaches `Root` sends one query. The two sets of fields have their arguments at the same time. The [rule for GraphQL requests](../../../crates/graphql_plugin/AGENTS.md) therefore applies to both.

```ts
export const root = iso(`field Pet.root to Root`)(() => applyDirectly(null));

export const Details = iso(`
  field Pet.Details => {
    load: fn() => {
      age
      root { count }
    }
  }
`)(({ data }) => data.load);
```

In [graphql-fn-with-two-requests](../../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-with-two-requests/run.expected), the page requests two IDs. Each call of `load` currently sends a query for `count` and another for `age`. With the change, the page still requests the IDs and each call sends this query with its own ID.

```graphql
query ($id: ID!) {
  count
  node(id: $id) { ... on Pet { id age } }
}
```

## One operation per call

[`GraphQLPlugin::additions`](../../../crates/graphql_plugin/src/lib.rs#L295-L318) builds the query selections and the selections on the record in one [`RequestBuilder`](../../../crates/graphql_plugin/src/request.rs). A request has one list of variables and one set of selections on the query type. The compiler wraps the object selections in a linked selection of `node`, as [upstream does for refetches](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_schema/src/refetch_strategy.rs#L67-L82). The plugin can merge the other query fields because all are in the same plan of the nested `fn`.

```rust
enum RequestRoot {
    Query,
    Node,
}

enum VariableIndex {
    Id,
    Argument(usize),
}
```

`RequestRoot` still distinguishes the source of each selection. `VariableIndex(usize)` becomes the enum above. `Id` denotes the ID from the current record. `Argument(0)` denotes `$v0` with its existing converter. Equal argument values with equal GraphQL types share a variable across both parts. The generated response key for the lookup must be distinct from the key of a `node` field the app selects with an argument.

- For [a record inside variants](./pr-graphql-linked-requests.md), the generated step chooses the operation for the active payload. Without an object, the operation contains only the query fields and their variables. Without either set of fields the step sends nothing.
- A linked client field whose function has yet to supply an ID starts its own request when the record exists. Its selections on `Root` stay in the enclosing query. Separate calls, including calls on different list items, keep their own cleanups. This change does not batch them.
- [`sendRequest`](../../../crates/graphql_plugin/src/fetch.ts) writes `count` at the query identity and `age` at the pet's ID. The lookup serves only to reach the pet. The generated selections identify the two sets of cells for clearing errors, writing the response and reporting failure. A rejected fetch, GraphQL errors, missing data or a null lookup fails the [whole request](../../../docs-website/docs/plugins/graphql-reference.md). Cells with a value keep it. One cleanup prevents late writes to either set.

## Checks and Pets

The fixture above goes from five requests to three. The two calls return ages 11 and 7 and both return a count of 2. A call around `when Some` with a selection on `Root` beside it sends just the query fields for `Option.None`, with no `$id` declaration or value.

In [Pets](../../../demos/pets/src/PetDetails.tsx), the details component can select `root { viewer { id } }` and compare the viewer ID with the IDs from `owners` to show whether the pet belongs to the viewer. Both `viewer` and `owners` are in the [schema](../../../demos/pets/schema.graphql). The [app test](../../../demos/pets/test/app.test.ts) checks that opening the details makes one call. This example needs [the list declaration](../async-enum/pr-graphql-list-fields-declare-their-list.md) for `owners`. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md#nested-fn) describes the combined query.
