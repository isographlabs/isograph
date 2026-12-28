# i2

## Automating repeated work

Before verifying a change manually, strongly consider adding a unit or integration test that we can keep running. Choose the smallest test that exercises the behavior. For example, a library test cannot verify the CLI’s exit status.

When you spend tokens repeating the same steps, strongly consider writing a script. Check for an existing command first. Keep project coordination scripts in `~/code/pico/plan-iso/scripts`.

## Shell commands

A command that the harness cannot analyze stops and waits for the owner’s approval, even when permissions are bypassed.

- One shell call runs one plain command, or a few joined by `&&` or `;`, with literal absolute paths. It has no shell variables, `$(...)`, `${...}`, subshells, loops, `sed -i`, `xargs`, heredocs or inline `python -c`.
- Put everything else into a Python script in the scratch folder, create it with the file tool, and run it with `python3 /absolute/path/script.py`.
- Edit files with the edit tool.
- If a call is declined or waits for approval, use a script or skip the step and report it. Do not send the same steps in another form.
- Copy these rules into the prompt of every subagent.

## Upstream isograph

- Check `~/code/isograph` before writing a type, function, error or pass. For each design decision, cite the upstream pattern at `path:line` and follow it unless you explain why it does not fit.
- Keep `crates/pico` and `crates/pico_macros` byte-identical on `i2` and `main`. Open matching PRs for both branches.
- The owner’s approval of an i2 PR covers its counterpart on main. Land both without asking for a second review.
- Send shared fixes and improvements to both branches for the SWC plugin, its dependencies (`isograph_config`, `common_lang_types`, `string_key_newtype`, `prelude`) and `resolve_position`. Changes specific to i2 stay on i2.
- Leave `relay-crates/` unchanged on both branches, including during cleanups. A confirmed upstream bug can go to Relay as a PR.

## Parser

Parser functions operate on `&str` without Pico. Memoize file and literal work above the parser. The iso parser tokenizes, matches brackets, chunks and consumes the grammar. The GraphQL schema parser tokenizes and consumes the grammar. Keep parsing and highlighting on these pipelines. Do not add tree-sitter.

## Mental model

Schema data model: `docs-website/docs/design-docs/mental-model.md`. Read it before working on entities, entity declarations, wrappers, selectables, selectable declarations, selections, selection sets, or loadables.

pico: `docs-website/docs/design-docs/pico.md`. Read it before working on sources, memos, or `IsographDb`. Read its "Structuring functions and memos" and "Errors" sections before writing a memo, a check or an LSP handler.

## Pico tracked maps

- For a single key, use `db.try_get(T::id_for_key(&key))`. It records a dependency even on a missing key. In `file_contents`, look up the client’s `EditorBuffer` before the `DiskFile`.
- For iteration, read `tracked()` so insertions and removals invalidate the memo. Never iterate `untracked()`. A `#[tracked]` field generates getters such as `get_disk_file_map()` and `get_disk_file_map_mut()`. Writes in `handle` use `tracked()` on the mutable view.

## Order of work

The owner should never wait for work that is built.

- Open a PR and send its link as soon as its tests pass locally. If it needs another open PR, that branch is its base. Independent review and CI run while the owner reads. Only landing waits for them.
- Approved work never waits for another design doc or a planned refactor. The later work adapts to it.
- Work on several approved designs at the same time, in one worktree each, within the limits of "Load on the computer". A design doc still needs the owner’s approval before anything is built.
- The stack that the owner is reviewing or has asked for lands first. A stack that conflicts with it waits.
- When the owner describes an API, the brief for the author quotes the message in full, with earlier messages on the same feature. Before the build, send the owner the resulting types and one example, in at most 20 lines, and list each difference from the owner’s words.
- A PR waits for the Windows jobs only when it changes the daemon, processes, paths or the config loader. The run on i2 covers Windows for the others.

## Load on the computer

The owner works on the same computer, often on battery.

- At most six subagents run at once. Two builds run at a time on mains power, and one on battery. The next task starts when one ends. The work that the owner is waiting for goes first.
- CI runs Clippy and the tests of the whole workspace. An agent runs only those of the crates that it changes, once at the top of a stack, and for a lower commit only if it had a conflict. It collects its edits before it builds.
- No benchmarks, stress runs or repeated runs of a test, unless the owner asks for them or the change is about speed or about a test that fails sometimes.
- An agent ends every process that it started, and removes its worktree when its commits are cherry-picked or on GitHub.
- Agents build with the `cargo` of `~/code/pico/plan-iso/scripts/limited_cargo.py`. It enforces the number of builds, shares the compiled dependencies between worktrees, and starts `clean_worktrees.py` once per hour. The commits of a removed worktree are in `refs/old-worktrees/<name>`.

## Review of a PR

An independent subagent reviews the exact commit of every PR, and starts when the PR is opened. The only exception is a PR that is obviously trivial, such as a simple rename, a mechanical sweep, moved code or a one-line fix. A PR lands after its findings are fixed. A second review covers changes of behavior and new types, cases or functions, and not comments, descriptions, tests or clean rebases.

The reviewer checks the PR’s scope and code against the refactor doc, both AGENTS files and `~/code/pico/plan-iso/i2/review-standards.md`, and answers each of these points in the report, with `path:line`:

- Unnecessary complexity. List every struct, enum, variant, field, parameter, type parameter, function, memo and check that the diff adds. For each one, name its consumer and the fact that the code could not express before. If an existing type or case can hold that fact, the new one goes. Then describe the smallest design with the same result, and what the diff could remove. For example, #2267 first added the variant `Id` next to `WholeRecord`. Its rule has one case, "a selection without braces gives `self`", and only the name of the key was missing.
- Unrequested rules and special cases. Name each error, restriction or branch that the owner did not ask for, or that the type check or another function already covers.
- Pico. Compare each new or changed memo and each read of a source with `pico.md`: the key is the narrowest input that decides the result, an unrelated edit does not invalidate it, a missing key is a dependency, and there is no memo per cursor position.
- Errors. Apply "Validate on demand". A fix that adds one more check for a broken part is a sign that a function asks for the wrong thing. Report that cause.
- One answer in one place. Name each question that the diff answers a second time, and each new case that several readers have to match on.
- Types. Name each impossible state that a type allows, each distinction that is thrown away, and each `bool`.
- Layers. Report knowledge of GraphQL or of the network in the core, an unapproved addition to the execution plan or the syntax, and a use of `useEffect`.
- Fit. Cite the upstream or i2 pattern at `path:line`. Report conflicts with the mental model even when the PR follows the refactor doc.
- The description. Each claim in it is true, and it says what the PR does not achieve of what the owner asked for.

A finding on one of these points is a defect and not a preference, even when the brief, the refactor doc or the code around it has the same problem. The main chat does not overrule a finding. It has the finding fixed, or brings it to the owner with both designs.

These rules decide how a PR lands:

- If the PR was already sent to the owner, send the owner the difference after the fixes.
- A Clippy lint with only uncontroversial fixes merges after green CI. Bring design decisions to the owner.
- A trivial change that is not controversial needs no approval of the owner, and it can land without a PR once the tests of CI pass. Examples are moved code, a new type or function that prepares a later change, a removal of something that nothing or only a test uses, such as a hidden command or an event, and a refactor that changes no behavior. A change of behavior, of the iso syntax, of the execution plan or of an API for authors always gets a PR.
- A PR that only adds an invariant, such as a panic or a thrown error in a state that cannot occur, lands after its review and green CI without the owner’s approval.

## Choose the narrowest reader

Before calling a function or memo, name the facts the caller needs and the errors that should prevent it from answering. Read only those facts. If the available reader also resolves or validates unrelated data, extract a narrower reader and share the underlying lookup. Keep the full checks where the answer depends on them.

For example, generating a field’s output type needs its directives and whether the declaration has a `to` clause. A misspelled target should still leave that information available. Choosing the type of the target itself requires resolving the annotation and reporting the error.

During review, identify an unrelated edit that could invalidate the result or suppress an answer. Check that changing a type argument leaves a name-only result unchanged and that a broken annotation leaves independent editor answers available.

## Return values from branches

Bind the result of a Rust `match`, `if` or `if let` directly to an immutable local. If a branch determines multiple values, return a tuple from each arm and destructure it in one `let`. A loop can still advance a cursor or accumulate results.

## PR scope

Keep a trivial, behavior-preserving function extraction in the same PR as the change that needs it.

Split a feature finely. Each PR is the smallest change that builds, passes its tests and can be reviewed by itself. For example, #1637 added `details: { ... }` to the parser, the checks, the planner, the generated files, the runtime and the editor in one PR, which was too much. A design doc lists its steps at this size.

## PR descriptions

Write for someone who has not read the chat or the stack.

- Start with `behavior-preserving refactor` for reorganization, `behavior-preserving addition` for unused additions, or `not behavior-preserving` for behavior changes, enabled features or mixed PRs.
- Under `What`, describe the before and after behavior or the responsibility that moves. Use an example when helpful. Give each new abstraction a sentence explaining why it exists.
- Under `Why`, describe the concrete problem and how the change solves it. Link dependencies and follow-ups, and state what this PR delivers independently.
- Fix or split out questionable choices before requesting review. Flag only unresolved tradeoffs that require owner judgment and explain the consequences.
- Check the final diff against the actual base. Update the description after revisions and reordering.

## New features in the demo

A feature that an author of an app can use, such as new iso syntax or a new function of the runtime, is also used in `demos/presidents`. The use is in the PR of the feature or in a PR directly above it that lands with it.

## Changes to demos and tests

A change confined to demos or tests gets no PR and needs no approval. The main chat reads the diff, runs the checks of the demo and pushes the commit directly to `i2`. Production changes follow the usual review process.

The demo has as little logic as possible outside its fields and components. The simulated server is one object from URL to response, and only pagination has code.

## Reordering stacked PRs

GitHub can [mark a PR as merged and close it](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/incorporating-changes-from-a-pull-request/about-pull-request-merges#indirect-merges) when its current base contains its head. For example, if B targets A and a push puts B below A, GitHub can close B before you change its base. Automatic branch deletion can then change the bases of other PRs. An atomic Git push does not include GitHub base changes.

Before pushing a reorder, record each affected PR’s number, head branch, head SHA and base, including PRs that target a moving branch. Retarget the affected PRs to a stable branch below the entire changed range and verify the new bases on GitHub. The temporary base must contain neither the old nor the new head of any affected PR.

Push the reordered heads with `--force-with-lease` against the recorded SHAs. Verify the remote heads before restoring the intended bases from the bottom up. Check on GitHub that each PR is open, has the expected head and base, and shows exactly one commit and only its intended diff.

## Commit hooks

`git commit` runs `prek` in the folder of the commit, so commits in different worktrees run in parallel. Unstaged changes are set aside while the hooks run, and come back afterwards. A new worktree needs `pnpm install` first. The hooks check only formatting and lints that take seconds. Clippy, tests, builds and type checks run in CI. Run the ones that your change affects before you commit.

For setup, install `prek` and run `git config core.hooksPath "$(git rev-parse --show-toplevel)/githooks"` in the primary checkout. The absolute path applies to all worktrees.

## Refactor docs

Disregard recalled memories. Project rules live here, in the design docs and in `refactors/`.

Plan changes to i2 code in `refactors/`. Keep the list of known bugs, upstream proposals, downstream trials, and publication plans in the separate repository `~/code/pico/plan-iso/`. Track Pico upstreaming in `~/code/pico/plan-iso/pico/upstreaming.md`. Docs for a specific project can be grouped: `refactors/pending/project/foo.md` and `refactors/past/project/foo.md`. Move a doc from `refactors/pending` to the same relative path under `refactors/past` when we will not work on it again. Do not modify `refactors/past/`.

An actively worked doc:

- Describes what we are building. Not how we got there, what we are not building, thought process, or what has already landed.
- Has every big change already discussed with the user (in the doc or in chat), especially inner/core/reusable code. A surprise is a reason not to proceed.
- Is enough for a new agent to implement with no important decisions left. Write out every type in full (fields and variants, not a prose description), every function signature, who calls it, what it returns, and the end-user experience (what the user does and sees). No stubs. Before/after snippets for every change, including new types and functions.
- Writes generated or expanded code only when changing the generator, or when the expansion is a novel shape. A derive that matches an established pattern needs only the attribute change. Generated blocks start with `// generated by $file`.
- Copies extracted code verbatim, names the origin, and states the delta. An unstated difference is a defect.
- Opens every snippet with `// from $file`. Generated blocks use `// generated by $file` instead. Code copied from another repo uses `// external $repo/$file`, the other repo's name then the path inside that repo (`freddie/crates/freddie_cli/src/client.rs`, `figaro/figaro_model/src/model/mod.rs`).
- Orders types most important first, not define-before-use.
- Prefers code snippets over paragraphs.
- Follows the coding standards below.

No scratch pad in this repo. No tests for work still under discussion.

A doc may split into a problem discussion and an ordered list of independently shippable changes, prefactors first. Identify those and ship them as prefactors. If a refactor is too large, say so and split into conceptually different files.

Doc changes ship without review: commit and push a change to a design doc, a refactor doc, or this file to `i2` directly. A doc that the owner should read is in `refactors/pending/` on `i2` or in `~/code/pico/plan-iso/` before the owner gets its path. Never send the owner a path in a worktree.

Stale is fine while a doc is idle. Update it when we start working on it. If we are working on `A` and `B` depends on `A`, do not keep `B` current unless `B` is in the discussion.

The user's approval of a doc, such as "looks good" or "lgtm", is permission to implement it. Do not ask again. Build what the doc describes and nothing else. Until then, stay in the doc: edits to it, questions, "go on," "continue," and further planning are not approval.

If a previous requirement becomes unachievable, raise it with the user.

## Implementing a refactor doc

Stop and ask as soon as the doc stops matching the code. Fix the doc first.

Stop on unexpected complexity: a redesign, a new shared-state primitive, a new trait, or a crate the doc never mentioned. Say what exploded and the options; the user picks.

`git stash` half-finished work if that leaves a cleaner tree. Say what you stashed and its state.

Do not paper over a gap by choosing the easy version, leaving a TODO, or narrowing the step so it fits.

## Bug fixes

For every bug fix, ask: if we followed best practices and had a clean internal architecture, could this bug have occurred? If not, what is the architectural fix that makes this class of bug impossible?

- Find the cause in the code before answering. Name the type, the function or the duplicated decision that allowed the bug.
- The description of the PR answers the question under `Why`. If the PR is not the architectural fix, it names that fix.
- The fix of the bug does not wait for the architectural fix. The architectural fix is a separate PR, built right after it. If it needs a design doc, write the doc.

For example, completion offered fields that go to definition could not find. The type `SelectionParent` had a successful value for a record whose type did not resolve, so each reader decided what to do with it. The bug fix corrects completion. The architectural fix removes that value: a record is a type or an error.

## Workarounds

If a solution requires a workaround or violates an invariant or coding standard, try to avoid it. If you cannot, explain the conflict and get the owner’s approval before proceeding.

## Test coverage

Every core behavior change needs an automated test. Write a unit test for the behavior or extend one that covers it. A manual check cannot replace that test. The global “Build the app” instruction applies to app work. It does not prohibit tests for the compiler, runtime, language server or tooling.

The language server fixture suite checks complete editor responses against checked-in outputs. Use small projects under `crates/isograph_cli/tests/fixtures/lsp`. Regenerate with `scripts/regenerate-lsp-fixtures.sh` and review the output diff. A bug fix needs an assertion or fixture that fails before the fix and passes afterward.

The fixtures in `crates/isograph_cli/tests/fixtures/compile` and `crates/isograph_cli/tests/fixtures/format` are small projects with the checked-in output of `isograph compile` and `isograph format`. The same script regenerates them. All other fixtures are inputs only. Assert expected behavior directly in tests. Do not snapshot internal representations.

`expect` is allowed with a reason that names an invariant the test itself established (a fixture it built, an env the harness sets). Production code is not a test fixture.

A helper used only by tests across the whole stack lives in the tests crate or under `#[cfg(test)]`.

Do not test another crate. pico, intern, serde, std. Re-invoke counts, intern identity, and `ptr::eq` of interned values are pico or intern. Assert `Eq` of the values those memos return.

A test of our own dependency tracking (which writes invalidate which memos) counts re-invocations; that is our behavior, not pico's. pico's own tests count re-invocations too.

Tests may use atomics and `static`s (for example, a re-invocation counter). "Shared state and interior mutability" governs production code.

## Wake on events

No polling. No sleeping. An idle process is parked, not waking every N milliseconds to look. Work arrives by waking whatever the consumer is blocked on: the channel it `recv`s, the socket it `read`s, the flock wait, the OS watcher. A loop that retries a predicate until a deadline fires is polling, including `sleep` then `try_recv`. Capture the position first (subscribe, open the follow) then produce the event, so a wake cannot be lost if it races the wait. `select!` or a woken channel is the shape.

A regular file does not become readable through `epoll`/`kqueue` when it grows. Watch the file (the directory, for create) with the OS watcher, then read. Do not `sleep` at EOF.

Absence has no edge of its own. Inject a later event that will fire, wait for that, and assert the forbidden thing did not arrive first.

## Event loop

`run_event_loop` recvs an event, calls `handle`, and sends the returned effects. It does not grow more logic. It does not match on the event. It does not match on the effect. It does not keep a table, filter, or other interpretation of what arrived or of what `handle` returned. That work is `handle` (a field on state) or `perform` (the effect).

## Shared state and interior mutability

Keep `handle` pure. Program-owned counters, IDs and other state belong on `IsographState` or in the owning task. Disk and editor changes arrive as events. Use a channel to send events to the thread that owns the state.

Before adding `Arc`, `Rc`, `Mutex`, `RwLock`, `Cell`, `RefCell`, `OnceCell`, `OnceLock`, `lazy_static`, `thread_local!` or atomics to a plan or production code, ask the owner. Identify the primitive, the data it shares and why single ownership cannot work. Keep program-owned state out of statics and thread locals.

## Booleans

Prefer an enum whose variants name the states. A `bool` field, parameter, or return type: question whether it is needed, default to the enum, and raise it with the user every time before it goes into a planning doc or into code. Name the `bool` and the two cases. Fall back to `bool` only when the value is a pure yes/no with no domain names.

A field that exists only when a flag is set is `Option<T>` or an enum with a payload-bearing variant, not `flag: bool` plus `payload: Option<T>`. Two booleans that cannot both be true are one enum.

## Panic and UnexpectedError

A broken programmer invariant the type system cannot express is `LSPRuntimeError::UnexpectedError` or a panic (`panic!`, `assert!`, `expect`, `unwrap`, `unreachable!`, `todo!`, `unimplemented!`). `UnexpectedError` surfaces to the user (an LSP error response). Usually `UnexpectedError`. Panic is the other choice. Do not pick panic because you did not look up `UnexpectedError`.

An `Option` or `Result` the body will always unwrap should not have been optional. A match arm that is always unreachable is a state the function should never have been handed. An `Infallible` error type (including `Result<T, Infallible>`) is a `Result` that should not be a `Result`. Question whether it is needed, default to types that do not need it, and raise a panic with the user every time before it goes into a planning doc or into code. Name the construct, the invariant, and why the type system cannot express it.

The parser never panics on any input. Malformed input is a representable state. Parses of user-supplied text, file reads, and socket reads return a typed error or a recovered region.

## Validate on demand

Follow "Errors" in `docs-website/docs/design-docs/pico.md`.

- The parser records structure, and which parts it could not parse. It does not decide whether a name, a directive or an argument is correct.
- A function asks for exactly the facts that its answer needs. If it gets them, the answer is correct and the function returns it. It returns an error only when it cannot get one of those facts.
- A function never asks whether something is broken nearby. It does not look for a parse error at a location, compare spans with a list of errors, ask whether a whole declaration is valid, or run a check and discard the errors.
- A function never reads text that did not parse in order to guess what the author meant.
- One pass, `project_errors`, collects every error in the project. The compiler writes files only when that pass finds none, except `built_ins.iso`, which does not depend on the project. A new kind of error must be found by that pass, and no other function guards against it.

Some code does not follow these rules yet. Do not copy it, and do not add to it.

For example, `field_directive_set` in `isograph_compiler` looks for `@disposable` in the directives of a field when something asks for it. An unknown directive leaves parsing, hover, semantic tokens, formatting and go-to-definition available.

## Coding standards

Make impossible states unrepresentable. Reuse existing types where they enforce the right constraints. Refactor when necessary.

Choose the cleanest design. i2 has no users, so a small diff, unchanged generated files and backward compatibility are not reasons to prefer a design.

Every API and recorded value needs a production reader. For a reader in a later PR in the same stack, identify the PR and the use during review. A semantic token, span or resolve leaf must convey useful information in the editor.

A token that carries no semantic information is not recorded and is not a resolve leaf. Consume it if the parse needs the presence, and leave it off the child's span. A position on it resolves to the parent. `!` after a type decides Null vs not and is this case.

A more performant, less idiomatic impl lives behind a newtype/struct/enum that exposes an idiomatic API.

No comment that restates the code, that describes what wasn't done, or that describes what lives elsewhere unless a reader of this file has a concrete reason to expect it here. A doc comment names what the thing is and stops. A comment never names the callers of the item it is on.

A comment line is at most 80 columns wide, counting its indentation, in Rust and in hand-written TypeScript. No formatter enforces this: rustfmt on the stable toolchain and prettier do not wrap comments.

Never rely on discipline what we can enforce with newtypes.

Generated files never follow declaration order. Where the order of items in the source does not change runtime behavior (record keys, enum variants, type aliases, members of a generated type, entries of a plan object), the generated file orders them canonically, by name. Reordering such items in the source does not change any generated file.

If std or an existing crate provides it, use that. A hand-rolled version needs a stated reason in the planning doc that introduces it.

Avoid custom traits. Prefer a concrete type, an enum, a plain function, or a std trait (`From`/`Into`, `Default`, the iterator traits). A trait with one implementor is the case to avoid. When a design introduces a trait, say what it buys over a concrete type, and default to the version without it.

Always test degenerate cases.

## Never throw information away

A cardinal rule. Never discard a distinction the program has already established. The type of a value must be as narrow as what is still possible.

Matching some variants and binding the rest at the original type throws information away:

```
Foo(Bar::A) => handle_a(),
Foo(another_bar) => handle_remainder(another_bar),
```

`another_bar` is `Bar`. That type still includes `A`. The match already ruled `A` out. Never do this. The remainder's type must not include `A`. Introduce that narrower type, or match every remaining variant.

If a function does not return every variant of an enum, return something narrower. Same rule. Propagating a final error type is allowed; it is still an anti-pattern.

Calling a function that takes `Option<T>` when you have a `T` (`foo(t.wrap_some())`) is the same defect on the input side. The callee still admits `None`. That is generally an anti-pattern, especially when `foo` contains business logic. If we own `foo`, rewrite it to take `T`, and add a `foo_opt` that takes `Option<T>` and calls `foo` internally.

### Kinds that the grammar distinguishes

The syntax says whether a name is an entity, a selectable, a variant or a parameter. There is never any doubt about it, so no data structure merges them. An enum such as `Entity | Selectable | Variant` loses a fact that the syntax node had, and each of its readers matches to get the fact back.

- A function that says what a name refers to exists once for each kind of node and returns the exact type: an `EntityName`, a `SelectableKey`.
- A feature matches on the node once. After that, each path has the exact type. Rename of an entity and rename of a selectable are two functions.
- A collection holds one kind. An index of references has a separate list for entities and for selectables.
- A member of a struct is a selectable, not another kind.

The same holds for everything else that is known when a literal is parsed, for example whether it declares a `field`, an `entity` or a `fn`.

## Result

Do not `match` a `Result` to bind the success value and return or convert the error. Write `let value = expr.map_err(...)?;`. Same type on both arms: `expr.unwrap_or_else(|err| ...)`.

Do not pass a value used only on one arm of the `Result` or `Option` the function returns, when the caller has that same arm. Return the success side; the caller fills the other. `require_token(kind)` plus `map_err(|()| cursor.expected(expected))`, not `require_token(kind, expected)`. Same for `require_group`.

## `&mut T`

A function may deliver its results by pushing to a `&mut` parameter (`errors: &mut Vec<CommaWithoutItem>`, `out: &mut String`) or by calling an `impl FnMut(T)` that the caller passes. Do not rewrite such a function to return a new collection or a new string. Each returned collection is an allocation, and allocating performs poorly.

## Iterators

Prefer iterator combinators over `for`, `while`, and `loop`. Do not `.collect()` into a `Vec` unless a later step needs the owned list (random access, stored length, ownership past the walk, or an API that takes a collection). A once-consumed walk stays an iterator.

A function whose callers only walk its result returns `impl Iterator<Item = T>`, not a `Vec<T>`. Two `match` arms with different iterator types are not by themselves a reason to collect: first try one chain (an `Option` chained with the rest). When no single iterator type exists (recursion, or branches that one chain cannot express), the function takes an `impl FnMut(T)` and calls it for each item, which is the preferred form, or it pushes to a `&mut Vec<T>`, returns a boxed iterator, or collects. Do not use `either::Either`. A memo returns an owned value, and a `Vec` that is stored in a field, indexed or measured stays a `Vec`.

Give the target type to the call, not to the binding: `let names = iter.collect::<Vec<_>>();`, not `let names: Vec<_> = iter.collect();`. The same holds for `sum`, `parse`, and `.to()`.

A loop is for a state machine the iterator traits do not express: a parser cursor, a worklist, a walk whose next step depends on mutation that is not the iterator's item. Pushing to a vec, setting a flag, or returning the first match is not that case.

## Errors

An error in an iso literal, a source file or the config is a `Diagnostic`, as upstream does it. The function that finds the mistake creates the diagnostic with its text, location and quick fixes. When a caller has to branch on the kind of mistake, the function returns a small enum that only this caller reads, and the caller turns it into a diagnostic.

Other error types, such as those of the CLI process, use `thiserror`: `#[error("...")]` on the derive, `#[error("{0}")]` when wrapping. No manual `Display` or `std::error::Error` impl.

A non-error type must not implement `std::error::Error`. A non-error enum that needs `Display` uses `strum::Display` (`#[strum(to_string = "...")]` on the variants).

`From` for an enum variant's payload is `derive_more::From`. `#[from]` on the variants that should convert; omit it or `#[from(skip)]` on the others. Do not hand-write `impl From<T> for TheEnum`. strum is `Display` / `FromStr` / `FromRepr`, not `From<payload>`.

## Postfix wrappers

Do not write prefix or constructor wrappers that `prelude::Postfix` or `span::WithSpanPostfix` already names.

- `Ok(value)` / `Err(value)` / `Some(value)` → `value.wrap_ok()` / `value.wrap_err()` / `value.wrap_some()`
- `Box::new(value)` → `value.boxed()`
- `vec![value]` (one element) → `value.wrap_vec()`
- `value.into()` → `value.to()`
- `*value` when copying out of a `Deref` whose target is `Copy` → `value.dereference()`
- `&value` when taking a shared reference to a value → `value.reference()`
- `cond.then(|| x)` / `cond.then_some(x)` → an `if`, or `cond.to_option().map(|()| x)` when a chain reads better. `clippy.toml` bans `bool::then` and `bool::then_some`.
- `WithSpan::new(item, span)` → `item.with_span(span)`

Patterns stay (`if let Some(x)`, `match r { Ok(v) =>`, `let Err(e) =`, `matches!(x, Some(_))`). `None` stays `None`. `&T` / `&str` / `&[T]` in type position, `&mut`, `&self`, `&mut self` stay. Empty `vec![]` and `vec![a, b, ..]` stay. `Some(x)`, `Ok(x)` and `Err(x)` stay in a `const` or `static` initializer, where a postfix method cannot run (the `Postfix` methods are not `const fn`). Prefix `&` also stays when `Postfix` cannot express it: `s[i..]` is unsized, `let x = &foo()` needs temporary lifetime extension, `&|...|` for higher-ranked `Fn` bounds. `.to()` takes a turbofish when the target type is not inferred.

Pass a constructor directly when a function takes it as an argument, as in `.map(Some)`, `.map(Ok)` and `.map(Box::new)`. The postfix rule applies when calling a constructor. `WithSpan::new` appears only in `span::WithSpanPostfix::with_span`. `clippy.toml` in `crates/prelude` bans `dbg` / `dbg_with_note` / `note_do_not_commit` and flags `Ok`/`Err`/`Some`, `Box::new`, one-element `vec![]`, and `.into()`. It does not flag `.reference()` / `.dereference()`; still write them in new code.

## Audits

An audit fixes the whole class, not the quoted instance. Sweep every file the standard touches before reporting done.

## Coding standards: nits

- Enums are unit variants (`NoData`) or a single named payload (`Named(NamedTypeAnnotation)`, `List(Box<ListTypeAnnotation>)`). `Foo { x: T }` is a named struct, then `Foo(TheStruct)`. `Foo(A, B)` is `Foo(FooPair)` or `Foo((A, B))`.
- Effect types are `FooEffect` (`IsographEffect`, `SendLspResponseEffect`). Event types are `FooEvent` (`IsographEvent`, `LspEvent`, `InternalEvent`, `ClientConnectionEvent`, `ClientStartedEvent`). The enum variant that holds one does not include `Effect` or `Event`: `IsographEffect::SendLspResponse(Box<SendLspResponseEffect>)`, `IsographEvent::Lsp(LspEvent)`, `IsographEvent::Internal(InternalEvent)`, `IsographEvent::ClientConnection(ClientConnectionEvent)`, `ClientConnectionEvent::Started(ClientStartedEvent)`.
- Span-carrying is decided once, at the type: every use of an enum is `WithSpan`-wrapped or none is, and within one enum every variant's payload carries its span or none does. A value's span lives on its nearest wrapper, exactly once: the field wrapper when the value is a struct field, the item wrapper when the value rides in an enum whose items are wrapped.
- A value that does not exist in the source has no span. Do not invent an empty span, a sibling's span, or the parent's span to fill `WithSpan`. A collection of source and synthetic nodes is `WithOptionalSpan<T>` (`WithGenericLocation<T, Option<Span>>`). `Some(span)` is the source range. `None` is not in the text. `ResolvePosition` does not enter `None`. `()` as a location is a tree with no positions at all (spanless parsing), not a missing node in a spanned tree.
- A struct with exactly one field is a newtype (`struct Foo(pub Bar)`), except shapes an external derive dictates (serde field names, clap flag names). If another field is suspected, keep the named-field struct.
- Parser interned-key wrappers are `$RoleWrapper` over the `common_lang_types` interned type (`ArgumentNameWrapper(ArgumentName)`, `SelectionNameWrapper(SelectionName)`, `SelectableNameWrapper(SelectableName)`). Inner field is `pub`; resolve returns the wrapper; callers read `.0`. No `From<StringKey>`: `string_key_newtype!` already does that on the inner type. Construction is `token.interned().map(SelectionNameWrapper)`. A selection name and a `reader_alias` are `SelectionNameWrapper`. A selectable name is a `SelectableNameWrapper`. The left-hand side of `Type.name` is `EntityNameWrapper`.
- Selection, Selectable, and SelectionSet are defined in `docs-website/docs/design-docs/mental-model.md`. Do not name a selection node `Selectable*`. Checking that a selection refers to a selectable that exists is a later pass.
- Prefer `map.entry(k).or_insert(...)`, `or_default`, `and_modify`, or a match on `Entry` over `contains_key` / `get` / `get_mut` plus `insert` when both reading and writing a slot.
- Try not to mix match levels in one function. If each variant calls a function, do not inline other arms. If each arm matches one level, do not match two levels on some arms. `Result<Option<T>, E>` and `Option<Result<T, E>>` break this regularly and correctly. Guidance, not a hard rule.
- Never `#[allow(lint)]`. Use `#[expect(lint)]`. An item that only tests call until a later PR in the stack uses `#[cfg_attr(not(test), expect(dead_code))]`. The PR that adds the production caller removes the attribute. Clippy `allow_attributes` is deny in workspace lints and covers outer `#[allow]` only; do not use inner `#![allow]` in our crates either. Relay crates keep crate-level `#![allow(clippy::all)]`.

## TypeScript

These rules cover hand-written TypeScript: the runtime, the Babel plugin, and the VS Code extension. Generated artifacts are plain object literals and types.

- Private state is an ES private field (`#field`), not TypeScript's `private`.
- A method that reads `this.#x` throws a `TypeError` when called through a `Proxy` wrapping the instance, because the `Proxy` does not have the private field. Do not wrap an object that has private fields in a `Proxy`.
- Properties are `readonly`. Arrays are `ReadonlyArray<T>`. Do not write the `readonly` modifier on an array type: not `readonly T[]`, and not a readonly tuple that encodes an array (`readonly [T, ...ReadonlyArray<T>]`). A fixed-length tuple, such as a pair, stays `readonly [A, B]`.
- No `any`. Use `unknown` and narrow.
- Every union of object types has a `kind` field, and code switches on it. The value of a `kind` is upper camel case: `'Loadable'`, not `'loadable'`. Never tell the variants apart by which key exists, as in `'selectionSet' in selection`.
- A parameter that the function mutates has a name that starts with `mutable`: `mutableValues`, `mutableCleanups`.
- Target ES2022 or later. ES2022 compiles private fields and class fields natively. An older target turns each private field into a `WeakMap` lookup.

## Framework invariants

- The execution plan and the iso syntax are minimal. Get the owner’s approval before you add a variant, a field or a kind of step to the execution plan, in the runtime or in the compiler, or anything to the syntax. First look for a way to express the new case with what exists. When nothing fits, stop and bring the owner the concrete case.
- A project never needs `useEffect` with Isograph. `useEffect` is a constructor, and the function of a field is a better place for a constructor. A side effect belongs in a field with `@disposable`: the function of the field starts it, and its cleanup ends it. A feature that forces a project to move a side effect into a component is wrong.
- The runtime and generated code pass user values through unchanged, including promise wrappers, cells and plain data.
- Keep the compiler core and runtime independent of where entities and selectables originate. Fields perform their own fetching. Keep network protocols, query generation, merged network selections and fetchability checks out of the core. See “Layers” in `docs-website/docs/design-docs/mental-model.md`.
- No manual `ResolvePosition` impls. If one seems needed, that is a missing feature in `resolve_position`; add it as a prefactor first.
