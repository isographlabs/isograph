## Choose the narrowest reader

Before calling a function or memo, name the facts the caller needs and the errors that should prevent it from answering. Read only those facts. If the available reader also resolves or validates unrelated data, extract a narrower reader and share the underlying lookup. Keep the full checks where the answer depends on them.

For example, generating a field’s output type needs its directives and whether the declaration has a `to` clause. A misspelled target should still leave that information available. Choosing the type of the target itself requires resolving the annotation and reporting the error.

During review, identify an unrelated edit that could invalidate the result or suppress an answer. Check that changing a type argument leaves a name-only result unchanged and that a broken annotation leaves independent editor answers available.

## Vendored Relay crates

Never change the code in `relay-crates/` on `i2` or `main`, including during repository-wide cleanups. The folder contains only what interning needs, which is `intern`. If you confirm a bug in upstream Relay, you may open a PR in the Relay repository.

## Return values from branches

Bind the result of a Rust `match`, `if` or `if let` directly to an immutable local. When a branch determines multiple values, return a tuple from each arm and destructure it in one `let`. For example, `let (first, export) = match item { ... };` makes each arm specify both results. Do not initialize a local to a placeholder and reassign it inside a branch.

This rule applies to values determined by a branch. A loop can still advance a cursor, and an iterator can still accumulate results.

## PR scope

Keep a trivial, behavior-preserving function extraction in the same PR as the change that needs it. Do not open a separate PR or request separate approval for the extraction.

## PR descriptions

Every PR description explains what changes and why. Write it for a reviewer who has read neither the chat nor the rest of the stack.

- Start with one classification. A `behavior-preserving refactor` reorganizes existing code. A `behavior-preserving addition` introduces code that existing paths do not use yet. A change that affects an existing path or enables a feature is `not behavior-preserving`. For a mixed PR, use the last category and identify what changes.
- Give each new abstraction one sentence that explains why it exists. Name the type, function, module or other abstraction and the constraint it enforces or the problem it solves.
- Under `What`, describe the behavior before and after the change. Use a small example when the difference would be hard to see from the diff. If behavior stays the same, say which responsibility moves and what stays unchanged.
- Under `Why`, describe the failure, unnecessary dependency or other concrete problem and explain how the change addresses it.
- When the PR belongs to a larger change, explain how the pieces fit together. Name the relevant prerequisite or follow-up, link the related PR when available and make clear what this PR delivers on its own.
- Fix a questionable choice or split it into a separate PR before requesting review. If a specific tradeoff or risk still needs the reviewer's judgment, explain the consequence and identify the decision. Most PRs need no special review note.

Read the final diff against its actual base and keep the description accurate when the patch or stack order changes.

## Owner review for demo and test changes

Small changes confined to demos or tests have standing owner approval. Verify and land them without asking the owner to review them. If a change depends on an unapproved PR, keep it with that dependency and land it when the dependency lands. A PR that also changes production code follows the usual review process.

## Reordering stacked PRs

GitHub can [mark a PR as merged and close it](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/incorporating-changes-from-a-pull-request/about-pull-request-merges#indirect-merges) when its current base contains its head. For example, if B targets A and a push puts B below A, GitHub can close B before you change its base. Automatic branch deletion can then change the bases of other PRs. An atomic Git push does not include GitHub base changes.

Before pushing a reorder, record each affected PR’s number, head branch, head SHA and base, including PRs that target a moving branch. Retarget the affected PRs to a stable branch below the entire changed range and verify the new bases on GitHub. The temporary base must contain neither the old nor the new head of any affected PR.

Push the reordered heads with `--force-with-lease` against the recorded SHAs. Verify the remote heads before restoring the intended bases from the bottom up. Check on GitHub that each PR is open, has the expected head and base, and shows exactly one commit and only its intended diff.
