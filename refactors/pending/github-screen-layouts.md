# Screen layouts for the GitHub demo

These layouts give a reviewer one route through the [GitHub demo](./github-demo.md). Open a pull request from a saved view across repositories, review a changed line on a phone, find a reply in order and check what can merge. The wireframes use illustrative data and describe the proposed behavior.

## A saved view across repositories

`My team's open work` includes open issues and pull requests in `isographlabs/isograph` and `isographlabs/pico` assigned to me or my selected coworkers. It also includes pull requests that request a review from me or my team. The filter panel lists those conditions and the people selected. Each item appears once, even if several conditions match. The row shows its repository, number, type, why it matched and the timestamp used to order it.

```text
Desktop
Work across repositories                       [Saved views v] [Filters]
My team's open work                [Last activity v] [Newest first v]
2 repositories · Issues and PRs · Assigned or review requested
[2 updates available] [Apply updates]
----------------------------------------------------------------------
isographlabs/isograph #42   Pull request        14 Dec 10:42
Keep frames queued during restart              Review requested from you
isographlabs/pico #18       Issue               14 Dec 09:08
Expose the canceled request                    Assigned to Morgan

360px phone
Work across repositories
[My team's open work v] [Filters]
[Last activity v] [Newest first v]
2 repositories · Issues and PRs
[2 updates available · Apply]
--------------------------------
isographlabs/isograph #42 · PR
Keep frames queued during
restart
Review requested from you
14 Dec 10:42
--------------------------------
isographlabs/pico #18 · Issue
Expose the canceled request
Assigned to Morgan · 14 Dec 09:08
```

`Last activity` orders by the newest event timestamp reported for each item. `Created` orders by the item's creation timestamp. The direction control applies to the displayed timestamp, and equal timestamps use the same ascending item ID order in either direction. The saved view stores repositories, people, matching conditions, sort field and direction. The URL carries the active view and its filter and sort values, so a shared link opens with the same criteria for the recipient's accessible repositories. An edit applies to the current URL. `Save changes` updates the saved view. `Save as new view` keeps the original and saves a second one.

New activity can change membership and rank. The update control occupies a reserved row and reports how many distinct items changed. `Apply updates` recomputes the list under the existing sort and keeps the focused item in view if it still matches. If it no longer matches, focus moves to the next surviving item in the previous order, then to the previous one if needed, then to the list heading. `Tab` reaches a row's title link. `Enter` or a tap opens it. Browser Back restores that link, its position in the viewport and the same displayed order, with any pending updates still available. If the user's access changes, the view removes affected content immediately, indicates that some repositories are unavailable and restores focus using the same rule.

On a failed refresh, the visible list keeps its last successful timestamps and offers `Retry updates` in the same row. On a first load with one inaccessible repository, the list shows results from accessible repositories and gives the unavailable repository its own status above the results. A successful query with zero matches says `No items match these filters`. These states keep the filter and sort controls usable.

## A pull request with fixed places for actions

The persistent PR header has a title and repository identity, a row of route links and an action area with fixed positions for `Review 2 comments` and `Review merge`. Desktop puts both actions at the right end of the route row. The phone uses a bottom bar with two equal columns and space for the device's safe area. The app reserves space for that bar below the content so it never covers the last focusable line. Changing tabs, loading checks and updating permissions leaves each action in the same position. Inside the action area the review label can report a new count and the merge label remains `Review merge`.

```text
Desktop
isographlabs/isograph #42      Keep frames queued during restart
[Summary] [Conversation] [Commits] [Files] [Checks]  [Review 2 comments] [Review merge]
Merge status • 1 required check failed              Head b56e7f8 into main
-----------------------------------------------------------------------------------
Files           lsp_proxy.rs · Hunk 2 of 4                            [Unified v] [Wrap on]
lsp_frame.rs    Old  New  Code                                        Thread · New 121
lsp_proxy.rs    118    -  - enqueue(message);                          Sam · Dec 14, 10:42
lsp_tests.rs      -  121  + enqueue(frame.with_extension_fields());     Does this preserve extension fields?
                119  122    flush();                                   [Reply] [Close thread]
                [Previous hunk] [Next hunk]                            [Comment on lines]

360px phone
isographlabs/isograph #42
Keep frames queued during restart
[Summary] [Conversation] [Files v]
Files · lsp_proxy.rs · Hunk 2 of 4
[File list] [Next hunk] [Diff options]
[Comment on lines]
--------------------------------
-118  enqueue(message);
+121  enqueue(frame.with_extension
      _fields());
 122  flush();
--------------------------------
[Review 2 comments] [Review merge]
```

`More` on the phone contains `Commits`, `Files` and `Checks` in that order. When one is current, the button shows that route as its label and the first line of content repeats the current section's heading. Each route is a link. The current link has `aria-current="page"`. `Tab` follows the visible layout. Desktop places actions after route links and before content. The phone places actions after content. A route change moves focus to the section heading, except when browser Back restores a previously focused control. Buttons have visible focus and the phone gives each control a touch target of at least 44 by 44 CSS pixels. The status row above the desktop content is reserved for merge eligibility. On the phone that status appears in the merge panel and on Summary, so check changes consume no space in the diff.

`Review merge` opens a panel from every route. It identifies the expected head, target branch, strategy and resulting commit message. It can explain a blocked merge even while the user's file and draft stay visible behind the panel. While eligibility is loading, the panel shows `Checking merge eligibility`. On a failed lookup it shows `Merge eligibility unavailable` and `Retry eligibility`. If the required check failed, the reason links to that check and `Confirm merge` is disabled with the reason alongside it. If eligibility passes, a second explicit action confirms the exact head and base. A new head invalidates the confirmation and offers `Review new head`. After a timeout the panel checks the PR's state before enabling a retry. A confirmed merge shows its resulting commit link. Escape, the panel's `Close` button and the phone's Back action close the panel and return focus to `Review merge` where the user opened it.

## A diff that keeps line references precise at 360px

Desktop uses separate original and new line numbers. At 360 CSS pixels, two 12-pixel outer margins leave 336 pixels. The unified diff gives one signed number 48 pixels, then a 4-pixel gap, leaving 284 pixels for code. A deleted line shows its original number with `-`, an added line shows its new number with `+` and context shows its new number without a sign. If a line number cannot fit at the user's text size, it wraps within the gutter, so the full number remains visible and the code keeps its width. The screen reader label gives the full side and number and reads both numbers for context. Wrapping preserves whitespace, breaks long tokens when needed and indents continuation rows to the code column. Copying the selected text preserves the code's original newlines. `Diff options` offers `Wrap` and, when wrap is off, horizontal scrolling stays inside the patch.

On desktop the reviewer can focus a line marker and press `Enter` to open its thread or start a comment. In the panel, `Comment on lines` also opens a range picker. On the phone the same button opens the picker directly. It has `Side` (`Original` or `New`), `From line`, `Through line`, a quoted preview and `Start comment`. The number inputs accept touch or keyboard. `Tab` and `Shift+Tab` move within the open dialog. `Escape` and `Cancel` close it and restore the opener. A phone user can also tap a visible `Thread on new line 121` button to open a thread. The thread opens below the selected code in a sheet and keeps the selected excerpt above the editor if the keyboard obscures the code. Closing the sheet restores the focused button and the visible line.

For `lsp_proxy.rs`, choosing `Original`, `118` through `118` quotes the deletion from `a12c3d4`. Choosing `New`, `121` through `121` quotes the added statement from `b56e7f8`, even when the statement wraps. An unchanged line can be quoted on either side using the number on that side. The composer displays the path, commit, side and range and preserves all four when a reviewer switches between unified and split views. The picker explains unavailable lines and leaves the draft on the old revision after a new push. A draft can target the new revision once the reviewer selects and previews a new range. If the old excerpt cannot load, the draft text and recorded location stay visible with `Retry original lines`.

## A conversation in chronological order

The conversation timeline defaults to `Oldest first` by event occurrence time. It offers `Newest first` and retains that direction in the conversation URL. Ties use stable event IDs. The author description appears before the timeline in either direction. An edit displays its own timestamp beneath the event and the original timestamp still controls sorting. The filters can hide bot activity, and every row retains its date and time. Dates use the viewer's timezone with the timezone identified in the timeline heading. A direct link reveals its event even if a filter would hide it, with `Shown from link` beside the event.

```text
Desktop
Conversation                         [Humans and bots v] [Oldest first v]
Activity · UTC                       [1 new reply] [Show new reply]
14 Dec 10:02   Morgan requested changes
14 Dec 10:42   Sam replied on lsp_proxy.rs · New 121    [Open thread]

360px phone
Conversation · UTC
[Oldest first v] [Activity filter]
[1 new reply · Show]
14 Dec 10:02
Morgan requested changes
14 Dec 10:42
Sam replied on lsp_proxy.rs
[Open thread · New 121]
```

`Show new reply` puts the event at its sorted position, scrolls there and focuses its heading. Incoming events otherwise update the status row without interrupting keyboard navigation or moving the event under the reader. A polite announcement reports the new reply count and stays silent about repeated refreshes with the same count. `Open thread` reaches the file and line or the original excerpt if that line is now outdated. Browser Back restores the event, the reading position and the direction. If loading older events fails, `Retry older activity` appears where that page would begin and the events already in view stay readable.

## A review that stays usable while requests finish

Opening a PR gives the title, links and saved selection a persistent place while content arrives. The selected file loads independently of the remaining patches and checks. Its placeholder sits in the code region, where `Retry this file` appears on failure. The filename, revision and navigation remain usable during that request. The reviewer can open another file, select a different revision or go Back while it is pending. A response for a file the reviewer left can populate its own data but cannot replace the current patch or take focus. An open thread or review draft remains usable when checks time out. When the reviewer returns to a loaded file at the same revision, the file can display immediately from available data and restore the selected hunk.

The upstream PR detail component selects the title, description and comment component together. The upstream PR list reads one repository connection and reverses its edges. [PR detail selection](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/PullRequestDetail.tsx#L6-L16), [PR list selection and ordering](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/PullRequestTable.tsx#L25-L60)

Here the top-level `fn` selects the PR identity and the data its active route needs. A nested `fn` starts a separately selected thread when the reviewer opens it and returns a cleanup for that open thread. That boundary lets the diff render when the thread is unavailable. Separate selections for the inbox item and its optional checks let the item stay visible when the check request fails. The application orders cross-repository items by the saved sort, independent of which source answers first.

The TypeScript for the range picker can distinguish the original and new targets with a `kind` discriminant and readonly fields. The component passes a branded line number and commit ID for the chosen side to the composer. The generated TypeScript for each Isograph selection exposes only the inputs that reader selected. The application still validates that the requested range exists on the selected side and that the server accepts the revision. Likewise, a result for a request to read checks can distinguish loading, unavailable and available, with different text and no change in the width of the status area.

## The explanation uses the same screens

With `Show how Isograph works` off, each route exposes its normal controls. Turning it on reveals an explanation button at the right of the desktop section heading, or in a reserved area in the phone's section toolbar. Neither placement adds a control to the diff gutter or shifts the merge action. The button is absent from keyboard navigation when off. It opens a side panel on desktop and a sheet on the phone. Closing either returns focus to the opener. Changing the setting keeps the route, scroll position, selected lines, draft and active requests. If the focused explanation control disappears, focus returns to the persistent settings switch that controls it.

On Files, `What loaded when I opened this thread?` shows the file selection beside the nested `fn` for the thread. It points to the generated parameter type and the operation selected on the click. The reader can follow the cleanup that releases the thread when they close it. On Work, `Why can I read this row while checks load?` shows what the row's type receives independently of the checks. On Conversation, `Where did this order come from?` shows the selected occurrence timestamp and the TypeScript ordering rule. On merge, `What does this confirmation apply to?` follows the expected head from the selected PR to the confirmation. Each example uses public fixture values and links to the source for the deployed revision.

## Reports supplied for the walkthrough

The following summaries come from the supplied descriptions of X posts.

- Chris Frantz (`@frantzfries`, Nov 11, 2026) reported misaligned controls in the PR interface. A GitHub engineer reportedly fixed the alignment in preview that day. The desktop and phone PR layouts make alignment visible before and after checks arrive.
- `@prathamdby` (Dec 14, 2026) reported that the merge button moves or changes between views. The fixed action area lets the reviewer find `Review merge` on each PR route.
- Daniel Lockyer (`@DanielLockyer`, Dec 24, 2026) reported that line numbers used about one third of his phone's width. The unified gutter gives the width back to code and the range picker preserves both line references.
- `@rarestbarbie` (Dec 6, 2026) reported inconsistent chronology. The saved view and conversation show which timestamp determines the order and retain the direction on Back.
- Andrew Hutchings (`@LinuxJedi`, Dec 14, 2026) said he built a tool for finding issues and pull requests across repositories, including coworkers' work. The saved view puts those filters and both kinds of work on one screen.
- `@uwukko` (May 2026) reported lag on pull request pages. Independent loading and recovery let the reviewer continue when a patch, thread or check is slow.
