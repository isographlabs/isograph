# No type in front of a selection set can introduce the name `_`, and the tests, a demo and the docs show `*_` before a field

not behavior-preserving

A literal in which a type introduces the name `_`, as in `Async(*_)`, gets one new error. Every other literal compiles as it does after the PRs of the minimum in [enum-block-prs.md](./enum-block-prs.md). One declaration of `demos/presidents` gets a `*_`, so its generated type and plan change. Nothing in this file is built, and nothing has run.

## What

### What `*_` before a field does

`*_` stands before a field in the place of a name. It is for a layer as a name is, it removes nothing, and its layer stays at the field. [pr-entry-validation.md](./pr-entry-validation.md) says which layer each entry of a field is for.

A `*_` changes the result in exactly two positions.

- Another entry is further from the field, as in `*live *_ name`. That entry is then for a layer inside the layer of the `*_`, which no entry can be for without the `*_`.
- Its layer is one that a starred type would otherwise remove. The owner's rule is that an entry is for its layer also when a starred type of the same type is in scope, and that a starred type removes every layer of its type that has no entry. This file derives the case of `*_` from that rule, and the owner has not stated the case itself: in `field Pet.PetCard => Async* { *_ name }` with `Pet.name: Async<String>`, the `Async` stays at `name`, and `data` is an `Async<{ readonly name: Async<string> }>`.

Everywhere else the layer of a `*_` stays without it. Such a `*_` is valid, and the compiler reports nothing for it. With `Pet.name: Cell<Cell<String>>`, `=> Cell(*live) { *_ *live name }` is the same as `=> Cell(*live) { *live name }`.

Each PR of the minimum already does its part for a `*_`, and this PR changes none of that code.

- The parser stores it as `LayerEntry::Stays` ([pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md)).
- `entry_layers` gives its layer `removed_by: None`. A `*_` without a layer gets the error `NoLayer`, and a `*_` gets no other error ([pr-entry-validation.md](./pr-entry-validation.md)).
- `layered_type` writes a layer without a `removed_by` into the type of the field. `plan_block` writes a `Variants` for such a layer if a removed layer is inside it ([pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md)).
- `removeLayers` reads only the `layers` of the plan ([pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md)).

### What this PR enforces

A type in front of a selection set does not introduce the name `_`.

```tsx
// Pet.name: Async<String>
export const PetCard = iso(`field Pet.PetCard => Async(*await) { *await name }`)(({ data }) => …);
// Error at `*_` in the parentheses: No type can introduce the name `_`. `*_` before a field marks a layer that stays.
export const PetCard = iso(`field Pet.PetCard => Async(*_) { *_ name }`)(({ data }) => …);
```

The `*_` before `name` in the second literal is an entry for the `Async` layer, which stays. It does not refer to the name in the parentheses, so without the error the literal compiles and `Async(*_)` removes no layer.

`check_types_in_front` of [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) reports the error. Its signature does not change.

```rust
// crates/isograph_compiler/src/validation.rs
fn check_types_in_front<'a, TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, types_in_front: impl Iterator<Item = &'a WithSpan<TypeInFront>>, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

- For each name in the parentheses of a type that parsed, it reports the message if the name is `_`. The error is at the name, whose span contains the `*`.
- It reads only the parentheses for this, so the PR adds no memo and no call of a memo, and no struct, enum, variant or function.
- `check_types_in_front` runs for the types after the `=>` of a field declaration, after the `=>` of a `fn` and after an alias, so the error is reported in all three places.

### An example from start to end

```tsx
// Pet.microchip: Option<Cell<Async<String>>>
export const Microchip = iso(`
  field Pet.Microchip => Cell* Async(*await) {
    *await *_ microchip
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<{ readonly microchip: Option<string> }>>;
```

1. The parser stores the entries of `microchip` in written order: `Name(await)` and `Stays`.
2. `check_types_in_front` reads `Cell*` and `Async(*await)`. No name is `_`, so it reports nothing.
3. `entry_layers` gets the layers `Enum(Option)`, `Cell` and `Enum(Async)` from `type_layers`. `*_` is nearest to the field and is for the `Option`, which gets `removed_by: None`. `Cell*` removes the `Cell`, and `*await` is for the `Async`, whose `removed_by` is the `Async(*await)` of the declaration.
4. `entry_errors` reports nothing. With `*await microchip`, `*await` is for the `Option`, and the author gets `` `*await` is introduced by `Async`, and the layer at its position is `Option`. The entry nearest to `microchip` is for its outermost layer. ``
5. `layered_type` writes `Option<string>` for `microchip`, and `block_type` writes the type of `data` above.
6. The generated plan of the field has two steps, shown without arguments and casts. The compiler has not written this plan.

   ```ts
   const microchipBlock = {
     enums: ['Cell', 'Async.Ready'],
     selections: [
       {
         alias: 'microchip',
         layers: {
           kind: 'Variants',
           arms: [
             {
               kind: 'Option.Some',
               payload: {
                 kind: 'Removed',
                 block: 0,
                 index: 0,
                 payload: { kind: 'Removed', block: 0, index: 1, payload: null },
               },
             },
           ],
         },
       },
     ],
   };
   steps: [
     /* 0 */ { kind: 'ConstructField', field: Pet__microchip, data: null, nested: wholeRecord },
     /* 1 */ { kind: 'ConstructOpaqueField', field: removeLayers(microchipBlock, Pet__Microchip), data: [{ alias: 'microchip', valueIndex: 0 }] },
   ],
   ```

7. Makayla has no microchip, so the value of step 0 is `{ kind: 'Option.None', value: null }`. The `Variants` has no arm for `Option.None`, so the walk of `valueOfBlock` ends there and collects no cell. `data` holds `{ kind: 'Async.Ready', value: { microchip: { kind: 'Option.None', value: null } } }`.
8. Mimi has a microchip, so the value of step 0 is `{ kind: 'Option.Some', value: C }` with a cell `C`. The walk takes the arm of `Option.Some` and collects `C`. While `C` holds `Pending`, the walk records it for the entry `'Async.Ready'`, and `data` holds `{ kind: 'Async.Pending', value: null }`.
9. `C` then holds `{ kind: 'Async.Ready', value: '900182' }`. Nothing is recorded, and `data` holds `{ kind: 'Async.Ready', value: { microchip: { kind: 'Option.Some', value: '900182' } } }`.

A `*_` can be for a `Cell` layer, and the cell then stays at the field. A name further from the field is for a layer inside that cell, so it gets the error of [pr-entry-validation.md](./pr-entry-validation.md) for a layer that would leave a cell. [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#the-rules-of-the-main-doc-for-cell) states this case.

## Why

[enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#names) states that no enum can introduce the name `_`, and [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) leaves the error to this PR. Without it, `Async(*_) { *_ name }` compiles and looks as if the entry used the introduced name, although the entry removes nothing. The PRs of the minimum give `*_` its effect in four separate parts, and no test and no demo of them shows the type and the plan of a declaration with `*_`. This PR adds those, so that a later change of one part cannot change what `*_` does without a failing test.

## Changes

The line numbers are those of commit f801893686 on `i2`, before the PRs that this one depends on are built.

1. [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L889-L909): `check_types_in_front`, which [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) adds next to `check_names_in_item`, reports the message for each name `_` in the `IntroducedNames` of a `TypeInFront`, at `LiteralSpan` of the location of that name. It reads the names with `items_that_parsed`, so a name that did not parse is not reported.
2. `crates/isograph_compiler/src/iso_type_tests/enum_blocks.rs`, which [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) adds, gets the test of the error. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L53-L59) gets two tests and [generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs#L743) gets one, next to the tests that [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) adds there.
3. [RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx#L11-L20) gets the literal of "Tests and demo", and the components `FunFact` (lines 52 to 74) and `Birthplace` (lines 76 to 104) become the one component `Facts`. `target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json` writes the generated files of the declaration: `param_type.ts` and `output_type.ts` in `demos/presidents/src/__isograph/entities/President/fields/RevealFunFact`, the `loadable.ts` of `loadFacts` under `demos/presidents/src/__isograph/loadables`, and each file that imports them. `./scripts/regenerate-demo-graphs.sh` writes `graph.dot` and `graph.mmd` again.
4. The section that [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) adds after "Enums" in [isograph-rules.md](../../../docs-website/docs/isograph-rules.md#L140-L147) gets one rule: a type in front of a selection set cannot introduce the name `_`.
5. The guide `docs-website/docs/blocks.md`, which [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) adds, gets a section about `*_` with the literal of `RevealFunFact` and the type of the value that a call of `loadFacts` returns.
6. [presidents-demo.md](../../../docs-website/docs/presidents-demo.md#L47) describes the new literal of `RevealFunFact` in the paragraph of line 47: one cell for both facts, a `Loading…` for each fact, and one message with "Try again" if a request fails. Line 75 stays as it is.
7. `./scripts/regenerate-lsp-fixtures.sh` writes the new error into `responses.expected` of the two fixtures of [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), if a literal there has a `(*_)`. The PR adds no fixture.
8. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. The API for plugins does not change, so `plugin-api.md` and `writing-a-plugin.md` stay as they are. No file of the parser and no file of `libs` changes.

## Tests and demo

- A test in `enum_blocks.rs` asserts the message and the text `*_` at the span for `field Pet.PetCard => Async(*_) { *_ name }`.
- A test in `param_type.rs` asserts the `data` type of the `Microchip` of the example.
- A test in `param_type.rs` asserts the `data` type `Async<{ readonly name: Async<string> }>` for `field Pet.PetCard => Async* { *_ name }` with `Pet.name: Async<String>`.
- A test in `generated_plan.rs` asserts the text of step 1 of the example with `microchipBlock`.

[pr-entry-validation.md](./pr-entry-validation.md) already has the test of `NoLayer` for a `*_` before a field of the type `String`.

The demo change is in `demos/presidents`, because `*_` is not GraphQL. `President.funFact` and `President.birthplace` have the type `Cell<Async<Result<String>>>` after [pr-fields-declare-cell.md](./pr-fields-declare-cell.md). No field of this demo has an `Async` inside another enum, so the `*_` is for the `Async`, which stays, and `*catch` is for the `Result` inside it.

```tsx
// demos/presidents/src/application/components/RevealFunFact.tsx
// before, the literal of pr-explicit-enum-syntax.md with the `Cell*` of pr-fields-declare-cell.md
export const RevealFunFact = iso(`
  field President.RevealFunFact @description(
    "Both requests start at the click."
  ) => {
    loadFacts: fn() => Cell* Async(*await) Result(*catch) {
      name
      *catch *await funFact
      *catch *await birthplace
    }
  }
`)(({ data, self }) => …);
// after
export const RevealFunFact = iso(`
  field President.RevealFunFact @description(
    "Both requests start at the click."
  ) => {
    loadFacts: fn() => Cell(*live) Result(*catch) {
      name
      *catch *_ *live funFact
      *catch *_ *live birthplace
    }
  }
`)(({ data, self }) => …);
```

```tsx
// The value of a call of loadFacts, before:
// ReadonlyCell<Async<Result<{ readonly birthplace: string; readonly funFact: string; readonly name: Name }>>>
// and after:
// ReadonlyCell<Result<{ readonly birthplace: Async<string>; readonly funFact: Async<string>; readonly name: Name }>>
function Facts({ facts, onTryAgain }: { readonly facts: …; readonly onTryAgain: () => void }) {
  const value = useCell(facts);
  if (value.kind === 'Result.Err') {
    return (
      <>
        <p>The facts did not load.</p>
        <button type="button" className="step" onClick={onTryAgain}>
          Try again
        </button>
      </>
    );
  }
  const { name, funFact, birthplace } = value.value;
  return (
    <>
      {funFact.kind === 'Async.Pending' ? <p className="fun-fact-pending">Loading…</p> : <p>{funFact.value}</p>}
      {birthplace.kind === 'Async.Pending' ? (
        <p className="fun-fact-pending">Loading…</p>
      ) : (
        <p>
          {name} was born in {birthplace.value}.
        </p>
      )}
    </>
  );
}
```

- `*live` is nearest to the field and is for the `Cell`, `*_` is for the `Async`, and `*catch` is for the `Result`. The literal has a name for the cell and no `Cell*`, so that no entry stands at a layer of a starred type and the literal does not depend on the rule of [pr-entry-validation.md](./pr-entry-validation.md) for that case.
- Before, the page shows one `Loading…` until both requests have ended. After, each fact has its own `Loading…`, and the fact whose request ends first appears first.
- While a request is `Pending`, its value has no `Result`, so nothing is recorded for `Result(*catch)` and the value of the block is `Ok`. When one request ends with `Err`, the block is `{ kind: 'Result.Err', value: null }`, and the page shows the one message in place of both facts.
- `RevealFunFactComponent` passes `state` to `Facts` in place of `state.funFact`, `state.name` and `state.birthplace`.
- No PR file of the minimum states the function of `RevealFunFact` after [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md). [enum-block-prs.md](./enum-block-prs.md) gives the demos to `pr-demos-use-blocks-everywhere.md`, which is not written. If that PR leaves `RevealFunFact` with another literal, the "before" above is that literal, and the "after" stays.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/presidents/isograph.config.json
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

None of these PRs is on `i2`.

- [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), for `LayerEntry::Stays`, `TypeInFront` and `IntroducedNames`.
- [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md), for `check_types_in_front` and the file `enum_blocks.rs` of the tests.
- [pr-entry-validation.md](./pr-entry-validation.md), for the layer of each entry in `entry_layers` and the error `NoLayer`. At commit f801893686, that file gives a layer of a starred type no entry, so `Async* { *_ name }` has the error `NoLayer` there. The rule of the owner for an entry at such a layer is not in it yet. The second test of `param_type.rs`, and step 3 of the example, in which `*await` stands after a `Cell` that `Cell*` removes, need that file with the rule.
- [pr-cell-is-a-built-in-type.md](./pr-cell-is-a-built-in-type.md) and [pr-fields-declare-cell.md](./pr-fields-declare-cell.md), for the type `Cell<Async<Result<String>>>` of `President.funFact` and `President.birthplace`.
- [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md) and [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), for the type and the plan of a block. Through the second one, this PR depends on every other PR of the minimum in [enum-block-prs.md](./enum-block-prs.md).
- `pr-demos-use-blocks-everywhere.md` of [enum-block-prs.md](./enum-block-prs.md), for the function of `RevealFunFact` that this PR changes.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts. It changes no core library.

## Decisions needed before the build

### The owner decides

1. Which selection of a demo gets a `*_`?
   - `RevealFunFact` of `demos/presidents` gets it, as written above. The page then shows one message for both facts where it shows a message and a "Try again" for each fact today.
   - A declaration of `demos/pets` gets it. Each field of the GraphQL plugin has the type `Cell<Async<Result<T>>>` or `Cell<Async<Result<Option<T>>>>`, so a `*_` there is for a `Result` that stays, with a name for each layer around it. Changes 3, 5 and 6 and the demo part of "Tests and demo" then have that declaration, its component and the generated files of `demos/pets`, and `RevealFunFact` does not change.

### Built as written

- A `*_` whose layer stays without it is valid, and nothing is reported for it. The owner decided this.
- `*_` keeps a layer that a starred type would remove, as in `=> Async* { *_ name }`. This file derives it from the owner's rule that an entry is for its layer also when a starred type of the same type is in scope. The owner has not stated it for `*_`.
- The message says "No type", and [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#names) says "No enum can introduce the name `_`". `Cell` can introduce a name and is no enum.
- `check_types_in_front` reports the error, and not `check_names_in_item`, so that the types after the `=>` of a field declaration have it too.
- `Async(*_, *now)` gets this error at `*_` and the error of the parentheses of [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) at `Async`.
- A `*_` for a `Cell` layer has no error.
- The PR adds no test of `NoLayer` for a `*_`, because [pr-entry-validation.md](./pr-entry-validation.md) has it.
- The text of the message, the name `Facts` and the text "The facts did not load." are proposals.
