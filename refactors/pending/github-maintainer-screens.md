# Maintainer screens for the GitHub demo

These proposed screens extend [the GitHub demo](./github-demo.md) from issue triage through debugging, release and deployment. The example follows a fictional report that a search page shows old results when the user switches filters. The linked reports describe individual experiences with GitHub. They do not establish how often a problem occurs.

The [upstream demo](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/GithubDemo.tsx#L8-L42) holds its current route in React state. A maintainer needs to share the exact failing run, source line or release comparison with another person. Each screen gets a URL for its public navigation state. Back restores the previous selection, scroll position and keyboard focus. Private notes, unsent comments and credentials stay out of URLs.

The questions beside each feature use the [Show how Isograph works switch](./github-demo.md#the-small-explanations-beside-the-feature). The source links below show existing examples of the mechanisms.

## Which report should I investigate next?

[Nolan Lawson describes](https://nolanlawson.com/2017/03/05/what-it-feels-like-to-be-an-open-source-maintainer/) moving from report to report and asking for missing details such as the browser, project version and steps to reproduce a bug. The maintainer needs to see what the reporter has supplied without leaving the list.

The issue list occupies the left third of the window. Each row shows the title, issue number, labels, last human response and who is assigned. The right pane opens the selected report with its reproduction steps, version, attachments and latest reply. A missing version appears as `Version not supplied`. Free text stays visible when the issue has no structured sections. A narrow screen shows the same detail as a page with a link back to the selected row. `Ask for details` opens an editable reply with a question for each missing section. The maintainer chooses the questions to send.

The maintainer filters to open bugs without an assignee, reads `Old rows return after switching filters` and chooses `Assign to me`. The row stays in place with an explanation that it falls outside the filter until the maintainer advances. An update from another maintainer appears as `3 reports changed` above the list. Applying updates keeps the selected issue in view. If the assignment fails, the row keeps the previous assignee and offers a retry. Up and Down move between rows when the list has focus. Enter moves focus into the report. Escape returns to the row.

`Why did changing the filter clear page two?` shows the filter as part of the list’s React key, then the [pagination hook](../../libs/isograph-react/src/useConnectionSpecPagination.ts) and [the typed branches for retry and the next page](../../demos/presidents/src/application/pages/TimelinePage.tsx#L123-L148). A filter change starts a new list. A failed next page leaves the loaded rows intact.

## Are these reports the same bug?

[Python’s triage guide](https://devguide.python.org/triage/triaging/) asks maintainers to search the tracker for duplicates. [Lawson also describes](https://nolanlawson.com/2017/03/05/what-it-feels-like-to-be-an-open-source-maintainer/) hunting for a workaround he remembers seeing before. GitHub introduced [duplicate suggestions during issue creation](https://github.blog/changelog/2026-06-18-duplicate-detection-and-issue-fields-mcp-support-for-github-issues/). This screen helps a maintainer compare reports that already exist.

`Compare reports` keeps the current issue on the left and opens a candidate on the right. Both columns align the affected version, steps, expected result, observed result and first error. Each excerpt links to the original paragraph. Empty template text collapses separately from the supplied answers. The maintainer can paste an issue URL or search for an error string. The next candidate replaces only the right column. On a phone, each question heads a pair of answers.

A maintainer who finds the workaround can insert the original comment link into a draft reply without marking a duplicate. One reporter changed filters during a request. The other changed them after the request finished. The maintainer can ask for that distinction in a reply, keep the reports separate or preview a duplicate reference showing the destination and exact comment. [GitHub requires write access for the duplicate event](https://docs.github.com/en/issues/tracking-your-work-with-issues/administering-issues/marking-issues-or-pull-requests-as-a-duplicate). The app confirms the timeline event before offering to close the report. If closing fails, retrying only closes the report. Each column has a heading that includes the issue number so a screen reader can distinguish the two sets of answers.

`What loaded when I changed the comparison?` shows the nested `fn` for the candidate, its argument and the cleanup returned with the detail component. [PetPage](../../demos/pets/src/PetPage.tsx#L5-L38) uses the same split between the record already on screen and work started by a click.

## What happened between the first report and the fix?

The [upstream comment list](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/CommentList.tsx#L18-L47) reverses one page of comments. A [Rust contributor](https://internals.rust-lang.org/t/greasemonkey-script-load-all-hidden-github-comments-in-long-thread/11937) wrote a browser script after seeing people repeat points buried in collapsed sections of long discussions.

The timeline opens at a linked comment. `Find in all comments` searches successive pages, including collapsed comments, showing the number searched and a link to each match. The reader can stop the search. A partial search reports how many pages remain unread when that count is available. The original report stays one click away. A margin lists the first reproduction, linked PRs, closing events and reopenings with dates. A maintainer can mark a comment as the reproduction for this reading session. The text remains available beside later replies. `Load earlier` inserts a page above the current comment and preserves its offset. `Read earlier` moves focus to the first inserted comment. A failed fetch leaves a retry button in the gap. New replies accumulate behind a count until the reader requests them.

`Why can I still read this comment without an author?` opens the [generated comment input](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/__isograph/PullRequest/CommentList/param_type.ts#L14-L36). TypeScript permits a missing author on a present comment. The demo can display `Author unavailable` while retaining the body, timestamp and link. The [formatted date’s generated type](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/__isograph/IssueComment/formattedCommentCreationDate/output_type.ts) shows how TypeScript infers a local field’s result from its function.

## Which change introduced this line?

One developer [wanted to trace a line back to a PR](https://stackoverflow.com/questions/74657585/which-pr-is-responsible-for-a-code-line-on-github). Another [could follow a rename locally but lost the earlier history in the browser](https://stackoverflow.com/questions/19101554/git-renaming-file-history-is-available-on-cmd-line-but-not-in-github-interface).

The maintainer selects the line that appends search results. The left pane shows that source range at the selected commit. The right pane shows the patch that last changed the line, its commit message and links to associated PRs. `Before this change` opens the parent revision beside the current one. At a merge, the user selects a parent by branch or commit. A breadcrumb keeps each revision, path and range. Back returns through the investigation.

When [the comparison provides a previous filename](https://docs.github.com/en/rest/commits/commits#compare-two-commits), the path changes with the revision. If GitHub reports a deletion and an addition, `Compare with another path` lets the user select the older file. A manual comparison stays labeled as such. If the line has no clear counterpart, the app shows the surrounding patch and asks the user to select a range. A unified view keeps added and removed line labels available without relying on color. A permalink includes the commit so a teammate can open the same code after the branch moves.

`Why can these two files have the same path?` shows the arguments for each side. The record for file contents depends on the repository, commit and path. Two aliases let the reader receive both values. The [selection rules](../../docs-website/docs/design-docs/mental-model.md#selectionset) explain when two selections can share work.

## Why did this test fail only on Windows?

A developer [could open logs for one run but could not expand the steps for another](https://stackoverflow.com/questions/78234263/github-actions-worklfow-logs-are-not-expandable-anymore). GitHub’s [workflow log search](https://docs.github.com/en/actions/how-tos/monitor-workflows/use-workflow-run-logs) covers expanded steps. Searching a whole job requires access to [the job log](https://docs.github.com/en/rest/actions/workflow-jobs#download-job-logs-for-a-workflow-run).

From [the checks screen](./github-demo.md#the-checks-screen-opens-at-the-failure), `Compare jobs` opens the failing job at the selected attempt. A compact list on the left shows each job’s duration and outcome, along with its operating system and runtime version when the workflow reports them. The main pane shows the failed step with line numbers and context around the failed assertion. `Compare with passing job` puts the same step from the selected job alongside it. The maintainer can see that only the Windows run returned results from the previous filter. When the step titles differ, the maintainer chooses the two steps explicitly.

`Search entire job` uses the full job log, fetching it on demand if needed. The app reports how much it has searched and lets the reader jump between matches with Enter and Shift+Enter. It renders a limited range around each match, with controls to expand in either direction. Missing logs, missing access and a complete search with zero matches have different messages. A link to the original job stays available when a run has no steps or logs.

`Why is the job list still usable?` shows separate results for the job metadata and the log. A cell exposes changes to the log request. TypeScript narrows the pending, failed and successful states before the component reads the text. [The branch checks in PetPage](../../demos/pets/src/PetPage.tsx#L20-L34) illustrate that distinction.

## Does the version I installed contain the change?

[Ned Batchelder](https://nedbatchelder.com/blog/202409/changelog_automation) built automation that links closed issues to the release containing the fix. A package user may already know which version they run and need to check that specific version.

An issue’s `Check a version` action opens three linked rows. The first shows the closing event and associated PRs. The second lets the reader select the commit that contains the change. The third accepts an installed version or a release tag. A maintainer can choose a commit manually when the issue closed without a linked change. The result includes links to the commit, tag and comparison. A release note that mentions the issue appears separately.

For example, the user selects `v2.4.1` and sees `This tag does not contain the selected commit`. They compare `v2.5.0` and see `This tag contains the selected commit`. [GitHub’s comparison](https://docs.github.com/en/rest/commits/commits#compare-two-commits) can establish ancestry when the merge base of the selected commit and the tag’s commit equals the selected commit. A cherry-pick can introduce the fix under another commit. A later revert can undo it. The screen therefore states exactly which commit it checked and offers `Check a backport`. If the tag cannot be resolved, the result stays unknown. The version picker accepts keyboard input and announces the result without moving focus.

`Why can a release exist without a comparison?` opens the [release fields](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L39829-L40013). The release has a tag name but its commit can be absent. The generated reader and the local comparison function show where TypeScript requires the component to handle that case before comparing commits.

## Which download should I use?

[Batchelder also reports](https://nedbatchelder.com/blog/202409/changelog_automation) that GitHub’s source archives are the wrong way to install his Python package. He includes the PyPI link and installation command in his release notes.

A release page keeps the version, publication date and prerelease label above its instructions. `Install` opens the maintainer’s instructions for the selected version. A separate list groups uploaded assets by filename, with an explicit link to the original release. The source archives appear under `Source code`. The user can search the uploaded files for a platform such as `arm64`. If the search is empty, clearing the filter restores all files. A failed page load leaves the list marked incomplete. If the notes provide no instructions, the page links to the project’s own documentation. It never guesses a shell command from a repository name.

When the maintainer supplies a command, the copy button reads `Copy install command for v2.5.0` and announces whether the browser accepted the copy. If the copy fails, the text remains selectable. When the user changes the version, the old command disappears before the new instructions load.

`Why can I read the notes before the downloads arrive?` shows the [release description and paginated assets](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L39829-L39980). The page selects the description immediately. A nested `fn` takes the cursor for the next group of files. TypeScript checks the cursor argument at the call site.

## Did the fix reach production?

[A developer asked how to tell whether a change preceded a deployed revision](https://stackoverflow.com/questions/17248255/checking-whether-a-commit-hash-has-already-been-deployed-in-git). [Kraken describes a release process with more than 25 environments](https://engineering.kraken.tech/news/2025/02/07/how-we-ship.html). The deployment view starts from the same selected commit and the environment the user cares about.

Each environment has a row for its last reported successful deployment, the most recent attempt and the time of each report. Each row also shows whether the deployed revision contains the selected commit, using the same ancestry check as the release comparison. Selecting a row opens [the deployment](https://docs.github.com/en/rest/deployments/deployments) and [its recorded statuses](https://docs.github.com/en/rest/deployments/statuses) in chronological order. A maintainer can copy a link to a particular attempt. The label includes the environment and commit so the destination is clear outside the app.

Suppose staging succeeded at the selected commit and production failed at that commit. Production still shows its earlier successful attempt alongside the failure. A later successful deployment of an older commit appears as a new row in the history. The app does not infer which code is serving traffic from the last success. If a deployment integration publishes nothing, the screen says `No deployment reports found`. A denied request displays the required access. Refreshing one environment preserves the selected attempt and expands no other rows.

`Why is the commit ID visible when its link is missing?` points to the [deployment selection’s source fields](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/schema.graphql#L10310-L10360). The deployment keeps `commitOid` even when the commit object disappears. A typed component can display the identifier unconditionally and render a link only when the record exists.
