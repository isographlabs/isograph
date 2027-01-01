# What i2 lacks for GitHub mutations

The [GitHub demo](./github-demo.md) needs to publish reviews and show what GitHub accepted. At `a837cc3044`, the GraphQL plugin generates only queries. The app can [send GraphQL text and variables](../../demos/pets/src/PetsApp.tsx#L9-L18), but would have to write each mutation by hand, check its result and update the screens that depend on it.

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
