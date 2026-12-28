# How we design Isograph

The [mental model](./mental-model.md) says what the language means, and [Working with pico](./pico.md) says how the compiler computes.

## Layers

- The core and the runtime know nothing about GraphQL, the network or where a declaration comes from. A field does its own fetching.
- The execution plan and the iso syntax are minimal. Look for a way to express a new case with what exists, and bring the owner the concrete case if there is none.
- The runtime passes the values of users through unchanged, also promise wrappers and cells.
- A field never throws.

## Validate on demand

- A function asks for exactly the facts that its answer needs, and fails only if one of them is missing. It never asks whether something nearby is broken, and never guesses from text that did not parse.
- The parser records structure. It does not decide whether a name, a directive or an argument is correct.
- `project_errors` finds every error of the project. The compiler writes generated code only if there is none.
- A memo has the narrowest key, so an unrelated edit does not run it again. A missing key is a dependency too: use `tracked()` to iterate and `try_get` for one key.

## Processes

- `handle` is pure. The event loop does not interpret events or effects.
- No polling and no sleeping, also in tests. Wait for the event.

## Generated files

Everything in them is ordered by name, and never by the order in the source.

## Upstream

- Upstream is `~/code/isograph`. Look there before you design something, cite the place, and say why when you differ.
- `crates/pico` and `crates/pico_macros` are byte-identical on `i2` and `main`. The SWC plugin, `resolve_position` and their dependencies get shared fixes on both. An approval on `i2` covers the PR on `main`.
- Never change `relay-crates`.

## Tests

- A change of the core has a test. A bug fix has one that fails without it.
- The expected outputs of the fixtures are regenerated with `scripts/regenerate-lsp-fixtures.sh`. Read the difference.
- Do not test pico or another library.
