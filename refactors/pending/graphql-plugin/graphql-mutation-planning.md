# How an app sends a GraphQL mutation

A GraphQL mutation changes server data when the user submits an action. The caller needs the outcome of that submission even if another page already has the requested values, a later submission changes them again or a refresh fails. Mutations have to work before the [GitHub demo](../github-demo-readiness.md) starts.

The first open decision is how the author declares the operation and calls it. The recommendations below come from reading the code. They leave the author API, iso syntax and execution plan open for review.

## What the query work supplies

The [Pets server](../../../demos/pets/server/schema.ts#L123-L178) already implements three mutations. Its [schema test](../../../demos/pets/test/schema.test.ts#L141-L156) sends a handwritten mutation. The [plugin](../../../crates/graphql_plugin/src/request.rs#L65-L91) generates only queries, including queries through `node`.

A save on [Makayla’s card](../../../demos/pets/src/PetCard.tsx) could send this operation with the indicated variables.

```graphql
mutation SaveTagline($input: SetTaglineInput!) {
  setTagline(input: $input) {
    pet { id tagline }
  }
}
```

```json
{ "input": { "petId": "pet-1", "tagline": "Ready for a walk" } }
```

The [schema](../../../demos/pets/schema.graphql) gives the input fields `petId: ID!` and `tagline: String!`. The caller provides both strings. The query work supplies input object conversion, the representation of `SetTaglinePayload!` without an ID and the shared fields of `Pet` with an ID. A write reuses the same variable conversions and generated response keys for every supported type, including nested lists, enums, custom scalars and abstract results. Under the [omission rule](./pr-graphql-argument-omission.md), `Option.None` omits an optional argument. The [Pets resolver](../../../demos/pets/server/schema.ts#L124-L144) treats an omitted `bestFriendId` and null alike. An operation that needs to send explicit null would require a separate decision.

## How the author calls the operation

- Where does the operation come from? [Upstream Pets](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/pet-demo/src/components/Pet/PetTaglineCard.tsx#L12-L43) calls a mutation entrypoint with the full input. An [exposed field](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/pet-demo/backend/schema-extension.graphql#L1-L15) instead binds arguments from a record. A top-level `fn` receives globals and explicit arguments. A nested `fn` can capture page values, but the page owns its lifetime. Either form needs a way to identify the mutation root separately from query fields with the same name.
- What starts the write? A field can return a callable value, or an explicit call can execute a plan that sends the operation. A field that sends on construction could also run during a page read. A nested `fn` can reuse fields captured from its parent. Neither construction nor capture establishes a new submission.
- Which fields come back? The author can select a payload, the plugin can include fields from live readers, or both. The last two require information about readers beyond the operation. A selection must also work for a scalar result and a payload containing several unrelated records.
- How many writes does one call represent? The [selection set](../../../docs-website/docs/design-docs/mental-model.md#selectionset) loses source order and the [request builder](../../../crates/graphql_plugin/src/request.rs#L47-L63) merges equal fields. Preserving repeated writes and their order in one operation would need an ordered input. Separate calls can pass the first result to the second and stop after a failure.

I recommend starting with an explicitly called operation, full typed arguments and one mutation field with an author-selected result. Two clicks with equal inputs send two mutations. Opening the page, rendering again, refreshing and retrying a query send none. The compiler can still merge reads within the payload. Separate calls cost an extra request when a batch could combine independent writes.

The first design needs to trace a click through generated code. An [added step](../../../crates/isograph_compiler/src/plugin.rs#L306-L358) can send a request but cannot give its return value to another step. A [plugin field](../../../crates/isograph_compiler/src/plugin.rs#L557-L587) can return a value but receives no selection set in `data`. Could a top-level `fn` give the step and field one private result cell through a global supplied for that call? A nested `fn` inherits the page’s globals, so that approach alone cannot separate overlapping calls there. The design should show the author’s literal, inferred TypeScript signature, click handler and cleanup together before proposing any change to the plan.

## What one submission returns

The caller could observe a cell, await a promise or receive a callback. Independently, the payload could be a snapshot or live fields. [Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/makeNetworkRequest.ts#L217-L315) normalizes data and reads the store for `onComplete`. A live read of Makayla’s tagline cannot answer which text the first save returned.

I recommend a separate snapshot per call. The following types describe the information to preserve for the example. They leave the delivery mechanism open.

```ts
type SavedTagline = {
  readonly pet: { readonly id: string; readonly tagline: string };
};

type Submission<T> = Async<
  | { readonly kind: 'Returned'; readonly value: T }
  | { readonly kind: 'Rejected'; readonly error: unknown }
  | { readonly kind: 'Unconfirmed'; readonly error: unknown }
>;
```

- A call starts pending and settles once. A complete response supplies the selected value. A nullable result can be null, and a typed business error can be part of the value. The app interprets that value.
- A failure before dispatch or proof that the server refused to execute the operation establishes rejection. The [built-in `Result.Err`](../../../crates/isograph_compiler/src/built_ins.iso#L33-L38) carries no reason. The design needs to specify what evidence the transport supplies. A thrown or rejected fetch alone gives no proof.
- A lost reply, malformed payload, missing selected key or execution error can leave the write unconfirmed. For example, if the author also selects `insuranceQuote { pricePerMonth }`, `setTagline` updates Makayla before the [quote resolver](../../../demos/pets/server/schema.ts#L208-L216) fails because she is over 15. The plugin can retain its policy of discarding data accompanied by GraphQL errors while preserving the error for the caller. A retry of `checkIn` could create a duplicate. The app checks the server before offering to resend.

## Who owns the request

A [nested `fn`](../../../libs/isograph-runtime/src/executionPlan.ts#L471-L511) loses its open calls when the enclosing selection is cleaned up. [Query cleanup](../../../crates/graphql_plugin/src/fetch.ts) discards a late response. A write can outlive its form. The choices are to discard the response and reconcile on return, or let a longer-lived owner finish the request.

I recommend that the caller can retain a submission across navigation. The form releases its subscription on cleanup. The original account’s store can still receive a confirmed update. Changing accounts must isolate late replies. Disposing the last owner releases retained resources once. If the client loses confirmation, cleanup cannot establish that the server rolled back the write.

## How open pages stay current

- Which values change? The client can wait for a refetch, normalize returned fields or predict values optimistically. I recommend writing confirmed fields into the [shared store](../../../crates/graphql_plugin/src/store.ts#L66-L76). The cards on the home page and the pet page then receive the returned tagline without a second request. Unselected fields keep their values. The mutation payload without an ID belongs to the call. Optimistic updates would also require a rollback policy for overlapping calls.
- Which reads need to run again? The app can identify affected requests, the plugin can refresh all active requests, or a dependency declaration can connect the two. Record IDs alone miss lists that gain a member. I recommend that the app identify affected lists and the plugin reuse their active selections and arguments. Setting Mimi as Tiberius’s best friend moves Tiberius between the two `hasBestFriend` filters. The server supplies membership, order, counts and cursors. If a [cursor disappears](../../../demos/pets/server/paginate.ts#L20-L28), subsequent pages need new cursors from the preceding page. A failed refresh leaves the last data visible and reports its own failure.
- What if another reader needs more fields? A new link can point at an object whose ID arrived without a field [another page needs](../../../demos/pets/test/graphqlPages.test.ts#L204-L220). The plugin can request the union of active selections up front or fetch missing fields after the link changes. I recommend merging compatible reads when possible and otherwise repeating the affected read. If a read cannot supply a field, the reader needs an error. A missing field must never wait without an outstanding request.
- Which response is current? Arrival order lets an old query undo a confirmed save. Request start order alone fails for a query started during the save. I recommend protecting each changed field and affected list against reads started before confirmation, including their errors. The same response can still supply unrelated fields. Two writes can run in sequence, use server revisions or overlap and reconcile with a fresh read. Without revisions, I recommend sequencing known conflicts and refreshing after ambiguous overlap. Neither click order nor response order proves server order. Each caller still gets its own outcome.

## Proposed PR boundaries after the decisions

- The first write PR depends on input objects and objects without IDs. It carries `setTagline` from the Pets form through a generated operation to a typed result and cleanup. Fixtures cover implicit, explicit and extended mutation roots, a schema without one, equal query and mutation field names, invalid arguments and payload selection. The [app test](../../../demos/pets/test/app.test.ts) checks zero writes on mount and one per submit. The same PR exercises rejection, partial data, loss of the reply and disposal.
- A read PR can proceed independently. It resolves the [overlapping query failures and cleanup cases](../../../demos/pets/test/graphqlPages.test.ts#L404-L542). Another read PR supplies fields missing after a link changes. Both apply to pages opened without a mutation.
- The next write PR depends on the first write and the read ordering policy. It normalizes a save into two mounted views. Controlled replies cover a late read, two saves of one pet and writes to different pets. The first result stays unchanged after the second save.
- A refresh PR depends on normalization, the missing-field fix and paginated reads. Pets exercises `setBestFriend` across filters and `checkIn` across pages. A refresh failure leaves the write confirmed. A retry sends only the read.

After these changes and the rest of the [plugin plan](../graphql-plugin-plan.md), the [GitHub assessment](../github-demo-readiness.md) can check thread resolution, file viewing and review submission against the actual generated operations.
