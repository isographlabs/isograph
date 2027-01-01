# No type in front of a selection set can introduce the name `_`

not behavior-preserving

A literal in which a type in front of a selection set introduces the name `_`, as in `Async(*_)`, gets one new error. Every other literal compiles as before. No generated file, no plan and no run-time behavior changes.

## What

### What is enforced

`*_` before a field is the entry for a layer that stays, and it refers to no introduced name. So a type that introduces the name `_` introduces a name that no entry can use.

```tsx
// Pet.name: Async<String>
export const PetCard = iso(`field Pet.PetCard => Async(*await) { *await name }`)(({ data }) => …);
// Error at `*_` in the parentheses: No type can introduce the name `_`. `*_` before a field marks a layer that stays.
export const PetCard = iso(`field Pet.PetCard => Async(*_) { *_ name }`)(({ data }) => …);
```

The `*_` before `name` in the second literal is an entry for the `Async` layer, which stays. Without the error, the literal compiles, and `Async(*_)` removes no layer.

### Where the error is reported

`check_types_in_front` of [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) reports it. Its signature does not change, and the PR adds no memo, struct, enum, variant or function.

```rust
// crates/isograph_compiler/src/validation.rs
fn check_types_in_front<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

- For each name `_` in the parentheses of a type, it reports the message at that name, whose span contains the `*`.
- A name `_` does not count for rule 4 of that file, which is the error of a name that is introduced twice. `=> Async(*_) Result(*_) { name }` gets this error at each `*_`, and no error of rule 4.
- The walk of `check_types_in_front` covers the types after the `=>` of a field declaration, after the `=>` of a `fn` and after an alias, so the error is reported in all three places.

## Why

Without the error, `Async(*_) { *_ name }` compiles and reads as if the entry used the introduced name, although the entry removes nothing.

## Changes

1. [validation.rs](../../../crates/isograph_compiler/src/validation.rs): `check_types_in_front` reports the message for each name `_` of a `TypeInFront`, and does not add such a name to its list for rule 4.
2. `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs` gets the two tests below.
3. The section about types in front of a selection set in [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) gets one rule: a type in front of a selection set cannot introduce the name `_`.
4. `./scripts/regenerate-lsp-fixtures.sh` writes the new error into `responses.expected` of each fixture whose literal has a `(*_)`. The PR adds no fixture.

No file of a demo and no generated file changes. The API for plugins does not change, so `plugin-api.md` and `writing-a-plugin.md` stay as they are. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`.

## Tests and demo

- One test asserts the message and the text `*_` at the span for `field Pet.PetCard => Async(*_) { *_ name }`.
- One test asserts that `field Pet.PetCard => Async(*_) Result(*_) { name }` has this error at each `*_` and no other error.

A project with the error writes no generated file, so a demo cannot hold it, and the tests show it. `PetDetails` of `demos/pets` shows the valid use of `*_` before a field.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/check-git-status.sh && ./scripts/check-file-names.sh
```

## Depends on

- [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md), for `check_types_in_front`, its list for rule 4 and the test file `types_in_front.rs`.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts. It changes no core library.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- The message says "No type", because `Cell` can introduce a name and is no enum.
- `Async(*_, *now)` gets this error at `*_` and the error of the parentheses of [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) at `Async`.
- The text of the message is a proposal.
