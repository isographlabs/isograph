# The `data` of a field is the object of its selection set, with no cell around it

not behavior-preserving

## What

This PR removes the cell that `runPlan` puts around the `data` of every field. The function of a field receives the object of its selection set, and each field in that object keeps its cells. The section ["The type of a selection set"](./enum-layers-in-selection-sets.md#the-type-of-a-selection-set) of enum-layers-in-selection-sets.md has the design, and this is PR 8 of [enum-block-prs.md](./enum-block-prs.md). Nothing in this doc is built, and nothing has run. The line numbers are those of commit 9cda7d7d11 on `i2`.

```ts
// libs/isograph-runtime/src/executionPlan.ts
type FieldInput = {
  readonly data: SelectionData | null; // was ReadonlyCell<SelectionData> | null
  readonly parameters: { readonly [name: string]: unknown };
  readonly self: unknown;
};

// was ({ data }: { readonly data: ReadonlyCell<D> }): D => data.getUnsafe()
export const returnData = <D>({ data }: { readonly data: D }): D => data;

// libs/isograph-runtime/src/cell.ts
// `createConstantCell` is deleted.
```

The generated type of the parameter of a field changes in the same way. For `Pet.PetCard` of `demos/pets`:

```ts
// demos/pets/src/__isograph/entities/Pet/fields/PetCard/param_type.ts, before
export type Pet__PetCard__param = {
  readonly data: ReadonlyCell<{
    readonly age: ReturnType<typeof Pet__age__read<Async<Result<number>>>>;
    readonly id: string;
    readonly name: ReturnType<typeof Pet__name__read<Type0__Result>>;
    readonly tagline: ReturnType<typeof Pet__tagline__read<Type0__Result>>;
  }>;
  readonly parameters: {};
  readonly self: string;
};

// after
export type Pet__PetCard__param = {
  readonly data: {
    readonly age: ReturnType<typeof Pet__age__read<Async<Result<number>>>>;
    readonly id: string;
    readonly name: ReturnType<typeof Pet__name__read<Type0__Result>>;
    readonly tagline: ReturnType<typeof Pet__tagline__read<Type0__Result>>;
  };
  readonly parameters: {};
  readonly self: string;
};
```

One field from start to end, with its reader before and after:

```tsx
export const PetCard = iso(`
  field Pet.PetCard => {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
  return function PetCardComponent() {
    // before
    const pet = useCell(data);
    const name = useCell(pet.name);
    // after
    const name = useCell(data.name);
    return …;
  };
});
```

1. `runPlan` runs the steps of `id`, `name`, `age` and `tagline`. The values of the last three are the cells that their functions returned.
2. For the step of `PetCard`, `selectionData` builds the object `{ age, id, name, tagline }` from these values. `runPlan` passes this object as `data`, where it passed `createConstantCell` of it before.
3. The function of `PetCard` receives the object. The component calls `useCell` on each of the three cells, as before, and no longer on `data`.

The cell around `data` never held a second value, so no component renders at another time than before.

## Why

`runPlan` is the only caller of `createConstantCell`, and the cell that it builds holds one object for its whole life. Every reader calls `useCell(data)` or `data.getUnsafe()` to get that object, and `President.tabTitle` subscribes to a cell whose listener is never called. After this PR, `data` is a cell exactly if `Cell` is the first type in front of the selection set ([enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#what-a-block-removes)), and the executor builds no cell.

## Changes

1. [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L151-L156): `FieldInput.data` is a `SelectionData | null`, and the comment in it is deleted. `returnData` takes `{ readonly data: D }` and returns `data` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L250-L254)). `runPlan` passes `selectionData(step.data, values)` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L349-L353)). The import in line 6 goes away, because these were the only uses of `ReadonlyCell` and of `createConstantCell` in the file.
2. [cell.ts](../../../libs/isograph-runtime/src/cell.ts#L14-L19): delete `createConstantCell`, which has no caller left. The PR of [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md) adds it again with its caller. If that PR is on `i2` first, the function stays.
3. [executionPlan.test.ts](../../../libs/isograph-runtime/test/executionPlan.test.ts#L47): `Input.data` is the object or `null`, `selected` returns `data!` ([executionPlan.test.ts](../../../libs/isograph-runtime/test/executionPlan.test.ts#L72)), and the import of `ReadonlyCell` in line 20 goes away. The test 'both functions of the cell that a field receives return the same object' is deleted ([executionPlan.test.ts](../../../libs/isograph-runtime/test/executionPlan.test.ts#L315-L328)).
4. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L53-L59): the arm `Some(data)` returns `object_type(…)` without `generic_runtime_type(RuntimeTypeName::ReadonlyCell, …)`. `RuntimeTypeName::ReadonlyCell` stays, because the PR of [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md) writes it for the type `Cell`. If this PR lands first, it deletes the variant ([imports.rs](../../../crates/typescript_artifacts/src/imports.rs#L109)), and that PR adds it again.
5. [generate_artifacts.rs](../../../crates/typescript_artifacts/tests/generate_artifacts.rs#L647-L663): the three assertions at the lines 663, 1159 and 1224 expect the object without `ReadonlyCell<…>`. The tests at the lines 647 and 1211 get the names `data_is_null_without_a_selection_set_and_an_empty_record_with_an_empty_selection_set` and `a_selection_set_with_one_selection_is_an_object_type_with_one_member`.
6. The 22 functions that read `data` through the cell read the object. `useCell(data)` and `data.getUnsafe()` become `data`, and an import of `useCell` without another use goes away.
   - `demos/pets/src`: [PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L13), [PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx#L11), [PetPage.tsx](../../../demos/pets/src/PetPage.tsx#L23) and [HomePage.tsx](../../../demos/pets/src/HomePage.tsx#L82). The type `Pets` of `HomePage.tsx` becomes `Root__HomePage__param['data']` ([HomePage.tsx](../../../demos/pets/src/HomePage.tsx#L99)).
   - `demos/presidents/src/application/components`: [TimelineRow.tsx](../../../demos/presidents/src/application/components/TimelineRow.tsx#L36), [Portrait.tsx](../../../demos/presidents/src/application/components/Portrait.tsx#L20) (lines 20 and 22), [Card.tsx](../../../demos/presidents/src/application/components/Card.tsx#L32), [NameplateControls.tsx](../../../demos/presidents/src/application/components/NameplateControls.tsx#L14), [Nameplate.tsx](../../../demos/presidents/src/application/components/Nameplate.tsx#L53), [RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx#L24), [Stepper.tsx](../../../demos/presidents/src/application/components/Stepper.tsx#L39), [ZoomablePortrait.tsx](../../../demos/presidents/src/application/components/ZoomablePortrait.tsx#L17) (lines 17 and 40) and [Lineage.tsx](../../../demos/presidents/src/application/components/Lineage.tsx#L31).
   - `demos/presidents/src/application/pages`: [LineagePage.tsx](../../../demos/presidents/src/application/pages/LineagePage.tsx#L38), [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx#L82-L83), [GalleryPage.tsx](../../../demos/presidents/src/application/pages/GalleryPage.tsx#L67) and [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L60) (lines 60 and 71).
   - [tabTitle.ts](../../../demos/presidents/src/application/tabTitle.ts#L19-L32): line 19 reads `data.name`. The subscription in line 26 and `unsubscribe()` in line 32 are deleted, and `showName(data)` takes their place.
   - [fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L50): `Term.yearsInOffice` (line 50), `PresidentRef.fetch` (line 150) and `TermRef.fetch` (line 193).
7. Generated files. `pnpm --filter pets-demo iso compile` and `pnpm --filter presidents-demo iso compile` write the 22 files `param_type.ts` of these fields under `src/__isograph/entities`, 4 in `demos/pets` and 18 in `demos/presidents`. No generated plan changes. `./scripts/regenerate-lsp-fixtures.sh` changes no file, because no expected file has the text `ReadonlyCell`, and the functions of the fixtures return `data` as it is.
8. Tests of the demos. [app.test.ts](../../../demos/pets/test/app.test.ts#L12-L17): `PetPageData` is `Root__PetPage__param['data']`, and the function of `PetPage` returns `data`. [graphqlPages.test.ts](../../../demos/pets/test/graphqlPages.test.ts#L235-L237): `petsOf` casts the page to `{ readonly pets: ReadonlyCell<unknown> }` and reads `.pets`. [generatedPlan.test.ts](../../../demos/presidents/test/generatedPlan.test.ts#L7-L12) changes as `app.test.ts` does. The files `run.expected` of `demos/pets` do not change, because `show` unwraps every cell ([fixture.ts](../../../demos/pets/test/fixture.ts#L105-L107)).
9. [README.md](../../../README.md#L23) (lines 23 and 41) and [\_petCard.mdx](../../../docs-website/src/pages/_petCard.mdx#L16) (lines 16 and 33, and the import in line 2): the components read `data` without `useCell`.
10. The 22 pages under `docs-website/docs` that show `useCell(data)`, `data.getUnsafe()` or `data.subscribe`. Each example reads `data` as the object, an import of `useCell` without another use goes away, and each sentence that says that `data` is a cell is corrected.
    - [index.md](../../../docs-website/docs/index.md#L39) (lines 39, 49, 68 and 102), [fields.md](../../../docs-website/docs/fields.md#L111) (111, 130, 165, 187, 225 and 235), [parameters.md](../../../docs-website/docs/parameters.md#L28) (28 and 58), [match.md](../../../docs-website/docs/match.md#L37) (37, 75, 97, 124 and 150), [pagination.md](../../../docs-website/docs/pagination.md#L195) (195, 213, 316 and 339), [loadable-fields.md](../../../docs-website/docs/loadable-fields.md#L44) (44 and 126), [refetching.md](../../../docs-website/docs/refetching.md#L40) (40) and [mutations.md](../../../docs-website/docs/mutations.md#L48) (48 and 108).
    - [local-updates.md](../../../docs-website/docs/local-updates.md#L44) (44, 59, 70, 81, 122 and 154), [external-data-sources.md](../../../docs-website/docs/external-data-sources.md#L143) (143 and 193), [data-driven-dependencies.md](../../../docs-website/docs/data-driven-dependencies.md#L73) (73, 99 and 157), [isograph-rules.md](../../../docs-website/docs/isograph-rules.md#L51) (51, 64, 97 and 119), [troubleshooting.md](../../../docs-website/docs/troubleshooting.md#L112) (112), [faq.md](../../../docs-website/docs/faq.md#L37) (37 and 39) and [presidents-demo.md](../../../docs-website/docs/presidents-demo.md#L63) (63).
    - [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#L132) (132, 154 and 462 to 467), [graphql.md](../../../docs-website/docs/plugins/graphql.md#L66) (66 and 186), [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md#L145) (145 and 148), [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#L362) (362), [writing-a-plugin.md](../../../docs-website/docs/plugins/writing-a-plugin.md#L219) (219, 379 and 469), [generated-artifacts.md](../../../docs-website/docs/how-isograph-works/generated-artifacts.md#L101) (101 and 112) and [babel-plugin.md](../../../docs-website/docs/how-isograph-works/babel-plugin.md#L62) (62 and 67).
11. `~/code/pico/plan-iso/i2/known-bugs.md`: delete the line "(Postponed idea, January 1) The `data` of a field is always a cell. The compiler could instead give a plain object when nothing in the selection set can change, and a cell only otherwise."

## Tests and demo

- Both demos run as before. Their 22 functions and the three tests of item 8 read `data` as an object.
- The tests of items 3 and 5 assert the new type of `data` and the new value.
- No test is added, because the PR removes a wrapper and adds no behavior.

## Checks

An agent runs `cargo` through `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test
cargo udeps --locked --workspace --all-targets
pnpm --filter presidents-demo iso compile && pnpm --filter pets-demo iso compile && ./scripts/check-git-status.sh
./scripts/regenerate-lsp-fixtures.sh && ./scripts/check-git-status.sh
./scripts/check-file-names.sh
pnpm run format-prettier && ./scripts/check-git-status.sh
pnpm run lint --deny-warnings
pnpm compile-libs
pnpm --filter @isograph/runtime test
pnpm --filter @isograph/react test
pnpm --filter @isograph/react-19-tests test
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm --filter @isograph/babel-plugin build && pnpm --dir docs-website build
```

## Depends on

No PR that is not on `i2`. It does not depend on [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md), and it lands before or after it. Items 2 and 4 say what differs with the order.

## Approval

The owner approves this PR, after a subagent that did not write it has reviewed it. It changes the type of `data` that the function of every field of an author receives, and `AGENTS.md` says that the APIs for authors do not change without the owner's approval. It changes no core library: `@isograph/runtime` is not one of them, and no file of `@isograph/react` changes.

## Decisions needed before the build

The owner decides:

No question of this PR needs the owner.

Built as written:

- `createConstantCell` is deleted, and the PR of [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md) adds it again. The other option keeps an exported function without a caller for the time between the two PRs.
- `returnData` stays, with the new signature, because the generated plans pass it as the `field` of a step that returns its `data`.
- `President.tabTitle` loses its subscription and gets no other one. The `name` in its `data` is a plain string, so the title is set once, as today.
