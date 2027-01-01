# Tests and the guide show the type and the plan of a selection with `*_` before a field

behavior-preserving addition

This change adds tests and one section of a guide, and it changes no code of the compiler or of the runtime. It needs the PRs of the minimum in [enum-block-prs.md](./enum-block-prs.md) that remove layers. The error for a type that introduces the name `_` is a PR of its own, [pr-no-type-introduces-underscore.md](../../past/async-enum/pr-no-type-introduces-underscore.md). Nothing in this file is built, and nothing has run.

## What

### What `*_` before a field does

`*_` stands before a field in the place of a name. It is for a layer as a name is, it removes nothing, and its layer stays at the field. [pr-entry-validation.md](./pr-entry-validation.md) says which layer each entry of a field is for.

A `*_` changes the result in exactly two positions.

- Another entry is further from the field, as in `*live *_ name`. That entry is then for a layer inside the layer of the `*_`, which no entry can be for without the `*_`.
- Its layer is one that a starred type would otherwise remove. The owner's rule is that an entry is for its layer also when a starred type of the same type is in scope, and that a starred type removes every layer of its type that has no entry. This file derives the case of `*_` from that rule, and the owner has not stated the case itself: in `field Pet.PetCard => Async* { *_ name }` with `Pet.name: Async<String>`, the `Async` stays at `name`, and `data` is an `Async<{ readonly name: Async<string> }>`.

Everywhere else the layer of a `*_` stays without it. Such a `*_` is valid, and the compiler reports nothing for it. With `Pet.name: Cell<Cell<String>>`, `=> Cell(*live) { *_ *live name }` is the same as `=> Cell(*live) { *live name }`.

Each PR of the minimum already does its part for a `*_`, and this change touches none of that code.

- The parser stores it as `LayerEntry::Stays` ([pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md)).
- `entry_layers` gives its layer `removed_by: None`. A `*_` without a layer gets the error `NoLayer`, and a `*_` gets no other error ([pr-entry-validation.md](./pr-entry-validation.md)).
- `layered_type` writes a layer without a `removed_by` into the type of the field. `plan_block` writes a `Variants` for such a layer if a removed layer is inside it ([pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md)).
- `removeLayers` reads only the `layers` of the plan ([pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md)).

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
2. `check_types_in_front` reports nothing for `Cell*` and `Async(*await)`.
3. `entry_layers` gets the layers `Enum(Option)`, `Cell` and `Enum(Async)` from `type_layers`. `*_` is nearest to the field and is for the `Option`, which gets `removed_by: None`. `Cell*` removes the `Cell`, and `*await` is for the `Async`, whose `removed_by` is the `Async(*await)` of the declaration.
4. `entry_errors` reports nothing. With `*await microchip`, `*await` is for the `Option`, and the author gets `` `*await` is introduced by `Async`, and the layer at its position is `Option`. The entry nearest to `microchip` is for its outermost layer. ``
5. `layered_type` writes `Option<string>` for `microchip`, and `block_type` writes the type of `data` above.
6. The generated plan of the field has two steps, shown without arguments and casts. The compiler has not written this plan.

   ```ts
   const microchipBlock = {
     typesInFront: ['Cell', 'Async.Ready'],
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

A `*_` can be for a `Cell` layer, and the cell then stays at the field. A name further from the field is for a layer inside that cell, so it gets the error of rule 6 of [pr-entry-validation.md](./pr-entry-validation.md).

## Why

The PRs of the minimum give `*_` its effect in four separate parts, and no test of them shows the type and the plan of a declaration with `*_`. These tests do, so that a later change of one part cannot change what `*_` does without a failing test.

## Changes

1. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs) gets two tests and [generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs) gets one, next to the tests that [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) adds there.
2. The guide `docs-website/docs/blocks.md`, which [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) adds, gets a section about `*_` with the literal of `PetDetails` and the type of its `data`.

No file of a demo, of the compiler, of the parser or of `libs` changes.

## Tests and demo

- A test in `param_type.rs` asserts the `data` type of the `Microchip` of the example.
- A test in `param_type.rs` asserts the `data` type `Async<{ readonly name: Async<string> }>` for `field Pet.PetCard => Async* { *_ name }` with `Pet.name: Async<String>`.
- A test in `generated_plan.rs` asserts the text of step 1 of the example with `microchipBlock`.

[pr-entry-validation.md](./pr-entry-validation.md) already has the test of `NoLayer` for a `*_` before a field of the type `String`.

The demo does not change. `PetDetails` of `demos/pets` has `*catch *_ favoritePhrase` since commit 5265ac14a1 on `i2`, and the guide shows that literal.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

- [pr-entry-validation.md](./pr-entry-validation.md), for the layer of each entry in `entry_layers`. Its rule 3 gives a `*_` the layer of a starred type, which the second test of `param_type.rs` and step 3 of the example need.
- [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md) and [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), for the type and the plan of a block and for the guide `blocks.md`. Through the second one, this change depends on every other PR of the minimum in [enum-block-prs.md](./enum-block-prs.md).

## Approval

Tests and docs need no PR and no approval, by "Landing" in `AGENTS.md`.

## Decisions needed before the build

### The owner decides

No question of this change needs the owner.

### Built as written

- A `*_` whose layer stays without it is valid, and nothing is reported for it. The owner decided this.
- `*_` keeps a layer that a starred type would remove, as in `=> Async* { *_ name }`. This file derives it from the owner's rule that an entry is for its layer also when a starred type of the same type is in scope. The owner has not stated it for `*_`.
- A `*_` for a `Cell` layer has no error.
- This change adds no test of `NoLayer` for a `*_`, because [pr-entry-validation.md](./pr-entry-validation.md) has it.
