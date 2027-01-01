# Requests for objects that linked client fields and nested `fn` selections reach

The GraphQL plugin fetches the fields of a concrete object when a linked client field returns the record or a nested `fn` constructs fields on it. Both can reach the record through enum variants.

`Pet` has the member `id: String @id`. The type of `Pet.name` stays `Cell<Async<Result<String>>>`.

```ts
import { applyDirectly, brand } from '@isograph/runtime';
import { iso } from './__isograph/iso';
import type { Pet } from './__isograph/types';

export const favoritePet = iso(`
  field Root.favoritePet to Pet
`)(() => applyDirectly(brand<Pet>({ id: 'pet-4' })));

export const loadFavorite = iso(`fn() => favoritePet { name }`);
```

The app supplies the ID when the function runs. The first step on its result sends this query with `{ id: 'pet-4' }`. The response writes `'Tiberius'` to the cell for `Pet`, `pet-4`, `name` and no arguments. The reader gets `Async.Ready(Result.Ok('Tiberius'))`.

```graphql
query ($id: ID!) {
  node(id: $id) { ... on Pet { id name } }
}
```

## Where the request runs

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/graphql_network_protocol/src/process_type_system_definition.rs#L61-L102) wraps selections in a fragment inside `node(id: $id)` for a type with an `id` field. The plugin uses [`is_node`](../../../crates/graphql_plugin/src/graphql_schema.rs#L318-L355) because the schema must allow that query. The object implements `Node`, the query type has `node` returning `Node` or `Node!`, its `id` argument takes `ID` or `ID!`, and every other required argument has a default. A generated store ID cannot fetch an object.

[`addition`](../../../crates/graphql_plugin/src/lib.rs#L321-L342) currently puts every request at `PlanIndex(0)`. The plugin passes the index from [`reached_plans`](../../../crates/isograph_compiler/src/execution_plan.rs#L841-L875) and keeps `StepIndex(0)`.

```rust
fn addition(plan: PlanIndex, request: Request, function: PluginExport) -> Addition;
```

- Each top-level or nested `fn` has a separate plan at index zero. Its query contains the fields of `Root` across its reached plans, including those below a link back to `Root`. A nested `fn` runs only on a call. Captured fields have no step to fetch.
- [`RequestBuilder::select_field`](../../../crates/graphql_plugin/src/request.rs) keeps fields reached through a GraphQL link in the request that fetches the link. For every other field step with a nested plan, the plugin starts another search for selections on the returned record. Its request runs in that nested plan. A selection of just the ID, a client field with no GraphQL dependencies or another nested `fn` needs no request on the record.
- The plugin visits each candidate plan once. Equal steps can share a plan, so the request belongs at the start of the linked field's record plan or the nested `fn` plan. A variant plan further down can also run below a GraphQL link that already fetched the same fields. Putting the step there would fetch them twice.

## When the record is an enum

[`record_entity`](../../../crates/graphql_plugin/src/request.rs) looks only at fields on the first record and misses a plan that starts with `when`. The plugin follows `PlanStep::Variant` through the selected payloads to the GraphQL fields. The generated step uses the full variant tags from those steps to reach the corresponding record in `self`. For example, a nested `fn` in [graphql-fn-around-when](../../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-around-when/src/page.ts) receives this value after the outer `Cell` has been removed.

```ts
const idOf = (self: Async<Result<Option<Pet>>>): string | null =>
  self.kind === 'Async.Ready' &&
  self.value.kind === 'Result.Ok' &&
  self.value.value.kind === 'Option.Some'
    ? self.value.value.value.id
    : null;
```

The compiler generates the path from the plan, including the variants of enums that an app declares. The step sends no object request on a branch without an object. For `Cell<Async<Result<Pet>>>` the runtime constructs the plan again on each new cell value and disposes the old step. [The list plan](../async-enum/pr-braces-are-on-each-item-of-a-list.md) gives the runtime the same job per item. When a variant contains a list or cell, the plugin follows the nested plan for the items or cell value. With the proposed `PlanStep::Layer`, that plan is `LayerStep.nested`. The runtime visits array items in order and replaces the previous requests when the cell changes. Cleanup disposes the requests of the current items.

## Open decision and scope

[Q122](../graphql-plugin-status.md#q122-what-happens-if-no-request-can-find-the-object) applies when a selected field needs an object request and the schema provides no way to fetch the object. A compile error prevents an indefinite wait and also rejects apps that populate the cell with another request. Leaving the cell pending permits those apps. The owner has not chosen. This question also applies to [graphql-type-without-node](../../../crates/isograph_cli/tests/fixtures/compile/graphql-type-without-node).

The existing diagnostic for an infinite GraphQL query still applies inside one request. A linked client field can return successive records and stop at `Option.None`. The compiler cannot tell whether an app's `Pet.neighbor` instead returns the same pet forever. That runtime cycle can still cause repeated requests and a `RangeError`. A different page adding an incompletely fetched item to a list also remains a separate problem.

## Checks and Pets

[graphql-link-from-the-project](../../../crates/isograph_cli/tests/fixtures/compile/graphql-link-from-the-project/schema.graphql) has neither `Node` nor `Query.node`. The positive case needs both, `Pet implements Node` and the [existing fixture resolver](../../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-around-when/server.ts). Its first call fetches Makayla once and returns her name. The `when` fixture requests age only on a call with a pet and returns `Option.Some(11)`. [graphql-link-to-root](../../../crates/isograph_cli/tests/fixtures/compile/graphql-link-to-root) still sends one page query.

In [Pets](../../../demos/pets/src/PetsApp.tsx), opening the favorite pet uses `favoritePet { PetCard }` and displays Tiberius. The [app test](../../../demos/pets/test/app.test.ts) checks the request on a fresh store. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md#nested-fn) describes which record supplies the ID and the outcome of Q122.
