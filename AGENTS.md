# i2

From upstream isograph we keep pico and pico_macros, the swc plugin and its dependency chain (isograph_config, common_lang_types, string_key_newtype, prelude), resolve_position, the relay crates, the docs website, and the build process. The new work is `crates/isograph_parser`, `crates/graphql_schema_parser` (SDL parse, unit tests in that crate; no crate depends on it), `crates/tests`, `crates/isograph_cli` (freddie_cli's lifecycle verbs around the daemon), and `crates/ts_graphql_react_isograph_cli` (the `isograph` binary).

`crates/pico` and `crates/pico_macros` are the same on `i2` and on `main`, byte for byte. A change to either crate goes to both branches: one PR against `i2` and one against `main`, with the same content.

The other crates kept from upstream (the swc plugin and its dependency chain, `resolve_position`) differ from `main` only where i2 adds something `main` does not have. A bug fix or a general improvement to code that exists on both branches goes to both: one PR against `i2` and one against `main`, with the same content. Code that exists only on `i2` (for example the postfix-constructor lint in `prelude`) has nothing to upstream.

The parser does not use pico. Parser functions are plain functions over `&str`. Memoization applies above the parser (which files changed, which literals were extracted). The iso parser is tokenize, match brackets, chunk, grammar consume. The GraphQL schema parser is tokenize, then grammar consume. We do not add tree-sitter, a tree-sitter grammar, or a tree-sitter crate.

## Upstream isograph

Before writing a type, function, error, or pass, check the isograph checkout (`../isograph`) for the existing pattern. If isograph has a good one, use it.

For every design decision, first state what upstream isograph does (`path:line` in `../isograph`). The held option is upstream's behavior unless there is a stated reason to deviate. A deviation names that reason.

## Mental model

Schema data model: `docs-website/docs/design-docs/mental-model.md`. Read it before working on entities, entity declarations, wrappers, selectables, selectable declarations, selections, selection sets, or entrypoints.

pico: `docs-website/docs/design-docs/pico.md`. Read it before working on sources, memos, or `IsographDb`. Read its "Structuring functions and memos" section before writing a memo or an LSP handler.

## pico tracked maps

`#[tracked]` on a database field (`disk_file_map`) gives `get_disk_file_map()` / `get_disk_file_map_mut()`. `handle` writes the map with `tracked()`; `MutView` has no `untracked()`.

A memo that iterates the map (compile, every file) uses `tracked()`. That records a dependency on the whole map. Inserting or removing any key re-invokes it.

A one-key lookup does not read the map. It is `db.try_get(T::id_for_key(&key))`, which returns `Option<&T>` and records a dependency on that key whether or not it is set. A later set or remove of that key re-invokes the reader. A set or remove of another key does not. `file_contents` reads `EditorBuffer::id_for_key(&EditorBufferKey { client, path })`, then `DiskFile::id_for_key(&path)`.

Do not iterate `untracked()`. A newly inserted key is not seen. pico `tracking_field::correctness` pins this.

## Review before a PR is ready

An important PR (a feature, the parser, the type system, code generation) is ready for the owner only after a reviewer subagent that did not write it has reviewed its exact commit against the refactor doc, this file, the owner's global instructions and the review standards in `../pico/plan-iso/i2/review-standards.md`, and its findings are fixed. A change to the commit after the review gets a new review before the PR is reported ready again. The review covers the PR's structure (whether it should exist in this form) as well as its lines.
A simple PR (a rename, a mechanical sweep, a one-line fix) does not need this review.

A PR that enables a clippy lint and makes only the uncontroversial fixes it requires merges once CI is green, without waiting for the owner's approval. A fix that needs a design decision is not uncontroversial and goes to the owner.

The refactor doc is not the authority on design. The reviewer checks each type, memo, lookup and special case in the PR against `docs-website/docs/design-docs/mental-model.md` and against the upstream or i2 pattern it should follow (`path:line`), and reports a finding where the PR or the doc it follows contradicts them. A PR that matches a wrong doc is not ready.

The review answers "why" for every item the PR adds or changes (a type, field, variant, function, parameter, return type, dependency, special case, test): what reads it, why it has this shape and not the simpler one, and which upstream or i2 pattern it follows. An item whose answer is "the doc says so", "the old code did it", or none is a finding. The owner should never be the first to ask why.

## Choose the narrowest reader

Before calling a function or memo, name the facts the caller needs and the errors that should prevent it from answering. Read only those facts. If the available reader also resolves or validates unrelated data, extract a narrower reader and share the underlying lookup. Keep the full checks where the answer depends on them.

For example, generating a field’s output type needs its directives and whether the declaration has a `to` clause. A misspelled target should still leave that information available. Choosing the type of the target itself requires resolving the annotation and reporting the error.

During review, identify an unrelated edit that could invalidate the result or suppress an answer. Check that changing a type argument leaves a name-only result unchanged and that a broken annotation leaves independent editor answers available.

## Vendored Relay crates

Leave `relay-crates/` unchanged on both `i2` and `main`, including during repository-wide cleanups. If you confirm a bug in upstream Relay, you may open a PR in the Relay repository.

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

## Commits

Commit after every change, small and atomically, without being asked. Each logical change is its own commit.

`git commit` runs `.pre-commit-config.yaml` with prek (`brew install prek`), a Rust implementation of pre-commit that reads the same config, in the dedicated worktree `<clone>-precommit` (for this clone, `/Users/rbalicki/code/i2-precommit`). The invoking working tree, index, and stash list are not modified. The `cargo clippy` and `cargo test` hooks run on the workspace crates the commit changes plus their reverse dependencies (`scripts/affected-crates.sh`), and on the full workspace when the commit changes `Cargo.toml`, `Cargo.lock`, `clippy.toml`, or `.cargo/`. CI runs both on the full workspace. `git commit --no-verify` skips the hooks. This clone needs `git config core.hooksPath "$(git rev-parse --show-toplevel)/githooks"` run from the `i2` worktree so the stored path is absolute and every worktree of this clone runs that hook.

## Memory

No Claude memory files. Disregard recalled memories. Project rules live here, in `docs-website/docs/design-docs/mental-model.md`, and in `refactors/`.

## Quiescent codebase

A quiescent codebase is one in which, over the last 5 minutes, there are no changes to files other than planning docs: no commits and no working-dir changes.

## Refactor docs

Plan changes to i2 code in `refactors/`. Keep the project backlog, upstream proposals, downstream trials, and publication plans in the separate repository `../pico/plan-iso/`. Track Pico upstreaming in `../pico/plan-iso/pico/upstreaming.md`. Docs for a specific project can be grouped: `refactors/pending/project/foo.md` and `refactors/past/project/foo.md`. Move a doc from `refactors/pending` to the same relative path under `refactors/past` when we will not work on it again. Do not modify `refactors/past/`.

An actively worked doc:

- Describes what we are building. Not how we got there, what we are not building, thought process, or what has already landed.
- Has every big change already discussed with the user (in the doc or in chat), especially inner/core/reusable code. A surprise is a reason not to proceed.
- Is enough for a new agent to implement with no important decisions left. Write out every type in full (fields and variants, not a prose description), every function signature, who calls it, what it returns, and the end-user experience (what the user does and sees). No stubs. Before/after snippets for every change, including new types and functions.
- Writes generated or expanded code only when changing the generator, or when the expansion is a novel shape. A derive that matches an established pattern needs only the attribute change. Generated blocks start with `// generated by $file`.
- Copies extracted code verbatim, names the origin, and states the delta. An unstated difference is a defect.
- Opens every snippet with `// from $file`. Generated blocks use `// generated by $file` instead. Code copied from another repo uses `// external $repo/$file`, the other repo's name then the path inside that repo (`freddie/crates/freddie_cli/src/client.rs`, `figaro/figaro_model/src/model/mod.rs`). Pending-doc postfix lint skips a rust snippet whose first non-empty line starts with `// external`.
- Orders types most important first, not define-before-use.
- Prefers code snippets over paragraphs.
- Follows the coding standards below.

No scratch pad in this repo. No tests for work still under discussion.

A doc may split into a problem discussion and an ordered list of independently shippable changes, prefactors first. Identify those and ship them as prefactors. If a refactor is too large, say so and split into conceptually different files.

Doc changes ship without review: commit and push a change to a design doc, a refactor doc, or this file to `i2` directly.

Stale is fine while a doc is idle. Update it when we start working on it. If we are working on `A` and `B` depends on `A`, do not keep `B` current unless `B` is in the discussion.

Stay in the doc until the user gives explicit permission to implement. "Looks good," edits to the doc, "go on," "continue," and further planning are not permission. Ambiguity means do not implement.

If a previous requirement becomes unachievable, raise it with the user.

## Implementing a refactor doc

Stop and ask as soon as the doc stops matching the code. Fix the doc first.

Stop on unexpected complexity: a redesign, a new shared-state primitive, a new trait, or a crate the doc never mentioned. Say what exploded and the options; the user picks.

`git stash` half-finished work if that leaves a cleaner tree. Say what you stashed and its state.

Do not paper over a gap by choosing the easy version, leaving a TODO, or narrowing the step so it fits.

## Workarounds

If a task cannot be fulfilled without a workaround, ugly code, or a violation of an invariant or coding standard, and the user has not explicitly approved that:

1. Attempt to avoid the workaround. Think carefully about how to make the solution align with the standards and architecture.
2. If that does not work, raise it with the user.

The final architecture is always clean. There is never a reason to introduce unclean or janky things. If the architecture cannot achieve the goal, the architecture changes until it can, with elegance. Shipping janky code is never an acceptable step.

Things to look out for include mixing levels of logic in a function. If a function passes a parameter onto another function and does not inspect it, inspecting that parameter and handling one specific case is a red flag.

## Tests

Every core behavior change needs an automated test. Write a unit test for the behavior or extend one that covers it. A manual check cannot replace that test. The global “Build the app” instruction applies to app work. It does not prohibit tests for the compiler, runtime, language server or tooling.

The language server fixture suite checks complete editor responses against checked-in outputs. Use small projects under `crates/isograph_cli/tests/fixtures/lsp`. Regenerate with `scripts/regenerate-lsp-fixtures.sh` and review the output diff. A bug fix needs an assertion or fixture that fails before the fix and passes afterward.

Other fixtures are inputs only. Assert expected behavior directly in tests. Do not snapshot internal representations.

`expect` is allowed with a reason that names an invariant the test itself established (a fixture it built, an env the harness sets). Production code is not a test fixture.

An API needs a production caller, which can come in a later PR in the same stack. A helper used only by tests across the whole stack lives in the tests crate or under `#[cfg(test)]`.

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

`Arc`, `Rc`, `Mutex`, `RwLock`, `Cell`, `RefCell`, `OnceCell`/`OnceLock`, `lazy_static`, `thread_local!`, and atomics are almost always the wrong reach. `handle` is a pure function of `IsographState` and event on one thread; the state lives in one place, and a caller that wants a value already holds it. A primitive that shares or mutates through a lock is papering over a design that put the value in the wrong place. Question whether it is needed, default to the version that does not need it, and raise it with the user every time before it goes into a planning doc or into code. Name the primitive, what it is sharing, and why the non-shared version does not work.

The preferred way to move data between threads is a channel whose sender is freely `Send` and cloneable while the receiver stays pinned to one thread. Sending an event to the worker that owns `IsographState` beats reaching into that state across a lock. If a design reaches for `Arc<Mutex<_>>`, the first question is what channel would carry that data instead.

Ambient state the program itself owns belongs on `IsographState` or a local on the task that owns it, not in a `static` or a `thread_local!`. A process-wide counter, a next-id source, anything `handle` reads or advances: make it a field and thread it to where it is used, so the value it hands out is a function of state. A `static NEXT: AtomicU64` is the shape to avoid: it is ambient, it makes the `handle` that reads it impure, and it is usually `Sync` only to satisfy `static` rather than because two threads touch it.

This is distinct from state the outside world owns. Disk files and editor buffers arrive as events (`DiskChanged`, `EditorChanged`); they are external truth mirrored into the database, not ambient state the program invented. The test is who mints the value. If the program mints it, it is a field on state. If the OS or the editor owns it, it arrives as an event.

## Booleans

Prefer an enum whose variants name the states. A `bool` field, parameter, or return type: question whether it is needed, default to the enum, and raise it with the user every time before it goes into a planning doc or into code. Name the `bool` and the two cases. Fall back to `bool` only when the value is a pure yes/no with no domain names.

A field that exists only when a flag is set is `Option<T>` or an enum with a payload-bearing variant, not `flag: bool` plus `payload: Option<T>`. Two booleans that cannot both be true are one enum.

## Panic and UnexpectedError

A broken programmer invariant the type system cannot express is `LSPRuntimeError::UnexpectedError` or a panic (`panic!`, `assert!`, `expect`, `unwrap`, `unreachable!`, `todo!`, `unimplemented!`). `UnexpectedError` surfaces to the user (an LSP error response). Usually `UnexpectedError`. Panic is the other choice. Do not pick panic because you did not look up `UnexpectedError`.

An `Option` or `Result` the body will always unwrap should not have been optional. A match arm that is always unreachable is a state the function should never have been handed. An `Infallible` error type (including `Result<T, Infallible>`) is a `Result` that should not be a `Result`. Question whether it is needed, default to types that do not need it, and raise a panic with the user every time before it goes into a planning doc or into code. Name the construct, the invariant, and why the type system cannot express it.

The parser never panics on any input. Malformed input is a representable state. Parses of user-supplied text, file reads, and socket reads return a typed error or a recovered region.

## Validate on demand

A check runs when a reader asks the question that the check answers, and not before. The parser answers one question: what is the structure of this text. The parser does not decide which directive names exist, which arguments a directive takes, whether a name refers to something that is declared, or whether a construct is supported. A later function answers each of those questions when something asks: a memo, or a plain function that a memo calls. The error first appears there, as a validation error or as the `Err` that the reader receives.

Invalid input does not break anything that does not depend on the invalid part. A literal with an unknown directive still parses, and hover, semantic tokens, formatting and go-to-definition still work on it. Only a reader of the directive set receives the error.

A function that rejects input which none of its callers asked it to judge validates too early. Move the check to the function that answers that question. `isograph_parser` records a directive list as written, and `directive_set` in `isograph_compiler` deserializes the list when validation or another reader asks for the set.

## Coding standards

Make impossible states unrepresentable. Use the correct representation. Extra refactoring to get the right building blocks is required. Prefer the structurally correct solution to the easy one, even when the easy one is fast. Reuse the seams the code already has. Over-engineering is good when it constrains future agents that lack this context.

We do not have anything we do not use. A token kind, field, variant, or recorded value exists only because something reads it. A production reader can come in a later PR in the same stack. In that case, the review identifies the later PR and what reads the item there. Tests alone do not count as a reader. A semantic token, span, or resolve leaf is a reader only if it carries information worth highlighting or hovering. An AST field is a reader only if resolve or a later pass uses it.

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

Error types use `thiserror`: `#[error("...")]` on the derive, `#[error("{0}")]` when wrapping. No manual `Display` or `std::error::Error` impl.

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
- Parser interned-key wrappers are `$RoleWrapper` over the `common_lang_types` interned type (`ArgumentNameWrapper(ArgumentName)`, `SelectionNameWrapper(SelectionName)`, `SelectableNameWrapper(SelectableName)`). Inner field is `pub`; resolve returns the wrapper; callers read `.0`. No `From<StringKey>`: `string_key_newtype!` already does that on the inner type. Construction is `token.interned().map(SelectionNameWrapper)`. A selection name and a `reader_alias` are `SelectionNameWrapper`. An entrypoint name and a selectable name are `SelectableNameWrapper`. The left-hand side of `Type.name` is `EntityNameWrapper`. `Description` is the same shape (`pub DescriptionValue`) without the `Wrapper` suffix.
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
- A parameter that the function mutates has a name that starts with `mutable`: `mutableValues`, `mutableCleanups`.
- Target ES2022 or later. ES2022 compiles private fields and class fields natively. An older target turns each private field into a `WeakMap` lookup.

## Invariants - do not work around these

- The framework is dumb. The runtime and the code the compiler generates know nothing about the values fields return: a user's types (a `PromiseWrapper`, a cell, plain data) pass through untouched.
- The framework does not know how an entity or a selectable came to exist. An iso literal declares one, a lower layer or a compiler plugin provides one, and nothing in the compiler core or the runtime branches on which. The model has no network protocol: no request, no merged selection, no query text, and no rule that something can or cannot be fetched. Fetching is an implementation detail of certain fields: the function of such a field sends the request inside its own step, and the plan and the runtime have nothing specific to a query. The code has no `NetworkProtocol` trait, and iso literals and the built-in entities of the iso types are the only definitions. Do not add fetching, query generation or a check of where a definition comes from to the core. See "Layers" and "Where entities and selectables come from" in `docs-website/docs/design-docs/mental-model.md`.
- Never throw information away. A remainder after matching some variants is a narrower type that does not include those variants, not the original type.
- No tree-sitter. Parsers are tokenize and grammar consume in our crates (the iso parser also match-brackets and chunks). A highlighting or schema-parse need is that pipeline, not a grammar.js.
- No manual `ResolvePosition` impls. If one seems needed, that is a missing feature in `resolve_position`; add it as a prefactor first.
- `run_event_loop` is recv, `handle`, send those effects. It does not match on the event or the effect. New behavior is an event `handle` interprets, a field on state `handle` writes, or an effect `perform` runs.
