# i2

Read before you touch the subject: `docs-website/docs/design-docs/mental-model.md` for the language and the types, `docs-website/docs/design-docs/pico.md` for any memo, source, check or LSP handler. Reviewers use `~/code/pico/plan-iso/i2/review-standards.md`.

## Simple

- Build what the owner asked for and nothing else. No extra rule, special case, option, type or helper.
- A new struct, enum, variant, field or function needs a fact that the code could not express before, and a production reader.
- Choose the cleanest design. i2 has no users, so a small diff and compatibility do not count.
- The execution plan, the iso syntax and the APIs for authors do not grow without the owner's approval.
- When the owner describes an API, send the resulting types and one example, at most 20 lines, before the build.

## Landing

- Demos, tests, docs and this file: no PR and no approval. Read the diff, run the checks, push to `i2`.
- Moved code, removed unused code and other trivial changes that change no behavior: no approval.
- Everything else: a PR with one commit, as small as possible. A subagent that did not write it reviews it. The owner approves it, unless it only adds a panic for a state that cannot occur.
- "LGTM" or a checked box is the approval. Land it without asking again.
- The first line of a PR is `behavior-preserving refactor`, `behavior-preserving addition` or `not behavior-preserving`. Then `## What` and `## Why`, for someone who has not read the chat.
- A bug fix has a test that fails without it, and says whether a better architecture would have made the bug impossible. That architecture is the next PR.
- A new feature for authors is used in `demos/presidents`.
- Before a push that reorders stacked PRs, retarget them to a base that contains none of their heads. Otherwise GitHub closes them as merged.

## Reviews

The reviewer lists everything that the diff adds, says why each thing is needed, and describes the smallest design with the same result. It checks memos against `pico.md`, and that the description is true. The main chat fixes a finding or brings it to the owner, and does not overrule it.

## Demo

The demo has as little logic as possible. The simulated server is a map from URL to response, and only pagination has code.

## The computer

- At most six subagents. Two builds at a time on mains power, one on battery. Build with the `cargo` of `~/code/pico/plan-iso/scripts/limited_cargo.py`.
- Never commit, edit or build in `~/code/i2`. The owner works there. Use a worktree in `~/code/i2-worktrees`, and remove it afterwards.
- A shell call is one plain command, or a few joined by `&&` or `;`, with absolute paths. No variables, `$(...)`, loops, heredocs, `sed -i`, `xargs` or inline Python. Anything else is a Python script in the scratch folder. Tell every subagent.
- No benchmarks unless the owner asks.

## Docs

- Designs are in `refactors/pending`, and move to `refactors/past` when they are done. Known bugs and postponed ideas are one line each in `~/code/pico/plan-iso/i2/known-bugs.md`.
- A design doc says what we build, with the types and examples in full. It contains no history and no rejected options.
- Nothing in a design doc is built before the owner approves it. If the code does not fit the doc, stop and ask.

## Architecture

- The core and the runtime know nothing about GraphQL, the network or where a declaration comes from. A field does its own fetching.
- The runtime passes the values of users through unchanged. A field never throws.
- No `useEffect`. A side effect is a field with `@disposable`.
- Upstream is `~/code/isograph`. Look there before you design something, and say why when you differ.
- `crates/pico` and `crates/pico_macros` are byte-identical on `i2` and `main`. The SWC plugin, `resolve_position` and their dependencies get shared fixes on both. An approval on i2 covers the PR on `main`. Never change `relay-crates`.

### Validate on demand

- A function asks for exactly the facts that its answer needs, and fails only if one of them is missing. It never asks whether something nearby is broken.
- The parser records structure and never panics. `project_errors` finds every error of the project, and the compiler writes files only if there is none.
- A memo has the narrowest key. An unrelated edit does not run it again.

### State

- `handle` is pure, and the event loop does not interpret events or effects.
- Ask the owner before you add `Arc`, `Mutex`, `RefCell`, a `static`, an atomic or similar.

### Wake on events

No polling and no sleeping, also in tests. Wait for the event.

## Code

- Impossible states cannot be written down. Never throw away a distinction that the program already made: a value has the narrowest type that is still possible.
- An enum in place of a `bool`. No type that merges entities, selectables, variants and parameters.
- A broken invariant is an `UnexpectedError` or a panic, and the owner hears about each new one. Mistakes of a user are a `Diagnostic`.
- Avoid traits. Avoid `Vec` where an iterator or a `&mut` output works. No `either`.
- `prelude::Postfix` in place of `Ok(x)`, `Some(x)`, `Box::new(x)`, `.into()` and `&x`.
- `#[expect]`, never `#[allow]`. No manual `ResolvePosition`.
- Generated files are ordered by name and never by the order in the source.
- A comment line is at most 80 columns wide.
- TypeScript: `readonly`, no `any`, `#private` fields. A union has a `kind` in upper camel case. A parameter that is mutated starts with `mutable`.
- Expected outputs are regenerated with `scripts/regenerate-lsp-fixtures.sh`. Read the difference. Do not test pico or another library.
