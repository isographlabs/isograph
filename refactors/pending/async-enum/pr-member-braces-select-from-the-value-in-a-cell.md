# The braces after a member of a struct whose type starts with `Cell` select from the value in the cell

not behavior-preserving

This PR is not built, and nothing in this file has run. It starts from the commits of [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md) and [pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md), which are not built either.

```text
// struct Kennel { favorite: Cell<Pet> }
// Root.kennel: Kennel

=> Cell* { kennel { favorite { name } } }
Before this PR, an error at `name`: Field `Cell<Pet>.name` is not defined.
After it, valid. `data.kennel.favorite` is a ReadonlyCell<{ name: … }>.
```

A member is a field, so it gets what a field with a function has after the two PRs before this one: the braces and a `match` are on the value in the `Cell` layers at the outside of its type, and they need a `Cell` in front of a selection set that removes those layers.

## What

### What changes for an author

1. Braces and a `match` after a member whose type has `Cell` layers at its outside are on the type inside those layers.

   ```text
   // struct SillyPet { mood: Cell<SillyMood> }

   => Cell* { sillyPet { mood { when Hungry { wants } } } }
   Valid. `data.sillyPet.mood` is a ReadonlyCell<{ Hungry: { wants: string } | null }>.
   ```

2. Without a `Cell` in front that removes each of those layers, they are the error of [pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md).

   ```text
   => { sillyPet { mood { when Hungry { wants } } } }
   An error at `mood`: The braces after `mood` are on the value in its `Cell`, and no `Cell` in front of a selection set around `mood` removes that cell.
   ```

3. A member that is selected without braces and without a `match` gives the reader a `ReadonlyCell` of its value, as before.

A member whose outermost type is `Array<X>` keeps what it has today, and so does a `Cell` inside an enum layer of a member.

### The changes of the compiler

- `field_target` ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs)) returns `inside_cells()` of the declared type for `SelectableFunction::SelectMember` too, in the arm that PR 2521 added for a field with a function. `selected_target` does not change.
- `selections_inside_cell_errors` of [pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md) goes on for `SelectableFunction::SelectMember` too.
- `function_expression` ([generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs)) writes `constructOnCellValue(…)` of [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md) around `selectMember('mood')`, once for each `Cell` layer at the outside of the type of the member.

  ```ts
  // before
  field: selectMember('mood'),
  // after
  field: constructOnCellValue(selectMember('mood')),
  ```

- `param_type.rs` writes `ReadonlyCell<…>` around the type of a selection of such a member, once for each of those layers. For a selection without braces, the type is the one of today.

No new struct, enum or function is needed, and the API for plugins does not grow.

### An example from start to end

1. The plugin `isograph_test_plugin` declares the member `mood: Cell<SillyMood>` of `SillyPet`, and its function `sillyPet` returns `mood: createCell({ kind: 'SillyMood.Hungry', value: { wants: 'a bone' } })`.
2. `MountRushmorePage` has `=> Cell* { … sillyPet { mood { when Hungry { wants } } } }`. `field_target` returns `SillyMood` for `mood`, so `when Hungry` is valid. `Cell*` removes the `Cell` of `mood`, so the check reports nothing.
3. The step of `mood` in the generated plan has `field: constructOnCellValue(selectMember('mood'))`. At run time, it constructs the `when` on the value that the cell holds, and its value is a cell.
4. The component reads it with `const mood = useCell(sillyPet.mood);` and shows `mood.Hungry?.wants`.

## Why

The owner decided that the function of a field that declares `Cell` returns the cell. A member of a struct already does that, so a member and a field with a function are the same thing at run time, and the braces on both follow one rule.

## Changes

1. `field_target`, `selections_inside_cell_errors`, `function_expression` and `param_type.rs`, as above.
2. [lib.rs](../../../crates/isograph_test_plugin/src/lib.rs) of `isograph_test_plugin`: the member `mood` of `SillyPet` gets the type `Cell<SillyMood>`, and `sillyPet` returns the cell of step 1. In [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx), the literal stays, and the component gets the line of step 4.
3. [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) gets the sentence that the rule for a field with a function holds for a member.

## Tests and demo

- A test in `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs` asserts no error for the valid literal of item 1 and the message of item 2.
- A test in `generate_artifacts.rs` asserts `constructOnCellValue(selectMember('favorite'))` in the plan and `ReadonlyCell<` around the object of the braces in `param_type.ts`, for `=> Cell* { kennel { favorite { name } } }`.

`demos/presidents` shows the member with `SillyPet.mood`. No reader of a demo stops compiling with this PR.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

- [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md), for `constructOnCellValue`.
- [pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md), for the check.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts and what the braces on a member with a `Cell` select from.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- A field that is declared on `Cell<T>`, such as `field<T> Cell<T>.describe`, cannot be selected in the braces after such a member any more. Before this PR, those braces are on the `Cell`, so it can. The owner decided that a reader can only remove a `Cell` for now, with a `Cell` in front of a selection set. Fields on `Cell<T>` are a postponed idea in `~/code/pico/plan-iso/i2/known-bugs.md`.
- The plan has `constructOnCellValue(…)` around `selectMember(…)` for every selection of such a member, also for one without braces. Its reader gets a `ReadonlyCell` of the value, which is another object than the cell that the struct holds.
- The demo is `SillyPet.mood`, whose cell never changes.
