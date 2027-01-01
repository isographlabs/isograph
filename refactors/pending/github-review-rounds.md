# Reviewing a pull request after a rebase

The review screen shows what changed since a reviewer’s last submitted review and preserves the conversations and drafts that began on earlier code. This walkthrough follows one pull request through the [GitHub demo](./github-demo.md#the-second-review-shows-what-changed-between-two-readings). The pull request, people, code and commit IDs are illustrative.

MaskRay describes the LLVM review workflow he lost when moving from Phabricator. A reviewer could compare two patch revisions and keep a useful connection to where a comment began. Dave Pacheco compares the diffs before and after restacking to check which edits survived. Ben Knoble pastes `git range-diff` into pull requests so reviewers can see how a series evolved. A Lobsters commenter describes base changes flooding a comparison after a rebase, and a Hacker News commenter describes losing file-level reviewed state after changing a single line. The walkthrough puts the comparison, the old question and the current place to write back on one screen. [MaskRay](https://maskray.me/blog/reflections-on-llvm-switch-to-github-pull-requests#patch-evolution) [Dave Pacheco](https://www.davepacheco.net/blog/2025/stacked-prs-on-github/) [Ben Knoble](https://benknoble.github.io/blog/2024/10/04/copy-range-diff/) [Lobsters](https://lobste.rs/c/fndjiw) [Hacker News](https://news.ycombinator.com/item?id=47765135)

## The pull request has three versions

Priya opens PR #42, `Keep the retry delay after a server reset`. Mira and Lucas review it at different times.

- At 09:00, Priya pushes v1 `72a6c10`, based on `d84ab05`. At 09:10, Mira requests changes and asks `Can a reset skip the minimum retry delay?` at `src/retry.ts:44`. Priya has yet to reply to that thread.
- At 10:15, Priya pushes v2 `9dc20b4` on the same base. She adds a cap on retry delay and a cap test. At 10:32, Lucas comments on the cap test and submits his review of v2. He later writes `Can we cover a reset at attempt zero?` in a private inline draft on `src/retry.ts:51`. He saves it in this client before leaving.
- At 11:40, Priya rebases onto `f13b708` and force-pushes v3 `c43fe19`. The new base contributes an upstream retry helper. Priya changes the PR’s reset handling and adds the attempt-zero test. The old return statement now appears in both `retryRequest` and `retryAfterReset`. The cap test has the same patch. The new reset test fails on v3.

## 1. The PR opens at each reviewer’s last submitted review

The title is the largest text. Beneath it, a persistent row gives the comparison and current check result. Each version row has a timestamp, head SHA and reviews submitted there. The latest row includes `Force-pushed at 11:40` and shows the base change under the head change. A GitHub force-push event provides the before and after heads when available. If Priya mentions the rebase in her update, the row links to her account of the change. [GitHub’s force-push event](https://docs.github.com/en/graphql/reference/pulls#headrefforcepushedevent)

```text
Keep the retry delay after a server reset  #42
Since my review  [v1 72a6c10 → v3 c43fe19 ▾]     [1 failed check on v3]

v3  c43fe19  11:40  Current · Force-pushed             Base f13b708
v2  9dc20b4  10:15  Lucas commented at 10:32           Base d84ab05
v1  72a6c10  09:00  You requested changes at 09:10    Base d84ab05
```

Mira opens v1 → v3 and sees both the cap and the reset changes. Lucas opens v2 → v3, sees the reset change, and gets `1 private draft on v2`. Their starting points come from their own last submitted review. Opening a later version, saving a draft or changing a viewed-file marker leaves that starting point alone. Priya can select either reviewer’s comparison by selecting the review row. A shared comparison link carries the exact versions and opens the same code for Mira and Lucas. `Since my review` in the recipient’s selector still points to that recipient’s own review. The timeline links to the submitted review and surfaces its actual state, including dismissal if GitHub reports it. [GitHub’s review objects and revision marker](https://docs.github.com/en/graphql/reference/pulls#pullrequestreview) [GitHub’s list of submitted and pending reviews](https://docs.github.com/en/rest/pulls/reviews#list-reviews-for-a-pull-request)

## 2. The comparison opens the edits made to the PR

Version selection decides which two states to read. The view selector decides what to compare. `Changes to the PR` aligns two patches, `d84ab05 → 9dc20b4` and `f13b708 → c43fe19`, for Lucas. `Changes between heads` compares the two complete trees at `9dc20b4` and `c43fe19` and includes changes introduced by the new base. `Full PR at v3` opens the current PR diff and gives the current GitHub comment locations. The selector keeps the SHA pair in sight when switching views.

```text
v2 9dc20b4 → v3 c43fe19     [Changes to the PR ▾]     [Full PR at v3]
                           v2 base d84ab05   v3 base f13b708

Files since v2             src/retry.ts
  retry.ts                 v2 PR patch · retryRequest
  retry.test.ts              + return retryDelay(attempt)
    Reset at attempt zero  v3 PR patch · retryAfterReset
    Cap test · Same patch    + return retryDelay(attempt)
                           [Open current diff]
```

Lucas sees the reset hunk and new test first. The cap hunk stays folded under `Same patch` when the comparison verifies it exactly. Mira sees the cap hunk too, because it was absent on v1. A moved hunk with an uncertain match shows the two patches independently under `Hunks could not be aligned`. An identical patch in a different base says only that the patch is the same. The reviewer can expand its base context, check the new test and mark the exact hunk they read. The app keeps those private marks with the comparison. GitHub’s file-viewed action affects a whole file and stays a separate control. [Git diff and merge-base semantics](https://git-scm.com/docs/git-diff) [GitHub’s file-viewed mutation](https://docs.github.com/en/graphql/reference/pulls#markfileasviewed)

With all four commits available, the client can compare the two base-to-head patches. If the reviewer asks how the commits changed, `Show patch series` can present human-readable `git range-diff d84ab05..9dc20b4 f13b708..c43fe19`. Git pairs commits by similarity and ignores merges by default. A pairing can guide reading. A pairing supplies neither a confirmed line location nor evidence about who authored a given change. Git documents the output as unstable for programs. [Git range-diff](https://git-scm.com/docs/git-range-diff)

## 3. The thread panel keeps both possible locations visible

Mira opens `Unanswered` and sees her thread at the top. The pane shows the original excerpt first, then the current evidence. The gutter has a thread marker on the original line. The two current rows link to code without a thread marker. On a narrow screen, the same pane opens below the selected hunk. Returning from a candidate restores the original excerpt and the scroll position in the thread.

```text
Unresolved · Outdated on GitHub · No reply from Priya
Mira on v1 72a6c10 · src/retry.ts:44 · Right side
Can a reset skip the minimum retry delay?

Two possible locations in v3 c43fe19
  [retryRequest · line 58]       The return statement matches.
  [retryAfterReset · line 93]    The return statement matches.

[Show original excerpt]  [Reply to thread]  [Open in GitHub]
```

Selecting a candidate scrolls to that line and shows its surrounding function. The original excerpt and the thread stay visible. The panel keeps `Two possible locations` until there is a verified current location. A reply uses the existing GitHub thread ID, regardless of which candidate is visible. The panel offers `Resolve thread` only if GitHub permits it. A reply, a changed line or a check result cannot resolve the thread automatically. `No reply from Priya` requires the available published thread to be complete. Until then, the panel says `Loading replies` or `Some replies are unavailable`. [GitHub’s thread fields](https://docs.github.com/en/graphql/reference/pulls#pullrequestreviewthread) [GitHub’s thread-reply mutation](https://docs.github.com/en/graphql/reference/pulls#addpullrequestreviewthreadreply)

Lucas’s published thread on the cap test has a verified current location and opens there. His private draft on v2 is a separate card. An outdated thread’s original location uses its original commit, path, diff side and line range when available. Its reported current location must agree with the current PR diff for the selected head. When GitHub supplies an excerpt and no usable location, `Original excerpt from GitHub` displays that excerpt, and the reply action stays available if the viewer can reply. If the app cannot read the excerpt, it still shows the text of the discussion and its GitHub link. [Original comment commit, side and hunk fields](https://docs.github.com/en/rest/pulls/comments#list-review-comments-on-a-pull-request)

## 4. The failure opens beside the code

Lucas selects `1 failed check on v3`. The comparison stays visible while the right pane opens the check. The heading gives the workflow, job, attempt and evaluated commit. The illustrative annotation reads `reset at attempt zero · expected 250 ms, received 0 ms` at `src/retry.test.ts:88`. `Show test at c43fe19` opens that line. `Open job attempt` opens its GitHub URL. Opening the check from v2 still shows `Failed on v3 c43fe19` and leaves the comparison intact. If a check actually ran on a merge commit, the heading gives that SHA and identifies what GitHub says it tested before linking to source.

When there is no annotation, the panel shows the failed job or step GitHub provides. If logs require access the viewer lacks, it says `Job logs are unavailable` and links to the job. If a check has a newer attempt, the older one retains its own result. A passing v2 run or a v3 rerun in progress supplies no information about whether the failed assertion passed in the attempt Lucas opened. [GitHub check runs for a commit](https://docs.github.com/en/rest/checks/runs#list-check-runs-for-a-git-reference) [GitHub check annotations](https://docs.github.com/en/rest/checks/runs#list-check-run-annotations) [GitHub Actions workflow jobs](https://docs.github.com/en/rest/actions/workflow-jobs#list-jobs-for-a-workflow-run-attempt)

## 5. The reviewer can read what the author and agent did

A code tour in Origin groups related edits beside their diffs. The product documentation says a tour may use notes from the agent that authored the PR, including the approach and what it tested. A reviewer can pass a section or passage to chat. The demo uses the same placement for an optional author account of the work on GitHub PR #42. [Origin Code Tours](https://docs.grok.com/build/agents-window/origin/code-tours)

After pushing v3, Priya opens `Share author context` on `c43fe19`. She gives Lucas a reading order by connecting each purpose to its hunks. She writes that she changed the reset path to use the upstream helper and that an agent drafted the new attempt-zero test, which she edited. She previews the note and the excerpt she selected for the PR’s readers, then shares them. Lucas opens `Author context` beside `Changes to the PR` while keeping v2 → v3 selected.

```text
Author context · Shared by Priya for v3 c43fe19

Use the rebased retry helper
  [src/retry.ts · retryAfterReset]    Priya says she changed this path.
Cover reset at attempt zero
  [src/retry.test.ts · line 88]       Priya says an agent drafted the test and she edited it.
  [Shared session excerpt]
  The session reports a passing local run. Its checkout is unknown.
  [GitHub check on c43fe19 failed]    Expected 250 ms, received 0 ms.
```

Selecting a hunk opens its diff beside the note. The file list, private draft and check are still a click away. The group and attribution come from Priya’s shared note. The separate session excerpt shows only what she explicitly shared and what Lucas may read. The GitHub check comes from the check pane. A session’s claim about a local run stays labeled as such, even if it supplies an exact SHA. The comparison’s file list includes hunks outside the note’s groups.

The demo stores the shared note as optional context for that PR and exact head, with the author’s identity and hunk links. GitHub continues to provide the PR, commits, reviews and checks. A note link carries its original head and requires access to the PR and the shared material. A hunk link with missing patch evidence says `Hunk unavailable` and offers the file diff where available. When there is no note, the diff opens on its own. When an excerpt is withheld or cannot be loaded, the note remains readable and shows `Session excerpt unavailable`. When someone pushes again, Lucas can keep reading the note at `c43fe19` and separately open the new diff. The client displays attribution only where the available note or shared evidence supports it.

## 6. The review form makes the destination of the draft explicit

Lucas clicks `1 private draft on v2`. The form shows his exact text beside the old excerpt. Because the old line has two possible destinations, it says `Choose a line in the current PR diff to publish this inline comment`. `Open current diff`, `Use as review summary` and `Keep draft` are available. Selecting a candidate in the thread panel only navigates. Lucas has to select the actual line in `Full PR at v3` to attach his draft there. If no line in the current diff is eligible, he can keep the draft or move its text into the review summary. These choices leave the original GitHub thread attached to its original comment.

Lucas opens `src/retry.test.ts:88` from the check, chooses the line in the current diff, and edits his draft to `Attempt zero returns 0 ms after reset. Can we keep the 250 ms minimum here?` The form previews the text, current code and destination as `Lucas · PR #42 · v3 c43fe19 · src/retry.test.ts:88 · Right side`. The final button says `Submit review · Request changes`. Saving the draft says `Private draft saved in this client`. Successful submission shows `Published on GitHub` and a link to the review. In read-only access the form shows the missing permission and a GitHub link. If an existing GitHub pending review prevents creating a fresh one, the client preserves the local text and links to the pending review for inspection. [GitHub’s review creation inputs](https://docs.github.com/en/graphql/reference/pulls#addpullrequestreviewinput) [GitHub’s draft review thread inputs](https://docs.github.com/en/graphql/reference/pulls#draftpullrequestreviewthread)

If the head moves before submission, the form shows `PR updated while you were reviewing. Compare c43fe19 with the new head.` The text survives, and Lucas confirms the intended line against the new head before sending. The app checks the PR head immediately before sending and includes the reviewed commit in the write. The documented review API accepts a commit argument and does not promise an atomic current-head check. If a push races with an accepted submission, the receipt shows the commit GitHub actually reviewed. If GitHub rejects the write, the draft stays private. After a timeout, the app checks whether the review appeared before offering to send again. [GitHub’s commit argument and submission endpoints](https://docs.github.com/en/rest/pulls/reviews#create-a-review-for-a-pull-request)

## 7. The author can send a published review question to an agent

After Lucas publishes his request for changes, Priya opens the thread at `src/retry.test.ts:88`. `Prepare agent task` opens a preview in the same pane. The preview shows the destination workspace, repository, PR #42, exact head `c43fe19`, the published thread link and text, and links to the reset hunk and the failing check attempt. Priya edits the task to `Keep the 250 ms minimum at attempt zero after reset. Run the attempt-zero and cap tests and return a patch.` Before sending, she sees the context the agent will receive. The preview contains no private review drafts, raw job logs or unshared session messages.

`Send to agent` is available for a configured workspace that is authorized to read the repository and start the task. The client checks the PR head before sending. If it moved, the task text survives and Priya must reopen the relevant diff and confirm the new target. Acknowledgment from the workspace gives `Task started for c43fe19` and a task link. While sending, the pane says `Sending`. If the request times out, it shows `Delivery unconfirmed` and links to the workspace so Priya can check whether a task started before sending again. A rejected request leaves the preview editable. Without a usable workspace, the pane gives the reason and the published GitHub thread remains available.

The agent works from the stated commit in an isolated workspace and returns a proposed patch and its test report. Priya can inspect those beside the original question, then apply and push the change through her ordinary GitHub workflow. Lucas sees the actual push in the next comparison. He decides whether to submit another review. The agent task uses its own workspace grant. GitHub separately authorizes pushes, review submissions and thread resolution.

## The screen works with incomplete GitHub history

On a first visit, GitHub may return all three head IDs and only the current base. Reviews give the commit they concern. A force-push event can supply the old and new heads. Neither supplies the historical PR base for every review. The current base SHA is the current tip of the target branch. To reproduce a historical PR patch the client needs the exact comparison base, meaning the merge base for that PR view, or the actual patch recorded when that view was available. The illustrative timeline has both historical comparison bases. A viewer with only current access may see `v1 72a6c10 · Historical base unavailable` while retaining the links to Mira’s review and original thread. An authorized integration can capture base and head when it observes updates. It cannot use later events to fill an older gap. [GitHub’s review data](https://docs.github.com/en/graphql/reference/pulls#pullrequestreview) [GitHub’s pull request webhook](https://docs.github.com/en/webhooks/webhook-events-and-payloads#pull_request) [GitHub’s PR comparison semantics](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/proposing-changes-to-your-work-with-pull-requests/about-comparing-branches-in-pull-requests)

When both exact patch endpoints are known, the GitHub compare API can supply pairwise patches. Each comparison has to be valid for the selected endpoints. Its returned file list caps at 300, and patch text may be absent. The view says `Showing 300 files from GitHub. Comparison may be incomplete` when the limit is reached, or `Patch text unavailable` on an affected file. It cannot count omitted changes or mark an omitted hunk as the same. For diverged heads, `Changes between heads` is available only when the client can read the two trees or otherwise obtain their exact endpoint diff. The GitHub compare endpoint alone does not establish that its file patch compares both head trees directly. When a commit, base or needed patch is unavailable, `Full PR at v3`, submitted reviews, retrievable thread excerpts and the check pane remain usable. [GitHub compare limits and patch responses](https://docs.github.com/en/rest/commits/commits#compare-two-commits) [Git endpoint and merge-base comparisons](https://git-scm.com/docs/git-diff)

## The explanations follow the action on screen

The demo-wide `Show how Isograph works` switch controls the explanations. With it off, there is no explanation text between code and a review action. With it on, `Why do we show two possible lines?` opens the component selection, its generated parameter type and a small TypeScript example. The draft composer can render the possible lines for navigation. The example shows a type error if a caller passes a candidate location directly to the function that sends an inline comment, which requires a confirmed location in the current PR diff. The example uses public sample code and no private reviews.

`What did opening this failed check load?` shows the nested `fn` that requests the selected attempt’s details after the click. The header’s check result is already available, and remains readable if the details request fails. The explanation links to the actual selection and generated type of the deployed demo when those exist. [The mental model for nested `fn`](../../docs-website/docs/design-docs/mental-model.md#fn) [The demo’s explanation switch](./github-demo.md#the-small-explanations-beside-the-feature)

`Why can I read the diff while the session loads?` shows the nested `fn` that requests the shared excerpt on click and the generated parameter type for the note panel. A public example shows how TypeScript narrows the excerpt’s available and unavailable results. The diff and its GitHub check use their own inputs. The server checks the viewer’s access before returning any shared excerpt.
