# GitHub in Isograph

The GitHub demo is a proposed client for reading code, reviewing pull requests and getting a change merged. A developer can use the client with explanations turned off. With `Show how Isograph works` on, a link next to a feature opens the component, the data it selects and the TypeScript the compiler generated for that build.

The first experience worth building is a second review. A reviewer returns after a force push, finds the three lines that answer their question, checks the new test and submits a real review under their own GitHub identity. They should have no reason to open another tab to remember what they asked or which version they read.

[What the GitHub demo needs after the GraphQL plugin is complete](./github-demo-readiness.md) covers account access, revision comparisons and recovery after a lost submission response.

These are product ideas. The reports linked below describe problems developers encountered. GitHub has since changed parts of the interface. Each report gives us a task to try in the demo.

## Screen designs and research

- [The desktop and phone layouts](./github-screen-layouts.md) show where controls stay as data arrives, how the phone diff uses its width and how one list spans repositories.
- [A review across three revisions](./github-review-rounds.md) follows two reviewers through a rebase, an agent-assisted change and a failing check.
- [Code navigation](./github-code-navigation.md) follows a feature across packages, from the editor to the compiler.
- [Actions](./github-actions-screens.md) covers the interval between starting a workflow and seeing its result, including the choices when a job fails.
- [Maintainer screens](./github-maintainer-screens.md) follow an issue from keyboard triage through cross-repository planning to release.
- [The product comparison](./github-product-comparison.md) examines which interactions developers value in Linear, Origin and other tools.
- [Three ways to count unresolved conversations](./github-pico-and-cells.md) explore the same interaction with Cells, Pico and a combination of the two. The choice remains open.

## What the reviewer sees

On a wide screen the left column holds the file tree, the middle holds the code and the right column holds the selected conversation. The file tree and conversation can close independently. The filename, revision pair and number of unsent comments stay visible as the reviewer scrolls. Here is a proposed layout with illustrative data.

```text
isographlabs / isograph      Pull requests / 42           Show how Isograph works  On
The proxy keeps the editor's bytes during a restart        2 comments are private

Since my review    a12c3d4 → b56e7f8      All changes     Checks  12 passed, 1 failed
─────────────────────────────────────────────────────────────────────────────────────
3 files changed       lsp_proxy.rs     2 of 4 hunks          1 of 2 open threads
                      enum Connection {                      You asked on a12c3d4
  crates                - Connecting(Vec<Message>),          Will an extension field
  ▾ isograph_cli        + Connecting(Vec<Queued>),           survive a restart?
    lsp_frame.rs        }
  ▸ lsp_proxy.rs                                             The author replied
    lsp_tests.rs       View unchanged lines                  The queue keeps Frame.
                                                             See the test
                                                             Reply       Resolve
─────────────────────────────────────────────────────────────────────────────────────
2 files reviewed       Next unread hunk                      Review 2 comments
```

The code gets the full remaining width. Directory labels use a muted sans serif. Line numbers and code use a monospace face at the same size. Added and deleted lines have a sign in the gutter, a pale background and a stronger highlight on just the changed words. Focus has its own outline. The active discussion has a numbered marker at the selected line. Colors never have to distinguish a failed check from one still running.

On a narrow screen the code stays in one column. A thread opens over the lower part of the file with the commented line still in view. Back returns to the same line. The reviewer can compare two short revisions by switching between them at the same hunk. Opening a lengthy job log on a phone should leave the draft reply intact.

## Screens for the first review and every review after it

### The inbox answers who needs me

The first row might say `You requested changes yesterday. The author pushed 2 commits and replied to you.` Selecting the reply opens that conversation. Selecting the commit count opens the comparison. A separate list holds requests to a team. A pull request in both lists appears once in the combined view, with both reasons visible.

The reviewer can combine repository, author, open or merged state, direct or team request and activity since their last review. A saved view such as `Direct requests in open PRs with passing checks` shows the active filters as removable text. A failed checks query leaves the review requests visible with `Checks unavailable`. A row that would disappear after a review stays in place until the reviewer moves on, with a link to the submitted review.

[A developer watching 321 repositories](https://patrick.cloke.us/posts/2023/10/06/handling-github-notifications/) describes how he filters notifications. [Another reader](https://www.reddit.com/r/github/comments/1hgp6fs/are_github_notifications_useless_or_am_i_not/) wants to see what happened since the last visit. The inbox distinguishes why the reviewer follows a PR from the event that brought it back. The Isograph link on the status column shows how the row renders before the optional status arrives.

### The pull request summary offers a specific next action

A short summary shows the author’s description, the base and head, the last review and any merge blockers that the viewer can inspect. A returning reviewer gets `Review 3 changed files`. A first-time reviewer gets `Start with the author’s first file` if the author supplied an order. An author sees `Answer 2 open threads`. Each count is a link to the items behind it.

The description, conversation, commits, files and checks have shareable URLs. A link to a file or comment works on a fresh load. [The browser’s Back button](https://news.ycombinator.com/item?id=44988854) returns to the inbox with its filters and selected row. If the PR author’s account disappears, the row stays in the list. The [upstream table](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/PullRequestTable.tsx#L60-L72) currently drops rows without an author.

### The file tree remembers where I stopped

The directory tree shows changed lines, open threads and review progress. A reviewer can follow the author’s proposed reading order, sort by path or jump between files with unresolved threads. Selecting a test alongside its implementation opens a second file at the same revision. Generated files can collapse as a group with a visible count. Collapsing a group leaves its contents unreviewed.

A reviewer halfway through a long file can save the current hunk privately. `Resume` restores the file, revision, visible line and context. A separate action marks the file viewed on GitHub. While that write is pending, the app shows `Saving` beside the filename.

For a large change the tree loads independently of the patches. The viewer opens the selected file first, keeps navigation available during loading and offers `Retry this file` on a failed fetch. GitHub’s [list of changed files](https://docs.github.com/en/rest/pulls/pulls#list-pull-requests-files) stops at 3,000. If the PR has more files than the app can list, the count reads `3,000 of 3,214 files available` and links to the full change. An unavailable patch stays in the tree with an explanation. A [reviewer searching for a function in collapsed code](https://lobste.rs/c/xoq2qq) should be able to search every available patch, including the ones hidden from view.

### The diff keeps code and discussion in view together

The reviewer selects unified or split view, follows a rename, expands unchanged lines and can hide whitespace changes. The heading reports how many changes a filter hides. Search can cover the open file or the loaded diff and tells the reviewer which scope it searched. Jumping to a match temporarily reveals a folded hunk. Returning from the match restores the previous folds.

[One reviewer opened a local checkout](https://news.ycombinator.com/item?id=47489658) to see enough context. Another [wanted to follow a symbol](https://news.ycombinator.com/item?id=50414158) as in an editor. A reviewer can open the whole file at the selected revision in the diff pane. When a definition is available for that revision, a link opens it beside the diff. Back returns to the same selection and draft. Without a definition, the action reads `Find occurrences` and shows the available search scope.

In the right column, a multi-line selection quotes those lines with the path, side and revision. The reviewer can write a question or propose replacement text and preview the resulting diff. A second click on the line marker hides the conversation without moving the code. Keyboard commands have visible equivalents for the next hunk, next discussion and next unreviewed file. They do nothing while the user types a comment.

### The conversation list keeps a question visible after its line changes

The conversation list groups by file or reviewer. It filters on unresolved, outdated, addressed to me and awaiting my reply. Resolution and age are independent. An old unresolved question still appears under `Unresolved`. The reviewer can move through open questions without scrolling past bot summaries or resolved discussions.

Each thread shows the original lines and a link to their revision. If the current revision still has a reliable location, the reviewer can compare the original with the current code in place. If the file disappeared, the thread keeps the old excerpt and says the file was deleted. The app never attaches a draft to a guessed line. The [schema](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L37703-L37765) separates resolution, age, location and the viewer’s ability to reply or resolve. [Reviewers describe difficulty distinguishing a blocking comment from an ordinary remark.](https://www.reddit.com/r/github/comments/1nre0l4/pr_pain/)

### The review form says who can see each comment

The composer distinguishes `Save to draft review` from `Post reply now`. A saved review comment reads `Only you can see this until you submit your review.` The header and the inbox both show the number of unsent comments. Closing the form keeps the summary and inline drafts. A draft that failed to save says so beside the text and remains editable. [David Gomes wants comments to start as drafts so he can submit them together.](https://davidgomes.com/phabricator-code-review/)

The submission screen lists every comment in file order with its excerpt and offers a jump back to edit it. The last step shows the account, repository, PR, reviewed commit and exact action. The reviewer can comment, approve or request changes when allowed. A new head prompts a comparison before the reviewer submits. A timeout leaves the review in an uncertain state. The client checks GitHub for the review before offering another submission. Success gives the reviewer a link to the published review. GitHub supports [draft and submitted reviews](https://docs.github.com/en/rest/pulls/reviews#create-a-review-for-a-pull-request).

### The second review shows what changed between two readings

The revision selector offers the full PR, the change since the reviewer’s last submitted review and any two available revisions. Each option displays the two commit IDs it compares. The last review and the last file the reviewer opened can refer to different commits. The reviewer chooses which one to revisit.

After a force push, the reviewer can compare the old PR diff with the new PR diff, each against its own base. This requires recording the base and head of each review while the commits are still available. A direct comparison of the two heads can include changes brought in from the base. The app labels that comparison separately. A file with the same patch can collapse, and a changed file shows both patches aligned by hunk. A missing old commit disables that comparison with a reason. The current PR remains readable. [MaskRay describes the unrelated changes a rebase brings into a comparison of heads.](https://maskray.me/blog/reflections-on-llvm-switch-to-github-pull-requests#patch-evolution) [Ben Knoble describes pasting the result of `git range-diff` into a PR.](https://benknoble.github.io/blog/2024/10/04/copy-range-diff/)

### The checks screen opens at the failure

A summary groups jobs by workflow and attempt for the selected commit. A failed test links to its first failing assertion, the surrounding log and the changed file when a location is available. A reviewer can compare the failing attempt with the most recent successful run and copy a link to the failure. Opening a log starts its own request. Losing access to logs leaves the job results visible.

[Mitchell Hashimoto reported losing access to review during an outage](https://mitchellh.com/writing/ghostty-leaving-github). If the checks request fails, a loaded diff stays readable and the review form keeps its draft. If the review service also fails, the app shows that the draft has yet to reach GitHub.

A required check with no corresponding run says `No run reported for this commit`. The app shows the expected check name and the source of the requirement if it can read them. It offers no retry button for a job that does not exist. If the app cannot read branch rules, it says which information is unavailable. A missing result cannot establish that a merge is safe.

## Screens that make the client useful outside review

- The author’s PR list separates changes waiting on me, changes waiting on others and changes with failing checks. Expanding a row shows what changed since I opened the list. A link from a failing check takes me to the relevant attempt. A link from a requested change takes me to the reviewer’s exact question.
- The stack view draws each PR beside its base branch. Selecting a row shows just that PR’s contribution against its base, with a switch to the cumulative diff. The reviewer can see that a lower PR changed since they reviewed a higher one. Approval applies to the selected PR alone. When a branch has several plausible parents the app shows the ambiguity.
- The repository screen opens at a branch or commit and keeps the revision through file navigation, search and links. A path search such as `lsp_proxy.rs` can run against the selected tree. The results say which revision was searched and whether the tree is complete.
- The file screen puts source, blame and the PR that introduced a line side by side. Selecting an earlier commit preserves the path when possible and offers the previous path after a rename. A permalink always uses a commit. The explanation link for this screen leads to the Isograph client’s source. The permalink leads to the code being read.
- The issue screen keeps reproduction steps visible beside the linked changes and their release status. Triage can filter issues with no response, no owner or a merged fix. The issue composer previews Markdown and the destination repository. A failed write preserves the text.
- The activity screen groups events for one change and opens at the first human reply since the reader’s last visit in the app. The reader can postpone a thread until the author replies or the checks finish. These reminders and read positions belong to the client. GitHub’s [notifications API](https://docs.github.com/en/rest/activity/notifications#list-notifications-for-the-authenticated-user) rejects GitHub App user and installation tokens. With that login the app builds its own inbox from accessible PRs, issues and review activity. It cannot mark GitHub notifications as read.
- The contributor screen combines the upstream profile and repository list with open requests between that person and the viewer. Selecting `Waiting on me` opens the same filtered inbox. An organization, a bot and an unavailable author each get a useful display without requiring a user profile.
- The merge screen shows the exact head, base, strategy and resulting commit message. A changed head invalidates the preview. GitHub’s [merge endpoint](https://docs.github.com/en/rest/pulls/pulls#merge-a-pull-request) can require the expected head SHA. Opening a review or approving a change never merges it.

## The small explanations beside the feature

The app has one persistent switch, `Show how Isograph works`. A public tour could start with it on. A person using the client for work could start with it off. The same preference applies across routes. Changing it leaves the current URL, scroll position, drafts, request state and keyboard focus intact. When it is off, the app hides every explanation and removes its controls from keyboard navigation. A single control in settings can turn them back on.

With explanations on, one short question sits beside the relevant feature. It takes no space in the lines of a diff. Opening the question shows a short answer and the relevant lines of code. The reader can follow a selection from the component to the generated TypeScript and the operation that fetched it. Source links open the exact commit used to build the deployed client. The panel shows public app code and variable types. Private repository data, review text, credentials and live variable values stay out of the examples.

### Why can’t the page read the author’s login?

The [upstream PR page](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/PullRequestDetail.tsx#L6-L16) selects `CommentList`. The [comment component](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/CommentList.tsx#L18-L34) selects `author { login }`. The [generated operation](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/__isograph/Query/PullRequest/query_text.ts#L4-L21) includes the login. The [page’s generated type](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/__isograph/Query/PullRequestDetail/param_type.ts#L4-L24) exposes the comment component. Only the [comment component’s type](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/__isograph/PullRequest/CommentList/param_type.ts#L17-L36) exposes the login there.

The panel can start at [the expression that renders the comment](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/CommentList.tsx#L36-L51). The reader sees the selected property in context.

```tsx
<small>
  {comment.author?.login} commented on{' '}
  {comment.formattedCommentCreationDate}
</small>
```

`Why the question mark?` highlights `author` in the generated type. GitHub can return a comment with a missing author. `Why is the date a string?` jumps to the [local field](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/CommentList.tsx#L5-L16) that selects `createdAt` and formats it. The [generated output type](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/__isograph/IssueComment/formattedCommentCreationDate/output_type.ts) uses TypeScript’s `ReturnType` to infer that result.

The reader can select `Remove the author selection` in a public example. The panel shows the corresponding change to the generated type and the TypeScript diagnostic at the line that reads `comment.author`. Restoring the selection restores the valid program. Isograph computes which fields the component selected. TypeScript checks how the component uses those fields. This explanation can use two checked examples from the build. Editing an example never changes a real review.

### Why is this row still here without an author?

The panel beside an unavailable author shows a successful lookup with an absent author next to a failed request for the row. The reader can select either case and see which branch displays it. The [generated enum types](../../demos/pets/src/__isograph/types.ts) let TypeScript narrow each value by its `kind`. A component can keep the title when the author is absent and offer a retry when the request fails. The two cases need different actions.

### What did opening this thread fetch?

The reader sees the selections needed for the file list alongside those requested when the conversation opened. An indicator marks which request began on that click. The link points to the nested `fn` in the component and the cleanup that releases its result. [RevealFunFact](../../demos/presidents/src/application/components/RevealFunFact.tsx#L11-L42) uses the same interaction for a click that starts two requests. The panel can show the actual operation text without printing a private thread ID.

### What else can explain itself?

- The inbox asks `Why can I read the title before the checks finish?` The panel shows the two selections that keep their pending and error states independent, then shows what a single combined block would make the user wait for.
- The review form asks `How does this button know I can resolve this thread?` The panel follows `viewerCanResolve` from the schema to the component. It explains why a Boolean in a rendered page cannot authorize a later write. GitHub decides again when it receives the action.
- The file list asks `Why did only the next page load?` The panel shows the previous page’s end cursor, represented by its type, the argument of the next call and the component that appends the result. It distinguishes the page size from the number of records already displayed.
- The status column asks `What would break if the check gained another state?` The panel shows a switch over a TypeScript discriminated union and the compiler error from an example that omits a case. The app must handle unknown server values at the network boundary before TypeScript can make that guarantee.
- The review summary asks `Where did the open-thread count come from?` The reader can follow the count to its selection and see whether the app has every page. A count computed from the first page says `3 open threads on this page` until the app can establish the total.

## Access and identity

The [upstream client](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/pages/_app.tsx#L10-L22) sends a token from `NEXT_PUBLIC_GITHUB_TOKEN`. [Next.js embeds that value in browser JavaScript.](https://nextjs.org/docs/pages/guides/environment-variables#bundling-environment-variables-for-the-browser) The [setup guide](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/README.md#L12-L20) suggests `public_repo`, which [includes writes](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps#available-scopes). A hosted client with private access needs a different credential boundary.

A visitor can explore an example public PR without granting access. A GitHub App can let a user review in selected public or private repositories. The account that installs the app chooses repositories. The reviewer separately authorizes the app to act [on their behalf](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app-on-behalf-of-a-user). The server keeps GitHub tokens out of browser code. The account menu shows the active identity and the repositories available to it.

The access screen explains which operations each grant enables. Reading reviews requires pull request read access on private repositories. [Writing reviews](https://docs.github.com/en/rest/pulls/reviews#submit-a-review-for-a-pull-request) requires pull request write access. Reading file contents, inspecting checks, reading workflow logs and merging code are separate needs. A reviewer should be able to use the client without granting permission to merge. A team that wants a read-only installation and a team that wants to write reviews may need different app registrations. GitHub Apps request a configured set of permissions at installation. Hiding a control does not reduce an installation’s grants.

## How the demo comes to i2

Implementation starts after the [GraphQL plugin plan](./graphql-plugin-plan.md) is complete, including [mutations](./graphql-plugin/graphql-mutation-planning.md). The proposed destination is `demos/github-demo` in `i2`. The [upstream demo](https://github.com/isographlabs/isograph/tree/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo) supplies the repository, profile, PR and comment screens. The port replaces [local route state](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/GithubDemo.tsx#L31-L69) with links that survive reloads and replaces [links to the moving main branch](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/RepoGitHubLink.tsx#L8-L18) with links to the deployed revision. The new app has its own config and regenerates its artifacts with the compiler in `i2`. It joins `pnpm watch` alongside Pets and Presidents.

A first usable version could connect an inbox row to a real diff, a private draft, a submitted review and a second review after a push. The author and reviewer could verify the resulting conversation in GitHub. The rest of these screens are candidates for the same client.
