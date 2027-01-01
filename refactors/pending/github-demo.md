# Review a GitHub pull request in Isograph

The GitHub demo lets a developer request changes on a line of code, return after a push and verify the fix. The author sees the review on GitHub under the reviewer’s account.

## Access and identity

The reviewer signs in through a GitHub App and opens a review request from a cross-repository inbox. The account menu shows which public and private repositories the reviewer can access. The server holds the GitHub token. Each account has its own drafts and cached data.

## Review the change

The reviewer opens `lsp_proxy.rs`, selects the line that queues a message and writes “Will an extension field survive a restart?” The draft stays private. The file tree shows where the reviewer stopped. The revision, draft count and `Submit review` stay in place as files and comments load. On a phone, the unified diff uses one narrow gutter. Opening a thread keeps its line visible above the conversation.

The reviewer previews the comment on the selected commit and chooses `Request changes`. If the head has moved, the form keeps the draft and asks the reviewer to check its location. The app [creates a pending GitHub review](https://github.com/isographlabs/isograph/blob/90af7d793e/demos/github-demo/schema.graphql#L796-L850) from the local draft, [submits it by ID](https://github.com/isographlabs/isograph/blob/90af7d793e/demos/github-demo/schema.graphql#L52822-L52862) and links to the published review.

A rejection leaves the draft editable. If a reply is lost, the app checks GitHub for the pending or published review, using its ID when available. The form shows `Submission unconfirmed` while the outcome is unknown and never resends automatically.

## The second review shows what changed between two readings

The inbox row now says `The author replied and pushed 2 commits`. `Since my review` opens the original question beside the revised hunk and links to the new test. If the old revision is unavailable, the reviewer can still read the current diff.

The thread list loads one page at a time without moving the selected line. The header counts distinct unresolved threads on this PR. It says `2 open in loaded threads` until the list is complete.

The inline conversation and the thread list read the [same thread](https://github.com/isographlabs/isograph/blob/90af7d793e/demos/github-demo/schema.graphql#L37419-L37539) by ID. When `viewerCanResolve` is false, the button is disabled. Otherwise, clicking `Resolve` marks the thread resolved in both views immediately and drops the count from two to one. If GitHub rejects the change, the thread reopens in both views, the count returns to two and the reviewer sees the error. A late read cannot undo a confirmed resolution.

## The checks screen opens at the failure

The reviewer opens the failing test for the selected commit. If the log fails to load, the diff and draft stay available.

## The small explanations beside the feature

With `Show how Isograph works` on, the reviewer can select `Why did both views change?` beside the count. The panel follows `isResolved` from the two components’ selections through the shared record to the count. `Why can I resolve this?` opens the button’s source beside its generated TypeScript. Removing `viewerCanResolve` from the example selection highlights the line TypeScript rejects. Source links point to the deployed revision and show only public demo code.

Turning the switch off hides the explanations and their controls without moving the diff or disturbing a draft. The app remembers the setting.
