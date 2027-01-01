# GitHub usability research

The [first version](./github-demo.md) lets people browse repositories. These notes collect reports and ideas for later work. The [X reports](./github-screen-layouts.md#reports-supplied-for-the-walkthrough) came from supplied summaries. One reports that GitHub fixed the preview’s alignment the same day.

## Finding work and getting back to it

- [Patrick Cloke](https://patrick.cloke.us/posts/2023/10/06/handling-github-notifications/) describes filtering notifications across 321 repositories. [Another reader](https://www.reddit.com/r/github/comments/1hgp6fs/are_github_notifications_useless_or_am_i_not/) wanted to know what changed since the last visit. An inbox row could show both why someone follows a PR and what brought it back, such as “You requested changes” and “The author replied.”
- [A discussion of browser history](https://news.ycombinator.com/item?id=44988854) and [reports from Linear users](./github-product-comparison.md#linear-keeps-the-next-item-within-reach) suggest a navigation check. After opening an issue, following a PR and visiting an author, three presses of Back should restore the original query, row and scroll position.
- [The layout studies](./github-screen-layouts.md) cover moving buttons, inconsistent sort order, mobile line numbers, images and private links.

## Reading and reviewing changes

- Reviewers described [searching collapsed code](https://lobste.rs/c/xoq2qq), [opening a checkout to get context](https://news.ycombinator.com/item?id=47489658) and [wanting to follow symbols](https://news.ycombinator.com/item?id=50414158). [Repository navigation](./github-code-navigation.md) explores how to open the surrounding code at the revision under review and return to the same line.
- [Reviewers had trouble distinguishing blocking comments from remarks](https://www.reddit.com/r/github/comments/1nre0l4/pr_pain/). [Review rounds](./github-review-rounds.md) follows a question across a rebase. It keeps the original code available when the new location is uncertain.
- [The tool comparison](./github-product-comparison.md) covers Origin’s grouped changes, Graphite’s stacked PRs, Phabricator’s comparisons between revisions, Reviewable’s per-file progress and Gerrit’s attention set. [The Cells and Pico sketches](./github-pico-and-cells.md) compare how to update unresolved counts when one thread changes.

## When part of GitHub fails

[Mitchell Hashimoto](https://mitchellh.com/writing/ghostty-leaving-github) described losing access to review during an outage. A useful failure case is a log request timing out while someone has a draft open. The loaded diff and draft should remain usable.

[Actions reports and API limits](./github-actions-screens.md) cover runs that initially open to a 404, duplicate CI, retries and cancellation. [Maintainer workflows](./github-maintainer-screens.md) trace a report through triage, debugging, release and deployment.

## Access and implementation

The [upstream demo](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/pages/_app.tsx#L10-L22) uses `NEXT_PUBLIC_GITHUB_TOKEN`. [Next.js inlines public variables in browser code](https://nextjs.org/docs/pages/guides/environment-variables#bundling-environment-variables-for-the-browser). The [suggested scope](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/README.md#L12-L20) also [permits writes](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps#available-scopes). The [implementation notes](./github-demo-readiness.md) separate account access and caching from the extra work a review client would need.
