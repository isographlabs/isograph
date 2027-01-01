# `Cell<T>` is a built-in type with a TypeScript type

not behavior-preserving

## What

This PR declares the entity `Cell<T>` in `built_ins.iso`, next to `Array<T>`, and gives it the TypeScript type `ReadonlyCell<T>` of `@isograph/runtime`. `Cell` is an entity like every other one, so it can be written wherever a type can: after `to`, in the type of a parameter, of a member and of a payload, and as a type argument. No enum for a type of iso gets a variant for it. `OpaqueBuiltIn` and `NativeType` get one, as they have one for `Array`, because they are how a provided entity gets its TypeScript type.

The compiler part is built. It is commit beb37fe643 in the worktree `~/code/i2-worktrees/cell-type`, on top of the PR for `_` (PR 2513, commit cc2d8c4c1b), and it is not pushed. The results below come from running the compiler and TypeScript on that commit. The demo change and the docs pages of this file are not in the commit, and they are not run. The links go to the code on `i2` at commit 9cda7d7d11.

```iso
entity Cell<T> @readonly @provided @description(
  "A value of the type `T` that can change."
)
```

```rust
// crates/iso_types/src/built_in.rs
pub enum OpaqueBuiltIn {
    Array,
    Boolean,
    Cell,
    Number,
    Root,
    String,
    Unit,
}

// crates/typescript_artifacts/src/native_type.rs
pub(crate) enum NativeType {
    String,
    Number,
    Boolean,
    Array,
    Cell,
    Null,
}
```

One declaration from start to end, which is the demo change of this PR:

```ts
export const funFact = iso(`
  field President.funFact(
    cache: ResponseCache @global
  ) to Cell<Async<Result<String>>> @disposable @description(
    "Each construction sends its own request, unless the fetch cache is on."
  )
`)(({ parameters: { cache }, self }) =>
  logLifetime(`President(${self}).funFact`, () => {
    const [wrapper, cancel] = cache.fetch<string>(`/fun-fact?id=${self}`);
    return [applyDirectly(loaded(wrapper)), cancel];
  }),
);
```

```tsx
export const RevealFunFact = iso(`
  field President.RevealFunFact => {
    loadFacts: fn() => {
      name
      funFact
      birthplace
    }
  }
`)(…);

function FunFact({ funFact }: { readonly funFact: ReadonlyCell<Async<Result<string>>> }) {
  const value = useCell(funFact);
  …
}
```

1. The parser returns a `TypeAnnotation` with the name `Cell` and one type argument. It does this today.
2. The compiler finds the entity `Cell` of `built_ins.iso`, checks the number of its type arguments, and returns an `IsoType::Entity` with the name `Cell`, as it returns one with the name `Array` for `Array<Pet>`.
3. `typescript_artifacts` writes `ReadonlyCell<Async<Result<string>>>` for the type, with the import from `@isograph/runtime`. The overload of `iso` for `funFact` demands a function that returns an `ItemCleanupPair<ConstructedField<ReadonlyCell<Async<Result<string>>>>>`.
4. `loaded(wrapper)` is a `ReadonlyCell<Async<Result<string>>>`, and `applyDirectly` makes the `ConstructedField` whose record is that cell. `latestRecord(loaded(wrapper))`, which the function returns today, is a type error there.
5. `RevealFunFact` selects `funFact` without braces and without a `match`, so it reads the record as it is. `state.funFact` is the cell, and `FunFact` reads it with `useCell`. The reader does not change.

What the built commit does, by running it:

- A field with `to Cell<Async<Result<String>>>` demands a `ConstructedField<ReadonlyCell<Async<Result<string>>>>` from its function. `applyDirectly(cell)` type checks, and `latestRecord(loaded(…))` does not. So no field can declare its `Cell` and keep a function that returns `latestRecord(…)`.
- Braces on a field with `to Cell<Async<Result<Pet>>>` are the error "Field `Cell<Async<Result<Pet>>>.name` is not defined." A `match` on it is the error "… is an opaque entity, so it has no variants to match." Both are today's messages for an opaque entity.
- `to Cell<_>` and `to Cell<Async<Result<_>>>` infer the exact type with the overload of the PR for `_`. With `to Cell<_>`, a cell with `set` reaches the reader as a `ReadonlyCell`, without `set`.
- `Cell<String>` is valid as the type of a parameter, of a member and of a payload. No value that iso can write is a cell, so only a variable of that type can be passed as the argument.
- A project that declares an entity `Cell` gets "Entity `Cell` is defined more than once."
- Completion of a type offers `Cell` with its description, as the regenerated case `type-completion` shows.

What this PR does not do:

- The braces of a field do not go through a `Cell`, and a `match` on a `Cell` does not get a message of its own. [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#a-selection-set-without-cell-in-front) has the design of both. The message for a `match` is change 3 of [pr-fields-declare-cell.md](./pr-fields-declare-cell.md). The braces are in no PR file yet: [pr-fields-declare-cell.md](./pr-fields-declare-cell.md) and [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md) both expect them from this PR. [pr-fields-declare-cell.md](./pr-fields-declare-cell.md) is the first PR with a reader that has braces on a field that declares `Cell`, so the change belongs there, together with what the function of such a field returns.
- No field of a plugin declares a `Cell`, and no reader gets `Cell*`.

## Why

A block can remove a cell only where the declared type says that a cell stands, and the executor never inspects a value to find one. This PR gives the types that fact before any block reads it. `Cell` is a declared entity, so its hover, its definition, its use in every type and the check of its type arguments come from the code for every entity, and the PR adds none.

## Changes

1. [built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso#L12-L14): the declaration of `Cell<T>` above, between `Boolean` and `Never`. Built.
2. [built_in.rs](../../../crates/iso_types/src/built_in.rs#L25-L32): `OpaqueBuiltIn::Cell`. With the variant, `provided_error` accepts `@provided` on the declaration ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L542-L543)). Built.
3. [native_type.rs](../../../crates/typescript_artifacts/src/native_type.rs#L5-L24): `NativeType::Cell`, which `native_type` returns for `OpaqueBuiltIn::Cell`. The types artifact then writes no alias for `Cell`, as for `Array`. Built.
4. [iso_type_alias.rs](../../../crates/typescript_artifacts/src/iso_type_alias.rs#L40): the arm `Some(NativeType::Cell) => imports.runtime_type_identifier(RuntimeTypeName::ReadonlyCell)?` below the arm of `Array`, and `NativeType::Cell` in the arm of `Array` in `wrapper_form` ([iso_type_alias.rs](../../../crates/typescript_artifacts/src/iso_type_alias.rs#L65)). The function of the first arm is `typescript_entity_type` on `i2` and `typescript_type` after the PR for `_`. Built.
5. Generated files and fixtures. The copy of `built_ins.iso` of each demo under `src/__isograph/sources` gets the declaration. 92 files `entities.expected` under `crates/isograph_cli/tests/fixtures` get the line of `Cell`, and 26 other expected files get the positions in `built_ins.iso` that moved down and `Cell` in a list of types. Built.
6. [fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L56-L67): `President.funFact` declares `to Cell<Async<Result<String>>>`, and its function returns `[applyDirectly(loaded(wrapper)), cancel]`. `pnpm --filter presidents-demo iso compile` and `./scripts/regenerate-demo-graphs.sh` write the generated files: the overload of `funFact` in `iso.ts`, the type of `funFact` in `President/fields/RevealFunFact/param_type.ts`, and the line of `President.funFact` in `graph.mmd`. [RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx#L11-L20) does not change. Not built.
7. Docs under `docs-website/docs`. `Cell<T>` joins the built-in types in [fields.md](../../../docs-website/docs/fields.md#L47), in [isograph-rules.md](../../../docs-website/docs/isograph-rules.md#L34) and in [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#L36) at the lines 36, 228 and 469. [presidents-demo.md](../../../docs-website/docs/presidents-demo.md#L47) says that `funFact` has the type `Cell<Async<Result<String>>>`, which says that its value is a cell. Not built.

## Tests and demo

`AGENTS.md` says that the demo and the tests exercise everything new in the first PR where that is possible, and that `demos/presidents` has what is not GraphQL. One field of `demos/presidents` can declare a `Cell` with what is built, so this PR has it.

- `President.funFact` is that field. `RevealFunFact` is its only reader, and it selects the field without braces and without a `match` and reads the value with `useCell`. The reader gets a `ReadonlyCell<Async<Result<string>>>` before and after, so the page shows the same. Before, that cell was the one that `latestRecord` made. After, it is the cell of `loaded`.
- `President.isFavorite` and `President.zoom` return a cell and have no `to`. They cannot declare `to Cell<…>` or `to Cell<_>`, because `NameplateControls` and `ZoomControls` call `set` on the cell, and a declared `Cell` gives the reader a `ReadonlyCell`.
- The other eleven functions that return `latestRecord(…)` have a reader with a `match` or with braces, which is an error at a `Cell` in this PR. They change in [pr-fields-declare-cell.md](./pr-fields-declare-cell.md).
- That the reader of `funFact` type checks after change 6 is derived from `applyDirectly`, whose `readerSelectionSet` returns what `read` returns ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L190-L203)). No one has run it.
- No new fixture case. The errors for braces, for a `match`, for a written value and for a second entity `Cell` are today's errors for every opaque entity and every built-in name, and existing cases assert them.

## Checks

An agent runs `cargo` through `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test
cargo run --locked --bin build_json_schema && ./scripts/check-git-status.sh
cargo udeps --locked --workspace --all-targets
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/presidents/isograph.config.json
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/pets/isograph.config.json
pnpm --filter presidents-demo iso compile && pnpm --filter pets-demo iso compile && ./scripts/check-git-status.sh
./scripts/regenerate-demo-graphs.sh && ./scripts/check-git-status.sh
./scripts/check-file-names.sh
pnpm run format-prettier && ./scripts/check-git-status.sh
pnpm run lint --deny-warnings
pnpm compile-libs
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
```

## Depends on

The built commit is on top of the PR for `_` ([opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md), PR 2513), which is not on `i2`. The four source changes read nothing that PR adds, and only the name of the function in change 4 differs. The result for `to Cell<_>` needs the overload of that PR. [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) and this PR do not depend on each other.

## Approval

The owner approves this PR, after a subagent that did not write it has reviewed it. It adds a built-in type that an author can write, and `AGENTS.md` says that the iso syntax and the APIs for authors do not grow without the owner's approval.

## Decisions needed before the build

The owner decides:

No question of this PR needs the owner. What the function of a field that declares `Cell` returns when its reader has braces or a `match` is a question of [pr-fields-declare-cell.md](./pr-fields-declare-cell.md#decisions-needed-before-the-build).

Built as written:

- The label is `not behavior-preserving`, because the generated `built_ins.iso` of every project changes, a project that declares an entity `Cell` gets an error, and the function of `President.funFact` changes.
- One demo field declares `Cell`, and it is `President.funFact`. `President.birthplace` has the same reader and stays for [pr-fields-declare-cell.md](./pr-fields-declare-cell.md).
- The compiler has no static `CELL` next to `ARRAY`, because nothing in this PR compares a name with it. The first PR that has to know that a layer is a cell adds it.
- A field can be declared on `Cell<T>`, as on every entity, and braces on a field of the type `Cell<Pet>` select such a field.
- The description of `Cell` in `built_ins.iso` is the text of the built commit.
