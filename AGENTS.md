# i2

These rules hold for all work. Read the other files when the work needs them, and tell a subagent which ones to read. They are in `docs-website/docs/design-docs/`:

- `rust-standards.md` before you write Rust.
- `typescript-standards.md` before you write TypeScript.
- `isograph-standards.md` before you design or change the compiler, the runtime or the language server.
- `mental-model.md` for the language and the types.
- `pico.md` for a memo, a source, a check or an LSP handler.

A folder can have an `AGENTS.md` of its own, with the rules for its code. Read it before you change something there, and put a rule that only concerns this code into it. `crates/graphql_plugin` has one.

## Design

The most important thing in a design is to articulate all of its degrees of freedom comprehensively, and to make sure that the primitives are orthogonal and comprehensive:

- List every choice that is independent of the others, with all of its options, before you recommend one.
- Orthogonal: each primitive decides exactly one of these choices, and any two can be combined.
- Comprehensive: the primitives together can express every combination that makes sense. Say which ones they cannot express.
- GraphQL is no model for a design. What GraphQL does is no argument for an option.

This is about the design. What gets built is still only what the owner asked for.

## Simple

- Build what the owner asked for and nothing else. No extra rule, special case, option, type or helper.
- Do not insert unnecessary restrictions that complicate the underlying model.
- Solve the general case with simple primitives that can be combined, and do not hard-code the cases that occur today. For example, a type is built from lists, `Option` and a named type, so there is one function for each of these, and `[[Pet]]` needs no code of its own. If a later PR has to add a case that follows from a general rule, the first PR was wrong: fix it there.
- Use no new pattern without a reason. Before you choose how to pass, return or store something, find out how the code does it for the same kind of thing, and do the same. If you deviate, tell the owner why before the PR.
- Before you design something that happens at run time, such as a store or a request, read how upstream does it (`~/code/isograph`), and do the same. List each difference and its reason for the owner before the PR.
- If the reason for a difference is a bug upstream, fix the bug on both branches: here, and on `main` in a PR of its own.
- A new struct, enum, variant, field or function needs a fact that the code could not express before, and a production reader.
- No two files of the repository have the same name, and CI checks this. A file says in its name what it is about, such as `readFromStore.ts` and not `read.ts`. The only exceptions are generated files, test fixtures, names that a tool requires, such as `Cargo.toml` and `package.json`, and conventional names, such as `lib.rs`, `index.ts` and `README.md`.
- Make many separate small files, also when the compiler or a plugin generates them. Assume a bundler that does not drop unused code: an app must still load nothing that it does not need. For example, each field of a GraphQL type has a generated file of its own, because a page that selects `Pet.name` does not need the function of `Pet.age`.
- Choose the cleanest design. i2 has no users, so a small diff and compatibility do not count.
- An error message is one short sentence in a form that the compiler already has: `… is not defined.`, `… is not in scope.`, `… does not fit ….` or `Expected …, found ….` If an existing error already appears for a mistake, do not add a check or a message for it. A message does not explain how the compiler works.
- The execution plan, the iso syntax and the APIs for authors do not grow without the owner's approval.
- When the owner describes an API, send the resulting types and one example, at most 20 lines, before the build. Then start the build in the same turn, and do not wait for another OK.

## Memos

- A memo returns one fact. A caller asks for exactly the fact that it needs, for one name. It never gets a whole definition or a list and picks a part of it.
- A type or a field from a literal and one from a plugin become the same private struct, in one place. No other code knows where it came from.
- A plugin can define everything that an author can write in iso, in the same representation. A gap is a bug, and closing it needs no question to the owner.
- A plugin follows the same rules: it gets the database and one name, and returns what belongs to that name.

`pico.md` has the reasons and an example.

## Landing

- Demos, tests, docs and this file can go directly to `i2` after a diff review and checks.
- All other changes require a PR. Each PR contains one commit and is as small as possible. A subagent that did not write the PR reviews it.
- Report each PR that needs the owner's review as soon as the owner can review it. Include the link and what changes. Leave out drafts, PRs awaiting independent review and PRs with unresolved findings.
- The owner approves each PR before it lands. Only a strictly trivial and uncontroversial PR can land without owner approval.
- The owner approves every code change to the core libraries that do not depend on Isograph, including trivial changes. These include `pico`, `pico_macros`, `pico-js`, the React hooks and disposable state, `reference-counted-pointer`, `prelude`, `resolve_position`, `scoped_stack` and similar libraries.
- "LGTM" or a checked box is the approval. Land it without asking again. "I won't review it" means that the owner is away, and the PR waits.
- Each session lands its own PRs. For work that `i2:gg3` owns, `i2:gg3` handles design and coordination and delegates as much as possible to `i2:gg4`, including implementation and landing. These two sessions work independently of `i2:gg1` and do not contact it.
- If you think that a PR is bad, close it and say so. Do not ask first.
- Do not list the open PRs for Pico and React, unless one of them blocks other work or fixes a visible bug.
- The first line of a PR is `behavior-preserving refactor`, `behavior-preserving addition` or `not behavior-preserving`. Then `## What` and `## Why`, for someone who has not read the chat.
- The title and the first sentence under `## What` state the main change. When a component starts using a library, both say which component adopts which library and what it replaces.
- A PR always shows its new and changed structs, enums and function signatures as code. It also shows the important ways in which information is conveyed: who returns a value, who asks for it, and what comes out, with one example from start to end. The same holds for an explanation in chat.
- The text of a PR says what changes for an author, not how the code does it. A PR that adds validation lists each rule, with one literal that breaks it and the message.
- A bug fix has a test that fails without it, and says whether a better architecture would have made the bug impossible. That architecture is the next PR.
- Everything new that the demo and the tests can exercise, they do, in the first PR where that is possible, also a new ability of plugins. `demos/pets` is the demo of the GraphQL plugin. Every other ability of plugins goes into `demos/silly-pets`, whose plugin is `isograph_test_plugin`. Everything else goes into `demos/presidents`, which has no plugin. The demo change is part of that PR.
- Before a push that reorders stacked PRs, retarget them to a base that contains none of their heads. Otherwise GitHub closes them as merged.

## Reviews

The reviewer lists everything that the diff adds, says why each thing is needed, and describes the smallest design with the same result. For each memo in the diff and each call of one, it answers the three questions in `pico.md`. It checks that the description is true. The main chat fixes a finding or brings it to the owner, and does not overrule it.

## Demo

`pnpm watch` starts everything, also the servers of all demos. The demo has as little logic as possible. The simulated server is a map from URL to response, and only pagination has code.

The pets in the demo, its tests and the docs are Makayla, Mimi, Henry, Tiberius, Kiki and Rezor, as in the pets demo on `main`. Do not invent others. Their owners have no names.

## The computer

- As many subagents at once as the work has parts that do not depend on each other. There is no upper limit. Two builds at a time on mains power, one on battery. Build with the `cargo` of `~/code/pico/plan-iso/scripts/limited_cargo.py`.
- Never change or commit code in `~/code/i2`. The owner works there. Use a worktree in `~/code/i2-worktrees`, and remove it afterwards.
- Keep `~/code/i2` up to date and working. To install packages and to build there is allowed. After every push to `i2`:
  - Run `git -C ~/code/i2 pull --ff-only origin i2`. If it has local changes that stop this, leave them alone and tell the owner.
  - If `libs` or a `package.json` changed, run `pnpm --dir ~/code/i2 install --frozen-lockfile` and `pnpm --dir ~/code/i2 compile-libs`.
  - Look at the tmux pane `i2:watch`, where `pnpm watch` runs. If it shows an error, repair it. Do not ask the owner to run a command.
- A shell call is one plain command, or a few joined by `&&` or `;`, with absolute paths. No variables, `$(...)`, loops, heredocs, `sed -i` or `xargs`. Anything else is a throwaway script in the git-ignored `target` folder of a worktree. Tell every subagent.
- Do not commit a file in a language that this repository does not use yet, such as Python.
- No benchmarks unless the owner asks.

## Terms

In chat, PRs, docs, comments and code, always say which `fn` is meant:

- A top-level `fn` is an `iso` literal that the app calls, such as ``iso(`fn() => HomePage`)``. An entrypoint is the same thing. It is one word.
- A nested `fn` is in a selection set, such as `loadMore: fn() => { age }`.

Write only `fn` if the sentence is about both.

The fields that a project declares itself have two kinds:

- A scalar client field has `_` as its innermost type. `field Pet.Card => { name }` has the type `_`, and `field Pet.upload to Async<Result<_>>` has it inside two enums.
- A linked client field has a named type as its innermost type, such as `field Root.favoriteUser to User`.

`Cell*`, `Async*` and `Async(*await)` before a selection are "unwraps", as in "`GalleryPage` has an unwrap of `Cell` at the top". The selection is a field, a `match`, a `when`, a `fn` or a selection set. They unwrap the selected field and the fields in the braces. Do not say "block", "type in front" or "selection set with types in front", in chat, docs or code. The selection set has no name of its own. A code block in Markdown keeps its name.

## Docs

- Designs are in `refactors/pending`, and move to `refactors/past` when they are done. Known bugs and postponed ideas are one line each in `~/code/pico/plan-iso/i2/known-bugs.md`.
- A design doc says what we build, with the types and examples in full. It contains no history and no rejected options.
- A design doc states each decision once, with the smallest example that shows it, and then what follows from it. It does not say a rule a second time in other words, and it does not show a second example of the same rule.
- Nothing in a design doc is built before the owner approves it. If the code does not fit the doc, stop and ask.
- Before you give the owner a doc to read, check that it is not built and not being built: no commit on `i2`, no open PR and no worktree of another session has it. Never offer a doc of built work for review.
- A PR file describes one change, the smallest that can land on its own, and only what a builder of that change needs. A rule, an ability, a rename or a demo change that can land separately is a PR file of its own.
- A rule for authors gets its error from the general mechanism, with a message that the compiler already has. No check and no message is written for one construct or one type, such as braces inside a `Cell`.
- The first sentence of a page says what its subject is, and what it does follows at once. No introduction about the reader's problems.
- Guides for people and references for agents are separate pages. A guide is short and shows how to do something. A reference is complete: each type, function, contract and error. Both follow the section "Don't sound like an LLM" of `~/code/dotfiles/agents/AGENTS.md`.
- A PR that changes the API for plugins also updates `docs-website/docs/plugins/writing-a-plugin.md` and `docs-website/docs/plugins/plugin-api.md`. The trait `Plugin`, each of its functions and each type of the API have a `///` comment that a plugin author understands without other knowledge, and `plugin-api.md` shows the trait with these comments.
- An `iso` block in Markdown shows the text of a `.iso` file. A `field` or a `fn` of an author is in a `ts` or `tsx` block, with its iso call.

## Comments

By default, code has no comments. Write one only for a fact that the code cannot show and without which a reader would break something. If a better name or type can say it, change that instead. These comments are useless, so delete them:

- One that repeats a name, a type or a signature in words, such as `/** The type and the ID of an object. */` above `StoreLink`, or "`None` if there is none".
- One that explains a common idiom, such as why an object is created with `Object.create(null)`.
- One that describes how the function works, or what its callers do with the result.

The API for plugins is the exception: the trait `Plugin` and its types have `///` comments. A comment line is at most 80 columns wide.
