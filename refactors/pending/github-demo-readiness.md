# The GitHub browser and later code review

The [GitHub browser](./github-demo.md) uses the [GraphQL plugin](./graphql-plugin-plan.md). The [repository list](./github-demo.md#your-repositories) reads `viewer.repositories`. The plugin supports all arguments of this field, such as `orderBy`, which is an [input object](../past/graphql-plugin/pr-graphql-input-objects.md). Each destination needs a query that can run from its URL. Hover and keyboard focus start that same query early. The app keeps the result for navigation and releases it when the user leaves the link without opening it.

Cross-repository search would also need the [union of search results](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L48300-L48344) that the [inbox search](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L38667-L38702) leads to. The plugin supports the arguments of this search, also the enum `SearchType`. On a PR, [`headRefOid: GitObjectID!`](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L35496) identifies the revision. The [thread connection](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L37544-L37568) has no ID. Both its list of nodes and individual nodes can be null. The app needs to distinguish `null`, `[]` and `[null]`.

## What code review would add later

Mutations reuse the support for input objects, enums, custom scalars and payloads without IDs. The plugin also needs to generate a typed write that runs on demand, report the outcome of each invocation and keep open views current. These examples describe what to verify against GitHub once the plugin work lands.

### Resolving one thread

The reviewer clicks `Resolve`. GitHub takes the [thread ID](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L47516-L47541) and can return the changed thread.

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

The button needs the result of this click. A cached `isResolved: false` can persist while the write runs and after a rejection. When GitHub confirms resolution, the thread leaves `Unresolved only` and the counts in the PR and inbox agree. A query that started before the write and finishes last must leave the confirmed state intact, even when the PR head never changed.

If a refresh of the open-thread count adds a thread to the shared list, the file tree also needs the new thread’s `path`. A response with just `id` and `isResolved` leaves the file tree waiting for [a field the count never requested](../../demos/pets/test/graphqlPages.test.ts#L204-L220).

### Marking a file viewed

[`markFileAsViewed`](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L20024-L20053) takes the PR ID and path and can return the PR. The file tree needs the updated [`viewerViewedState` for that path](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L36259-L36284). Refreshing only the first page misses a file on page two.

### Publishing a review

For a new inline review, [`addPullRequestReview`](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L796-L855) accepts the PR ID, reviewed commit (`GitObjectID`), event (`PullRequestReviewEvent`) and a list of [thread inputs](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L12451-L12481). For an existing pending review, [`submitPullRequestReview`](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L52822-L52862) accepts the review ID and requires an event.

The client needs the [review’s state and URL](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L36842-L36860) to show what GitHub published. The review ID alone cannot tell the client which page includes the new review or which filtered inboxes still include the PR. The client needs to refresh the affected lists. An inbox refresh can fail after GitHub accepts the review. The confirmation must stay visible.

In [issue triage](./github-maintainer-screens.md#which-iteration-should-take-this-report), adding an issue to a project can succeed while assigning its iteration fails. Retrying only the second mutation needs the project item ID from the first response.

## What a review client still needs

- The GitHub App requires the reviewer’s authorization and access to the repository. The server keeps GitHub tokens out of the browser. The app isolates the cache and drafts by account. Two accounts can receive different values for the same field on the same record.
- A [changed file](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L36259-L36284) has a path and line counts but no patch text. The client needs a source such as [GitHub’s REST diff](https://docs.github.com/en/rest/pulls/pulls#get-a-pull-request). Comparing two versions of the PR after a rebase requires [the patch for each version or its exact base and head commits](./github-review-rounds.md#the-screen-works-with-incomplete-github-history). If the old patch is unavailable, the current diff stays usable.
- In the [review across three revisions](./github-review-rounds.md#6-the-review-form-makes-the-destination-of-the-draft-explicit), Lucas chooses a line on the current diff. If the head changes before submission, the app preserves the draft and asks him to check the line again. A push can race with submission. The confirmation shows the [commit GitHub associates with the review](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L36705-L36708) when available.
- A rejection leaves Lucas’s draft editable. A timeout or navigation away can hide a successful submission. The app checks GitHub for the published review before offering to resend. If the app cannot determine whether GitHub accepted the review, the outcome stays unconfirmed.
- The app needs to keep the PR readable when checks fail. If the plugin rejects the whole response on a GraphQL error, the app can request checks separately. A [cached title can survive a failed refresh](../../demos/pets/test/graphqlPages.test.ts#L347-L367), so the title alone cannot establish whether the refresh succeeded.

## What can wait until after the first review?

The reviewer can request the latest head and threads when returning to the PR. Making a snoozed item reappear on the next reply while the inbox stays open requires a source of updates from GitHub.

A long session across many repositories needs a way to bound cache retention. Each page can have different arguments and its own [field keys](../../crates/graphql_plugin/src/graphQLFieldKey.ts#L24-L40). Neither a Cell nor [a Pico computation over the same values](./github-pico-and-cells.md) decides when the app can discard a page.

## What makes a review complete?

A reviewer publishes an inline request for changes on a private PR. The author can open the same review in GitHub. If the response is lost, the reviewer can find the published review before sending a duplicate. After the author pushes, the reviewer can find the original comment, compare the fix and resolve the thread.

When the reviewer switches accounts, the new session starts without the previous account’s cached results and drafts. A late response for the first account must never populate the second account’s store.
