## Reordering stacked PRs

GitHub can [mark a PR as merged and close it](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/incorporating-changes-from-a-pull-request/about-pull-request-merges#indirect-merges) when its current base contains its head. For example, if B targets A and a push puts B below A, GitHub can close B before you change its base. Automatic branch deletion can then change the bases of other PRs. An atomic Git push does not include GitHub base changes.

Before pushing a reorder, record each affected PR’s number, head branch, head SHA and base, including PRs that target a moving branch. Retarget the affected PRs to a stable branch below the entire changed range and verify the new bases on GitHub. The temporary base must contain neither the old nor the new head of any affected PR.

Push the reordered heads with `--force-with-lease` against the recorded SHAs. Verify the remote heads before restoring the intended bases from the bottom up. Check on GitHub that each PR is open, has the expected head and base, and shows exactly one commit and only its intended diff.
