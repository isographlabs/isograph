# What i2 needs for a working GitHub review

The [GitHub demo](./github-demo.md) needs to publish a review under the reviewer’s account and show what GitHub accepted. At [`c373016711`](https://github.com/isographlabs/isograph/commit/c373016711a78069d90ba2235d159a7c71a55481), the GraphQL plugin generates only queries. An app can [send a write from a field](../../docs-website/docs/mutations.md) and [supply GraphQL text and variables](../../demos/pets/src/PetsApp.tsx#L9-L18). The app would have to write each mutation by hand, check its result and update the screens that depend on it.

The [planned GraphQL work](./graphql-plugin-status.md#an-order-of-work) covers types that both queries and mutations need. Completing those reads still leaves three separate problems. The plugin needs to generate a typed mutation that runs on demand. The caller needs the outcome of that invocation. Readers need current data after a successful write. A successful write can leave a field unchanged, and a subsequent read can fail independently.

## Resolving one thread

The reviewer clicks `Resolve` on an existing thread. GitHub takes the [thread ID](https://docs.github.com/en/graphql/reference/pulls#resolvereviewthreadinput) and can [return the changed thread](https://docs.github.com/en/graphql/reference/pulls#resolvereviewthread).

```graphql
mutation Resolve($input: ResolveReviewThreadInput!) {
  resolveReviewThread(input: $input) {
    thread {
      id
      isResolved
    }
  }
}
```

- The [runtime](../../libs/isograph-runtime/src/executionPlan.ts#L471-L503) can already defer a nested `fn` until a [click](../../demos/pets/src/ShowMore.tsx). The plugin [maps `Root` to the query type](../../crates/graphql_plugin/src/lib.rs#L425-L438) and [prints a query](../../crates/graphql_plugin/src/request.rs#L64-L91) even for a request that starts at a node.
- The [plugin’s type checks](../../crates/graphql_plugin/src/lib.rs#L374-L488) exclude input objects and objects without an ID, including the payload around `thread`. The [thread itself](https://docs.github.com/en/graphql/reference/pulls#pullrequestreviewthread) has an ID, so the [store](../../crates/graphql_plugin/src/store.ts) can already share its `isResolved` cell across views.
- A [step added by a plugin](../../crates/isograph_compiler/src/plugin.rs#L303-L310) returns no value to the app. The [request step](../../crates/graphql_plugin/src/fetch.ts#L125-L164) discards responses with GraphQL errors, records failures only for fields without values and ignores responses after cleanup. The cell for `isResolved` can hold the previous value `false` while the request runs and after GitHub rejects it. The button needs the outcome of this click.

After confirmation, the thread disappears from `Unresolved only` and the counts in the PR and inbox agree. An older query can currently [overwrite the change](../../demos/pets/test/graphqlPages.test.ts#L454-L463) even if the PR head never moved.

## Marking a file viewed

[GitHub takes the PR ID and path](https://docs.github.com/en/graphql/reference/pulls#markfileasviewedinput) and [returns the PR](https://docs.github.com/en/graphql/reference/pulls#markfileasviewed). The PR ID alone cannot update a checkmark. [`PullRequestChangedFile`](https://docs.github.com/en/graphql/reference/pulls#pullrequestchangedfile) has no ID and `viewerViewedState` is an enum. The file tree needs the updated state for that path, even when the file falls outside the first page.

## Publishing a review

For a new inline review, [`addPullRequestReview`](https://docs.github.com/en/graphql/reference/pulls#addpullrequestreviewinput) accepts the PR ID, reviewed commit (`GitObjectID`), event (`PullRequestReviewEvent`) and a list of [thread inputs](https://docs.github.com/en/graphql/reference/pulls#draftpullrequestreviewthread). For an existing pending review, [`submitPullRequestReview`](https://docs.github.com/en/graphql/reference/pulls#submitpullrequestreviewinput) accepts the review ID and requires an event. Besides input objects, the plugin lacks custom scalars and enums, including the review link’s type, `URI`.

In the [review across three revisions](./github-review-rounds.md), Lucas submits once. A rejection leaves his draft intact. A timeout or navigation away can hide a success, so the client checks GitHub before offering to resend. Once GitHub confirms [the review’s state](https://docs.github.com/en/graphql/reference/pulls#pullrequestreview), Lucas sees the published review link and the reviewed commit when available. A failed inbox refresh leaves the confirmation visible.

Writing the review’s fields by ID cannot insert it into a page of reviews or determine which filtered inboxes still include the PR. The minimum is to refresh the affected lists without letting older responses replace the fresh data. [Which requests to repeat](./runtime/mutations-without-store.md) remains open. The proposed [`onNormalize`](./runtime/on-normalize.md) runs on record construction and supplies no write result. Updating lists locally or showing an [optimistic change as upstream does](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/pet-demo/src/components/Pet/PetTaglineCard.tsx#L12-L43) can wait.

The same distinction applies to [issue triage](./github-maintainer-screens.md#which-iteration-should-take-this-report). Adding an issue to a project can succeed while assigning its iteration fails. Retrying only the second mutation needs the project item ID from the first response.

## What can prevent the reviewer from reaching the form?

- The [inbox search](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L38667-L38702) takes an enum and returns a connection of [union members](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L48300-L48344). Opening a PR directly still needs [`headRefOid: GitObjectID!`](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L35496) to identify the revision. The [thread connection](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L37544-L37568) has no ID, and both its list and the individual threads can be null. The [current plugin](../../docs-website/docs/plugins/graphql-reference.md#the-compiler-reports-an-error) rejects those selections.
- Even a non-null list of objects with IDs can produce a single object with `undefined` fields under `Cell*`. The [existing fixture](../../crates/isograph_cli/tests/fixtures/compile/graphql-objects/run.expected#L34-L77) gives that same result for zero pets and for two. The [list changes](./graphql-plugin-status.md#an-order-of-work) address how the compiler and plugin represent items before a thread list can render.
- The [changed file](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L36259-L36284) has a path and line counts. It lacks patch text. The client needs a source such as [GitHub’s REST diff](https://docs.github.com/en/rest/pulls/pulls#get-a-pull-request) and the [comparison bases](./github-review-rounds.md#the-screen-works-with-incomplete-github-history) for a second review. A missing historical patch leaves the current diff usable.
- If GitHub returns a GraphQL error for the checks field alongside a valid PR title, the plugin discards both results. The title can stay usable if the app requests checks separately. A [cached title can survive a failed refresh](../../demos/pets/test/graphqlPages.test.ts#L347-L367), so seeing a title tells the reviewer nothing about whether the latest refresh succeeded.
- Once the plugin supports connections, a count refresh that selects only `isResolved` could add a thread to a shared list while the open file tree waits for its `path`. The [Pets test](../../demos/pets/test/graphqlPages.test.ts#L204-L220) shows this behavior with two selections on one list. The missing fields need a request.

## What can wait until after the first review?

The plugin [has no subscriptions](../../docs-website/docs/plugins/graphql-reference.md#requests). A reviewer who returns to a PR can request the latest head and threads explicitly. If a snoozed item should reappear on the next reply while the inbox stays open, the client needs to poll for changes or receive an update from a server.

The [store keeps every requested cell](../../crates/graphql_plugin/src/store.ts#L66-L76) for its lifetime, including different arguments for each page. Leaving a PR releases the view’s subscriptions. The store can still retain the PR data. A long session across many repositories needs a way to bound retention. Neither a Cell nor [a Pico computation over the same values](./github-pico-and-cells.md) decides when GitHub data is stale or safe to discard.

## How do we know the demo is usable?

A reviewer publishes an inline request for changes on a private PR. The author can open the same review in GitHub. If the response is lost, the reviewer can find the published review before sending a duplicate. After the author pushes, the reviewer can find the original comment, compare the fix and resolve the thread. Both counts stay correct even if an earlier read finishes last.

The [account and access design](./github-demo.md#access-and-identity) needs a separate check. Pets [reuses one store](../../demos/pets/src/PetsApp.tsx#L9-L25) and the [store key](../../crates/graphql_plugin/src/store.ts#L66-L76) omits the viewer. Reusing that store across accounts could show a previous reviewer’s private data. When the reviewer switches accounts, the new session must start without the previous account’s cached results and drafts. A late response for the first account must never populate the second account’s store.
